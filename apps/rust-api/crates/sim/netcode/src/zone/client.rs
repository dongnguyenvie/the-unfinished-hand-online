//! The zone client (`docs/specs/mmo.md` §9.3): handshake, one `Input` per local tick, the
//! replica of what the server sends, own-avatar prediction, `Action`s, and the events of the
//! last messages for the renderer. Time is passed in (µs on the caller's clock). Every buffer is
//! sized in `new`; the terrain the prediction walks on is generated once per zone, at
//! `ZoneWelcome`.

use rb_sim_contract::Layout;
use rb_sim_world::zone::ZoneEventKind;
use rb_sim_world::zone::systems::book::BookLog;
use rb_sim_world::zone::systems::skills::EvadeWish;
use rb_sim_world::zone::systems::stakes;
use rb_sim_world::zone::terrain::{DungeonTheme, ZoneTerrain};

use crate::chat::{CHAT_SHARE_BYTES, CHAT_TEXT_BYTES, ChatChannel, ChatLoc, ChatSend};
use crate::clock::{ClockSync, LeadController};
use crate::error::DecodeError;
use crate::input::{InputFrame, MAX_REDUNDANCY, encode_input, sanitize};
use crate::msg::{
    Control, Hello, Kick, KickReason, MsgTag, Ping, Pong, Reject, RejectCode, ResyncReason,
    ResyncRequest, decode_control, encode_control, peek_tag,
};
use crate::zone::book::decode_book;
use crate::zone::events::{NO_WIRE, WireEvent, ZoneEventsReader};
use crate::zone::gear::GearView;
use crate::zone::interp::RenderClock;
use crate::zone::journal::Journal;
use crate::zone::msg::{
    Action, ActionCode, ActionOp, ActionResult, Dialogue, TerrainKey, ZoneTransfer, ZoneWelcome,
};
use crate::zone::owner::OwnerState;
use crate::zone::predict::{OwnPredictor, PursuitTrack, zone_input};
use crate::zone::replica::{ZReplica, ZView};
use crate::zone::{MAX_EVENTS_PER_TICK, ZONE_PROTO_VERSION, zone_fingerprint};

const PING_EVERY_US: u64 = 250_000;
const OUTBOX_CAP: usize = 4096;
/// Due ticks run per `advance`; more are dropped (the lead feedback recovers).
const MAX_DUE: u32 = 16;
/// Extra (catch-up) ticks run per `advance`.
const MAX_CATCH_UP: u32 = 4;
/// Catch-up ticks owed at most: a snap's worth (the room's lead saturates at about 3.3 s, 65 ticks
/// at 20 Hz); a deficit past it takes the next snap.
const MAX_OWED: u32 = 64;
/// Held ticks owed at most.
const MAX_HOLD: u32 = 16;
const LOCAL: usize = 16;
/// Events kept between two `clear_events` (a few ticks' worth).
pub const ZONE_EVENTS_KEPT: usize = MAX_EVENTS_PER_TICK * 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneCloseCause {
    Rejected(RejectCode),
    Kicked(KickReason),
    /// The server sent something this client cannot follow, or other content.
    Protocol,
    /// `ZoneTransfer`: reconnect with its token (P11).
    Transfer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoneClientState {
    Idle,
    AwaitWelcome,
    Running,
    /// A `ResyncRequest` is out; deltas are dropped until the next `ZoneWelcome`.
    Resyncing,
    Closed(ZoneCloseCause),
}

impl ZoneClientState {
    /// The `zone_state()` code: 0 Idle, 1 AwaitWelcome, 3 Running, 4 Resyncing, 5 Closed (as
    /// the arena `net_state()`).
    pub fn code(&self) -> u32 {
        match self {
            Self::Idle => 0,
            Self::AwaitWelcome => 1,
            Self::Running => 3,
            Self::Resyncing => 4,
            Self::Closed(_) => 5,
        }
    }

    /// 0 open, 1 protocol, 2 transfer, 100 + `RejectCode`, 200 + `KickReason`.
    pub fn close_code(&self) -> u32 {
        match self {
            Self::Closed(ZoneCloseCause::Protocol) => 1,
            Self::Closed(ZoneCloseCause::Transfer) => 2,
            Self::Closed(ZoneCloseCause::Rejected(c)) => 100 + *c as u32,
            Self::Closed(ZoneCloseCause::Kicked(k)) => 200 + *k as u32,
            _ => 0,
        }
    }
}

/// Read by JS through `zone_stats_ptr()`: all fields 4 bytes.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, Layout)]
pub struct ZoneStats {
    pub state: u32,
    pub close: u32,
    pub own_id: u32,
    pub tick_hz: u32,
    pub rtt_us: u32,
    pub jitter_us: u32,
    pub lead_us: i32,
    pub rate: f32,
    /// Newest `ZoneDelta` tick.
    pub server_tick: u32,
    /// Newest own input tick.
    pub input_tick: u32,
    /// Render tick × 256.
    pub render_q8: u32,
    pub entities: u32,
    pub corrections: u32,
    /// Last correction distance (world units).
    pub correction: f32,
    pub resyncs: u32,
    pub snaps: u32,
    pub bytes_in: u32,
    pub bytes_out: u32,
    pub msgs_in: u32,
    pub msgs_out: u32,
    pub dropped_out: u32,
    pub events_dropped: u32,
    /// Bumped on every `OwnerState`.
    pub owner_seq: u32,
    pub action_seq: u32,
    /// `ActionCode` of `action_seq`.
    pub action_code: u32,
    /// The realm's world clock at the last welcome, in ms into its day (`stakes::DAY_SECONDS`, M15).
    pub world_day_ms: u32,
    /// The welcome's terrain: `0` an overworld zone, `1 + DungeonTheme` a dungeon (the renderer
    /// draws the matching ground, docs/decisions.md).
    pub terrain: u32,
    /// The welcome's `world_seed`: a dungeon's own seed.
    pub terrain_seed: i32,
    /// How far remote entities are drawn behind an on-time snapshot now, µs (`RenderClock`).
    pub interp_us: u32,
    /// Snapshot arrival jitter (EWMA of the inter-arrival deviation), µs.
    pub snap_jitter_us: u32,
    /// Samples drawn past the newest snapshot (extrapolated or held), cumulative, wraps.
    pub extrapolated: u32,
    /// Of them, those past the extrapolation cap (entities held), cumulative, wraps.
    pub held: u32,
}

pub struct ZoneClient {
    content_hash: u64,
    state: ZoneClientState,
    welcome: ZoneWelcome,
    dt_us: u32,
    clock: ClockSync,
    lead: LeadController,
    next_tick_us: u64,
    /// Ticks a snap still owes: run (`catch_up`, up to `MAX_CATCH_UP` an `advance`) or skip
    /// (`hold`). A snap larger than one `advance` used to lose its rest, so a clock seconds
    /// behind (a stalled thread, a tab back from the background) caught up 4 ticks a snap, one
    /// snap every 2 s, and sent its inputs late all that time (docs/decisions.md, capacity ramp).
    catch_up: u32,
    hold: u32,
    /// Ticks held only while the hero stands (`LeadController::take_early`); dropped when it moves.
    rest: u32,
    last_ping_us: u64,
    local: [InputFrame; LOCAL],
    input_tick: u32,
    first_input: u32,
    acked_input: u32,
    render_q8: u32,
    /// The render tick of remote entities, from the snapshots' arrival.
    render_clock: RenderClock,
    replica: ZReplica,
    owner: OwnerState,
    gear: Box<GearView>,
    journal: Journal,
    /// `Journal` messages applied (wraps): 0 before the first.
    journal_seq: u32,
    book: BookLog,
    /// `Book` messages applied (wraps): 0 before the first.
    book_seq: u32,
    predictor: OwnPredictor,
    /// The terrain of `terrain_key`.
    terrain: Option<Box<ZoneTerrain>>,
    terrain_key: Option<(i32, TerrainKey)>,
    /// Space was pressed: sent and predicted on the first tick the hero may roll, or dropped.
    evade: Option<EvadeWish>,
    /// The `seq` of the last evade sent.
    evade_seq: u16,
    /// The tick of a `ZoneDelta` not reconciled yet: the reconcile waits for the next `advance`,
    /// so that the same tick's `OwnerState` (sent after the delta) has set the pursuit.
    reconcile_tick: Option<u32>,
    next_seq: u16,
    events: Vec<WireEvent>,
    /// The tick each kept event came in on.
    event_ticks: Vec<u32>,
    dialogue: Option<Dialogue>,
    transfer: Option<ZoneTransfer>,
    /// A hidden page: `keepalive` since the last `advance`. Its events are not kept (nobody
    /// draws them, and the page shown again starts from now).
    away: bool,
    out: Vec<u8>,
    stats: ZoneStats,
}

impl ZoneClient {
    /// `content_hash` is the client's content bundle (`Content::hash`): the server must run the
    /// same.
    pub fn new(content_hash: u64) -> Self {
        Self {
            content_hash,
            state: ZoneClientState::Idle,
            welcome: ZoneWelcome::default(),
            dt_us: 50_000,
            clock: ClockSync::new(20),
            lead: LeadController::default(),
            next_tick_us: 0,
            catch_up: 0,
            hold: 0,
            rest: 0,
            last_ping_us: 0,
            local: [InputFrame::default(); LOCAL],
            input_tick: 0,
            first_input: 0,
            acked_input: 0,
            render_q8: 0,
            render_clock: RenderClock::default(),
            replica: ZReplica::new(),
            owner: OwnerState::default(),
            gear: Box::default(),
            journal: Journal::default(),
            journal_seq: 0,
            book: BookLog::new(),
            book_seq: 0,
            predictor: OwnPredictor::new(0.05),
            terrain: None,
            terrain_key: None,
            evade: None,
            evade_seq: 0,
            reconcile_tick: None,
            next_seq: 1,
            events: Vec::with_capacity(ZONE_EVENTS_KEPT),
            event_ticks: Vec::with_capacity(ZONE_EVENTS_KEPT),
            dialogue: None,
            transfer: None,
            away: false,
            out: Vec::with_capacity(OUTBOX_CAP),
            stats: ZoneStats::default(),
        }
    }

    pub fn fingerprint(&self) -> u64 {
        zone_fingerprint(self.content_hash)
    }

    /// Starts (or restarts, on reconnect) the handshake: queues `Hello`.
    pub fn hello(&mut self, ticket: &[u8], now_us: u64) {
        self.out.clear();
        self.clock.reset();
        self.lead.reset();
        self.catch_up = 0;
        self.hold = 0;
        self.rest = 0;
        self.last_ping_us = now_us;
        self.transfer = None;
        self.away = false;
        self.dialogue = None;
        let hello = Hello {
            proto: ZONE_PROTO_VERSION,
            fingerprint: self.fingerprint(),
            ticket,
            resume_tick: None,
            build: 0,
        };
        self.push_control(&hello);
        self.state = ZoneClientState::AwaitWelcome;
        self.sync_stats();
    }

    pub fn state(&self) -> &ZoneClientState {
        &self.state
    }

    pub fn stats(&self) -> &ZoneStats {
        &self.stats
    }

    pub fn welcome(&self) -> &ZoneWelcome {
        &self.welcome
    }

    pub fn replica(&self) -> &ZReplica {
        &self.replica
    }

    pub fn gear(&self) -> &GearView {
        &self.gear
    }

    pub fn gear_mut(&mut self) -> &mut GearView {
        &mut self.gear
    }

    /// The last `Journal` and how many came (0: none yet).
    pub fn journal(&self) -> (&Journal, u32) {
        (&self.journal, self.journal_seq)
    }

    /// The last `Book` and how many came (0: none yet).
    pub fn book(&self) -> (&BookLog, u32) {
        (&self.book, self.book_seq)
    }

    pub fn owner(&self) -> &OwnerState {
        &self.owner
    }

    pub fn predictor(&self) -> &OwnPredictor {
        &self.predictor
    }

    pub fn terrain(&self) -> Option<&ZoneTerrain> {
        self.terrain.as_deref()
    }

    /// Hands in the terrain of `(world_seed, key)` ([`zone_terrain`]) before the welcome that
    /// needs it, which then does not generate it (about 160 ms native): a load bot keeps one per
    /// zone for all its bots. Ignored while the zone runs, and when it is the current one.
    pub fn preload_terrain(&mut self, world_seed: i32, key: TerrainKey, terrain: Box<ZoneTerrain>) {
        if matches!(
            self.state,
            ZoneClientState::Running | ZoneClientState::Resyncing
        ) || self.terrain_key == Some((world_seed, key))
        {
            return;
        }
        self.terrain = Some(terrain);
        self.terrain_key = Some((world_seed, key));
    }

    /// The last `Dialogue` (P15), until `take_dialogue`.
    pub fn take_dialogue(&mut self) -> Option<Dialogue> {
        self.dialogue.take()
    }

    /// The `ZoneTransfer` that closed the session (P11).
    pub fn transfer(&self) -> Option<&ZoneTransfer> {
        self.transfer.as_ref()
    }

    /// The events received since the last `clear_events`.
    pub fn events(&self) -> &[WireEvent] {
        &self.events
    }

    /// The server tick of `events()[i]`.
    pub fn event_tick(&self, i: usize) -> u32 {
        self.event_ticks.get(i).copied().unwrap_or(0)
    }

    pub fn clear_events(&mut self) {
        self.events.clear();
        self.event_ticks.clear();
    }

    /// The next local tick deadline (0 when not running).
    pub fn next_wakeup_us(&self) -> u64 {
        match self.state {
            ZoneClientState::Running | ZoneClientState::Resyncing => self.next_tick_us,
            _ => 0,
        }
    }

    /// Queued messages, `[len u16 LE][msg]…`.
    pub fn outgoing(&self) -> &[u8] {
        &self.out
    }

    pub fn clear_outgoing(&mut self) {
        self.out.clear();
    }

    fn push_raw(&mut self, msg: &[u8]) {
        if self.out.len() + 2 + msg.len() > OUTBOX_CAP {
            self.stats.dropped_out += 1;
            return;
        }
        self.out
            .extend_from_slice(&(msg.len() as u16).to_le_bytes());
        self.out.extend_from_slice(msg);
        self.stats.msgs_out += 1;
        self.stats.bytes_out = self.stats.bytes_out.wrapping_add(msg.len() as u32);
    }

    fn push_control<T: Control + serde::Serialize>(&mut self, msg: &T) {
        let mut buf = [0u8; 1024];
        if let Ok(n) = encode_control(msg, &mut buf) {
            self.push_raw(&buf[..n]);
        }
    }

    fn close(&mut self, cause: ZoneCloseCause) {
        self.state = ZoneClientState::Closed(cause);
        self.sync_stats();
    }

    fn request_resync(&mut self, reason: ResyncReason) {
        let tick = self.replica.newest_tick().unwrap_or(0);
        self.push_control(&ResyncRequest {
            reason,
            tick,
            client_hash: 0,
        });
        self.state = ZoneClientState::Resyncing;
        self.stats.resyncs += 1;
    }

    pub fn on_message(&mut self, msg: &[u8], now_us: u64) -> Result<(), DecodeError> {
        self.stats.msgs_in += 1;
        self.stats.bytes_in = self.stats.bytes_in.wrapping_add(msg.len() as u32);
        let tag = peek_tag(msg)?;
        let r = match tag {
            MsgTag::ZoneWelcome => self.on_welcome(decode_control(msg)?, now_us),
            MsgTag::ZoneDelta => self.on_delta(msg, now_us),
            MsgTag::EntityInfo => self.on_info(msg),
            MsgTag::ZoneEvents => self.on_events(msg),
            MsgTag::OwnerState => {
                self.owner.apply(msg)?;
                self.predictor
                    .set_body(self.owner.move_speed, self.owner.radius);
                self.predictor.set_pursuit(self.owner.pursuit.active());
                self.predictor.set_evade_ready(self.owner.evade_ready_tick);
                self.predictor.set_run_cast(self.owner.run);
                self.stats.owner_seq = self.stats.owner_seq.wrapping_add(1);
                Ok(())
            }
            MsgTag::OwnerGear => self.gear.apply(msg).map(|_| ()),
            MsgTag::Journal => {
                self.journal.apply(msg)?;
                self.journal_seq = self.journal_seq.wrapping_add(1).max(1);
                Ok(())
            }
            MsgTag::Book => {
                self.book = decode_book(msg)?;
                self.book_seq = self.book_seq.wrapping_add(1).max(1);
                Ok(())
            }
            MsgTag::ActionResult => {
                let a: ActionResult = decode_control(msg)?;
                if a.seq == self.evade_seq {
                    // It goes out after the delta of the tick that took the action.
                    let tick = self.replica.newest_tick().unwrap_or(0);
                    self.predictor
                        .evade_answered(tick, a.code == ActionCode::Ok);
                }
                self.stats.action_seq = u32::from(a.seq);
                self.stats.action_code = a.code as u32;
                Ok(())
            }
            MsgTag::Dialogue => {
                self.dialogue = Some(decode_control(msg)?);
                Ok(())
            }
            // The caller reads chat lines from the message itself; decoded so a bad one is
            // caught.
            MsgTag::Chat => decode_control::<crate::chat::Chat<'_>>(msg).map(|_| ()),
            MsgTag::ZoneTransfer => {
                self.transfer = Some(decode_control(msg)?);
                self.close(ZoneCloseCause::Transfer);
                Ok(())
            }
            MsgTag::Pong => {
                let p: Pong = decode_control(msg)?;
                self.clock.on_pong(&p, now_us);
                Ok(())
            }
            MsgTag::Reject => {
                let r: Reject = decode_control(msg)?;
                self.close(ZoneCloseCause::Rejected(r.code));
                Ok(())
            }
            MsgTag::Kick => {
                let k: Kick = decode_control(msg)?;
                self.close(ZoneCloseCause::Kicked(k.reason));
                Ok(())
            }
            _ => Err(DecodeError::BadTag),
        };
        self.sync_stats();
        r
    }

    fn on_welcome(&mut self, w: ZoneWelcome, now_us: u64) -> Result<(), DecodeError> {
        if !matches!(
            self.state,
            ZoneClientState::AwaitWelcome | ZoneClientState::Resyncing
        ) {
            return Err(DecodeError::BadValue);
        }
        if w.proto != ZONE_PROTO_VERSION || w.content_hash != self.content_hash || w.tick_hz == 0 {
            self.close(ZoneCloseCause::Protocol);
            return Err(DecodeError::BadValue);
        }
        let key = (w.world_seed, w.terrain);
        if self.terrain_key != Some(key) {
            // A new zone: its terrain (the one allocation after `new`).
            self.terrain = Some(Box::new(zone_terrain(w.world_seed, w.terrain)));
            self.terrain_key = Some(key);
        }
        let resync = self.state == ZoneClientState::Resyncing;
        self.welcome = w;
        self.stats.world_day_ms = (w.unix_ms % (stakes::DAY_SECONDS * 1000)) as u32;
        self.stats.terrain = match w.terrain {
            TerrainKey::Overworld { .. } => 0,
            TerrainKey::Dungeon { theme } => 1 + u32::from(theme),
        };
        self.stats.terrain_seed = w.world_seed;
        self.dt_us = 1_000_000 / u32::from(w.tick_hz);
        self.replica.reset(w.origin);
        self.replica.set_tick_hz(w.tick_hz);
        self.restart_prediction();
        self.state = ZoneClientState::Running;
        if resync {
            // The local clock goes on; the server dropped its baselines.
            return Ok(());
        }
        self.owner = OwnerState::default();
        // The ticks of another zone.
        self.predictor.set_evade_ready(0);
        *self.gear = GearView::default();
        if !self.clock.has_rate(w.tick_hz) {
            self.clock = ClockSync::new(w.tick_hz);
        }
        let tick = w.server_tick.saturating_add(2);
        self.input_tick = tick;
        self.first_input = tick + 1;
        self.acked_input = tick;
        self.catch_up = 0;
        self.hold = 0;
        self.rest = 0;
        self.render_q8 = 0;
        self.render_clock = RenderClock::new(self.dt_us);
        self.next_tick_us = now_us + u64::from(self.dt_us);
        self.clear_events();
        self.push_control(&Ping {
            client_us: now_us as u32,
        });
        self.last_ping_us = now_us;
        Ok(())
    }

    /// The prediction starts again from the next delta.
    fn restart_prediction(&mut self) {
        self.predictor = OwnPredictor::new(self.dt_us as f32 / 1_000_000.0);
        self.predictor
            .set_body(self.owner.move_speed, self.owner.radius);
        self.predictor.set_pursuit(self.owner.pursuit.active());
        self.predictor.set_evade_ready(self.owner.evade_ready_tick);
        self.predictor.set_run_cast(self.owner.run);
        self.evade = None;
        self.reconcile_tick = None;
    }

    fn on_delta(&mut self, msg: &[u8], now_us: u64) -> Result<(), DecodeError> {
        match self.state {
            ZoneClientState::Running => {}
            // Deltas in flight before the new welcome: their baselines are gone.
            ZoneClientState::Resyncing => return Ok(()),
            _ => return Err(DecodeError::BadValue),
        }
        let header = match self.replica.apply_delta(msg) {
            Ok(h) => h,
            Err(e) => {
                self.request_resync(ResyncReason::Decode);
                return Err(e);
            }
        };
        self.acked_input = self.acked_input.max(header.ack_input_tick);
        // A hidden page's messages come throttled: not the link's jitter.
        self.render_clock
            .on_snapshot(header.tick, now_us, !self.away);
        self.stats.lead_us = i32::from(header.lead_100us) * 100;
        let before = self.lead.snap_pending();
        self.lead.on_feedback(
            header.lead_100us,
            self.clock_lead_us(now_us),
            self.clock.rtt_us(),
            self.clock.jitter_us(),
            self.dt_us,
        );
        if !before && self.lead.snap_pending() {
            self.stats.snaps += 1;
        }
        let own_id = self.welcome.own_id;
        if let Some(own) = self.replica.get(own_id)
            && self.terrain.is_some()
        {
            let own = *own;
            let q = *self.replica.quant();
            if !self.predictor.started() || own.generation != self.welcome.own_gen {
                // First record, or a new body (P10 keeps one generation per session).
                self.welcome.own_gen = own.generation;
                self.predictor.reset(
                    &q,
                    &own,
                    header.tick.max(self.input_tick),
                    self.owner.move_speed,
                    self.owner.radius,
                );
                self.reconcile_tick = None;
            } else {
                self.reconcile_tick = Some(header.tick);
            }
        }
        Ok(())
    }

    /// The lead of the next input by the client's own clock: its deadline less its arrival, half a
    /// round trip after it is due. Ticks a snap still owes or holds count as run.
    fn clock_lead_us(&self, now_us: u64) -> Option<i32> {
        let server_q8 = i64::from(self.clock.server_tick_q8(now_us)?);
        let tick = i64::from(self.input_tick) + 1 + i64::from(self.catch_up)
            - i64::from(self.hold + self.rest);
        let until = (tick * 256 - server_q8) * i64::from(self.dt_us) / 256;
        let sent_in = self.next_tick_us.saturating_sub(now_us) as i64;
        let lead = until - sent_in - i64::from(self.clock.rtt_us() / 2);
        Some(lead.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
    }

    /// Reconciles the prediction with the newest delta, if one came since the last time.
    fn reconcile(&mut self) {
        let Some(tick) = self.reconcile_tick.take() else {
            return;
        };
        let own_id = self.welcome.own_id;
        if self.replica.newest_tick() != Some(tick) {
            return;
        }
        if let (Some(own), Some(terrain)) = (self.replica.get(own_id), self.terrain.as_deref()) {
            let own = *own;
            let track = self
                .predictor
                .pursuing()
                .and_then(|id| PursuitTrack::of(&self.replica, id));
            self.stats.correction =
                self.predictor
                    .reconcile(terrain, self.replica.quant(), &own, tick, track.as_ref());
        }
    }

    fn on_info(&mut self, msg: &[u8]) -> Result<(), DecodeError> {
        match self.state {
            ZoneClientState::Running => {}
            ZoneClientState::Resyncing => return Ok(()),
            _ => return Err(DecodeError::BadValue),
        }
        self.replica.apply_info(msg).map(|_| ())
    }

    fn on_events(&mut self, msg: &[u8]) -> Result<(), DecodeError> {
        if !matches!(
            self.state,
            ZoneClientState::Running | ZoneClientState::Resyncing
        ) {
            return Err(DecodeError::BadValue);
        }
        let r = ZoneEventsReader::new(msg)?;
        let tick = r.tick;
        for e in r {
            if e.kind == ZoneEventKind::LevelUp as u8 && e.actor != NO_WIRE {
                self.replica.set_level(e.actor, e.value.min(255) as u8);
            }
            if self.away {
                continue;
            }
            if e.kind == ZoneEventKind::Evade as u8 && e.actor == self.welcome.own_id {
                self.predictor.evade_started(tick, e.a, e.b);
            }
            if self.events.len() >= ZONE_EVENTS_KEPT {
                self.stats.events_dropped += 1;
                continue;
            }
            self.events.push(e);
            self.event_ticks.push(tick);
        }
        Ok(())
    }

    /// Queues an `Action`; returns its `seq` (0 when not running). An evade waits for the tick it
    /// is predicted on and gets its `seq` then: here it returns 0.
    pub fn send_action(&mut self, op: ActionOp) -> u16 {
        if self.state != ZoneClientState::Running {
            return 0;
        }
        if let ActionOp::Evade { dir_x, dir_z, .. } = op {
            self.evade = Some(EvadeWish::new(
                dir_x,
                dir_z,
                self.dt_us as f32 / 1_000_000.0,
            ));
            return 0;
        }
        self.push_action(op)
    }

    fn push_action(&mut self, op: ActionOp) -> u16 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1).max(1);
        self.push_control(&Action { seq, op });
        self.sync_stats();
        seq
    }

    /// The evade that starts on local tick `tick`: sent now, stamped with the tick. One that may
    /// not start yet waits for a moment, as on the server; a press the server would refuse is
    /// neither sent nor predicted.
    fn take_evade(&mut self, tick: u32) -> Option<(f32, f32)> {
        let wish = self.evade.take()?;
        if !self.predictor.evade_ready(tick) {
            self.evade = wish.wait(self.predictor.dashing());
            return None;
        }
        self.evade_seq = self.push_action(ActionOp::Evade {
            dir_x: wish.x,
            dir_z: wish.z,
            tick,
        });
        Some((wish.x, wish.z))
    }

    /// Queues a chat line (§11.1). `target` is the whisper target's character id; `loc` shares
    /// the hero's position (issue 305), and the text may then be empty. The node answers on
    /// `Chat`; false when the zone is not running or the line cannot be sent.
    pub fn send_chat(
        &mut self,
        channel: ChatChannel,
        target: Option<[u8; 16]>,
        text: &str,
        loc: Option<ChatLoc>,
    ) -> bool {
        let room = if loc.is_some() {
            CHAT_TEXT_BYTES - CHAT_SHARE_BYTES
        } else {
            CHAT_TEXT_BYTES
        };
        if self.state != ZoneClientState::Running
            || !channel.client_may_send()
            || (text.is_empty() && loc.is_none())
            || text.len() > room
        {
            return false;
        }
        let queued = self.stats.msgs_out;
        self.push_control(&ChatSend {
            channel,
            target,
            text,
            loc,
        });
        self.sync_stats();
        self.stats.msgs_out != queued
    }

    /// Runs the local ticks that are due with `input`: one `Input` per tick, the own avatar's
    /// prediction, a `Ping` every 250 ms, and the render time. Returns the ticks run.
    pub fn advance(&mut self, now_us: u64, input: InputFrame) -> u32 {
        if !matches!(
            self.state,
            ZoneClientState::Running | ZoneClientState::Resyncing
        ) {
            return 0;
        }
        self.away = false;
        self.reconcile();
        if now_us.saturating_sub(self.last_ping_us) >= PING_EVERY_US {
            self.last_ping_us = now_us;
            self.push_control(&Ping {
                client_us: now_us as u32,
            });
        }
        let snap = self.lead.snap_ticks();
        let step_us = (self.dt_us as f32 / self.lead.rate()) as u64;
        let mut due = 0u32;
        while now_us >= self.next_tick_us && due < MAX_DUE {
            self.next_tick_us += step_us.max(1);
            due += 1;
        }
        if now_us >= self.next_tick_us {
            // Far behind (tab in background): drop the rest, the lead feedback recovers.
            self.next_tick_us = now_us + step_us;
            self.lead.unsettle();
        }
        if snap > 0 {
            self.catch_up = (self.catch_up + snap as u32).min(MAX_OWED);
            self.hold = 0;
            self.rest = 0;
        } else if snap < 0 {
            self.hold = (self.hold + snap.unsigned_abs()).min(MAX_HOLD);
            self.catch_up = 0;
        }
        let input = sanitize(input);
        let stands = !zone_input(&input).moving()
            && self.evade.is_none()
            && !self.predictor.dashing()
            && self.predictor.chasing().is_none();
        if !stands {
            self.rest = 0;
        } else if self.rest == 0 {
            self.rest = self.lead.take_early();
        }
        let extra = self.catch_up.min(MAX_CATCH_UP);
        self.catch_up -= extra;
        let mut run = due + extra;
        let held = self.hold.min(run);
        self.hold -= held;
        run -= held;
        let rested = self.rest.min(run);
        self.rest -= rested;
        run -= rested;
        let redundancy = u32::from(self.welcome.input_redundancy).clamp(1, MAX_REDUNDANCY as u32);
        for _ in 0..run {
            self.input_tick = self.input_tick.wrapping_add(1);
            let tick = self.input_tick;
            self.local[tick as usize % LOCAL] = input;
            let n = redundancy
                .min(tick.saturating_sub(self.acked_input))
                .min(tick.saturating_sub(self.first_input) + 1)
                .max(1);
            let mut frames = [InputFrame::default(); MAX_REDUNDANCY];
            for (i, f) in frames.iter_mut().take(n as usize).enumerate() {
                *f = self.local[(tick - i as u32) as usize % LOCAL];
            }
            // Before the tick's input, so that it is not the later of the two.
            let evade = if self.state == ZoneClientState::Running {
                self.take_evade(tick)
            } else {
                None
            };
            let ack = self.replica.newest_tick().unwrap_or(0);
            let mut buf = [0u8; 80];
            if let Ok(len) = encode_input(&mut buf, tick, ack, &frames[..n as usize]) {
                self.push_raw(&buf[..len]);
            }
            if self.state == ZoneClientState::Running
                && let Some(terrain) = self.terrain.as_deref()
            {
                let track = self
                    .predictor
                    .chasing()
                    .and_then(|id| PursuitTrack::of(&self.replica, id));
                self.predictor
                    .step(terrain, tick, &input, evade, track.as_ref());
            }
        }
        // Remote entities: behind the snapshots' arrival by the jitter-sized delay
        // (`interp::RenderClock`, docs/specs/mmo.md §9.3).
        self.render_clock.advance(now_us);
        self.render_q8 = self.render_q8.max(self.render_clock.render_q8());
        self.stats.interp_us = self.render_clock.behind_us(now_us);
        self.sync_stats();
        run
    }

    /// The step of a hidden page (`docs/specs/mmo.md` §9.5), in place of `advance`: no
    /// prediction, no render time, no events kept. The input clock moves on with the due ticks
    /// (and the lead's snaps), and one `Input` for the newest of them, the last aim with no move
    /// and no button, says the hero stands still (the room repeats the last input it got); with a
    /// `Ping` it keeps the session past the server's idle timeout and the lead and the clock
    /// valid, so the first `advance` after it runs on as if the page had never slept. The
    /// prediction starts again from the next delta. Returns false when the zone is not running.
    pub fn keepalive(&mut self, now_us: u64) -> bool {
        if !matches!(
            self.state,
            ZoneClientState::Running | ZoneClientState::Resyncing
        ) {
            return false;
        }
        self.last_ping_us = now_us;
        self.push_control(&Ping {
            client_us: now_us as u32,
        });
        let step_us = ((self.dt_us as f32 / self.lead.rate()) as u64).max(1);
        let mut due = 0u64;
        if now_us >= self.next_tick_us {
            due = (now_us - self.next_tick_us) / step_us + 1;
            self.next_tick_us += due * step_us;
        }
        let snap = i64::from(self.lead.snap_ticks());
        self.catch_up = 0;
        self.hold = 0;
        self.rest = 0;
        let run = (due as i64 + snap).clamp(0, i64::from(u32::MAX)) as u32;
        let still = InputFrame {
            buttons: 0,
            move_x: 0,
            move_y: 0,
            aim: self.local[self.input_tick as usize % LOCAL].aim,
        };
        if run > 0 {
            self.input_tick = self.input_tick.wrapping_add(run);
            self.local = [still; LOCAL];
        }
        let ack = self.replica.newest_tick().unwrap_or(0);
        let mut buf = [0u8; 80];
        if let Ok(len) = encode_input(&mut buf, self.input_tick, ack, &[still]) {
            self.push_raw(&buf[..len]);
        }
        self.restart_prediction();
        self.away = true;
        self.clear_events();
        self.sync_stats();
        true
    }

    pub fn render_tick_q8(&self) -> u32 {
        self.render_q8
    }

    /// The entities to draw now: the replica at the render tick, the own avatar at its
    /// prediction.
    pub fn sample(&mut self) -> &[ZView] {
        let render = f64::from(self.render_q8) / 256.0;
        let own = self.welcome.own_id;
        let started = self.predictor.started();
        let (px, pz, pyaw) = self.predictor.drawn();
        let views = {
            self.replica.sample(render);
            self.replica.views_mut()
        };
        if started && let Some(v) = views.iter_mut().find(|v| v.id == own) {
            v.x = px;
            v.z = pz;
            v.yaw = pyaw;
        }
        self.stats.entities = views.len() as u32;
        self.replica.views()
    }

    fn sync_stats(&mut self) {
        let s = &mut self.stats;
        s.state = self.state.code();
        s.close = self.state.close_code();
        s.own_id = u32::from(self.welcome.own_id);
        s.tick_hz = u32::from(self.welcome.tick_hz);
        s.rtt_us = self.clock.rtt_us();
        s.jitter_us = self.clock.jitter_us();
        s.rate = self.lead.rate();
        s.server_tick = self.replica.newest_tick().unwrap_or(0);
        s.input_tick = self.input_tick;
        s.render_q8 = self.render_q8;
        s.corrections = self.predictor.corrections();
        s.snap_jitter_us = self.render_clock.jitter_us();
        (s.extrapolated, s.held) = self.replica.late_samples();
    }
}

/// `ActionCode` from `ZoneStats.action_code`.
pub fn action_code(v: u32) -> ActionCode {
    match v {
        1 => ActionCode::RateLimited,
        2 => ActionCode::Invalid,
        3 => ActionCode::Unsupported,
        _ => ActionCode::Ok,
    }
}

/// The terrain of zone `key` in world `world_seed`: the generator the server runs.
pub fn zone_terrain(world_seed: i32, key: TerrainKey) -> ZoneTerrain {
    match key {
        TerrainKey::Overworld { zx, zz } => ZoneTerrain::generate_overworld(world_seed, zx, zz),
        TerrainKey::Dungeon { theme } => {
            ZoneTerrain::generate_dungeon(world_seed, DungeonTheme::from_u8(theme))
        }
    }
}
