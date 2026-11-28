//! `ZoneRoom`: lifecycle, join/leave, `step`, saves (§6.2, §4.4) and the zone wire protocol
//! (§9, §10; per-slot wire state in [`super::net`]). Alloc-free after `new`.

use std::sync::Arc;

use rb_sim_content::ContentDb;
use rb_sim_netcode::zone::{
    ActionCode, ENTITY_INFO_MAX, OWNER_STATE_MAX, OwnerState, TerrainKey, ZONE_DELTA_MAX,
    ZONE_EVENTS_MAX, ZONE_PROTO_VERSION, ZoneEncoder, ZoneFrame, ZoneSyncConfig, ZoneWelcome,
    action_command, avatar_wire, zone_input,
};
use rb_sim_netcode::{
    DeltaHeader, Inbound, KickReason, MatchId, MsgTag, NO_OWN_ID, SessionId, TickTimeline,
    encode_control, sanitize,
};
use rb_sim_world::zone::systems::vendors::Goods;
use rb_sim_world::zone::{ZoneCommand, ZoneCommandKind, ZoneError, ZoneEventKind, ZoneWorld};

use crate::arena::FrameArena;
use crate::config::ModeSpec;
use crate::player::{Link, SessionParts};
use crate::relay_mode::Sent;
use crate::room::{Fifo, PublishReport, StepReport};
use crate::zone::config::{ZoneRoomConfig, ZoneStateRecord};
use crate::zone::net::{
    ACTIONS_PER_TICK, EARLY_MAX, KICK_AFTER_DROP_TICKS, SLOT_BYTES, SlotNet, or_empty, send,
};
use crate::zone::record::{
    AvatarRecord, EntryPoint, Retired, SaveReason, SaveTicket, SocialCtl, ZoneEffect, ZoneJoin,
    ZoneJoinError, is_zone,
};

/// Inputs drained per session per tick.
const DRAIN_MAX: usize = 64;
/// Effects kept until the shard forwards them: a drain of a full channel queues two per avatar.
const EFFECTS: usize = 512;
/// `Kick` frames outside a publish.
const KICK_BYTES: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneStatus {
    Running,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotState {
    Free,
    /// In the world.
    Live,
    /// Out of the world; the record waits for its `Leave`/`Drain` save to be sent.
    Leaving,
}

struct Slot {
    state: SlotState,
    record: Option<Box<AvatarRecord>>,
    /// The avatar slot in the `ZoneWorld`.
    avatar: u16,
    session: Option<SessionParts>,
    link: Link,
    seq: u64,
    next_save: u32,
    joined_tick: u32,
    played_base: u64,
    priority: bool,
}

impl Slot {
    fn free() -> Self {
        Self {
            state: SlotState::Free,
            record: None,
            avatar: 0,
            session: None,
            link: Link::Empty,
            seq: 0,
            next_save: 0,
            joined_tick: 0,
            played_base: 0,
            priority: false,
        }
    }

    fn character(&self) -> Option<[u8; 16]> {
        self.record.as_ref().map(|r| r.character_id)
    }
}

pub struct ZoneRoom {
    instance_id: MatchId,
    mode: &'static ModeSpec,
    save_every: u32,
    grace: u32,
    empty_close: u32,
    uid_block: u64,
    state: ZoneStateRecord,
    state_seq: u64,
    world: ZoneWorld,
    timeline: Arc<TickTimeline>,
    slots: Vec<Slot>,
    /// World avatar slot → room slot.
    by_avatar: Vec<u16>,
    cmds: Vec<ZoneCommand>,
    effects: Fifo<ZoneEffect, EFFECTS>,
    retired: Vec<Option<Retired>>,
    arena: FrameArena,
    /// Per room slot: inputs, lead, what the client holds and is owed.
    nets: Vec<SlotNet>,
    /// The quantized world of this tick, shared by every client's encode.
    frame: ZoneFrame,
    encoder: ZoneEncoder,
    content_hash: u64,
    terrain_key: TerrainKey,
    status: ZoneStatus,
    empty_since: Option<u32>,
    unix_ms: u64,
    kicks: u8,
}

impl ZoneRoom {
    /// Builds the world, the slots and the queues. Side runtime only (D1).
    pub fn new(
        cfg: ZoneRoomConfig,
        content: &'static ContentDb,
        timeline: Arc<TickTimeline>,
    ) -> Result<ZoneRoom, ZoneError> {
        if !is_zone(cfg.mode) {
            return Err(ZoneError::Config("not a zone mode"));
        }
        let slots = usize::from(cfg.mode.slots);
        if slots == 0 {
            return Err(ZoneError::Config("a zone mode needs slots"));
        }
        let mut zone = cfg.zone;
        zone.max_avatars = zone.max_avatars.min(u16::from(cfg.mode.slots));
        let mut world = ZoneWorld::new(zone, content, cfg.terrain)?;
        // Item uids of this room (§8.6); a block is < 2^24 (`UID_BLOCK_MAX`).
        world.set_uid_block(u32::try_from(cfg.uid_block).unwrap_or(u32::MAX));
        let avatars = usize::from(zone.max_avatars);
        let terrain = world.terrain();
        let (w, d) = terrain.collision().dimensions();
        let sync = ZoneSyncConfig {
            zone_size: w.max(d) as f32,
            view_radius_cells: cfg.mode.view_radius_cells.max(1),
            byte_budget: cfg.mode.byte_budget.clamp(64, ZONE_DELTA_MAX as u32),
            // 1 s.
            hysteresis_ticks: zone.tick_hz.max(1),
            ..ZoneSyncConfig::default()
        };
        let terrain_key = match terrain.theme() {
            Some(theme) => TerrainKey::Dungeon { theme: theme as u8 },
            None => {
                let (zx, zz) = terrain.zone_coords();
                TerrainKey::Overworld { zx, zz }
            }
        };
        Ok(ZoneRoom {
            instance_id: cfg.instance_id,
            mode: cfg.mode,
            save_every: cfg.save_every_ticks.max(1),
            grace: cfg.reconnect_grace_ticks,
            empty_close: cfg.empty_close_ticks,
            uid_block: cfg.uid_block,
            state: cfg.state,
            state_seq: 0,
            world,
            timeline,
            slots: (0..slots).map(|_| Slot::free()).collect(),
            by_avatar: vec![u16::MAX; avatars],
            cmds: Vec::with_capacity(slots * (1 + usize::from(ACTIONS_PER_TICK))),
            effects: Fifo::new(ZoneEffect::Closed),
            retired: (0..2 * slots + 8).map(|_| None).collect(),
            arena: FrameArena::new(KICK_BYTES + slots * SLOT_BYTES),
            nets: (0..slots).map(|_| SlotNet::new(&sync)).collect(),
            frame: ZoneFrame::new(),
            encoder: ZoneEncoder::new(sync),
            content_hash: cfg.content_hash,
            terrain_key,
            status: ZoneStatus::Running,
            empty_since: Some(0),
            unix_ms: 0,
            kicks: 0,
        })
    }

    pub fn instance_id(&self) -> MatchId {
        self.instance_id
    }

    pub fn mode(&self) -> &'static ModeSpec {
        self.mode
    }

    pub fn tick(&self) -> u32 {
        self.world.tick_count() as u32
    }

    pub fn next_deadline_us(&self) -> u64 {
        self.timeline.deadline_us(self.tick().wrapping_add(1))
    }

    pub fn timeline(&self) -> &Arc<TickTimeline> {
        &self.timeline
    }

    pub fn status(&self) -> ZoneStatus {
        self.status
    }

    pub fn uid_block(&self) -> u64 {
        self.uid_block
    }

    pub fn zone_state(&self) -> &ZoneStateRecord {
        &self.state
    }

    pub fn world(&self) -> &ZoneWorld {
        &self.world
    }

    /// The wall clock of the last `step` (ms since the Unix epoch).
    pub fn unix_ms(&self) -> u64 {
        self.unix_ms
    }

    /// Avatars in the world (connected or inside the reconnect grace).
    pub fn players(&self) -> u16 {
        self.slots
            .iter()
            .filter(|s| s.state == SlotState::Live)
            .count() as u16
    }

    /// Avatars with a live session.
    pub fn connected(&self) -> u16 {
        self.slots
            .iter()
            .filter(|s| s.state == SlotState::Live && s.link == Link::Connected)
            .count() as u16
    }

    /// The world slot of `character`, while it is in the world.
    pub fn avatar_of(&self, character: [u8; 16]) -> Option<u16> {
        self.slots
            .iter()
            .find(|s| s.state == SlotState::Live && s.character() == Some(character))
            .map(|s| s.avatar)
    }

    /// Puts the character in the world, or gives a reconnecting session of the same character
    /// and epoch its avatar back (no reload). A newer lease replaces the avatar without a save
    /// (the old lease's saves are fenced anyway, M7). Alloc-free; on an error the join comes back.
    #[allow(clippy::result_large_err)]
    pub fn join(&mut self, j: ZoneJoin) -> Result<(), (ZoneJoinError, ZoneJoin)> {
        if self.status != ZoneStatus::Running {
            return Err((ZoneJoinError::Closed, j));
        }
        let t = self.tick();
        let cid = j.character.character_id;
        if let Some(i) = self.slots.iter().position(|s| s.character() == Some(cid)) {
            let cur = self.slots[i].record.as_ref().map_or(0, |r| r.epoch);
            if self.slots[i].state != SlotState::Live || j.epoch < cur {
                return Err((ZoneJoinError::Duplicate, j));
            }
            if j.epoch == cur {
                self.take_back(i, j);
                return Ok(());
            }
            self.drop_stale(i);
        }
        let Some(i) = self.slots.iter().position(|s| s.state == SlotState::Free) else {
            return Err((ZoneJoinError::Full, j));
        };
        let rec = &j.character;
        let (x, z) = match j.entry {
            EntryPoint::Saved => (rec.x, rec.z),
            EntryPoint::At { x, z } => (x, z),
        };
        let Some(avatar) = self.world.join_avatar(&rec.sheet, x, z) else {
            return Err((ZoneJoinError::Full, j));
        };
        self.world
            .restore_avatar(avatar, rec.xp, rec.hp, rec.resource);
        self.world.set_party(avatar, rec.party);
        self.world.set_potions(avatar, rec.potions, rec.potion_tier);
        let mut goods = Goods::new();
        goods.gold = rec.gold;
        goods.stock_key = rec.stock_key;
        self.world.set_goods(avatar, &goods);
        let ZoneJoin {
            session,
            character,
            epoch,
            input,
            outbox,
            ..
        } = j;
        let user_id = character.user_id;
        let s = &mut self.slots[i];
        s.state = SlotState::Live;
        s.played_base = character.played_s;
        s.record = Some(character);
        s.avatar = avatar;
        s.session = Some(SessionParts {
            session,
            input,
            outbox,
        });
        s.link = Link::Connected;
        s.seq = 0;
        s.joined_tick = t;
        // Stagger the periodic saves by slot so a full channel does not save at one tick.
        s.next_save = t
            .wrapping_add(self.save_every)
            .wrapping_add((i as u32 * 7) % self.save_every);
        s.priority = false;
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = i as u16;
        }
        // A new avatar in the world slot: clients drop what they held of the last one.
        self.frame.bump_avatar(avatar);
        if let Some(rec) = self.slots[i].record.as_deref() {
            self.frame.set_avatar_ident(avatar, rec.name(), rec.look);
        }
        self.nets[i].restart();
        self.empty_since = None;
        self.effects.push(ZoneEffect::Entered {
            character_id: cid,
            user_id,
            epoch,
        });
        Ok(())
    }

    /// Same character and epoch: the new session takes the avatar; the old one is kicked.
    fn take_back(&mut self, i: usize, j: ZoneJoin) {
        let ZoneJoin {
            session,
            character,
            input,
            outbox,
            ..
        } = j;
        if let Some(mut old) = self.slots[i].session.take() {
            self.kick(&mut old, KickReason::Replaced);
            self.retire(Retired::Session(old));
        }
        self.retire(Retired::Record(character));
        let s = &mut self.slots[i];
        s.session = Some(SessionParts {
            session,
            input,
            outbox,
        });
        s.link = Link::Connected;
        self.nets[i].restart();
    }

    /// A newer lease of the same character: the avatar leaves without a save.
    fn drop_stale(&mut self, i: usize) {
        let avatar = self.slots[i].avatar;
        self.world.leave(avatar);
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = u16::MAX;
        }
        if let Some(mut old) = self.slots[i].session.take() {
            self.kick(&mut old, KickReason::Replaced);
            self.retire(Retired::Session(old));
        }
        if let Some(rec) = self.slots[i].record.take() {
            let (character_id, epoch) = (rec.character_id, rec.epoch);
            self.retire(Retired::Record(rec));
            self.effects.push(ZoneEffect::Left {
                character_id,
                epoch,
            });
        }
        self.slots[i] = Slot::free();
    }

    /// The session is gone: the avatar stands still for the reconnect grace (a stale id is
    /// ignored).
    pub fn leave(&mut self, session: SessionId) {
        let t = self.tick();
        if let Some(i) = self
            .slots
            .iter()
            .position(|s| s.session.as_ref().is_some_and(|p| p.session == session))
        {
            self.disconnect(i, t);
        }
    }

    fn disconnect(&mut self, i: usize, t: u32) {
        if let Some(parts) = self.slots[i].session.take() {
            self.retire(Retired::Session(parts));
        }
        let s = &mut self.slots[i];
        if s.state == SlotState::Live {
            s.link = Link::Disconnected { since: t };
            let avatar = s.avatar;
            self.world.apply(&[ZoneCommand {
                avatar,
                kind: ZoneCommandKind::Stop,
            }]);
        }
    }

    pub fn social(&mut self, msg: &SocialCtl) {
        match *msg {
            SocialCtl::Party {
                character_id,
                party,
            } => {
                if let Some(s) = self
                    .slots
                    .iter_mut()
                    .find(|s| s.state == SlotState::Live && s.character() == Some(character_id))
                {
                    self.world.set_party(s.avatar, party);
                    if let Some(r) = s.record.as_mut() {
                        r.party = party;
                    }
                }
            }
        }
    }

    /// Drains inputs → `ZoneWorld::apply` → `tick` → saves due, grace, empty close. Alloc-free.
    pub fn step(&mut self, now_us: u64, unix_ms: u64) -> StepReport {
        let _ = now_us;
        let mut rep = StepReport::default();
        if self.status == ZoneStatus::Closed {
            return rep;
        }
        self.unix_ms = unix_ms;
        let t = self.tick().wrapping_add(1);

        // 1. Inputs: the frame of tick `t` of each session, and its actions.
        self.cmds.clear();
        for i in 0..self.slots.len() {
            self.drain(i, t, &mut rep);
        }

        // 2. Apply and tick.
        self.world.apply(&self.cmds);
        self.world.tick();

        // 3. World events: a level up saves at once.
        for e in self.world.events() {
            if e.kind == ZoneEventKind::LevelUp
                && let Some(&i) = self.by_avatar.get(usize::from(e.actor))
                && let Some(s) = self.slots.get_mut(usize::from(i))
                && s.state == SlotState::Live
            {
                s.priority = true;
            }
        }

        // 4. Saves due, then the grace.
        let mut occupied = false;
        for i in 0..self.slots.len() {
            let s = &self.slots[i];
            match s.state {
                SlotState::Free => continue,
                SlotState::Leaving => {
                    occupied = true;
                    continue;
                }
                SlotState::Live => occupied = true,
            }
            if let Link::Disconnected { since } = s.link
                && t.wrapping_sub(since) >= self.grace
            {
                self.leave_world(i, SaveReason::Leave);
                continue;
            }
            let due = if s.priority {
                Some(SaveReason::Priority)
            } else if t.wrapping_sub(s.next_save) < u32::MAX / 2 {
                Some(SaveReason::Periodic)
            } else {
                None
            };
            if let Some(reason) = due
                && self.push_save(i, reason)
            {
                let s = &mut self.slots[i];
                s.priority = false;
                s.next_save = t.wrapping_add(self.save_every);
            }
        }

        // 5. Empty close (the zone state is saved first).
        if occupied {
            self.empty_since = None;
        } else {
            let since = *self.empty_since.get_or_insert(t);
            if self.empty_close > 0 && t.wrapping_sub(since) >= self.empty_close {
                self.close(KickReason::MatchEnded);
            }
        }
        rep.tick = t;
        rep
    }

    /// Takes the session's inputs into the slot's tick ring and its actions into commands, then
    /// applies the frame of tick `t` (the last one again when it is missing; FIRE held = stand,
    /// as the client predicts it).
    fn drain(&mut self, i: usize, t: u32, rep: &mut StepReport) {
        let mut popped = 0;
        let mut gone = false;
        let s = &mut self.slots[i];
        if s.state != SlotState::Live {
            return;
        }
        let Some(parts) = s.session.as_mut() else {
            return;
        };
        let avatar = s.avatar;
        let net = &mut self.nets[i];
        net.actions = 0;
        loop {
            if popped == DRAIN_MAX {
                rep.overflow = rep.overflow.saturating_add(1);
                break;
            }
            let Ok(m) = parts.input.pop() else {
                gone = parts.input.is_abandoned();
                break;
            };
            popped += 1;
            match m {
                Inbound::Input(pk) => {
                    let deadline = self.timeline.deadline_us(pk.newest_tick);
                    net.lead.push(deadline as i64 - pk.recv_us as i64);
                    let n = usize::from(pk.count).min(pk.frames.len());
                    for (k, f) in pk.frames[..n].iter().enumerate() {
                        let ft = pk.newest_tick.wrapping_sub(k as u32);
                        if ft < t {
                            // Older redundant copies are expected; a late newest frame means
                            // the client's lead is too small.
                            if k == 0 {
                                rep.inputs_late = rep.inputs_late.saturating_add(1);
                            }
                        } else if ft > t.wrapping_add(EARLY_MAX) {
                            rep.inputs_early = rep.inputs_early.saturating_add(1);
                        } else {
                            net.buffer.put(ft, sanitize(*f));
                        }
                    }
                }
                Inbound::Action(a) => {
                    let code = if net.actions >= ACTIONS_PER_TICK {
                        ActionCode::RateLimited
                    } else {
                        match action_command(&a.op, &self.world) {
                            Ok(kind) => {
                                net.actions += 1;
                                self.cmds.push(ZoneCommand { avatar, kind });
                                ActionCode::Ok
                            }
                            Err(code) => code,
                        }
                    };
                    net.answer(a.seq, code);
                }
                // The client dropped its replica: welcome it again and start from nothing.
                Inbound::Resync(_) => net.welcomed = false,
                Inbound::Leave => {
                    gone = true;
                    break;
                }
            }
        }
        if gone {
            self.disconnect(i, t);
            return;
        }
        let f = match net.buffer.take(t) {
            Some(f) => f,
            None => {
                rep.inputs_missing = rep.inputs_missing.saturating_add(1);
                net.last_input
            }
        };
        net.last_input = f;
        self.cmds.push(ZoneCommand {
            avatar,
            kind: ZoneCommandKind::Input(zone_input(&f)),
        });
    }

    /// Queues a save of slot `i`. False when the effect queue is full (retried next tick).
    fn push_save(&mut self, i: usize, reason: SaveReason) -> bool {
        if self.effects.len() >= EFFECTS {
            return false;
        }
        let s = &mut self.slots[i];
        let Some(rec) = s.record.as_ref() else {
            return false;
        };
        s.seq += 1;
        let ticket = SaveTicket {
            slot: i as u16,
            character_id: rec.character_id,
            epoch: rec.epoch,
            seq: s.seq,
            reason,
        };
        self.effects.push(ZoneEffect::Save(ticket))
    }

    /// Takes the avatar out of the world: its last values are kept in the slot's record until
    /// the save is sent. False when the effect queue has no room (retried next tick).
    fn leave_world(&mut self, i: usize, reason: SaveReason) -> bool {
        if self.effects.len() + 2 > EFFECTS || self.slots[i].state != SlotState::Live {
            return false;
        }
        self.snapshot(i);
        let avatar = self.slots[i].avatar;
        self.world.leave(avatar);
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = u16::MAX;
        }
        if let Some(parts) = self.slots[i].session.take() {
            self.retire(Retired::Session(parts));
        }
        self.push_save(i, reason);
        let s = &mut self.slots[i];
        s.state = SlotState::Leaving;
        s.link = Link::Empty;
        if let Some(rec) = s.record.as_ref() {
            let (character_id, epoch) = (rec.character_id, rec.epoch);
            self.effects.push(ZoneEffect::Left {
                character_id,
                epoch,
            });
        }
        true
    }

    /// Copies the avatar's live values into its slot record.
    fn snapshot(&mut self, i: usize) {
        let hz = u64::from(self.world.config().tick_hz.max(1));
        let t = self.tick();
        let s = &mut self.slots[i];
        if s.state != SlotState::Live {
            return;
        }
        let Some(rec) = s.record.as_mut() else {
            return;
        };
        let a = usize::from(s.avatar);
        let av = self.world.avatars();
        rec.sheet = av.sheet[a];
        rec.x = av.mv[a].x;
        rec.z = av.mv[a].z;
        rec.hp = if av.life[a].dead { 0.0 } else { av.life[a].hp };
        rec.resource = av.life[a].resource;
        rec.xp = av.progress[a].xp;
        rec.kills = av.progress[a].kills;
        rec.deaths = av.progress[a].deaths;
        rec.party = av.party[a];
        rec.potions = self.world.potions(s.avatar);
        if let Some(g) = self.world.goods(s.avatar) {
            rec.gold = g.gold;
        }
        rec.played_s = s.played_base + u64::from(t.wrapping_sub(s.joined_tick)) / hz;
    }

    /// Fills `out` for a queued save (the shard calls this with a pooled record when it
    /// forwards `ZoneEffect::Save`). False when the ticket no longer matches its slot.
    pub fn write_save(&mut self, t: &SaveTicket, out: &mut AvatarRecord) -> bool {
        let i = usize::from(t.slot);
        if self.slots.get(i).and_then(Slot::character) != Some(t.character_id) {
            return false;
        }
        self.snapshot(i);
        match self.slots[i].record.as_deref() {
            Some(rec) => {
                *out = *rec;
                true
            }
            None => false,
        }
    }

    /// Quantizes the world once, then sends every connected client what it is owed this tick.
    /// Alloc-free (the arena is sized for every slot in `new`).
    pub fn publish(&mut self) -> PublishReport {
        let mut rep = PublishReport {
            kicks: core::mem::take(&mut self.kicks),
            ..PublishReport::default()
        };
        if self.status == ZoneStatus::Closed {
            return rep;
        }
        let t = self.tick();
        self.frame.fill(&self.world);
        self.encoder.prepare(&self.frame, self.world.events());
        let connected = self
            .slots
            .iter()
            .filter(|s| s.state == SlotState::Live && s.session.is_some())
            .count();
        self.arena.begin(connected * SLOT_BYTES);
        for i in 0..self.slots.len() {
            if self.slots[i].state != SlotState::Live || self.slots[i].session.is_none() {
                continue;
            }
            match self.publish_slot(i, t, &mut rep) {
                Sent::Ok => {}
                Sent::Full => {
                    let since = self.nets[i].drop_since.unwrap_or(t);
                    if t.wrapping_sub(since) >= KICK_AFTER_DROP_TICKS {
                        if let Some(mut parts) = self.slots[i].session.take() {
                            self.kick(&mut parts, KickReason::SlowConsumer);
                            self.slots[i].session = Some(parts);
                        }
                        self.disconnect(i, t);
                    }
                }
                Sent::Closed => self.disconnect(i, t),
            }
        }
        rep.kicks = rep.kicks.saturating_add(core::mem::take(&mut self.kicks));
        rep.arena_grew = self.arena.take_grew() > 0;
        rep
    }

    /// `ZoneWelcome` (once per session), then `ZoneDelta`, owed `EntityInfo`, `ZoneEvents`,
    /// changed `OwnerState` sections and queued `ActionResult`s. A refused frame stops the slot
    /// for this tick; nothing it would have committed is (§10, as `sync_mode`).
    fn publish_slot(&mut self, i: usize, t: u32, rep: &mut PublishReport) -> Sent {
        let avatar = self.slots[i].avatar;
        let own_id = avatar_wire(avatar);
        let own = self.frame.get(own_id).copied();
        let Self {
            slots,
            nets,
            arena,
            frame,
            encoder,
            world,
            ..
        } = self;
        let session = &mut slots[i].session;
        let net = &mut nets[i];

        if !net.welcomed {
            let welcome = ZoneWelcome {
                proto: ZONE_PROTO_VERSION,
                session: session.as_ref().map_or(0, |p| p.session.0),
                instance: u64::from_le_bytes(prefix8(&self.instance_id.0)),
                mode: self.mode.id,
                channel: 0,
                own_id,
                own_gen: own.map_or(0, |e| e.generation),
                world_seed: world.terrain().seed(),
                terrain: self.terrain_key,
                origin: world.terrain().origin(),
                tick_hz: world.config().tick_hz,
                server_tick: t,
                unix_ms: self.unix_ms,
                input_redundancy: rb_sim_netcode::MAX_REDUNDANCY as u8,
                content_hash: self.content_hash,
            };
            let Ok(m) = arena.frame(MsgTag::ZoneWelcome.max_size(), |b| {
                encode_control(&welcome, b)
            }) else {
                return Sent::Ok;
            };
            match send(session, net, t, m, rep) {
                Sent::Ok => {
                    net.sync.reset();
                    net.welcomed = true;
                    net.owner_full = true;
                }
                other => return other,
            }
        }

        // 1. The delta.
        let header = DeltaHeader {
            tick: t,
            ack_input_tick: net.buffer.newest,
            lead_100us: net.lead.lead_100us(),
            own_id: if own.is_some() { own_id } else { NO_OWN_ID },
            count: 0,
        };
        let sync = &mut net.sync;
        let Ok(m) = arena.frame(ZONE_DELTA_MAX, |out| {
            encoder.encode(frame, sync, avatar, &header, out)
        }) else {
            net.sync.discard();
            return Sent::Ok;
        };
        match send(session, net, t, m, rep) {
            Sent::Ok => net.sync.commit(),
            other => {
                net.sync.discard();
                return other;
            }
        }

        // 2. `EntityInfo` for what entered the client's view.
        if net.sync.info_due() > 0 {
            let mut covered = 0;
            let sync = &net.sync;
            let r = arena.frame(ENTITY_INFO_MAX, |out| {
                or_empty(encoder.encode_info(frame, world, sync, out).map(|(n, c)| {
                    covered = c;
                    n
                }))
            });
            if let Ok(m) = r {
                if m.is_empty() {
                    net.sync.info_sent(covered);
                } else {
                    match send(session, net, t, m, rep) {
                        Sent::Ok => net.sync.info_sent(covered),
                        other => return other,
                    }
                }
            }
        }

        // 3. Events in the client's interest (after the commit: the held set).
        let sync = &net.sync;
        if let Ok(m) = arena.frame(ZONE_EVENTS_MAX, |out| {
            or_empty(encoder.encode_events(sync, avatar, out))
        }) && !m.is_empty()
        {
            // Events are not resent: a full outbox loses them like a dropped frame.
            if let s @ (Sent::Full | Sent::Closed) = send(session, net, t, m, rep) {
                return s;
            }
        }

        // 4. The own avatar's private state.
        let mut cur = OwnerState::default();
        if cur.fill(world, avatar) {
            let sections = net.owner_due(&cur, t);
            if sections != 0 {
                if let Ok(m) = arena.frame(OWNER_STATE_MAX, |out| cur.encode(sections, out)) {
                    match send(session, net, t, m, rep) {
                        Sent::Ok => {
                            net.owner = cur;
                            net.owner_tick = t;
                            net.owner_full = false;
                        }
                        other => return other,
                    }
                }
            }
        }

        // 5. Action answers.
        while let Some(&r) = net.results.peek() {
            let Ok(m) = arena.frame(MsgTag::ActionResult.max_size(), |b| encode_control(&r, b))
            else {
                net.results.pop();
                continue;
            };
            match send(session, net, t, m, rep) {
                Sent::Ok => {
                    net.results.pop();
                }
                other => return other,
            }
        }
        Sent::Ok
    }

    /// Every avatar is saved (`Drain`) and leaves; the zone state is saved; the room closes.
    pub fn abort(&mut self) {
        if self.status == ZoneStatus::Closed {
            return;
        }
        for i in 0..self.slots.len() {
            if let Some(mut parts) = self.slots[i].session.take() {
                self.kick(&mut parts, KickReason::ServerShutdown);
                self.retire(Retired::Session(parts));
            }
            self.leave_world(i, SaveReason::Drain);
        }
        self.close(KickReason::ServerShutdown);
    }

    fn close(&mut self, reason: KickReason) {
        for i in 0..self.slots.len() {
            if let Some(mut parts) = self.slots[i].session.take() {
                self.kick(&mut parts, reason);
                self.retire(Retired::Session(parts));
            }
        }
        self.state_seq += 1;
        self.effects.push(ZoneEffect::ZoneStateSave {
            state: self.state,
            seq: self.state_seq,
        });
        self.effects.push(ZoneEffect::Closed);
        self.status = ZoneStatus::Closed;
    }

    fn kick(&mut self, parts: &mut SessionParts, reason: KickReason) {
        let kick = rb_sim_netcode::Kick { reason };
        let max = rb_sim_netcode::MsgTag::Kick.max_size();
        if let Ok(frame) = self
            .arena
            .frame(max, |b| rb_sim_netcode::encode_control(&kick, b))
        {
            let _ = parts.outbox.try_send(frame);
            self.kicks = self.kicks.saturating_add(1);
        }
    }

    fn retire(&mut self, r: Retired) {
        match self.retired.iter_mut().find(|x| x.is_none()) {
            Some(x) => *x = Some(r),
            // The shard drains `retired` every loop; dropping here frees on the shard (the one
            // exception to D1, as in `Room`).
            None => drop(r),
        }
    }

    pub fn peek_effect(&self) -> Option<&ZoneEffect> {
        self.effects.peek()
    }

    /// The front effect was forwarded. A sent `Leave`/`Drain` save frees its slot.
    pub fn effect_sent(&mut self) {
        let Some(e) = self.effects.pop() else {
            return;
        };
        if let ZoneEffect::Save(t) = e
            && matches!(t.reason, SaveReason::Leave | SaveReason::Drain)
            && let Some(s) = self.slots.get_mut(usize::from(t.slot))
            && s.state == SlotState::Leaving
        {
            let rec = s.record.take();
            *s = Slot::free();
            if let Some(rec) = rec {
                self.retire(Retired::Record(rec));
            }
        }
    }

    /// One retired session or record per call; the shard forwards it to the side runtime.
    pub fn retired(&mut self) -> Option<Retired> {
        self.retired.iter_mut().find_map(Option::take)
    }
}

#[inline]
fn prefix8(id: &[u8; 16]) -> [u8; 8] {
    let mut b = [0; 8];
    b.copy_from_slice(&id[..8]);
    b
}
