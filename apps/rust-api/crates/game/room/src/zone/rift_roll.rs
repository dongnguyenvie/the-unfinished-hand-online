//! What a rift room tells the ladders (`docs/specs/mmo.md` §14.3, §14.6): who ran it, how long
//! it took and whether it was in time. One [`RiftOutcome`] per instance, sent when the guardian
//! falls, or when the room closes on a run that never got there. Fixed size: no allocation.

use rb_sim_content::ids::ClassId;
use rb_sim_world::zone::systems::rift::{RiftPhase, RiftStatus};

/// The most characters a rift run records: its party of five, and who took a place later.
pub const RIFT_MEMBERS: usize = 8;

/// How a rift run ended and who ran it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RiftOutcome {
    /// The keystone level, 0 for a normal rift.
    pub level: u8,
    /// The run's clock: to the guardian's death, or to the close.
    pub time_ms: u32,
    /// The guardian died within the time limit.
    pub success: bool,
    /// The first `len` entries: each character that was ever in, and its class.
    pub members: [([u8; 16], ClassId); RIFT_MEMBERS],
    pub len: u8,
    /// Bit `k`: member `k` was in the instance when the guardian died.
    pub present: u8,
    /// The week of a weekly rift (#198), 0 for any other.
    pub week: u16,
}

impl RiftOutcome {
    /// The recorded members.
    pub fn members(&self) -> &[([u8; 16], ClassId)] {
        &self.members[..usize::from(self.len).min(RIFT_MEMBERS)]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// The run is on: members still join the roll.
    Open,
    /// The outcome waits for room in the effect queue.
    Due,
    Sent,
}

/// The roll of one rift instance.
pub(crate) struct RiftRoll {
    out: RiftOutcome,
    state: State,
}

impl RiftRoll {
    pub(crate) fn new(level: u8, week: u16) -> Self {
        Self {
            out: RiftOutcome {
                level,
                week,
                time_ms: 0,
                success: false,
                members: [([0; 16], ClassId(0)); RIFT_MEMBERS],
                len: 0,
                present: 0,
            },
            state: State::Open,
        }
    }

    /// A character came in.
    pub(crate) fn joined(&mut self, character_id: [u8; 16], class: ClassId) {
        let n = usize::from(self.out.len);
        if self.state != State::Open
            || n >= RIFT_MEMBERS
            || self.out.members().iter().any(|m| m.0 == character_id)
        {
            return;
        }
        self.out.members[n] = (character_id, class);
        self.out.len += 1;
    }

    /// After a tick: the guardian's death ends the roll, with who is `here` to rank.
    pub(crate) fn watch(&mut self, status: &RiftStatus, here: impl Fn(&[u8; 16]) -> bool) {
        if self.state != State::Open || status.phase != RiftPhase::Cleared {
            return;
        }
        let mut present = 0u8;
        for (k, m) in self.out.members().iter().enumerate() {
            if here(&m.0) {
                present |= 1 << k;
            }
        }
        self.out.present = present;
        self.out.time_ms = status.run_ms;
        self.out.success = status.in_time;
        self.state = State::Due;
    }

    /// The room closes: a run whose clock started and never ended is a failed one.
    pub(crate) fn closing(&mut self, status: &RiftStatus) {
        if self.state == State::Open && status.phase != RiftPhase::Waiting && self.out.len > 0 {
            self.out.time_ms = status.run_ms;
            self.state = State::Due;
        }
    }

    /// The outcome to send, while one waits.
    pub(crate) fn due(&self) -> Option<RiftOutcome> {
        (self.state == State::Due).then_some(self.out)
    }

    pub(crate) fn sent(&mut self) {
        self.state = State::Sent;
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn status(phase: RiftPhase, in_time: bool, run_ms: u32) -> RiftStatus {
        RiftStatus {
            level: 4,
            phase,
            percent: 0,
            end_tick: 0,
            in_time,
            run_ms,
            week: 0,
        }
    }

    /// A run to the guardian's death tells the ladders once: everyone who was ever in, and who
    /// of them saw it fall.
    #[test]
    fn the_guardians_death_makes_one_result() {
        let mut roll = RiftRoll::new(4, 0);
        roll.joined([1; 16], ClassId(0));
        roll.joined([2; 16], ClassId(1));
        // A reconnect is not a second member.
        roll.joined([1; 16], ClassId(0));
        roll.watch(&status(RiftPhase::Guardian, false, 50_000), |_| true);
        assert_eq!(roll.due(), None);

        // The second left before the end.
        roll.watch(&status(RiftPhase::Cleared, true, 61_000), |id| id[0] == 1);
        let out = roll.due().unwrap();
        assert_eq!((out.level, out.time_ms, out.success), (4, 61_000, true));
        assert_eq!(
            out.members(),
            [([1; 16], ClassId(0)), ([2; 16], ClassId(1))]
        );
        assert_eq!(out.present, 0b01);

        roll.sent();
        roll.joined([3; 16], ClassId(0));
        roll.watch(&status(RiftPhase::Cleared, true, 99_000), |_| true);
        roll.closing(&status(RiftPhase::Cleared, true, 99_000));
        assert_eq!(roll.due(), None, "one result per instance");
    }

    /// A room that closes on a running rift reports a failed run; one whose clock never started,
    /// or that nobody entered, reports nothing.
    #[test]
    fn a_room_that_closes_early_reports_a_failed_run() {
        let mut roll = RiftRoll::new(4, 0);
        roll.joined([1; 16], ClassId(0));
        roll.closing(&status(RiftPhase::Waiting, false, 0));
        assert_eq!(roll.due(), None);
        roll.closing(&status(RiftPhase::Running, false, 1_800_000));
        let out = roll.due().unwrap();
        assert_eq!(
            (out.success, out.time_ms, out.present),
            (false, 1_800_000, 0)
        );

        let mut empty = RiftRoll::new(0, 0);
        empty.closing(&status(RiftPhase::Running, false, 10));
        assert_eq!(empty.due(), None);
    }
}
