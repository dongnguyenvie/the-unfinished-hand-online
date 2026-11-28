//! The client's zone replica (`docs/specs/mmo.md` §9.3): what the server sent, by wire id, in a
//! ring of the last frames, sampled `INTERP_TICKS` behind for drawing. Sized in `new`.

use crate::error::DecodeError;
use crate::zone::delta::{ZDeltaReader, ZRecord};
use crate::zone::entity::{ZEntity, ZONE_MAX_IDS, ZoneQuant};
use crate::zone::info::{EntityInfo, EntityInfoReader};

/// Remote entities are drawn this many ticks behind the newest frame (100 ms at 20 Hz).
pub const INTERP_TICKS: f32 = 2.0;
const RING: usize = 4;
const N: usize = ZONE_MAX_IDS as usize;

/// One entity as drawn: world units, radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZView {
    pub id: u16,
    pub generation: u8,
    pub kind: u8,
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub yaw: f32,
    /// `0..=1`.
    pub hp: f32,
    pub flags: u16,
    pub action: u8,
    /// `0..=1`.
    pub action_t: f32,
    pub status: u16,
}

pub struct ZReplica {
    quant: ZoneQuant,
    /// `RING` frames of `N` entities; `ticks[r]` is the tick of frame `r`.
    frames: Vec<ZEntity>,
    live: Vec<bool>,
    ticks: [u32; RING],
    /// Frames received (`frames[(head - 1) % RING]` is the newest).
    head: usize,
    info: Vec<EntityInfo>,
    info_ok: Vec<bool>,
    /// The ids live in the newest frame, for `sample`.
    ids: Vec<u16>,
    views: Vec<ZView>,
}

impl Default for ZReplica {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Shortest-arc lerp of 10-bit yaws, in steps.
#[inline]
fn lerp_yaw(a: u16, b: u16, t: f32) -> f32 {
    let mut d = i32::from(b) - i32::from(a);
    if d > 512 {
        d -= 1024;
    } else if d < -512 {
        d += 1024;
    }
    let v = f32::from(a) + d as f32 * t;
    if v < 0.0 {
        v + 1024.0
    } else if v >= 1024.0 {
        v - 1024.0
    } else {
        v
    }
}

impl ZReplica {
    pub fn new() -> Self {
        Self {
            quant: ZoneQuant::new((0, 0)),
            frames: vec![ZEntity::default(); RING * N],
            live: vec![false; RING * N],
            ticks: [0; RING],
            head: 0,
            info: vec![EntityInfo::default(); N],
            info_ok: vec![false; N],
            ids: Vec::with_capacity(N),
            views: Vec::with_capacity(N),
        }
    }

    /// Forgets everything (welcome, resync). `origin` is the zone minimum corner.
    pub fn reset(&mut self, origin: (i32, i32)) {
        self.quant = ZoneQuant::new(origin);
        self.live.fill(false);
        self.ticks = [0; RING];
        self.head = 0;
        self.info_ok.fill(false);
        self.ids.clear();
        self.views.clear();
    }

    pub fn quant(&self) -> &ZoneQuant {
        &self.quant
    }

    /// The tick of the newest frame, if any.
    pub fn newest_tick(&self) -> Option<u32> {
        (self.head > 0).then(|| self.ticks[(self.head - 1) % RING])
    }

    #[inline]
    fn newest(&self) -> usize {
        (self.head + RING - 1) % RING
    }

    /// The newest record of `id`.
    pub fn get(&self, id: u16) -> Option<&ZEntity> {
        if self.head == 0 || usize::from(id) >= N {
            return None;
        }
        let at = self.newest() * N + usize::from(id);
        self.live[at].then(|| &self.frames[at])
    }

    /// The `EntityInfo` of `id` for the generation held now.
    pub fn info(&self, id: u16) -> Option<&EntityInfo> {
        let e = self.get(id)?;
        let i = usize::from(id);
        (self.info_ok[i] && self.info[i].generation == e.generation && self.info[i].kind == e.kind)
            .then(|| &self.info[i])
    }

    /// Applies one `ZoneDelta`. Returns its header. A bad message leaves the newest frame as it
    /// was (the frame being written is dropped).
    pub fn apply_delta(&mut self, msg: &[u8]) -> Result<crate::delta::DeltaHeader, DecodeError> {
        let (header, mut reader) = ZDeltaReader::new(msg)?;
        if let Some(t) = self.newest_tick()
            && header.tick <= t
        {
            return Err(DecodeError::BadValue);
        }
        let prev = (self.head > 0).then(|| self.newest());
        let cur = self.head % RING;
        let (c0, c1) = (cur * N, cur * N + N);
        match prev {
            Some(p) => {
                let (p0, p1) = (p * N, p * N + N);
                self.frames.copy_within(p0..p1, c0);
                self.live.copy_within(p0..p1, c0);
            }
            None => self.live[c0..c1].fill(false),
        }
        loop {
            let frames = &self.frames;
            let live = &self.live;
            let base = |id: u16| {
                let i = usize::from(id);
                (i < N && live[c0 + i]).then(|| frames[c0 + i])
            };
            let rec = reader.next(base)?;
            match rec {
                None => break,
                Some(ZRecord::Upsert(e)) => {
                    let i = usize::from(e.id);
                    if i >= N {
                        return Err(DecodeError::BadValue);
                    }
                    self.frames[c0 + i] = e;
                    self.live[c0 + i] = true;
                }
                Some(ZRecord::Remove(id)) => {
                    let i = usize::from(id);
                    if i >= N {
                        return Err(DecodeError::BadValue);
                    }
                    self.live[c0 + i] = false;
                }
            }
        }
        self.ticks[cur] = header.tick;
        self.head += 1;
        self.ids.clear();
        for i in 0..N {
            if self.live[c0 + i] {
                self.ids.push(i as u16);
            }
        }
        Ok(header)
    }

    /// Applies one `EntityInfo` message. Returns the number of records.
    pub fn apply_info(&mut self, msg: &[u8]) -> Result<usize, DecodeError> {
        let mut r = EntityInfoReader::new(msg)?;
        let mut n = 0;
        while let Some(e) = r.next_info()? {
            let i = usize::from(e.id);
            if i < N {
                self.info[i] = e;
                self.info_ok[i] = true;
                n += 1;
            }
        }
        Ok(n)
    }

    /// Changes the level in the held `EntityInfo` of `id` (a `LevelUp` event).
    pub fn set_level(&mut self, id: u16, level: u8) {
        if let Some(i) = self.info.get_mut(usize::from(id)) {
            i.level = level;
        }
    }

    /// The entities at `render_tick` (fractional), interpolated between the two frames around
    /// it; an entity new since the older frame is drawn at its newest record. Clamped to the
    /// frames held. The own avatar is drawn like the others: the client overrides it with its
    /// prediction.
    pub fn sample(&mut self, render_tick: f64) -> &[ZView] {
        self.views.clear();
        if self.head == 0 {
            return &self.views;
        }
        let newest = self.newest();
        let held = self.head.min(RING);
        // The two frames around `render_tick`.
        let mut b = newest;
        let mut a = newest;
        let mut t = 0.0f32;
        for k in 1..held {
            let older = (self.head - 1 - k) % RING;
            let (to, tb) = (f64::from(self.ticks[older]), f64::from(self.ticks[b]));
            if render_tick >= to {
                a = older;
                t = if tb > to {
                    ((render_tick - to) / (tb - to)).clamp(0.0, 1.0) as f32
                } else {
                    1.0
                };
                break;
            }
            b = older;
            a = older;
            t = 0.0;
        }
        if a == b {
            t = 1.0;
        }
        let q = self.quant;
        for &id in &self.ids {
            let i = usize::from(id);
            let eb = self.frames[newest * N + i];
            // Interpolate inside the chosen pair; `b` may be older than the newest frame.
            let (from, to) = if self.live[b * N + i] {
                let e1 = self.frames[b * N + i];
                let e0 = if self.live[a * N + i] {
                    let e0 = self.frames[a * N + i];
                    (e0.generation == e1.generation && e0.kind == e1.kind).then_some(e0)
                } else {
                    None
                };
                (e0.unwrap_or(e1), e1)
            } else {
                (eb, eb)
            };
            let (x, z, yaw) = (
                lerp(from.x as f32, to.x as f32, t),
                lerp(from.y as f32, to.y as f32, t),
                lerp_yaw(from.yaw, to.yaw, t),
            );
            self.views.push(ZView {
                id,
                generation: eb.generation,
                kind: eb.kind,
                x: x / crate::zone::entity::POS_SCALE + q.origin[0],
                z: z / crate::zone::entity::POS_SCALE + q.origin[1],
                vx: q.world_vel(to.vx),
                vz: q.world_vel(to.vy),
                yaw: yaw * (core::f32::consts::TAU / 1024.0),
                hp: f32::from(to.hp) / 255.0,
                flags: to.flags,
                action: to.action,
                action_t: f32::from(to.action_t) / 255.0,
                status: to.status,
            });
        }
        &self.views
    }

    /// The views of the last `sample`.
    pub fn views(&self) -> &[ZView] {
        &self.views
    }

    pub fn views_mut(&mut self) -> &mut [ZView] {
        &mut self.views
    }
}
