//! `RoomSlot` (mmo.md M1): one shard runs match rooms and zone rooms side by side.

use rb_game_room::zone::{ZoneRoom, ZoneStatus};
use rb_game_room::{PublishReport, Room, RoomStatus, StepReport};
use rb_sim_netcode::{MatchId, TickTimeline};

pub enum RoomSlot {
    Match(Box<Room>),
    Zone(Box<ZoneRoom>),
}

impl RoomSlot {
    #[inline]
    pub fn id(&self) -> MatchId {
        match self {
            RoomSlot::Match(r) => r.match_id(),
            RoomSlot::Zone(z) => z.instance_id(),
        }
    }

    #[inline]
    pub fn is_zone(&self) -> bool {
        matches!(self, RoomSlot::Zone(_))
    }

    /// A shard's first look at a room: what the loop reads of every room it holds. Returns its
    /// id.
    pub fn adopt(&mut self) -> MatchId {
        match self {
            RoomSlot::Match(r) => r.adopt(),
            RoomSlot::Zone(z) => z.adopt(),
        }
        let _ = (
            self.closed(),
            self.next_deadline_us(),
            self.tick(),
            self.connected(),
        );
        self.id()
    }

    #[inline]
    pub fn next_deadline_us(&self) -> u64 {
        match self {
            RoomSlot::Match(r) => r.next_deadline_us(),
            RoomSlot::Zone(z) => z.next_deadline_us(),
        }
    }

    #[inline]
    pub fn timeline(&self) -> &TickTimeline {
        match self {
            RoomSlot::Match(r) => r.timeline(),
            RoomSlot::Zone(z) => z.timeline(),
        }
    }

    #[inline]
    pub fn step(&mut self, now_us: u64, unix_ms: u64) -> StepReport {
        match self {
            RoomSlot::Match(r) => r.step(now_us),
            RoomSlot::Zone(z) => z.step(now_us, unix_ms),
        }
    }

    #[inline]
    pub fn publish(&mut self) -> PublishReport {
        match self {
            RoomSlot::Match(r) => r.publish(),
            RoomSlot::Zone(z) => z.publish(),
        }
    }

    #[inline]
    pub fn closed(&self) -> bool {
        match self {
            RoomSlot::Match(r) => r.status() == RoomStatus::Closed,
            RoomSlot::Zone(z) => z.status() == ZoneStatus::Closed,
        }
    }

    #[inline]
    pub fn tick(&self) -> u32 {
        match self {
            RoomSlot::Match(r) => r.tick(),
            RoomSlot::Zone(z) => z.tick(),
        }
    }

    /// Sessions with a live link (the players gauge).
    #[inline]
    pub fn connected(&self) -> u32 {
        match self {
            RoomSlot::Match(r) => u32::from(r.connected()),
            RoomSlot::Zone(z) => u32::from(z.connected()),
        }
    }
}
