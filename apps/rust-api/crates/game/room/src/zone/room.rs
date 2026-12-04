//! `ZoneRoom`: lifecycle, join/leave, `step`, saves (§6.2, §4.4) and the zone wire protocol
//! (§9, §10; per-slot wire state in [`super::net`]). Alloc-free after `new`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use rb_sim_content::ContentDb;
use rb_sim_netcode::zone::{
    ActionCode, ActionOp, BOOK_EVERY_S, BOOK_MAX, Book, ENTITY_INFO_MAX, GEAR_MAX, JOURNAL_MAX,
    Journal, NPC_BASE, OWNER_STATE_MAX, OwnerState, TerrainKey, ZONE_DELTA_MAX, ZONE_EVENTS_MAX,
    ZONE_PROTO_VERSION, ZoneEncoder, ZoneFrame, ZoneSyncConfig, ZoneTransfer, ZoneWelcome,
    action_command, avatar_wire, encode_book, zone_input,
};
use rb_sim_netcode::{
    CHAT_MAX, Chat, ChatChannel, DeltaHeader, Inbound, KickReason, MatchId, MsgTag, NO_OWN_ID,
    SessionId, TickTimeline, encode_control, sanitize,
};
use rb_sim_world::zone::systems::arena::ArenaPhase;
use rb_sim_world::zone::systems::news::NewsKind;
use rb_sim_world::zone::systems::pvp::vendetta_code;
use rb_sim_world::zone::systems::quests::WarReport;
use rb_sim_world::zone::systems::rift;
use rb_sim_world::zone::systems::trade::TradeCommit;
use rb_sim_world::zone::systems::zones::{entry_point, walkable_near};
use rb_sim_world::zone::{
    ZoneCommand, ZoneCommandKind, ZoneEntry, ZoneError, ZoneEventKind, ZoneWorld,
};

use crate::arena::FrameArena;
use crate::config::ModeSpec;
use crate::player::{Link, SessionParts};
use crate::room::Sent;
use crate::room::{Fifo, PublishReport, StepReport};
use crate::zone::config::{ARENA_PLAYERS, ArenaRoster, ZoneRoomConfig, ZoneStateRecord};
use crate::zone::guard::{Guard, REJECT_REASONS, Reject, RejectCounts};
use crate::zone::net::{
    ACTIONS_PER_TICK, EARLY_MAX, EVADE_EARLY_MAX, KICK_AFTER_DROP_TICKS, SLOT_BYTES, SlotNet,
    or_empty, send,
};
use crate::zone::record::{
    ArenaOutcome, AvatarRecord, EntryPoint, LocalChat, NewsNotice, PK_KILLS_KEPT, PkKillRow,
    Retired, SatchelSpot, SaveReason, SaveTicket, SocialCtl, TradeTicket, TransferCtl,
    TransferTicket, TransferTo, ZoneEffect, ZoneJoin, ZoneJoinError,
};
use crate::zone::rift_roll::RiftRoll;

/// Inputs drained per session per tick.
const DRAIN_MAX: usize = 64;
/// Actions (`ZoneRoom::act`) queued between two steps; more are refused.
const ACTIONS_MAX: usize = 256;
/// Effects kept until the shard forwards them: a drain of a full channel queues two per avatar.
const EFFECTS: usize = 512;
/// What closing queues: a war score, a rift result, the zone state and `Closed`.
const CLOSE_EFFECTS: usize = 4;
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
const CHATS: usize = 64;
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
enum SlotState {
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
struct Committed {
    record: Box<AvatarRecord>,
    /// The slot's save seq the record covers; `None`: nothing of the slot's present lease.
    seq: Option<u64>,
    /// Scratch of [`ZoneRoom::commit`]: a save of the slot is queued.
    queued: bool,
    /// The seq of the lease's last written save that carried rows sent only once; 0 = none.
    /// See [`order_saves`].
    once_seq: u64,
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
    /// The seq of the last trade save of this lease (`SaveTicket::requires_seq`).
    trade_seq: u64,
    /// A trade commit whose pair of saves is not queued yet (full effect queue): no other
    /// save of the slot goes out before it.
    pending_trade: Option<TradeCommit>,
    /// Kicked from the social bus: saved and out at the next step, no take-back.
    kicked: bool,
    /// A transfer the effect queue had no room for (retried every step).
    pending_transfer: Option<TransferTicket>,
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
            trade_seq: 0,
            pending_trade: None,
            kicked: false,
            pending_transfer: None,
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
    world_state_ver: u32,
    /// The war report last sent: its version, the tick and the effect's seq.
    war_sent: u32,
    war_tick: u32,
    war_seq: u32,
    /// An arena match's roster, the character of each roster slot that joined, and the tick
    /// the match ended.
    roster: Option<ArenaRoster>,
    played: [[u8; 16]; ARENA_PLAYERS],
    ended: Option<u32>,
    /// A rift instance's roll (§14.3).
    rift: Option<RiftRoll>,
    world: ZoneWorld,
    timeline: Arc<TickTimeline>,
    slots: Vec<Slot>,
    /// World avatar slot → room slot.
    by_avatar: Vec<u16>,
    cmds: Vec<ZoneCommand>,
    /// Actions for the next step (trade, inventory, vendor…), in arrival order.
    actions: Vec<ZoneCommand>,
    effects: Fifo<ZoneEffect, EFFECTS>,
    /// Per room slot: what a panic may still save ([`ZoneRoom::drain_committed`]).
    committed: Vec<Committed>,
    /// The effects at the front of the queue that completed steps queued.
    committed_effects: usize,
    /// The tick of a step under way; it stays set when the step panics.
    stepping: Option<u32>,
    /// A bug to be found half way through a step, after the trade commits.
    #[cfg(test)]
    panic_mid_step: bool,
    #[cfg(feature = "fault-injection")]
    fault: Option<crate::Fault>,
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
    /// Debug kit: ops applied, and what the last one did.
    #[cfg(feature = "debug-tools")]
    debug_applied: u64,
    #[cfg(feature = "debug-tools")]
    debug_last: Option<rb_sim_world::zone::systems::debug::DebugOutcome>,
    /// Debug kit: how far the game clock of this room is moved from the wall clock.
    #[cfg(feature = "debug-tools")]
    clock_warp_ms: i64,
    kicks: u8,
    /// Say and yell lines for the next publish.
    chats: Vec<LocalChat>,
    /// Chat lines dropped: queue full, unknown speaker or a full outbox.
    chat_dropped: u64,
    /// Mails put into a mailbox from the social bus (P21).
    mail_notices: u64,
    /// The node drains (§7.4): avatars move to another channel, then the room closes.
    draining: bool,
    /// Transfers sent to clients (`ZoneTransfer`) and failed (kicked).
    transfers: u64,
    transfers_failed: u64,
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

    /// Puts the character in the world, or gives a reconnecting session of the same character
    /// and epoch its avatar back (no reload). A newer lease replaces the avatar without a save
    /// (the old lease's saves are fenced anyway, M7). Alloc-free; on an error the join comes back.
    #[allow(clippy::result_large_err)]
    pub fn join(&mut self, j: ZoneJoin) -> Result<(), (ZoneJoinError, ZoneJoin)> {
        if self.status != ZoneStatus::Running || self.draining {
            return Err((ZoneJoinError::Closed, j));
        }
        let t = self.tick();
        let cid = j.character.character_id;
        // An arena takes its rostered accounts only, and nobody twice once the fight is on
        // (a fallen player cannot come back with a fresh lease).
        let side = match &self.roster {
            None => None,
            Some(roster) => {
                let Some(k) = roster.slot_of(j.character.user_id) else {
                    return Err((ZoneJoinError::NotInMatch, j));
                };
                let started = matches!(
                    self.world.arena_phase(),
                    Some(ArenaPhase::Fight | ArenaPhase::Done)
                );
                let same_lease = self.slots.iter().any(|s| {
                    s.state == SlotState::Live
                        && s.character() == Some(cid)
                        && s.record.as_ref().is_some_and(|r| r.epoch == j.epoch)
                });
                if started && !same_lease {
                    return Err((ZoneJoinError::NotInMatch, j));
                }
                Some((k, (k % 2) as u8))
            }
        };
        if let Some(i) = self.slots.iter().position(|s| s.character() == Some(cid)) {
            let cur = self.slots[i].record.as_ref().map_or(0, |r| r.epoch);
            if self.slots[i].state != SlotState::Live || j.epoch < cur || self.slots[i].kicked {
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
        let terrain = self.world.terrain();
        let (x, z) = match j.entry {
            // A saved point inside a prop or off the map (a GM `gm/zone`) lands on the nearest free ground.
            EntryPoint::Saved => walkable_near(terrain, rec.x, rec.z),
            EntryPoint::At { x, z } => walkable_near(terrain, x, z),
            EntryPoint::Waystone => entry_point(terrain, ZoneEntry::Waystone, rec.journey.attuned),
            EntryPoint::Door { site } => entry_point(terrain, ZoneEntry::Door { site }, 0),
            EntryPoint::Start => entry_point(terrain, ZoneEntry::Start, 0),
        };
        let Some(avatar) = self.world.join_avatar(&rec.sheet, x, z) else {
            return Err((ZoneJoinError::Full, j));
        };
        self.world.set_transit(avatar, rec.ways);
        self.world
            .restore_avatar(avatar, rec.xp, rec.hp, rec.resource);
        self.world.set_progression(avatar, &rec.progress);
        self.world.set_party(avatar, rec.party);
        self.world.set_potions(avatar, rec.potions, rec.potion_tier);
        self.world.set_goods(avatar, &rec.goods);
        self.world.set_journey(avatar, &rec.journey);
        self.world.set_craft_progress(avatar, &rec.craft);
        self.world.set_quests(avatar, &rec.quests);
        self.world.set_market_open(avatar, rec.market_open);
        self.world.set_mailbox(avatar, &rec.mailbox);
        self.world.set_pvp(avatar, &rec.pk.restore);
        self.world.set_pets(avatar, &rec.pets);
        self.world.set_companion(avatar, &rec.companion);
        self.world.set_book(avatar, &rec.book);
        if let Some(sp) = rec.satchel {
            self.world.restore_satchel(avatar, sp.x, sp.z, sp.n);
        }
        if let Some((k, team)) = side {
            self.world.set_arena_team(avatar, team);
            self.played[k] = cid;
        }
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
        s.trade_seq = 0;
        s.pending_trade = None;
        s.kicked = false;
        s.pending_transfer = None;
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = i as u16;
        }
        if let Some(roll) = self.rift.as_mut()
            && let Some(rec) = self.slots[i].record.as_deref()
        {
            roll.joined(cid, rec.sheet.class_id);
        }
        // A new avatar in the world slot: clients drop what they held of the last one.
        self.frame.bump_avatar(avatar);
        if let Some(rec) = self.slots[i].record.as_deref() {
            self.frame.set_avatar_ident(avatar, rec.name(), rec.look);
        }
        self.committed[i].seq = None;
        self.committed[i].once_seq = 0;
        self.nets[i].restart();
        self.nets[i].guard = Guard::NEW;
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
        // Actions queued for this avatar must not reach the next one in its slot.
        self.actions.retain(|c| c.avatar != avatar);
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
        #[cfg(feature = "fault-injection")]
        assert!(
            self.fault != Some(crate::Fault::Leave),
            "injected panic in a leave"
        );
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

    fn disconnect(&mut self, i: usize, t: u32) {
        if let Some(parts) = self.slots[i].session.take() {
            self.retire(Retired::Session(parts));
        }
        let s = &mut self.slots[i];
        if s.state == SlotState::Live {
            s.link = Link::Disconnected { since: t };
            let avatar = s.avatar;
            self.world.unattended(avatar);
        }
    }

    /// A message of the node's social bus (P14). Alloc-free.
    pub fn social(&mut self, msg: &SocialCtl) {
        match *msg {
            SocialCtl::Party {
                character_id,
                party,
            } => {
                // In an arena the side is the party.
                if self.roster.is_some() {
                    return;
                }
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
            SocialCtl::Kick {
                character_id,
                max_epoch,
                reason,
            } => self.kick_character(character_id, max_epoch, reason),
            SocialCtl::Chat(c) => {
                if matches!(c.channel, ChatChannel::Say | ChatChannel::Yell)
                    && self.chats.len() < CHATS
                {
                    self.chats.push(c);
                } else {
                    self.chat_dropped += 1;
                }
            }
            SocialCtl::Territory { owner } => {
                self.world.set_territory_owner(owner);
                self.state.owner_house = owner;
            }
            SocialCtl::Teleport { character_id, x, z } => {
                if let Some(avatar) = self.avatar_of(character_id) {
                    self.world.gm_teleport(avatar, x, z);
                }
            }
            #[cfg(feature = "debug-tools")]
            SocialCtl::Debug { character_id, op } => {
                if let rb_sim_world::zone::systems::debug::DebugOp::Warp { ms } = op {
                    self.clock_warp_ms = self.clock_warp_ms.saturating_add(ms);
                    self.debug_applied += 1;
                } else if let Some(avatar) = self.avatar_of(character_id) {
                    let out = self.world.debug_apply(avatar, &op);
                    self.debug_last = Some(out);
                    self.debug_applied += 1;
                }
            }
            SocialCtl::Mail {
                character_id,
                ref mail,
            } => {
                if let Some(avatar) = self.avatar_of(character_id)
                    && self.world.deliver_mail(avatar, mail)
                {
                    self.mail_notices += 1;
                }
            }
        }
    }

    /// Kicks every live lease of `character` up to `max_epoch`: the session gets `Kick`, the
    /// avatar stands still and the next step saves it (`Leave`, with the handoff) and takes it
    /// out, as at the end of the reconnect grace. Its pending trade is saved first.
    fn kick_character(&mut self, character: [u8; 16], max_epoch: u64, reason: KickReason) {
        let t = self.tick();
        for i in 0..self.slots.len() {
            let s = &self.slots[i];
            if s.state != SlotState::Live
                || s.character() != Some(character)
                || s.record.as_ref().is_none_or(|r| r.epoch > max_epoch)
            {
                continue;
            }
            if let Some(mut parts) = self.slots[i].session.take() {
                self.kick(&mut parts, reason);
                self.retire(Retired::Session(parts));
            }
            let grace = self.grace;
            let s = &mut self.slots[i];
            s.kicked = true;
            s.link = Link::Disconnected {
                since: t.wrapping_sub(grace),
            };
            let avatar = s.avatar;
            self.world.unattended(avatar);
        }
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

    /// The step is complete: what it queued is owed whatever happens next. Every slot with a
    /// save queued keeps its record as it is now, which a later panic cannot touch.
    fn commit(&mut self) {
        for k in 0..self.effects.len() {
            if let ZoneEffect::Save(t) = self.effects.get(k)
                && let Some(c) = self.committed.get_mut(usize::from(t.slot))
            {
                c.queued = true;
            }
        }
        for i in 0..self.slots.len() {
            // A slot whose trade pair is not queued yet keeps its record from before the trade.
            if !core::mem::take(&mut self.committed[i].queued) || self.trading(i) {
                continue;
            }
            self.snapshot(i);
            let s = &self.slots[i];
            if let Some(record) = s.record.as_deref() {
                let c = &mut self.committed[i];
                *c.record = *record;
                c.seq = Some(s.seq);
            }
        }
        self.committed_effects = self.effects.len();
    }

    /// A trade of slot `i`'s avatar, on either side, whose pair of saves is not queued yet.
    fn trading(&self, i: usize) -> bool {
        let avatar = self.slots[i].avatar;
        self.slots.iter().any(|s| {
            s.pending_trade
                .is_some_and(|c| c.a.avatar == avatar || c.b.avatar == avatar)
        })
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

    /// Queues a save of slot `i`. False when the effect queue is full (retried next tick).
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

    fn push_save(&mut self, i: usize, reason: SaveReason) -> bool {
        self.push_save_with(i, reason, None)
    }

    fn push_save_with(
        &mut self,
        i: usize,
        reason: SaveReason,
        transfer: Option<TransferTicket>,
    ) -> bool {
        // An arena fights with a copy of the character: nothing of it is ever saved.
        if self.roster.is_some() {
            return true;
        }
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
            requires_seq: s.trade_seq,
            trade: None,
            transfer,
        };
        self.effects.push(ZoneEffect::Save(ticket))
    }

    /// The room slot of world avatar `avatar`, while it is live.
    fn room_slot(&self, avatar: u16) -> Option<usize> {
        let i = usize::from(*self.by_avatar.get(usize::from(avatar))?);
        (self.slots.get(i)?.state == SlotState::Live).then_some(i)
    }

    /// Queues the two saves of slot `i`'s pending trade back to back (the side runtime joins
    /// them into one `characters.save-pair` job). Kept for the next tick when the effect queue
    /// has no room for both. Both sides were live at the commit: they left the world only
    /// through `leave_world`, which waits for this.
    fn push_trade(&mut self, i: usize) {
        let Some(c) = self.slots[i].pending_trade else {
            return;
        };
        if self.roster.is_some() {
            self.slots[i].pending_trade = None;
            return;
        }
        let Some(j) = self.room_slot(c.b.avatar) else {
            // The partner slot is gone (cannot happen: `leave_world` waits); drop it.
            self.slots[i].pending_trade = None;
            return;
        };
        if self.effects.len() + 2 > EFFECTS {
            return;
        }
        let (Some(ra), Some(rb)) = (self.slots[i].character(), self.slots[j].character()) else {
            self.slots[i].pending_trade = None;
            return;
        };
        for (me, partner, gave, got) in [(i, rb, c.a, c.b), (j, ra, c.b, c.a)] {
            let s = &mut self.slots[me];
            let Some(rec) = s.record.as_ref() else {
                continue;
            };
            s.seq += 1;
            let ticket = SaveTicket {
                slot: me as u16,
                character_id: rec.character_id,
                epoch: rec.epoch,
                seq: s.seq,
                reason: SaveReason::Priority,
                requires_seq: s.trade_seq,
                trade: Some(TradeTicket {
                    id: c.id,
                    partner,
                    gave,
                    got,
                }),
                transfer: None,
            };
            s.trade_seq = s.seq;
            s.pending_trade = None;
            self.effects.push(ZoneEffect::Save(ticket));
        }
    }

    /// Takes the avatar out of the world: its last values are kept in the slot's record until
    /// the save is sent. False when the effect queue has no room (retried next tick).
    fn leave_world(&mut self, i: usize, reason: SaveReason) -> bool {
        self.take_out(i, reason, None)
    }

    /// [`Self::leave_world`]; with a transfer the session stays in the slot until its token
    /// comes (`TransferCtl`), and the save is the `Handoff` that carries the transfer.
    fn take_out(&mut self, i: usize, reason: SaveReason, transfer: Option<TransferTicket>) -> bool {
        if self.effects.len() + 2 > EFFECTS || self.slots[i].state != SlotState::Live {
            return false;
        }
        // A trade of this avatar (on either side) is saved first.
        let avatar = self.slots[i].avatar;
        for k in 0..self.slots.len() {
            if self.slots[k]
                .pending_trade
                .is_some_and(|c| c.a.avatar == avatar || c.b.avatar == avatar)
            {
                self.push_trade(k);
                if self.slots[k].pending_trade.is_some() {
                    return false;
                }
            }
        }
        if self.effects.len() + 2 > EFFECTS {
            return false;
        }
        self.snapshot(i);
        let avatar = self.slots[i].avatar;
        self.world.leave(avatar);
        // Actions queued for this avatar must not reach the next one in its slot.
        self.actions.retain(|c| c.avatar != avatar);
        if let Some(b) = self.by_avatar.get_mut(usize::from(avatar)) {
            *b = u16::MAX;
        }
        if transfer.is_none()
            && let Some(parts) = self.slots[i].session.take()
        {
            self.retire(Retired::Session(parts));
        }
        self.push_save_with(i, reason, transfer);
        let t = self.tick();
        let s = &mut self.slots[i];
        s.pending_transfer = None;
        if transfer.is_some() {
            s.state = SlotState::Transferring {
                since: t,
                sent: false,
            };
        } else {
            s.state = SlotState::Leaving;
            s.link = Link::Empty;
        }
        if let Some(rec) = s.record.as_ref() {
            let (character_id, epoch) = (rec.character_id, rec.epoch);
            self.effects.push(ZoneEffect::Left {
                character_id,
                epoch,
            });
        }
        // No save will come to free the slot of an arena player.
        if self.roster.is_some() {
            self.free_slot(i);
        }
        true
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

    /// Copies the avatar's live values into its slot record.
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
        if let Some(p) = self.world.progression(s.avatar) {
            rec.progress = *p;
        }
        rec.potions = self.world.potions(s.avatar);
        if let Some(g) = self.world.goods(s.avatar) {
            rec.goods = *g;
        }
        if let Some(j) = self.world.journey(s.avatar) {
            rec.journey = *j;
        }
        rec.pets = self.world.pet_save(s.avatar);
        rec.companion = self.world.companion_save(s.avatar);
        rec.book = self.world.book(s.avatar);
        if let Some(c) = self.world.craft_progress(s.avatar) {
            rec.craft = *c;
        }
        rec.gold_flows.merge(&self.world.take_gold_flows(s.avatar));
        let start = usize::from(rec.craft_ledger_len);
        if start < rec.craft_ledger.len() {
            let added = self
                .world
                .drain_craft_ledger(s.avatar, &mut rec.craft_ledger[start..]);
            rec.craft_ledger_len = (start + added) as u8;
        }
        let start = usize::from(rec.market_len);
        if start < rec.market.len() {
            let added = self.world.drain_market(s.avatar, &mut rec.market[start..]);
            rec.market_len = (start + added) as u8;
        }
        let start = usize::from(rec.mail_claims_len);
        if start < rec.mail_claims.len() {
            let added = self
                .world
                .drain_mail_claims(s.avatar, &mut rec.mail_claims[start..]);
            rec.mail_claims_len = (start + added) as u8;
        }
        if let Some(q) = self.world.quests(s.avatar) {
            rec.quests = *q;
        }
        rec.cup_points = rec
            .cup_points
            .saturating_add(self.world.take_cup_points(s.avatar));
        if let Some(p) = self.world.pvp(s.avatar) {
            rec.pk.restore.mode = p.mode as u8;
            rec.pk.restore.vendettas = p.vendettas;
        }
        rec.pk.restore.decay_s = self.world.pk_decay_s(s.avatar);
        if let Some(tr) = self.world.transit(s.avatar) {
            rec.ways = tr.ways;
        }
        rec.satchel = self.world.satchel(s.avatar).map(|sp| SatchelSpot {
            x: sp.x,
            z: sp.z,
            n: sp.n,
        });
        rec.played_s = s.played_base + u64::from(t.wrapping_sub(s.joined_tick)) / hz;
    }

    /// Fills `out` for a queued save (the shard calls this with a pooled record when it
    /// forwards `ZoneEffect::Save`) and completes `t.requires_seq`, which depends on the rows
    /// the records before this one took. The caller sends the ticket it passed in. False when
    /// the ticket no longer matches its slot.
    pub fn write_save(&mut self, t: &mut SaveTicket, out: &mut AvatarRecord) -> bool {
        let i = usize::from(t.slot);
        if self.slots.get(i).and_then(Slot::character) != Some(t.character_id) {
            return false;
        }
        self.snapshot(i);
        let s = &mut self.slots[i];
        let offers = s.state == SlotState::Live && self.world.note_trade_save(s.avatar);
        match s.record.as_mut() {
            Some(rec) => {
                *out = **rec;
                clear_once(rec);
                // Gone with this save: a flush after a panic must not send them again.
                let committed = &mut self.committed[i];
                if committed.record.character_id == t.character_id {
                    clear_once(&mut committed.record);
                }
                order_saves(&mut committed.once_seq, t, out);
                if offers {
                    committed.once_seq = t.seq;
                }
                true
            }
            None => false,
        }
    }

    /// Quantizes the world once, then sends every connected client what it is owed this tick,
    /// then the queued say and yell lines (one frame per line, shared by every reader). Reports
    /// the kicks of replaced sessions. Alloc-free (the arena is sized for every slot in `new`).
    pub fn publish(&mut self) -> PublishReport {
        let mut rep = PublishReport {
            kicks: core::mem::take(&mut self.kicks),
            ..PublishReport::default()
        };
        if self.status == ZoneStatus::Closed {
            self.chats.clear();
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
        self.arena
            .begin(connected * SLOT_BYTES + self.chats.len() * CHAT_MAX);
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
        for k in 0..self.chats.len() {
            let c = self.chats[k];
            self.fan_out(&c, &mut rep);
        }
        self.chats.clear();
        rep.kicks = rep.kicks.saturating_add(core::mem::take(&mut self.kicks));
        rep.arena_grew = self.arena.take_grew() > 0;
        rep
    }

    /// One local line to every connected session in range (say) or in the room (yell).
    fn fan_out(&mut self, c: &LocalChat, rep: &mut PublishReport) {
        let speaker = self.slots.iter().find(|s| {
            s.state == SlotState::Live && s.character() == Some(c.from_character) && !s.kicked
        });
        let Some(speaker) = speaker else {
            self.chat_dropped += 1;
            return;
        };
        let av = self.world.avatars();
        let at = usize::from(speaker.avatar);
        let (x, z) = (av.mv[at].x, av.mv[at].z);
        let msg = Chat {
            channel: c.channel,
            from_character: c.from_character,
            from: c.from.as_str(),
            guild_tag: c.guild_tag.as_str(),
            text: c.text.as_str(),
        };
        let Ok(frame) = self.arena.frame(CHAT_MAX, |b| encode_control(&msg, b)) else {
            self.chat_dropped += 1;
            return;
        };
        let say = c.channel == ChatChannel::Say;
        for (s, net) in self.slots.iter_mut().zip(self.nets.iter()) {
            // Before `ZoneWelcome` the client takes no other message.
            if s.state != SlotState::Live || s.link != Link::Connected || !net.welcomed {
                continue;
            }
            let Some(parts) = s.session.as_mut() else {
                continue;
            };
            if say {
                let a = usize::from(s.avatar);
                let (dx, dz) = (av.mv[a].x - x, av.mv[a].z - z);
                if dx * dx + dz * dz > SAY_RANGE * SAY_RANGE {
                    continue;
                }
            }
            match parts.outbox.try_send(frame.clone()) {
                Ok(()) => {
                    rep.frames = rep.frames.saturating_add(1);
                    rep.bytes = rep.bytes.saturating_add(frame.len() as u32);
                }
                Err(_) => {
                    rep.drops = rep.drops.saturating_add(1);
                    self.chat_dropped += 1;
                }
            }
        }
    }

    /// `ZoneWelcome` (once per session), then `ZoneDelta`, owed `EntityInfo`, `ZoneEvents`,
    /// changed `OwnerState` sections and queued `ActionResult`s. A refused frame stops the slot
    /// for this tick; nothing it would have committed is (§10, as `sync_mode`).
    fn publish_slot(&mut self, i: usize, t: u32, rep: &mut PublishReport) -> Sent {
        let avatar = self.slots[i].avatar;
        let own_id = avatar_wire(avatar);
        let own = self.frame.get(own_id).copied();
        let content = self.world.content();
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

        // 2. `EntityInfo` for what entered the client's view, and for avatars that changed gear.
        net.sync.refresh_gear(frame);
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
            if !net.owner_full {
                // Only the quest slots that moved (a full send carries every used slot).
                cur.diff_quests(&net.owner);
            }
            if sections != 0
                && let Ok(m) = arena.frame(OWNER_STATE_MAX, |out| cur.encode(sections, out))
            {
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

        // 4a. Bag, gear, stock and progress (P29), the difference only.
        if let Ok(m) = arena.frame(GEAR_MAX, |out| {
            net.gear.build(world, content, avatar, t, out)
        }) && !m.is_empty()
        {
            match send(session, net, t, m, rep) {
                Sent::Ok => net.gear.commit(),
                other => return other,
            }
        }

        // 4b. The quests done and open to take: when the log moved, and once a second (levels,
        // resets and the clock open quests without moving it).
        if let Some(version) = world.quests(avatar).map(|l| l.version) {
            let hz = u32::from(world.config().tick_hz.max(1));
            if net.journal_version != Some(version) || t.wrapping_add(u32::from(avatar)) % hz == 0 {
                let mut cur = Journal::default();
                if cur.fill(world, avatar) {
                    if net.journal_version.is_none() || cur != net.journal {
                        if let Ok(m) = arena.frame(JOURNAL_MAX, |out| cur.encode(out)) {
                            match send(session, net, t, m, rep) {
                                Sent::Ok => {
                                    net.journal = cur;
                                    net.journal_version = Some(version);
                                }
                                other => return other,
                            }
                        }
                    } else {
                        net.journal_version = Some(version);
                    }
                }
            }
        }

        // 4b'. The achievements and the collection book (§12.8).
        let book = world.book(avatar);
        let every = BOOK_EVERY_S * u32::from(world.config().tick_hz.max(1));
        if net.book_due(&book, t.wrapping_add(u32::from(avatar)) % every == 0)
            && let Ok(m) = arena.frame(BOOK_MAX, |out| {
                encode_book(&Book::of(world, avatar, &book), out)
            })
        {
            match send(session, net, t, m, rep) {
                Sent::Ok => net.book = Some((book.version, book.achievements, book.pages)),
                other => return other,
            }
        }

        // 4c. The open dialogue, when it moved (§12.2).
        if let Some(v) = world.dialogue(avatar)
            && v.seq != net.dialogue_seq
        {
            let d = rb_sim_netcode::zone::Dialogue::of(v);
            if let Ok(m) = arena.frame(MsgTag::Dialogue.max_size(), |b| encode_control(&d, b)) {
                match send(session, net, t, m, rep) {
                    Sent::Ok => net.dialogue_seq = v.seq,
                    other => return other,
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

    /// The node drains (§7.4): from the next step on, [`DRAIN_PER_TICK`] avatars a tick move
    /// to the same zone on another channel (a `Handoff` save each), disconnected ones save and
    /// leave, no one joins, and the room closes once it is empty.
    pub fn start_drain(&mut self) {
        self.draining = true;
        #[cfg(feature = "fault-injection")]
        assert!(
            self.fault != Some(crate::Fault::Drain),
            "injected panic in a drain"
        );
    }

    pub fn draining(&self) -> bool {
        self.draining
    }

    /// Transfers handed to clients so far, and those that failed (kicked: the client enters
    /// again).
    pub fn transfer_counts(&self) -> (u64, u64) {
        (self.transfers, self.transfers_failed)
    }

    fn transfer_wait(&self) -> u32 {
        TRANSFER_WAIT_S.saturating_mul(u32::from(self.world.config().tick_hz.max(1)))
    }

    fn drain_some(&mut self) {
        let mut moved = 0;
        for i in 0..self.slots.len() {
            if moved == DRAIN_PER_TICK {
                break;
            }
            let s = &self.slots[i];
            if s.state != SlotState::Live
                || s.pending_trade.is_some()
                || s.pending_transfer.is_some()
            {
                continue;
            }
            moved += 1;
            if s.session.is_some() && !s.kicked {
                self.slots[i].pending_transfer = Some(TransferTicket {
                    to: TransferTo::Channel,
                    entry: EntryPoint::Saved,
                });
            } else {
                self.leave_world(i, SaveReason::Drain);
            }
        }
    }

    /// The side runtime's answer to a `Handoff` save. Alloc-free.
    pub fn transfer(&mut self, msg: &TransferCtl) {
        let (cid, epoch) = match *msg {
            TransferCtl::Ready {
                character_id,
                epoch,
                ..
            }
            | TransferCtl::Failed {
                character_id,
                epoch,
            } => (character_id, epoch),
        };
        let Some(i) = self.slots.iter().position(|s| {
            matches!(s.state, SlotState::Transferring { .. })
                && s.record
                    .as_ref()
                    .is_some_and(|r| r.character_id == cid && r.epoch == epoch)
        }) else {
            return;
        };
        let TransferCtl::Ready {
            token,
            zone,
            zone_len,
            kind,
            ..
        } = *msg
        else {
            self.transfer_failed(i);
            return;
        };
        if let Some(mut parts) = self.slots[i].session.take() {
            let m = ZoneTransfer {
                token,
                zone,
                zone_len,
                kind,
            };
            if let Ok(frame) = self
                .arena
                .frame(MsgTag::ZoneTransfer.max_size(), |b| encode_control(&m, b))
            {
                let _ = parts.outbox.try_send(frame);
            }
            self.retire(Retired::Session(parts));
        }
        self.transfers += 1;
        self.free_slot(i);
    }

    /// No token: the session is kicked (the client enters again; the handoff is written).
    fn transfer_failed(&mut self, i: usize) {
        if let Some(mut parts) = self.slots[i].session.take() {
            self.kick(&mut parts, KickReason::MatchEnded);
            self.retire(Retired::Session(parts));
        }
        self.transfers_failed += 1;
        self.free_slot(i);
    }

    fn free_slot(&mut self, i: usize) {
        let rec = self.slots[i].record.take();
        self.slots[i] = Slot::free();
        if let Some(rec) = rec {
            self.retire(Retired::Record(rec));
        }
    }

    /// Every avatar is saved (`Drain`) and leaves; the zone state is saved; the room closes.
    /// With a full effect list some of it does not fit: the room then stays `Running`, and
    /// [`Self::drain_final`] finishes the job.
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
        if self.slots.iter().all(|s| s.state != SlotState::Live) {
            self.close(KickReason::ServerShutdown);
        }
    }

    /// The last drain of a healthy room its shard hands back: every avatar still in the world
    /// gets a `Drain` save, the room closes, and `sink` takes every effect in order, a save
    /// with its record in `record`. It does not depend on the effect list having room, kicks
    /// nobody (dropping the room closes the sockets) and may be called on a finished room.
    ///
    /// A panic on the way makes it a broken room: nothing more is read from it, only what
    /// completed steps had queued goes out ([`Self::drain_committed`]), and the result is
    /// false. Side runtime only.
    pub fn drain_final(
        &mut self,
        record: &mut AvatarRecord,
        mut sink: impl FnMut(ZoneEffect, Option<&AvatarRecord>),
    ) -> bool {
        let clean = catch_unwind(AssertUnwindSafe(|| self.drain_all(record, &mut sink))).is_ok();
        if !clean {
            self.drain_committed(record, sink);
        }
        clean
    }

    fn drain_all(
        &mut self,
        record: &mut AvatarRecord,
        sink: &mut impl FnMut(ZoneEffect, Option<&AvatarRecord>),
    ) {
        loop {
            // Trades first: no other save of their two slots may go out before the pair.
            for i in 0..self.slots.len() {
                self.push_trade(i);
            }
            for i in 0..self.slots.len() {
                if self.slots[i].state == SlotState::Live {
                    self.save_out(i);
                }
            }
            let live = self.slots.iter().any(|s| s.state == SlotState::Live);
            // With the list too full for it, closing waits for the next round.
            if self.status != ZoneStatus::Closed
                && (!live || self.effects.len() == 0)
                && self.effects.len() + CLOSE_EFFECTS <= EFFECTS
            {
                self.queue_close();
            }
            if self.effects.len() == 0 {
                return;
            }
            while let Some(&effect) = self.effects.peek() {
                if let ZoneEffect::Save(mut ticket) = effect {
                    if self.write_save(&mut ticket, record) {
                        sink(ZoneEffect::Save(ticket), Some(record));
                    }
                } else {
                    sink(effect, None);
                }
                self.effect_sent();
            }
        }
    }

    /// What a room that panicked still gives out (§4.4). Nothing is read from its world, which
    /// may be half way through a change: only what completed steps queued goes out, each save
    /// as its character stood at the end of the last of them. What the step that panicked
    /// queued is dropped, and every character keeps the last save that went out.
    ///
    /// Returns the saves handed to `sink` and the saves dropped. Side runtime only.
    pub fn drain_committed(
        &mut self,
        record: &mut AvatarRecord,
        mut sink: impl FnMut(ZoneEffect, Option<&AvatarRecord>),
    ) -> (u32, u32) {
        let (mut saved, mut dropped) = (0, 0);
        let mut owed = core::mem::take(&mut self.committed_effects);
        while let Some(effect) = self.effects.pop() {
            let committed = owed > 0;
            owed = owed.saturating_sub(1);
            let sent = match effect {
                ZoneEffect::Save(mut ticket) => {
                    let sent = committed
                        && self.committed_save(&mut ticket, record)
                        && catch_unwind(AssertUnwindSafe(|| {
                            sink(ZoneEffect::Save(ticket), Some(record));
                        }))
                        .is_ok();
                    saved += u32::from(sent);
                    dropped += u32::from(!sent);
                    continue;
                }
                // The room is gone: nobody entered it, and its end is not news.
                ZoneEffect::Entered { .. } | ZoneEffect::Closed => false,
                _ => committed,
            };
            if sent {
                // One effect the host cannot handle does not cost the rest.
                let _ = catch_unwind(AssertUnwindSafe(|| sink(effect, None)));
            }
        }
        (saved, dropped)
    }

    /// Fills `out` for a queued save from the committed record of its slot.
    fn committed_save(&mut self, t: &mut SaveTicket, out: &mut AvatarRecord) -> bool {
        let Some(c) = self.committed.get_mut(usize::from(t.slot)) else {
            return false;
        };
        if c.seq.is_none_or(|seq| seq < t.seq)
            || c.record.character_id != t.character_id
            || c.record.epoch != t.epoch
        {
            return false;
        }
        *out = *c.record;
        clear_once(&mut c.record);
        order_saves(&mut c.once_seq, t, out);
        true
    }

    /// [`Self::leave_world`] for the final drain: the avatar stays in the world, which is
    /// dropped with the room. Nothing happens while the effect list is full or a trade of the
    /// slot still waits.
    fn save_out(&mut self, i: usize) {
        if self.trading(i) || self.effects.len() + 2 > EFFECTS {
            return;
        }
        self.snapshot(i);
        self.push_save_with(i, SaveReason::Drain, None);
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
        if self.roster.is_some() {
            self.free_slot(i);
        }
    }

    fn sync_zone_state(&mut self) {
        self.state.world = self.world.world_state();
    }

    /// Closes the room. False while the effect list has no room for what closing queues: the
    /// room stays as it is, and the next step tries again.
    fn close(&mut self, reason: KickReason) -> bool {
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

    fn queue_close(&mut self) {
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

/// Market operations, mail claims, PK kills, cup points and the rows that let a picked-up item
/// change hands (a later save with the item and without its row is refused) travel with one save only. The
/// queue may apply a later save first, which would drop that one as stale and lose them while
/// the later state already shows their effect (a listed item gone, a claim's gold kept). So `t`
/// waits for the lease's last save that carried some, and becomes that save when `rec`, the
/// record it takes, does. Audit rows (gold flows, the craft ledger) need no order.
fn order_saves(once_seq: &mut u64, t: &mut SaveTicket, rec: &AvatarRecord) {
    t.requires_seq = t.requires_seq.max(*once_seq);
    if rec.market_len > 0
        || rec.mail_claims_len > 0
        || rec.pk.kill_count > 0
        || rec.cup_points > 0
        || !rec.loot_takes.is_empty()
    {
        *once_seq = t.seq;
    }
}

/// The rows of a record that travel with one save only.
fn clear_once(rec: &mut AvatarRecord) {
    rec.craft_ledger_len = 0;
    rec.gold_flows = Default::default();
    rec.loot_takes.clear();
    rec.market_len = 0;
    rec.mail_claims_len = 0;
    rec.pk.kill_count = 0;
    rec.cup_points = 0;
}

/// Counts one refusal: the room's metric and the slot's flag window.
fn refuse(guard: &mut Guard, rejects: &mut RejectCounts, reason: Reject, tick: u32, hz: u32) {
    let c = &mut rejects[reason as usize];
    *c = c.saturating_add(1);
    guard.strike(reason, tick, hz);
}

#[inline]
fn prefix8(id: &[u8; 16]) -> [u8; 8] {
    let mut b = [0; 8];
    b.copy_from_slice(&id[..8]);
    b
}

#[cfg(test)]
#[path = "room_tests.rs"]
mod tests;
