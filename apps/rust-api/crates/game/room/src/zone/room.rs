//! `ZoneRoom`: lifecycle, `step` (§6.2, §4.4) and the zone wire protocol (§9, §10; per-slot
//! wire state in [`super::net`]). Join/leave, save flush and publish live in [`super::join`],
//! [`super::save`] and [`super::publish`]. Alloc-free after `new`.

use std::sync::Arc;

use rb_sim_content::ContentDb;
use rb_sim_netcode::zone::{
    ActionCode, ActionOp, NPC_BASE, TerrainKey, ZONE_DELTA_MAX, ZoneEncoder, ZoneFrame,
    ZoneSyncConfig, action_command, zone_input,
};
use rb_sim_netcode::{CHAT_MAX, Inbound, KickReason, MatchId, TickTimeline, sanitize};
use rb_sim_world::zone::systems::news::NewsKind;
use rb_sim_world::zone::systems::pvp::vendetta_code;
use rb_sim_world::zone::systems::quests::WarReport;
use rb_sim_world::zone::systems::rift;
use rb_sim_world::zone::systems::trade::TradeCommit;
use rb_sim_world::zone::{ZoneCommand, ZoneCommandKind, ZoneError, ZoneEventKind, ZoneWorld};

use crate::arena::FrameArena;
use crate::config::ModeSpec;
use crate::player::{Link, SessionParts};
use crate::room::{Fifo, StepReport};
use crate::zone::config::{ARENA_PLAYERS, ArenaRoster, ZoneRoomConfig, ZoneStateRecord};
use crate::zone::guard::{Guard, REJECT_REASONS, Reject, RejectCounts};
use crate::zone::net::{ACTIONS_PER_TICK, EARLY_MAX, EVADE_EARLY_MAX, SLOT_BYTES, SlotNet};
use crate::zone::record::{
    ArenaOutcome, AvatarRecord, EntryPoint, LocalChat, NewsNotice, PK_KILLS_KEPT, PkKillRow,
    Retired, SaveReason, TransferTicket, TransferTo, ZoneEffect,
};
use crate::zone::rift_roll::RiftRoll;

/// Inputs drained per session per tick.
const DRAIN_MAX: usize = 64;
/// Actions (`ZoneRoom::act`) queued between two steps; more are refused.
const ACTIONS_MAX: usize = 256;
/// Effects kept until the shard forwards them: a drain of a full channel queues two per avatar.
pub(super) const EFFECTS: usize = 512;
/// What closing queues: a war score, a rift result, the zone state and `Closed`.
pub(super) const CLOSE_EFFECTS: usize = 4;
/// Seconds between two score reports of a running war.
pub const WAR_REPORT_S: u32 = 10;
/// Ticks between two [`ZoneEffect::Seen`] of one avatar (the online list, mmo.md §11.6): the slots take turns,
/// so a tick reports about `slots / SEEN_EVERY` of them.
pub const SEEN_EVERY: u32 = 40;
/// `Seen` effects are left out while the queue holds more than this: saves come first.
const SEEN_ROOM: usize = EFFECTS / 2;
/// Seconds an arena match stays open after its end, for the players to see it.
const ARENA_LINGER_S: u32 = 5;
/// `Kick` frames outside a publish.
const KICK_BYTES: usize = 1024;
/// Local chat lines (say, yell) waiting for the next publish; more are dropped.
pub(super) const CHATS: usize = 64;
/// Say reaches this far (mmo.md §11.1), in world units.
pub const SAY_RANGE: f32 = 30.0;
/// A transferring session waits this long for its token (`TransferCtl`), then is kicked and
/// enters again through `/v1/mmo/enter` (the handoff is written by then).
pub const TRANSFER_WAIT_S: u32 = 30;
/// Avatars the drain moves to another channel per tick (§7.4).
pub const DRAIN_PER_TICK: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneStatus {
    Running,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlotState {
    Free,
    /// In the world.
    Live,
    /// Out of the world; the record waits for its `Leave`/`Drain` save to be sent.
    Leaving,
    /// Out of the world through a transfer (§7.2): the session waits for its token. `sent`:
    /// the `Handoff` save left the room.
    Transferring {
        since: u32,
        sent: bool,
    },
}

/// A slot's record as the last completed step that had a save of it queued left it.
pub(super) struct Committed {
    pub(super) record: Box<AvatarRecord>,
    /// The slot's save seq the record covers; `None`: nothing of the slot's present lease.
    pub(super) seq: Option<u64>,
    /// Scratch of [`ZoneRoom::commit`]: a save of the slot is queued.
    pub(super) queued: bool,
    /// The seq of the lease's last written save that carried rows sent only once; 0 = none.
    /// See [`super::save::order_saves`].
    pub(super) once_seq: u64,
}

pub(super) struct Slot {
    pub(super) state: SlotState,
    pub(super) record: Option<Box<AvatarRecord>>,
    /// The avatar slot in the `ZoneWorld`.
    pub(super) avatar: u16,
    pub(super) session: Option<SessionParts>,
    pub(super) link: Link,
    pub(super) seq: u64,
    pub(super) next_save: u32,
    pub(super) joined_tick: u32,
    pub(super) played_base: u64,
    pub(super) priority: bool,
    /// The seq of the last trade save of this lease (`SaveTicket::requires_seq`).
    pub(super) trade_seq: u64,
    /// A trade commit whose pair of saves is not queued yet (full effect queue): no other
    /// save of the slot goes out before it.
    pub(super) pending_trade: Option<TradeCommit>,
    /// Kicked from the social bus: saved and out at the next step, no take-back.
    pub(super) kicked: bool,
    /// A transfer the effect queue had no room for (retried every step).
    pub(super) pending_transfer: Option<TransferTicket>,
}

impl Slot {
    pub(super) fn free() -> Self {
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
            trade_seq: 0,
            pending_trade: None,
            kicked: false,
            pending_transfer: None,
        }
    }

    pub(super) fn character(&self) -> Option<[u8; 16]> {
        self.record.as_ref().map(|r| r.character_id)
    }
}

pub struct ZoneRoom {
    pub(super) instance_id: MatchId,
    pub(super) mode: &'static ModeSpec,
    pub(super) save_every: u32,
    pub(super) grace: u32,
    empty_close: u32,
    uid_block: u64,
    pub(super) state: ZoneStateRecord,
    state_seq: u64,
    world_state_ver: u32,
    /// The war report last sent: its version, the tick and the effect's seq.
    war_sent: u32,
    war_tick: u32,
    war_seq: u32,
    /// An arena match's roster, the character of each roster slot that joined, and the tick
    /// the match ended.
    pub(super) roster: Option<ArenaRoster>,
    pub(super) played: [[u8; 16]; ARENA_PLAYERS],
    ended: Option<u32>,
    /// A rift instance's roll (§14.3).
    pub(super) rift: Option<RiftRoll>,
    pub(super) world: ZoneWorld,
    timeline: Arc<TickTimeline>,
    pub(super) slots: Vec<Slot>,
    /// World avatar slot → room slot.
    pub(super) by_avatar: Vec<u16>,
    cmds: Vec<ZoneCommand>,
    /// Actions for the next step (trade, inventory, vendor…), in arrival order.
    pub(super) actions: Vec<ZoneCommand>,
    pub(super) effects: Fifo<ZoneEffect, EFFECTS>,
    /// Per room slot: what a panic may still save ([`ZoneRoom::drain_committed`]).
    pub(super) committed: Vec<Committed>,
    /// The effects at the front of the queue that completed steps queued.
    pub(super) committed_effects: usize,
    /// The tick of a step under way; it stays set when the step panics.
    stepping: Option<u32>,
    /// A bug to be found half way through a step, after the trade commits.
    #[cfg(test)]
    panic_mid_step: bool,
    #[cfg(feature = "fault-injection")]
    pub(super) fault: Option<crate::Fault>,
    retired: Vec<Option<Retired>>,
    pub(super) arena: FrameArena,
    /// Per room slot: inputs, lead, what the client holds and is owed.
    pub(super) nets: Vec<SlotNet>,
    /// The quantized world of this tick, shared by every client's encode.
    pub(super) frame: ZoneFrame,
    pub(super) encoder: ZoneEncoder,
    pub(super) content_hash: u64,
    pub(super) terrain_key: TerrainKey,
    pub(super) status: ZoneStatus,
    pub(super) empty_since: Option<u32>,
    pub(super) unix_ms: u64,
    /// Debug kit: ops applied, and what the last one did.
    #[cfg(feature = "debug-tools")]
    pub(super) debug_applied: u64,
    #[cfg(feature = "debug-tools")]
    pub(super) debug_last: Option<rb_sim_world::zone::systems::debug::DebugOutcome>,
    /// Debug kit: how far the game clock of this room is moved from the wall clock.
    #[cfg(feature = "debug-tools")]
    pub(super) clock_warp_ms: i64,
    pub(super) kicks: u8,
    /// Say and yell lines for the next publish.
    pub(super) chats: Vec<LocalChat>,
    /// Chat lines dropped: queue full, unknown speaker or a full outbox.
    pub(super) chat_dropped: u64,
    /// Mails put into a mailbox from the social bus (P21).
    pub(super) mail_notices: u64,
    /// The node drains (§7.4): avatars move to another channel, then the room closes.
    pub(super) draining: bool,
    /// Transfers sent to clients (`ZoneTransfer`) and failed (kicked).
    pub(super) transfers: u64,
    pub(super) transfers_failed: u64,
    /// Rejected actions and inputs since the last [`ZoneRoom::take_rejects`] (§16.3).
    rejects: RejectCounts,
}

impl ZoneRoom {
    /// Builds the world, the slots and the queues. Side runtime only (D1).
    pub fn new(
        cfg: ZoneRoomConfig,
        content: &'static ContentDb,
        timeline: Arc<TickTimeline>,
    ) -> Result<ZoneRoom, ZoneError> {
        let slots = usize::from(cfg.mode.slots);
        if slots == 0 {
            return Err(ZoneError::Config("a zone mode needs slots"));
        }
        let mut zone = cfg.zone;
        zone.max_avatars = zone.max_avatars.min(u16::from(cfg.mode.slots));
        let mut world = ZoneWorld::new(zone, content, cfg.terrain)?;
        // Item uids of this room (§8.6); a block is < 2^24 (`UID_BLOCK_MAX`).
        world.set_uid_block(u32::try_from(cfg.uid_block).unwrap_or(u32::MAX));
        world.set_world_state(&cfg.state.world);
        if let Some(z) = cfg.content_zone {
            world.set_zone(z);
        }
        if let Some((ev, opens_min)) = cfg.event_instance {
            world.set_event_instance(ev, opens_min);
        }
        world.set_territory_owner(cfg.state.owner_house);
        let world_state_ver = world.world_state_version();
        // An arena never saves.
        world.set_trade_after_save(cfg.arena.is_none());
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
            world_state_ver,
            war_sent: 0,
            war_tick: 0,
            war_seq: 0,
            roster: cfg.arena,
            played: [[0; 16]; ARENA_PLAYERS],
            ended: None,
            rift: zone.rift.map(|level| RiftRoll::new(level, zone.rift_week)),
            world,
            timeline,
            slots: (0..slots).map(|_| Slot::free()).collect(),
            by_avatar: vec![u16::MAX; avatars],
            cmds: Vec::with_capacity(slots * (1 + usize::from(ACTIONS_PER_TICK)) + ACTIONS_MAX),
            actions: Vec::with_capacity(ACTIONS_MAX),
            effects: Fifo::new(ZoneEffect::Closed),
            committed: (0..slots)
                .map(|_| Committed {
                    record: Box::new(AvatarRecord::blank()),
                    seq: None,
                    queued: false,
                    once_seq: 0,
                })
                .collect(),
            committed_effects: 0,
            stepping: None,
            #[cfg(test)]
            panic_mid_step: false,
            #[cfg(feature = "fault-injection")]
            fault: None,
            retired: (0..2 * slots + 8).map(|_| None).collect(),
            arena: FrameArena::new(KICK_BYTES + CHATS * CHAT_MAX + slots * SLOT_BYTES),
            nets: (0..slots).map(|_| SlotNet::new(&sync)).collect(),
            frame: ZoneFrame::new(),
            encoder: ZoneEncoder::new(sync),
            content_hash: cfg.content_hash,
            terrain_key,
            status: ZoneStatus::Running,
            empty_since: Some(0),
            unix_ms: 0,
            #[cfg(feature = "debug-tools")]
            clock_warp_ms: 0,
            #[cfg(feature = "debug-tools")]
            debug_applied: 0,
            #[cfg(feature = "debug-tools")]
            debug_last: None,
            kicks: 0,
            chats: Vec::with_capacity(CHATS),
            chat_dropped: 0,
            mail_notices: 0,
            draining: false,
            transfers: 0,
            transfers_failed: 0,
            rejects: [0; REJECT_REASONS],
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

    /// Queues an action of `character` for the next step, from the host (tests, GM tools). The
    /// clients' zone `Action` messages (P10) come through the session inbox instead
    /// ([`Inbound::Action`]). False when the character is not in the world or the queue is full.
    pub fn act(&mut self, character: [u8; 16], kind: ZoneCommandKind) -> bool {
        let Some(avatar) = self.avatar_of(character) else {
            return false;
        };
        if self.actions.len() >= ACTIONS_MAX {
            return false;
        }
        self.actions.push(ZoneCommand { avatar, kind });
        true
    }

    /// A shard takes the room, under its `catch_unwind`.
    pub fn adopt(&mut self) {
        #[cfg(feature = "fault-injection")]
        assert!(
            self.fault != Some(crate::Fault::Adopt),
            "injected panic in an adoption"
        );
    }

    /// Makes the room panic at `at`.
    #[cfg(feature = "fault-injection")]
    pub fn arm_fault(&mut self, at: crate::Fault) {
        self.fault = Some(at);
    }

    /// Chat lines dropped so far (queue full, speaker gone, outbox full).
    pub fn chat_dropped(&self) -> u64 {
        self.chat_dropped
    }

    /// Mails the social bus put into a mailbox so far (P21).
    pub fn mail_notices(&self) -> u64 {
        self.mail_notices
    }

    /// Debug kit: how many ops this room applied, and the outcome of the last avatar op.
    #[cfg(feature = "debug-tools")]
    pub fn debug_stats(
        &self,
    ) -> (
        u64,
        Option<rb_sim_world::zone::systems::debug::DebugOutcome>,
    ) {
        (self.debug_applied, self.debug_last)
    }

    /// Drains inputs → `ZoneWorld::apply` → `tick` → saves due, grace, empty close. Alloc-free.
    pub fn step(&mut self, now_us: u64, unix_ms: u64) -> StepReport {
        let _ = now_us;
        if self.status == ZoneStatus::Closed {
            return StepReport::default();
        }
        let t = self.tick().wrapping_add(1);
        self.stepping = Some(t);
        let rep = self.run_step(t, unix_ms);
        self.commit();
        self.stepping = None;
        rep
    }

    /// The tick a panic of this room belongs to: that of the step under way, else the last one.
    pub fn failed_tick(&self) -> u32 {
        self.stepping.unwrap_or_else(|| self.tick())
    }

    fn run_step(&mut self, t: u32, unix_ms: u64) -> StepReport {
        let mut rep = StepReport::default();
        self.unix_ms = unix_ms;
        // The shared world clock (M15): world hour, night and the day of daily limits.
        #[cfg(feature = "debug-tools")]
        let world_ms = unix_ms.saturating_add_signed(self.clock_warp_ms);
        #[cfg(not(feature = "debug-tools"))]
        let world_ms = unix_ms;
        self.world.set_clock(world_ms);

        // 1. Inputs: the frame of tick `t` of each session, and its actions.
        self.cmds.clear();
        for i in 0..self.slots.len() {
            self.drain(i, t, &mut rep);
        }

        // 2. Actions, apply and tick.
        self.cmds.extend_from_slice(&self.actions);
        self.actions.clear();
        self.world.apply(&self.cmds);
        let backlog = self.effects.len() > 0;
        self.world.hold_trades(backlog);
        self.world.tick();

        // 2b. A rift's result, before anyone leaves on this tick (§14.3).
        self.watch_rift();

        // 2c. Items of other characters picked up this tick.
        self.record_takes();

        // 3. Trade commits: both characters save as one pair, before any other save of theirs.
        for k in 0..self.world.trade_commits().len() {
            let c = self.world.trade_commits()[k];
            if let Some(i) = self.room_slot(c.a.avatar) {
                self.slots[i].pending_trade = Some(c);
            }
        }
        for i in 0..self.slots.len() {
            self.push_trade(i);
        }
        #[cfg(test)]
        assert!(
            !self.panic_mid_step,
            "injected panic after the trade commits"
        );

        // 3b. Gates, doors and waystone jumps (§7.1): the avatar is frozen in the sim until the
        // room takes it out below.
        for k in 0..self.world.transfers().len() {
            let out = self.world.transfers()[k];
            if let Some(i) = self.room_slot(out.avatar) {
                self.slots[i].pending_transfer = Some(TransferTicket {
                    to: TransferTo::Zone(out.target),
                    entry: EntryPoint::of(out.entry),
                });
            }
        }
        // An arena match plays out; the drain moves nobody out of it.
        if self.draining && self.roster.is_none() {
            self.drain_some();
        }

        // 3c. Flags a slot owes (§16.3); a full effect queue retries next tick.
        self.push_flags();

        // 4. World events: a level, mastery level, or high-value craft (> 1 000 gold) saves at once.
        for e in self.world.events() {
            if e.kind == ZoneEventKind::OpResult
                && e.flags != rb_sim_world::zone::systems::vendors::OpResult::Ok as u8
                && self
                    .by_avatar
                    .get(usize::from(e.actor))
                    .is_some_and(|&i| usize::from(i) < self.slots.len())
            {
                let c = &mut self.rejects[Reject::Refused as usize];
                *c = c.saturating_add(1);
            }
            let priority_craft = e.kind == ZoneEventKind::OpResult
                && e.flags == rb_sim_world::zone::systems::vendors::OpResult::Ok as u8
                && (e.value as u16) & 0xFF00 == rb_sim_world::zone::systems::vendors::OP_CRAFTING
                && (e.a as u32) > rb_sim_world::zone::systems::crafting::PRIORITY_GOLD;
            // Every market op and mail taken saves at once (§16.1); a mail arriving does not.
            let op = e.value as u16;
            let market = e.kind == ZoneEventKind::OpResult
                && e.flags == rb_sim_world::zone::systems::vendors::OpResult::Ok as u8
                && op & 0xFF00 == rb_sim_world::zone::systems::vendors::OP_MARKET
                && op != rb_sim_world::zone::systems::mail::OP_MAIL_ARRIVED;
            let register_tick = e.kind == ZoneEventKind::Quest
                && e.value == rb_sim_world::zone::systems::quests::quest_code::REGISTER;
            let achievement = e.kind == ZoneEventKind::Quest
                && e.value == rb_sim_world::zone::systems::quests::quest_code::ACHIEVEMENT;
            if (matches!(e.kind, ZoneEventKind::LevelUp | ZoneEventKind::MasteryUp)
                || priority_craft
                || market
                || register_tick
                || achievement)
                && let Some(&i) = self.by_avatar.get(usize::from(e.actor))
                && let Some(s) = self.slots.get_mut(usize::from(i))
                && s.state == SlotState::Live
            {
                s.priority = true;
            }
        }
        self.record_pk(unix_ms);
        self.push_news();

        // 5. Saves due, then the grace.
        let mut occupied = false;
        for i in 0..self.slots.len() {
            let s = &self.slots[i];
            match s.state {
                SlotState::Free => continue,
                SlotState::Leaving => {
                    occupied = true;
                    continue;
                }
                SlotState::Transferring { since, sent } => {
                    occupied = true;
                    if sent && t.wrapping_sub(since) >= self.transfer_wait() {
                        self.transfer_failed(i);
                    }
                    continue;
                }
                SlotState::Live => occupied = true,
            }
            if s.pending_trade.is_some() {
                // `push_trade` retries next tick; nothing of the slot goes out before it.
                continue;
            }
            if let Some(ticket) = s.pending_transfer {
                self.take_out(i, SaveReason::Handoff, Some(ticket));
                continue;
            }
            if let Link::Disconnected { since } = s.link
                && t.wrapping_sub(since) >= self.grace
            {
                self.leave_world(i, SaveReason::Leave);
                continue;
            }
            let due = if s.priority || (!backlog && self.world.trade_needs_save(s.avatar)) {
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

        // 5b. World flags and counters changed by events or quest actions (P23).
        let wv = self.world.world_state_version();
        if wv != self.world_state_ver && self.effects.len() < EFFECTS {
            self.world_state_ver = wv;
            self.sync_zone_state();
            self.state_seq += 1;
            self.effects.push(ZoneEffect::ZoneStateSave {
                state: self.state,
                seq: self.state_seq,
            });
        }

        // 5c. This channel's war score (P28).
        if let Some(war) = self.world.war_report()
            && war.version != self.war_sent
            && (war.over
                || self.war_seq == 0
                || t.wrapping_sub(self.war_tick)
                    >= WAR_REPORT_S * u32::from(self.world.config().tick_hz))
        {
            self.send_war(war, t);
        }

        // 5c'. Where each avatar is, for the online list (§11.6): every slot once per `SEEN_EVERY` ticks.
        for i in 0..self.slots.len() {
            if !(i as u32).wrapping_add(t).is_multiple_of(SEEN_EVERY)
                || self.effects.len() >= SEEN_ROOM
            {
                continue;
            }
            let s = &self.slots[i];
            if s.state != SlotState::Live {
                continue;
            }
            let Some(rec) = s.record.as_deref() else {
                continue;
            };
            let a = usize::from(s.avatar);
            let av = self.world.avatars();
            let (Some(mv), Some(sheet)) = (av.mv.get(a), av.sheet.get(a)) else {
                continue;
            };
            self.effects.push(ZoneEffect::Seen {
                character_id: rec.character_id,
                epoch: rec.epoch,
                x: mv.x,
                z: mv.z,
                level: sheet.level,
            });
        }

        // 5d. The arena's result, then the room closes (§15.8).
        if self.roster.is_some() && self.arena_over(t) {
            rep.tick = t;
            return rep;
        }

        // 6. Empty close (the zone state is saved first); a drained room closes at once.
        if self.draining && !occupied {
            self.close(KickReason::ServerShutdown);
        } else if occupied {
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

    fn push_flags(&mut self) {
        for (s, net) in self.slots.iter().zip(self.nets.iter_mut()) {
            // Two entries stay free for a save and its `Left`.
            if self.effects.len() + 3 > EFFECTS {
                return;
            }
            if s.state != SlotState::Live {
                continue;
            }
            let (Some(rec), Some(kind)) = (s.record.as_deref(), net.guard.due()) else {
                continue;
            };
            if self.effects.push(ZoneEffect::Flag {
                character_id: rec.character_id,
                epoch: rec.epoch,
                kind,
                counts: net.guard.counts(),
            }) {
                net.guard.raise(kind);
            }
        }
    }

    /// Takes the session's inputs into the slot's tick ring and its actions into commands, then
    /// applies the frame of tick `t` (the newest one before it when it is missing; FIRE held =
    /// stand, as the client predicts it).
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
        let rejects = &mut self.rejects;
        let hz = u32::from(self.timeline.hz());
        net.actions = 0;
        loop {
            if popped == DRAIN_MAX {
                rep.overflow = rep.overflow.saturating_add(1);
                refuse(&mut net.guard, rejects, Reject::InputFlood, t, hz);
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
                                if ft > net.last_input_tick {
                                    net.last_input = sanitize(*f);
                                    net.last_input_tick = ft;
                                }
                            }
                        } else if ft > t.wrapping_add(EARLY_MAX) {
                            rep.inputs_early = rep.inputs_early.saturating_add(1);
                            // One strike a packet: its older frames are copies.
                            if k == 0 {
                                refuse(&mut net.guard, rejects, Reject::InputFlood, t, hz);
                            }
                        } else {
                            net.buffer.put(ft, sanitize(*f));
                        }
                    }
                }
                Inbound::Action(a) => {
                    // The class bucket, then the per-tick cap, then the op itself.
                    let class = Reject::class_of(&a.op);
                    let code = if !net.guard.allow(class, t, hz) {
                        refuse(&mut net.guard, rejects, class, t, hz);
                        ActionCode::RateLimited
                    } else if net.actions >= ACTIONS_PER_TICK {
                        refuse(&mut net.guard, rejects, Reject::RateTick, t, hz);
                        ActionCode::RateLimited
                    } else if let ActionOp::Shop { npc } = a.op {
                        let idx = npc.checked_sub(NPC_BASE).filter(|_| npc != u16::MAX);
                        net.gear.set_shop(idx);
                        net.actions += 1;
                        ActionCode::Ok
                    } else {
                        match action_command(&a.op, &self.world) {
                            Ok(kind) => {
                                net.actions += 1;
                                match (a.op, kind) {
                                    // Early: kept for the tick the client rolls on.
                                    (ActionOp::Evade { tick, .. }, _)
                                        if tick > t && tick - t <= EVADE_EARLY_MAX =>
                                    {
                                        net.evade = Some((tick, kind));
                                    }
                                    (_, ZoneCommandKind::Cast(_)) if net.evade.is_some() => {
                                        net.after_evade = Some(kind);
                                    }
                                    _ => self.cmds.push(ZoneCommand { avatar, kind }),
                                }
                                ActionCode::Ok
                            }
                            Err(code) => {
                                let reason = match code {
                                    ActionCode::Unsupported => Reject::Unsupported,
                                    _ => Reject::Invalid,
                                };
                                refuse(&mut net.guard, rejects, reason, t, hz);
                                code
                            }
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
        if let Some((_, kind)) = net.evade.take_if(|(tick, _)| *tick <= t) {
            self.cmds.push(ZoneCommand { avatar, kind });
            if let Some(kind) = net.after_evade.take() {
                self.cmds.push(ZoneCommand { avatar, kind });
            }
        }
        let f = match net.buffer.take(t) {
            Some(f) => {
                net.last_input_tick = t;
                f
            }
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

    fn send_war(&mut self, war: WarReport, t: u32) {
        if self.effects.len() >= EFFECTS {
            return;
        }
        self.war_seq += 1;
        if self.effects.push(ZoneEffect::WarScore {
            war,
            seq: self.war_seq,
        }) {
            self.war_sent = war.version;
            self.war_tick = t;
        }
    }

    /// Ends the rift's roll when the guardian is dead, and sends a result that is due (a full
    /// effect queue retries next tick).
    fn watch_rift(&mut self) {
        let Some(roll) = self.rift.as_mut() else {
            return;
        };
        let slots = &self.slots;
        if let Some(status) = rift::status(&self.world) {
            roll.watch(&status, |cid| {
                slots
                    .iter()
                    .any(|s| s.state == SlotState::Live && s.character() == Some(*cid))
            });
        }
        self.send_rift();
    }

    fn send_rift(&mut self) {
        let Some(roll) = self.rift.as_mut() else {
            return;
        };
        if let Some(out) = roll.due()
            && self.effects.len() < EFFECTS
            && self.effects.push(ZoneEffect::RiftResult(out))
        {
            roll.sent();
        }
    }

    /// Sends the result of a match once it ends, and closes the room a little later. True
    /// when the room closed.
    fn arena_over(&mut self, t: u32) -> bool {
        let Some(result) = self.world.arena_result() else {
            return false;
        };
        let Some(ended) = self.ended else {
            if result.rated {
                if self.effects.len() >= EFFECTS {
                    return false;
                }
                let mut players = [([0; 16], 0); ARENA_PLAYERS];
                let mut len = 0;
                for (k, c) in self.played.iter().enumerate() {
                    if *c != [0; 16] {
                        players[len] = (*c, (k % 2) as u8);
                        len += 1;
                    }
                }
                self.effects.push(ZoneEffect::ArenaResult(ArenaOutcome {
                    winner: result.winner,
                    team_size: (self.world.config().max_avatars / 2) as u8,
                    players,
                    len: len as u8,
                }));
            }
            self.ended = Some(t);
            return false;
        };
        if t.wrapping_sub(ended) < ARENA_LINGER_S * u32::from(self.world.config().tick_hz) {
            return false;
        }
        for i in 0..self.slots.len() {
            if let Some(mut parts) = self.slots[i].session.take() {
                self.kick(&mut parts, KickReason::MatchEnded);
                self.retire(Retired::Session(parts));
            }
            self.leave_world(i, SaveReason::Leave);
        }
        self.close(KickReason::MatchEnded)
    }

    /// The room slot of world avatar `avatar`, while it is live.
    pub(super) fn room_slot(&self, avatar: u16) -> Option<usize> {
        let i = usize::from(*self.by_avatar.get(usize::from(avatar))?);
        (self.slots.get(i)?.state == SlotState::Live).then_some(i)
    }

    /// Items of other characters taken this tick (thrown out, or a red name's) go into the taker's
    /// record with the character that had them, and it saves at once (M9, §16.3).
    fn record_takes(&mut self) {
        for i in 0..self.slots.len() {
            let s = &mut self.slots[i];
            if s.state != SlotState::Live || !self.world.owes_loot_takes(s.avatar) {
                continue;
            }
            let Some(rec) = s.record.as_ref() else {
                continue;
            };
            s.priority = true;
            let mut takes = rec.loot_takes;
            let had = takes.rows().len();
            self.world.drain_loot_takes(s.avatar, &mut takes);
            for t in &mut takes.rows_mut()[had..] {
                t.giver = self
                    .slots
                    .iter()
                    .filter_map(|g| g.record.as_deref())
                    .find(|g| g.pk.restore.key == t.from)
                    .map_or([0; 16], |g| g.character_id);
            }
            if let Some(rec) = self.slots[i].record.as_mut() {
                rec.loot_takes = takes;
            }
        }
    }

    /// PK kills and declared vendettas of this tick into the records (P27): the killer's save
    /// carries the `pk_kills` row; a vendetta names its target by character id.
    fn record_pk(&mut self, unix_ms: u64) {
        for k in 0..self.world.pk_kills().len() {
            let kill = self.world.pk_kills()[k];
            let victim = self
                .room_slot(kill.victim)
                .and_then(|j| self.slots[j].character());
            let (Some(i), Some(victim)) = (self.room_slot(kill.killer), victim) else {
                continue;
            };
            if let Some(rec) = self.slots[i].record.as_mut() {
                let n = usize::from(rec.pk.kill_count);
                if n < PK_KILLS_KEPT {
                    rec.pk.kills[n] = PkKillRow {
                        victim,
                        lawful: kill.lawful,
                        reason: kill.reason,
                        at_unix_ms: unix_ms,
                    };
                    rec.pk.kill_count += 1;
                }
            }
        }
        for e in self.world.events() {
            if e.kind != ZoneEventKind::Vendetta || e.value != vendetta_code::DECLARED {
                continue;
            }
            let key = self.world.pvp(e.other).map_or(0, |p| p.key);
            let at = self
                .world
                .pvp(e.actor)
                .and_then(|p| p.vendettas.iter().position(|v| key != 0 && v.target == key));
            let target = self
                .room_slot(e.other)
                .and_then(|j| self.slots[j].character());
            let (Some(i), Some(at), Some(target)) = (self.room_slot(e.actor), at, target) else {
                continue;
            };
            if let Some(rec) = self.slots[i].record.as_mut() {
                rec.pk.vendetta_targets[at] = target;
            }
        }
    }

    /// Forwards server news of this tick off the room loop (mmo.md §11.1).
    /// Dropped when the effect queue is half full: news is never worth backpressure.
    fn push_news(&mut self) {
        for k in 0..self.world.news().len() {
            if self.effects.len() >= SEEN_ROOM {
                return;
            }
            let ev = self.world.news()[k];
            let Some(character_id) = self
                .room_slot(ev.avatar)
                .and_then(|j| self.slots[j].character())
            else {
                continue;
            };
            let other_id = if ev.kind == NewsKind::Duel {
                let Some(id) = self
                    .room_slot(ev.other)
                    .and_then(|j| self.slots[j].character())
                else {
                    continue;
                };
                id
            } else {
                [0; 16]
            };
            self.effects.push(ZoneEffect::News(NewsNotice {
                kind: ev.kind,
                character_id,
                other_id,
                a: ev.a,
                b: ev.b,
                c: ev.c,
            }));
        }
    }

    fn sync_zone_state(&mut self) {
        self.state.world = self.world.world_state();
    }

    /// Closes the room. False while the effect list has no room for what closing queues: the
    /// room stays as it is, and the next step tries again.
    pub(super) fn close(&mut self, reason: KickReason) -> bool {
        if self.effects.len() + CLOSE_EFFECTS > EFFECTS {
            return false;
        }
        for i in 0..self.slots.len() {
            if let Some(mut parts) = self.slots[i].session.take() {
                self.kick(&mut parts, reason);
                self.retire(Retired::Session(parts));
            }
        }
        self.queue_close();
        true
    }

    pub(super) fn queue_close(&mut self) {
        // A war's last score from a channel closing during it (or just after).
        if let Some(war) = self.world.war_report()
            && war.version != self.war_sent
        {
            let t = self.tick();
            self.send_war(war, t);
        }
        // A rift that closes before its guardian died is a failed run.
        if let Some(roll) = self.rift.as_mut()
            && let Some(status) = rift::status(&self.world)
        {
            roll.closing(&status);
        }
        self.send_rift();
        self.sync_zone_state();
        self.state_seq += 1;
        self.effects.push(ZoneEffect::ZoneStateSave {
            state: self.state,
            seq: self.state_seq,
        });
        self.effects.push(ZoneEffect::Closed);
        self.status = ZoneStatus::Closed;
    }

    pub(super) fn kick(&mut self, parts: &mut SessionParts, reason: KickReason) {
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

    pub(super) fn retire(&mut self, r: Retired) {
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
        self.committed_effects = self.committed_effects.saturating_sub(1);
        if let ZoneEffect::Save(t) = e
            && t.reason == SaveReason::Handoff
            && let Some(s) = self.slots.get_mut(usize::from(t.slot))
            && let SlotState::Transferring { since, .. } = s.state
            && s.character() == Some(t.character_id)
        {
            s.state = SlotState::Transferring { since, sent: true };
            return;
        }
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

    /// The rejections since the last call, by [`Reject`]: the shard adds them to its metrics.
    pub fn take_rejects(&mut self) -> RejectCounts {
        core::mem::replace(&mut self.rejects, [0; REJECT_REASONS])
    }

    /// One retired session or record per call; the shard forwards it to the side runtime.
    pub fn retired(&mut self) -> Option<Retired> {
        self.retired.iter_mut().find_map(Option::take)
    }
}

/// Counts one refusal: the room's metric and the slot's flag window.
fn refuse(guard: &mut Guard, rejects: &mut RejectCounts, reason: Reject, tick: u32, hz: u32) {
    let c = &mut rejects[reason as usize];
    *c = c.saturating_add(1);
    guard.strike(reason, tick, hz);
}

#[cfg(test)]
#[path = "room_tests.rs"]
mod tests;
