//! The per-client zone encoder (`docs/specs/mmo.md` §10): grid interest around the avatar plus
//! the forced relations (target, threat, party, own drops), a visibility filter, the priority
//! accumulator inside the byte budget, then the `ZoneDelta`, `EntityInfo` and `ZoneEvents` of one
//! client. Same commit rule as `sync.rs`: a frame refused by the transport commits nothing.

use rb_sim_world::zone::{NONE, ZoneEvent, ZoneWorld};

use crate::delta::DeltaHeader;
use crate::error::EncodeError;
use crate::interest::{Grid, select_top};
use crate::zone::delta::{Z_MIN_UPSERT_BITS, ZDeltaWriter};
use crate::zone::entity::{
    POS_SCALE, ZEntity, ZKind, ZONE_MAX_IDS, ZoneFrame, avatar_wire, zflags,
};
use crate::zone::events::{NEAR_RANGE, NO_WIRE, Scope, WireEvent, ZoneEventsWriter, event_scope};
use crate::zone::info::EntityInfoWriter;
use rb_sim_world::zone::world::MAX_AVATARS;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneSyncConfig {
    /// The zone side, world units (the grid covers `origin .. origin + zone_size`).
    pub zone_size: f32,
    /// Grid cell side, world units.
    pub cell: f32,
    pub view_radius_cells: u16,
    /// An entity out of view for more ticks than this is removed from the client.
    pub hysteresis_ticks: u16,
    /// Bytes per client per tick, header included.
    pub byte_budget: u32,
    /// Missiles and areas farther than this (world units) are not sent.
    pub hazard_range: f32,
    /// Far party members are updated every this many ticks.
    pub party_far_every: u32,
}

impl Default for ZoneSyncConfig {
    fn default() -> Self {
        Self {
            zone_size: 1024.0,
            cell: 8.0,
            view_radius_cells: 8,
            hysteresis_ticks: 20,
            byte_budget: crate::zone::ZONE_DELTA_BUDGET,
            hazard_range: 40.0,
            party_far_every: 10,
        }
    }
}

const W_TARGET: f32 = 8.0;
const W_THREAT: f32 = 6.0;
const W_PARTY: f32 = 6.0;
const W_HAZARD: f32 = 5.0;
const W_AVATAR: f32 = 3.0;
const W_MONSTER: f32 = 2.0;
const W_OWN_DROP: f32 = 2.0;
const W_NPC: f32 = 1.0;
/// Somebody else's drop: after everything that moves.
const W_DROP: f32 = 0.5;

#[derive(Clone, Copy)]
struct Pending {
    entity: ZEntity,
    removed: bool,
    /// A full record: the client needs its `EntityInfo`.
    full: bool,
}

/// What one client holds and is owed. Sized at `new`.
pub struct ZoneClientSync {
    last_sent: Vec<ZEntity>,
    sent: Vec<bool>,
    prio: Vec<f32>,
    out_for: Vec<u16>,
    pending: Vec<Pending>,
    /// Ids whose `EntityInfo` the client still needs, oldest first.
    info_due: Vec<u16>,
    info_queued: Vec<bool>,
    /// Per avatar slot: the gear digest the client has, or is queued to get.
    gear_sent: Vec<u16>,
}

impl ZoneClientSync {
    pub fn new(cfg: &ZoneSyncConfig) -> Self {
        let n = ZONE_MAX_IDS as usize;
        let records = (cfg.byte_budget as usize * 8 / Z_MIN_UPSERT_BITS as usize + 2).min(n);
        Self {
            last_sent: vec![ZEntity::default(); n],
            sent: vec![false; n],
            prio: vec![0.0; n],
            out_for: vec![0; n],
            pending: Vec::with_capacity(records),
            info_due: Vec::with_capacity(n),
            info_queued: vec![false; n],
            gear_sent: vec![0; MAX_AVATARS],
        }
    }

    /// The client holds nothing (join, resync).
    pub fn reset(&mut self) {
        self.sent.fill(false);
        self.prio.fill(0.0);
        self.out_for.fill(0);
        self.pending.clear();
        self.info_due.clear();
        self.info_queued.fill(false);
        self.gear_sent.fill(0);
    }

    /// The last `ZoneDelta` was accepted: its records are the client's baselines, and the
    /// entities it introduced owe an `EntityInfo`.
    pub fn commit(&mut self) {
        for p in &self.pending {
            let i = usize::from(p.entity.id);
            self.sent[i] = !p.removed;
            self.last_sent[i] = p.entity;
            self.prio[i] = 0.0;
            self.out_for[i] = 0;
            if p.full && !self.info_queued[i] && self.info_due.len() < self.info_due.capacity() {
                self.info_queued[i] = true;
                self.info_due.push(p.entity.id);
            }
        }
        self.pending.clear();
    }

    /// The last `ZoneDelta` was refused: nothing changes.
    pub fn discard(&mut self) {
        self.pending.clear();
    }

    pub fn holds(&self, id: u16) -> Option<&ZEntity> {
        let i = usize::from(id);
        self.sent
            .get(i)
            .copied()
            .unwrap_or(false)
            .then(|| &self.last_sent[i])
    }

    /// Owes the `EntityInfo` of a held avatar again when what it wears changed. Once per tick,
    /// before `encode_info`.
    pub fn refresh_gear(&mut self, frame: &ZoneFrame) {
        for slot in 0..MAX_AVATARS as u16 {
            let id = avatar_wire(slot);
            let i = usize::from(id);
            if !self.sent[i] {
                continue;
            }
            let digest = frame.gear_digest_of(slot);
            if self.gear_sent[usize::from(slot)] == digest {
                continue;
            }
            self.gear_sent[usize::from(slot)] = digest;
            if !self.info_queued[i] && self.info_due.len() < self.info_due.capacity() {
                self.info_queued[i] = true;
                self.info_due.push(id);
            }
        }
    }

    /// `EntityInfo` records still owed.
    pub fn info_due(&self) -> usize {
        self.info_due.len()
    }

    /// The first `n` owed records were sent (the `EntityInfo` written by `encode_info` was
    /// accepted).
    pub fn info_sent(&mut self, n: usize) {
        let n = n.min(self.info_due.len());
        for &id in &self.info_due[..n] {
            self.info_queued[usize::from(id)] = false;
        }
        self.info_due.drain(..n);
    }
}

/// Shared by the clients of one zone room: the grid of the current frame, the events of the
/// tick in wire form, and scratch space.
pub struct ZoneEncoder {
    cfg: ZoneSyncConfig,
    grid: Grid,
    seen: Vec<u32>,
    /// `force[id] == stamp`: a forced candidate with weight `force_w[id]`.
    force: Vec<u32>,
    force_w: Vec<f32>,
    stamp: u32,
    scratch: Vec<(f32, u16)>,
    events: Vec<(WireEvent, Scope)>,
    tick: u32,
}

impl ZoneEncoder {
    pub fn new(cfg: ZoneSyncConfig) -> Self {
        let n = ZONE_MAX_IDS as usize;
        let side = cfg.zone_size * POS_SCALE;
        Self {
            cfg,
            grid: Grid::new(
                [0.0, 0.0],
                [side, side],
                cfg.cell * POS_SCALE,
                u32::from(ZONE_MAX_IDS),
            ),
            seen: vec![0; n],
            force: vec![0; n],
            force_w: vec![0.0; n],
            stamp: 0,
            scratch: Vec::with_capacity(n),
            events: Vec::with_capacity(rb_sim_world::zone::world::MAX_EVENTS),
            tick: 0,
        }
    }

    pub fn config(&self) -> &ZoneSyncConfig {
        &self.cfg
    }

    /// Once per tick, after `frame.fill`, before the clients: the grid and the tick's events.
    pub fn prepare(&mut self, frame: &ZoneFrame, events: &[ZoneEvent]) {
        self.tick = frame.tick;
        self.grid.rebuild(&frame.list);
        self.events.clear();
        for e in events.iter().take(self.events.capacity()) {
            let (w, scope) = event_scope(e, frame);
            if scope != Scope::Skip {
                self.events.push((w, scope));
            }
        }
    }

    #[inline]
    fn next_stamp(&mut self) -> u32 {
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.seen.fill(0);
            self.force.fill(0);
            self.stamp = 1;
        }
        self.stamp
    }

    #[inline]
    fn mark_force(&mut self, id: u16, w: f32) {
        let i = usize::from(id);
        if i < self.force.len() {
            if self.force[i] != self.stamp || self.force_w[i] < w {
                self.force_w[i] = w;
            }
            self.force[i] = self.stamp;
        }
    }

    /// Writes the `ZoneDelta` of avatar `slot` into `out`. `header.own_id` is the avatar's wire
    /// id. Call `client.commit()` once the transport accepts it, `client.discard()` otherwise.
    pub fn encode(
        &mut self,
        frame: &ZoneFrame,
        client: &mut ZoneClientSync,
        slot: u16,
        header: &DeltaHeader,
        out: &mut [u8],
    ) -> Result<usize, EncodeError> {
        client.pending.clear();
        let budget = self.cfg.byte_budget;
        let mut w = ZDeltaWriter::new(out, header, budget);
        let stamp = self.next_stamp();
        let own_id = avatar_wire(slot);
        let own = frame.get(own_id).copied();
        let party = frame.party_of(slot);
        let cell_q = self.grid.cell_size();
        let hazard_q = (self.cfg.hazard_range * POS_SCALE) as u32;

        // 1. Candidates: the cells around the avatar, then the forced relations.
        let center = own.map_or([0, 0], |e| [e.x, e.y]);
        if own.is_some() {
            let seen = &mut self.seen;
            self.grid.query(center, self.cfg.view_radius_cells, |id| {
                if let Some(s) = seen.get_mut(usize::from(id)) {
                    *s = stamp;
                }
            });
        }
        let target = frame.target_of(slot);
        if target != NONE {
            self.mark_force(target, W_TARGET);
        }
        for &id in frame.threat_on(slot) {
            self.mark_force(id, W_THREAT);
        }
        for &id in frame.own_drops(slot) {
            self.mark_force(id, W_OWN_DROP);
        }
        // The own companions are always held (the HUD frames read them).
        for id in frame.pets_of(slot) {
            if id != NONE {
                self.mark_force(id, W_PARTY);
            }
        }
        // Who hunts whom: both hold the other, however far.
        if frame.hunts() {
            for e in &frame.list {
                if e.kind == ZKind::Avatar as u8 && frame.fighting(e.id, slot) {
                    self.mark_force(e.id, W_TARGET);
                }
            }
        }
        let party_tick = self.tick.is_multiple_of(self.cfg.party_far_every.max(1));
        if party != 0 {
            for e in &frame.list {
                if e.kind != ZKind::Avatar as u8 || e.id == own_id {
                    continue;
                }
                if frame.party_of(e.id) == party {
                    let i = usize::from(e.id);
                    // Far members stay held; they are refreshed on party ticks only.
                    if self.seen[i] == stamp || party_tick {
                        self.mark_force(e.id, W_PARTY);
                    } else if client.sent[i] {
                        client.out_for[i] = 0;
                    }
                }
            }
        }

        // 2. The own entity first.
        if let Some(e) = own {
            put(&mut w, client, &personal(e, slot, party, frame));
        }

        // 3. Removals: gone, no longer visible, or out of view past the hysteresis.
        for i in 0..client.sent.len() {
            if !client.sent[i] || i == usize::from(own_id) {
                continue;
            }
            let id = i as u16;
            let gone = match frame.get(id) {
                None => true,
                Some(e) => {
                    if !frame.visible_to(id, slot, party) {
                        true
                    } else if self.visible(e, center, hazard_q, stamp) {
                        client.out_for[i] = 0;
                        false
                    } else if frame.party_of(id) == party
                        && party != 0
                        && e.kind == ZKind::Avatar as u8
                    {
                        // A far party member.
                        false
                    } else {
                        client.out_for[i] = client.out_for[i].saturating_add(1);
                        client.out_for[i] > self.cfg.hysteresis_ticks
                    }
                }
            };
            if gone && client.pending.len() < client.pending.capacity() && w.remove(id) {
                client.pending.push(Pending {
                    entity: client.last_sent[i],
                    removed: true,
                    full: false,
                });
            }
        }

        // 4. Changed visible candidates gain priority; the highest are written.
        self.scratch.clear();
        for e in &frame.list {
            let i = usize::from(e.id);
            if e.id == own_id {
                continue;
            }
            let forced = self.force[i] == stamp;
            if !forced && !self.visible(e, center, hazard_q, stamp) {
                continue;
            }
            if !frame.visible_to(e.id, slot, party) {
                continue;
            }
            let cur = personal(*e, slot, party, frame);
            if client.sent[i] && client.last_sent[i] == cur {
                client.prio[i] = 0.0;
                continue;
            }
            let weight = if forced {
                self.force_w[i]
            } else {
                kind_weight(e.kind)
            };
            let dist = e.x.abs_diff(center[0]).max(e.y.abs_diff(center[1])) as f32 / cell_q;
            client.prio[i] += weight / (1.0 + dist);
            self.scratch.push((client.prio[i], e.id));
        }
        let fit = budget as usize * 8 / Z_MIN_UPSERT_BITS as usize + 1;
        for &(_, id) in select_top(&mut self.scratch, fit) {
            if let Some(e) = frame.get(id) {
                put(&mut w, client, &personal(*e, slot, party, frame));
            }
        }
        w.finish()
    }

    /// In the grid view this tick, and for missiles and areas also within `hazard_range`.
    #[inline]
    fn visible(&self, e: &ZEntity, center: [u32; 2], hazard_q: u32, stamp: u32) -> bool {
        if self.seen[usize::from(e.id)] != stamp {
            return false;
        }
        if e.kind == ZKind::Missile as u8 || e.kind == ZKind::Area as u8 {
            return e.x.abs_diff(center[0]).max(e.y.abs_diff(center[1])) <= hazard_q;
        }
        true
    }

    /// Writes the owed `EntityInfo` records that fit into `out`. Returns the message length and
    /// the number of queue entries it covers (pass to `client.info_sent` on accept), or `None`
    /// when nothing is owed. Stale entries (gone, or another generation) are covered unsent.
    pub fn encode_info(
        &self,
        frame: &ZoneFrame,
        w: &ZoneWorld,
        client: &ZoneClientSync,
        out: &mut [u8],
    ) -> Option<(usize, usize)> {
        if client.info_due.is_empty() {
            return None;
        }
        let mut wr = EntityInfoWriter::new(out);
        let mut covered = 0;
        for &id in &client.info_due {
            let held = client.holds(id);
            let info = held.and_then(|h| {
                frame
                    .info(w, id)
                    .filter(|i| i.generation == h.generation && i.kind == h.kind)
            });
            if let Some(info) = info
                && !wr.push(&info)
            {
                break;
            }
            covered += 1;
        }
        if wr.count() == 0 {
            // Only stale entries: nothing to send, but they are done.
            return (covered > 0).then_some((0, covered));
        }
        wr.finish().ok().map(|n| (n, covered))
    }

    /// Writes the `ZoneEvents` of avatar `slot` (after its `ZoneDelta` was committed, so the
    /// interest is the held set). `None` when no event is for it.
    pub fn encode_events(
        &self,
        client: &ZoneClientSync,
        slot: u16,
        out: &mut [u8],
    ) -> Option<usize> {
        let own = avatar_wire(slot);
        let sees = |id: u16| id != NO_WIRE && (id == own || client.holds(id).is_some());
        let at = client
            .holds(own)
            .map(|e| (e.x as f32 / POS_SCALE, e.y as f32 / POS_SCALE));
        let near = |x: f32, z: f32| {
            at.is_some_and(|(ox, oz)| rb_sim_math::len2(x - ox, z - oz) <= NEAR_RANGE * NEAR_RANGE)
        };
        let mut wr = ZoneEventsWriter::new(out, self.tick);
        for (e, scope) in &self.events {
            let send = match *scope {
                Scope::Interest(a, b) => sees(a) || sees(b),
                Scope::Near(x, z) => near(x, z),
                Scope::Owner(s) => s == slot,
                Scope::Pair(a, b) => a == slot || b == slot,
                Scope::Global => true,
                Scope::Skip => false,
            };
            if send && !wr.push(e) {
                break;
            }
        }
        if wr.count() == 0 {
            return None;
        }
        wr.finish().ok()
    }
}

#[inline]
fn kind_weight(kind: u8) -> f32 {
    match ZKind::from_u8(kind) {
        Some(ZKind::Avatar) => W_AVATAR,
        Some(ZKind::Monster) => W_MONSTER,
        Some(ZKind::Npc) => W_NPC,
        Some(ZKind::Drop) => W_DROP,
        Some(ZKind::Missile | ZKind::Area) => W_HAZARD,
        Some(ZKind::Pet) => W_MONSTER,
        None => 1.0,
    }
}

/// `e` as the client of avatar `slot`, in party `party`, sees it (the per-client flags).
#[inline]
fn personal(mut e: ZEntity, slot: u16, party: u16, frame: &ZoneFrame) -> ZEntity {
    if e.kind == ZKind::Drop as u8 && frame.drop_of(e.id, slot) {
        e.flags |= zflags::PERSONAL;
    }
    if e.kind != ZKind::Avatar as u8 {
        return e;
    }
    if party != 0 && frame.party_of(e.id) == party {
        e.flags |= zflags::PARTY;
    }
    if frame.fighting(e.id, slot) {
        e.flags |= zflags::HOSTILE;
    }
    e
}

/// Writes `cur` against the client's baseline when it changed and fits.
fn put(w: &mut ZDeltaWriter<'_>, client: &mut ZoneClientSync, cur: &ZEntity) {
    let i = usize::from(cur.id);
    let base = client.sent[i].then(|| &client.last_sent[i]);
    if !ZDeltaWriter::changed(cur, base) || client.pending.len() >= client.pending.capacity() {
        return;
    }
    let full = base.is_none_or(|b| b.generation != cur.generation || b.kind != cur.kind);
    if w.entity(cur, base) {
        client.pending.push(Pending {
            entity: *cur,
            removed: false,
            full,
        });
    }
}
