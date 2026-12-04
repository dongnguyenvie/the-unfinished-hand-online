//! The zone wire side of a `ZoneRoom` (`docs/specs/mmo.md` §9, §10): per-session input ring,
//! lead window, action answers, and what one client is owed each tick (`ZoneWelcome`, then
//! `ZoneDelta`, `EntityInfo`, `ZoneEvents`, `OwnerState`, `ActionResult`). Alloc-free after
//! `new`.

use bytes::Bytes;
use rb_sim_netcode::zone::{
    ActionCode, ActionResult, BOOK_MAX, ENTITY_INFO_MAX, GEAR_MAX, JOURNAL_MAX, Journal,
    OWNER_STATE_MAX, OwnerState, ZONE_DELTA_MAX, ZONE_EVENTS_MAX, ZoneClientSync, ZoneSyncConfig,
    owner_sections,
};
use rb_sim_netcode::{EncodeError, InputFrame, MsgTag};
use rb_sim_world::zone::ZoneCommandKind;
use rb_sim_world::zone::systems::book::BookLog;

use super::gear::GearSync;
use crate::jitter::{InputBuffer, LeadWindow};
use crate::outbox::OutboxError;
use crate::player::SessionParts;
use crate::room::Sent;
use crate::room::{Fifo, PublishReport};
use crate::zone::guard::Guard;

/// Actions taken from one session per tick; more answer `RateLimited` (the session's own bucket
/// drops floods before they reach the room).
pub(crate) const ACTIONS_PER_TICK: u8 = 4;
/// `ActionResult`s waiting for the outbox.
const RESULTS: usize = 8;
/// Inputs further ahead than this are dropped (the ring holds 64 ticks).
pub(crate) const EARLY_MAX: u32 = 60;
/// An evade stamped further ahead than this runs at once: the stamp is not a tick the client can
/// be on.
pub(crate) const EVADE_EARLY_MAX: u32 = 20;
/// A vitals-only change (regeneration) goes out every this many ticks.
const VITALS_EVERY: u32 = 2;
/// A session whose outbox stays full this long is kicked (2 s at 20 Hz).
pub(crate) const KICK_AFTER_DROP_TICKS: u32 = 40;

/// The most one client is sent in one publish.
pub(crate) const SLOT_BYTES: usize = ZONE_DELTA_MAX
    + ENTITY_INFO_MAX
    + ZONE_EVENTS_MAX
    + OWNER_STATE_MAX
    + GEAR_MAX
    + JOURNAL_MAX
    + BOOK_MAX
    + MsgTag::ZoneWelcome.max_size()
    + RESULTS * MsgTag::ActionResult.max_size();

/// The wire state of one room slot.
pub(crate) struct SlotNet {
    pub sync: ZoneClientSync,
    pub buffer: InputBuffer,
    pub lead: LeadWindow,
    /// The newest frame up to the last tick, and its input tick. It is repeated while inputs are
    /// missing, and a late one replaces it: the hero turns a tick late instead of running on the
    /// old way until an input comes in time (docs/decisions.md).
    pub last_input: InputFrame,
    pub last_input_tick: u32,
    /// An evade that came before its tick, with that tick.
    pub evade: Option<(u32, ZoneCommandKind)>,
    /// A cast sent after `evade`: it runs on the same tick, so the two keep their order.
    pub after_evade: Option<ZoneCommandKind>,
    /// False until the session got its `ZoneWelcome` (join, take back, resync).
    pub welcomed: bool,
    /// The `OwnerState` last sent and its tick; `owner_full` asks for every section.
    pub owner: OwnerState,
    pub owner_tick: u32,
    pub owner_full: bool,
    /// What the client holds of its bag, gear and progress (P29).
    pub gear: GearSync,
    /// The `Journal` last sent; `journal_version` is the quest log's version it was read at, none
    /// before the first.
    pub journal: Journal,
    pub journal_version: Option<u32>,
    /// `BookLog::{version, achievements, pages}` of the `Book` last sent.
    pub book: Option<(u32, u64, u16)>,
    pub results: Fifo<ActionResult, RESULTS>,
    /// `DialogueView::seq` last sent.
    pub dialogue_seq: u32,
    pub actions: u8,
    /// Rate buckets and the flag window of the slot's occupant: kept across a reconnect.
    pub guard: Guard,
    pub drop_since: Option<u32>,
}

impl SlotNet {
    pub fn new(cfg: &ZoneSyncConfig) -> Self {
        Self {
            sync: ZoneClientSync::new(cfg),
            buffer: InputBuffer::default(),
            lead: LeadWindow::default(),
            last_input: InputFrame::default(),
            last_input_tick: 0,
            evade: None,
            after_evade: None,
            welcomed: false,
            owner: OwnerState::default(),
            owner_tick: 0,
            owner_full: true,
            gear: GearSync::new(),
            journal: Journal::default(),
            journal_version: None,
            book: None,
            results: Fifo::new(ActionResult::default()),
            dialogue_seq: 0,
            actions: 0,
            guard: Guard::NEW,
            drop_since: None,
        }
    }

    /// A new session on this slot: it starts from a `ZoneWelcome` and an empty replica.
    pub fn restart(&mut self) {
        self.sync.reset();
        self.buffer.clear();
        self.lead.clear();
        self.last_input = InputFrame::default();
        self.last_input_tick = 0;
        self.evade = None;
        self.after_evade = None;
        self.welcomed = false;
        self.owner_full = true;
        self.gear.restart();
        self.journal_version = None;
        self.book = None;
        while self.results.pop().is_some() {}
        self.actions = 0;
        self.drop_since = None;
    }

    /// Whether `book` goes out now: at once the first time and with a new achievement or page,
    /// else on the slot's `turn` when it changed.
    pub fn book_due(&self, book: &BookLog, turn: bool) -> bool {
        self.book.is_none_or(|(version, achievements, pages)| {
            (achievements, pages) != (book.achievements, book.pages)
                || (turn && version != book.version)
        })
    }

    /// Queues the answer to action `seq` (dropped when the queue is full: the client times out).
    pub fn answer(&mut self, seq: u16, code: ActionCode) {
        self.results.push(ActionResult { seq, code });
    }

    /// The sections of `cur` to send now (0 = none). Vitals-only changes are throttled, but for
    /// those the client's prediction steps with.
    pub fn owner_due(&self, cur: &OwnerState, t: u32) -> u8 {
        if self.owner_full {
            return owner_sections::ALL;
        }
        let c = cur.changed(&self.owner);
        let vitals_only = c == owner_sections::VITALS;
        let steps = cur.move_speed != self.owner.move_speed
            || cur.evade_ready_tick != self.owner.evade_ready_tick;
        if vitals_only && !steps && t.wrapping_sub(self.owner_tick) < VITALS_EVERY {
            // A level, gold or xp change is a vitals change too, but rare: it waits a tick.
            return 0;
        }
        c
    }
}

/// One `try_send`; a full outbox counts a drop and starts the slow-consumer clock.
pub(crate) fn send(
    session: &mut Option<SessionParts>,
    net: &mut SlotNet,
    t: u32,
    frame: Bytes,
    rep: &mut PublishReport,
) -> Sent {
    let len = frame.len() as u32;
    let Some(parts) = session.as_mut() else {
        return Sent::Closed;
    };
    match parts.outbox.try_send(frame) {
        Ok(()) => {
            net.drop_since = None;
            rep.frames = rep.frames.saturating_add(1);
            rep.bytes = rep.bytes.saturating_add(len);
            Sent::Ok
        }
        Err(OutboxError::Full) => {
            rep.drops = rep.drops.saturating_add(1);
            net.drop_since.get_or_insert(t);
            Sent::Full
        }
        Err(OutboxError::Closed) => Sent::Closed,
    }
}

/// `Option`-returning encoders inside `FrameArena::frame`: nothing to send is an empty frame.
#[inline]
pub(crate) fn or_empty(n: Option<usize>) -> Result<usize, EncodeError> {
    Ok(n.unwrap_or(0))
}
