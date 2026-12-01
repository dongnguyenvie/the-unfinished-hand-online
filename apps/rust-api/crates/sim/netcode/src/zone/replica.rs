//! The client's zone replica (`docs/specs/mmo.md` §9.3): what the server sent, by wire id, in a
//! ring of the last frames, sampled for drawing at the render tick of `interp::RenderClock`.
//! Between two frames an entity is interpolated; past the newest frame (a late snapshot) it goes
//! on along its last velocity for at most `EXTRAP_MAX_S`, then holds; when the late frame comes,
//! the jump between what was drawn and the new data is blended away over `BLEND_S`. Sized in
//! `new`.

use crate::error::DecodeError;
use crate::zone::delta::{ZDeltaReader, ZRecord};
use crate::zone::entity::{POS_SCALE, ZEntity, ZONE_MAX_IDS, ZoneQuant, zaction, zflags};
use crate::zone::info::{EntityInfo, EntityInfoReader};

/// Frames held: the render delay (at most `interp::DELAY_MAX` ticks) and the burst after a
/// retransmit hold (a 400 ms hold is 8 frames at 20 Hz) fit.
const RING: usize = 16;
const N: usize = ZONE_MAX_IDS as usize;
/// Extrapolation past the newest frame lasts at most this long (s); then the entity holds.
pub const EXTRAP_MAX_S: f32 = 0.2;
/// Faster than this (units/s) is a blink or a knock, not a walk: not extrapolated.
const EXTRAP_SPEED_MAX: f32 = 40.0;
/// A move of more than this between two frames a tick apart (units) is a teleport: drawn at
/// once, not slid, and not extrapolated.
const TELEPORT_PER_TICK: f32 = 4.0;
/// Time constant of the blend back after a late frame (s).
const BLEND_S: f32 = 0.12;
/// A correction longer than this (units) is not blended but drawn at once.
const BLEND_MAX: f32 = 4.0;
/// Flags of a body that does not go on moving: dead, rooted or mid-dash (a dash ends at once).
const NO_EXTRAP_FLAGS: u16 = zflags::DEAD | zflags::HELD | zflags::DASHING;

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
    /// Seconds per tick.
    tick_s: f32,
    /// Per id: the blend offset (world units), the position before it at the last sample, and
    /// the `sample` that wrote them with the generation and kind they belong to.
    off: Vec<[f32; 2]>,
    last_raw: Vec<[f32; 2]>,
    last_seq: Vec<u32>,
    last_key: Vec<u16>,
    /// `sample` calls (wraps, 0 = never).
    seq: u32,
    last_render: f64,
    last_head: usize,
    /// The last sample's render tick minus its newest frame's tick (> 0: past the data).
    last_ahead: f64,
    extrapolated: u32,
    held: u32,
}

/// The two frames around a render tick, the weight of the newer, and the extrapolation past the
/// newest frame (s).
#[derive(Clone, Copy)]
struct Pair {
    a: usize,
    b: usize,
    t: f32,
    ext_s: f32,
}

#[inline]
fn key_of(e: &ZEntity) -> u16 {
    u16::from(e.generation) | (u16::from(e.kind) << 8)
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
            tick_s: 0.05,
            off: vec![[0.0; 2]; N],
            last_raw: vec![[0.0; 2]; N],
            last_seq: vec![0; N],
            last_key: vec![0; N],
            seq: 0,
            last_render: 0.0,
            last_head: 0,
            last_ahead: 0.0,
            extrapolated: 0,
            held: 0,
        }
    }

    /// The room's tick rate (the welcome's), for extrapolation and blending.
    pub fn set_tick_hz(&mut self, hz: u16) {
        self.tick_s = 1.0 / f32::from(hz.max(1));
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
        self.last_seq.fill(0);
        self.seq = 0;
        self.last_head = 0;
        self.last_ahead = 0.0;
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

    /// The frames around `render_tick`: clamped to the oldest held, past the newest the
    /// extrapolation time.
    fn pair_at(&self, render_tick: f64) -> Pair {
        let newest = self.newest();
        let held = self.head.min(RING);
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
        let ahead = render_tick - f64::from(self.ticks[newest]);
        let ext_s = if b == newest && ahead > 0.0 {
            (ahead as f32 * self.tick_s).min(EXTRAP_MAX_S)
        } else {
            0.0
        };
        Pair { a, b, t, ext_s }
    }

    /// Entity `i` in `p`: world x, z, yaw in steps, and the record its state comes from.
    fn pose(&self, p: Pair, i: usize) -> (f32, f32, f32, ZEntity) {
        let newest = self.frames[self.newest() * N + i];
        if !self.live[p.b * N + i] {
            // Newer than frame `b`: drawn at its newest record.
            return (
                self.quant.world(newest.x, 0),
                self.quant.world(newest.y, 1),
                f32::from(newest.yaw),
                newest,
            );
        }
        let to = self.frames[p.b * N + i];
        let from = if self.live[p.a * N + i] {
            let e0 = self.frames[p.a * N + i];
            let ticks = self.ticks[p.b].wrapping_sub(self.ticks[p.a]).max(1) as f32;
            let (dx, dy) = (to.x as f32 - e0.x as f32, to.y as f32 - e0.y as f32);
            let lim = TELEPORT_PER_TICK * POS_SCALE * ticks;
            (e0.generation == to.generation && e0.kind == to.kind && dx * dx + dy * dy <= lim * lim)
                .then_some(e0)
        } else {
            None
        };
        let t = if from.is_some() { p.t } else { 1.0 };
        let from = from.unwrap_or(to);
        let mut x = lerp(from.x as f32, to.x as f32, t) / POS_SCALE;
        let mut z = lerp(from.y as f32, to.y as f32, t) / POS_SCALE;
        let yaw = lerp_yaw(from.yaw, to.yaw, t);
        // Past the newest frame: on along the last velocity, unless the body stops, teleported
        // or just appeared.
        if p.ext_s > 0.0
            && p.a != p.b
            && from != to
            && to.flags & NO_EXTRAP_FLAGS == 0
            && !matches!(to.action, zaction::DEATH | zaction::DASH | zaction::LEAP)
        {
            let (vx, vz) = (self.quant.world_vel(to.vx), self.quant.world_vel(to.vy));
            if vx * vx + vz * vz <= EXTRAP_SPEED_MAX * EXTRAP_SPEED_MAX {
                x += vx * p.ext_s;
                z += vz * p.ext_s;
            }
        }
        (x + self.quant.origin[0], z + self.quant.origin[1], yaw, to)
    }

    /// The entities at `render_tick` (fractional), interpolated between the two frames around
    /// it; an entity new since the older frame is drawn at its newest record. Before the oldest
    /// frame held: clamped to it. Past the newest: extrapolated for at most `EXTRAP_MAX_S`, then
    /// held; when the missing frames come, the step between what was drawn and the new data at
    /// the same render tick is blended away. The own avatar is drawn like the others: the client
    /// overrides it with its prediction.
    pub fn sample(&mut self, render_tick: f64) -> &[ZView] {
        self.views.clear();
        if self.head == 0 {
            return &self.views;
        }
        let p = self.pair_at(render_tick);
        let prev_seq = self.seq;
        self.seq = self.seq.wrapping_add(1).max(1);
        // Data came while the last sample was past its newest frame: what that instant looks
        // like now, for the blend.
        let sampled = prev_seq != 0;
        let refit = (sampled && self.head != self.last_head && self.last_ahead > 0.0)
            .then(|| self.pair_at(self.last_render));
        let el_s = if sampled {
            (render_tick - self.last_render).max(0.0) as f32 * self.tick_s
        } else {
            0.0
        };
        let keep = 1.0 / (1.0 + el_s / BLEND_S);
        let newest = self.newest();
        for k in 0..self.ids.len() {
            let id = self.ids[k];
            let i = usize::from(id);
            let (x, z, yaw, to) = self.pose(p, i);
            let eb = self.frames[newest * N + i];
            let key = key_of(&eb);
            let same = sampled && self.last_seq[i] == prev_seq && self.last_key[i] == key;
            let mut off = if same { self.off[i] } else { [0.0; 2] };
            if same && let Some(pp) = refit {
                let (px, pz, _, _) = self.pose(pp, i);
                off[0] += self.last_raw[i][0] - px;
                off[1] += self.last_raw[i][1] - pz;
            }
            off = [off[0] * keep, off[1] * keep];
            if off[0] * off[0] + off[1] * off[1] > BLEND_MAX * BLEND_MAX {
                off = [0.0; 2];
            }
            self.off[i] = off;
            self.last_raw[i] = [x, z];
            self.last_seq[i] = self.seq;
            self.last_key[i] = key;
            self.views.push(ZView {
                id,
                generation: eb.generation,
                kind: eb.kind,
                x: x + off[0],
                z: z + off[1],
                vx: self.quant.world_vel(to.vx),
                vz: self.quant.world_vel(to.vy),
                yaw: yaw * (core::f32::consts::TAU / 1024.0),
                hp: f32::from(to.hp) / 255.0,
                flags: to.flags,
                action: to.action,
                action_t: f32::from(to.action_t) / 255.0,
                status: to.status,
            });
        }
        let ahead = render_tick - f64::from(self.ticks[newest]);
        if ahead > 0.0 {
            self.extrapolated = self.extrapolated.wrapping_add(1);
            if ahead as f32 * self.tick_s > EXTRAP_MAX_S {
                self.held = self.held.wrapping_add(1);
            }
        }
        self.last_render = render_tick;
        self.last_head = self.head;
        self.last_ahead = ahead;
        &self.views
    }

    /// `sample` calls past the newest frame (extrapolated or held), and of them those past
    /// `EXTRAP_MAX_S` (held). Both wrap.
    pub fn late_samples(&self) -> (u32, u32) {
        (self.extrapolated, self.held)
    }

    /// The views of the last `sample`.
    pub fn views(&self) -> &[ZView] {
        &self.views
    }

    pub fn views_mut(&mut self) -> &mut [ZView] {
        &mut self.views
    }
}
