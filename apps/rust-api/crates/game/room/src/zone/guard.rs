//! Anti-cheat of a zone room (`docs/specs/mmo.md` §16.3, P31): one rate bucket per action
//! class and avatar slot, the rejection counts behind `zone_action_rejected_total{reason}`, and
//! the one-minute window that turns repeated rejections into a character flag.
//!
//! The buckets count in ticks (the room is clockless) and everything is fixed arrays, so a tick
//! allocates nothing. The sim still owns the game rules (cooldowns, range, ownership); a bucket
//! only bounds how often a client may ask.

use rb_sim_netcode::zone::ActionOp;

/// Why an action or an input was refused: the `reason` label of the metric.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Reject {
    /// The rate buckets, one per action class (the first [`CLASSES`] variants).
    RateCast,
    RateEvade,
    RatePotion,
    RatePickUp,
    RateMove,
    RateInteract,
    RateItems,
    RateSocial,
    /// More than the per-tick action cap.
    RateTick,
    /// An action the room cannot turn into a command.
    Invalid,
    Unsupported,
    /// Inputs too far ahead of the server's tick, or more than a tick drains: a sped-up or
    /// flooding client.
    InputFlood,
    /// The sim refused the operation (`OpResult` other than ok). Counted only: honest clients
    /// get these too, so they never lead to a flag.
    Refused,
}

pub const REJECT_REASONS: usize = 13;
const CLASSES: usize = 8;

impl Reject {
    pub const ALL: [Reject; REJECT_REASONS] = [
        Reject::RateCast,
        Reject::RateEvade,
        Reject::RatePotion,
        Reject::RatePickUp,
        Reject::RateMove,
        Reject::RateInteract,
        Reject::RateItems,
        Reject::RateSocial,
        Reject::RateTick,
        Reject::Invalid,
        Reject::Unsupported,
        Reject::InputFlood,
        Reject::Refused,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Reject::RateCast => "rate_cast",
            Reject::RateEvade => "rate_evade",
            Reject::RatePotion => "rate_potion",
            Reject::RatePickUp => "rate_pickup",
            Reject::RateMove => "rate_move",
            Reject::RateInteract => "rate_interact",
            Reject::RateItems => "rate_items",
            Reject::RateSocial => "rate_social",
            Reject::RateTick => "rate_tick",
            Reject::Invalid => "invalid",
            Reject::Unsupported => "unsupported",
            Reject::InputFlood => "input_flood",
            Reject::Refused => "refused",
        }
    }

    /// The rate bucket of an action.
    pub const fn class_of(op: &ActionOp) -> Reject {
        match op {
            ActionOp::Cast { .. } => Reject::RateCast,
            ActionOp::Evade { .. } => Reject::RateEvade,
            ActionOp::Potion { .. } => Reject::RatePotion,
            ActionOp::PickUp { .. } => Reject::RatePickUp,
            ActionOp::Target { .. } | ActionOp::Stop | ActionOp::MoveTo { .. } => Reject::RateMove,
            ActionOp::Inventory(_)
            | ActionOp::Vendor { .. }
            | ActionOp::Progress { .. }
            | ActionOp::Craft { .. }
            | ActionOp::MailTake { .. } => Reject::RateItems,
            ActionOp::Trade { .. } | ActionOp::Pvp { .. } | ActionOp::Market { .. } => {
                Reject::RateSocial
            }
            _ => Reject::RateInteract,
        }
    }
}

/// `(actions per second, burst)` of each class. Far above what the web client sends (a held
/// click repeats every 0.14 s, about 7 a second): only a script reaches them.
const RATES: [(u32, u32); CLASSES] = [
    (10, 15), // cast
    (3, 5),   // evade
    (3, 5),   // potion
    (10, 15), // pick up
    (12, 24), // move, target, stop
    (6, 12),  // interact, dialogue, quests, respawn, travel
    (10, 30), // inventory, vendor, craft, progression, mail
    (6, 18),  // trade, pk, market
];

/// The window the flag thresholds count in.
pub const FLAG_WINDOW_S: u32 = 60;
/// Rejected actions in one window that flag the character.
pub const SPAM_STRIKES: u32 = 30;
/// Refused inputs in one window that flag the character: five seconds of inputs at 20 Hz.
pub const FLOOD_STRIKES: u32 = 100;

/// What a flag is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagKind {
    ActionSpam,
    InputFlood,
}

impl FlagKind {
    /// The `character_flags.reason`.
    pub const fn name(self) -> &'static str {
        match self {
            FlagKind::ActionSpam => "action_spam",
            FlagKind::InputFlood => "input_flood",
        }
    }

    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

/// Rejection counts by [`Reject`].
pub type RejectCounts = [u32; REJECT_REASONS];

/// Credit units per tick, so a rate that does not divide the tick rate stays exact enough.
const SCALE: u64 = 256;

/// The anti-cheat state of one avatar slot. It lives as long as the slot's occupant: a
/// reconnect does not refill the buckets.
#[derive(Clone, Copy, Debug)]
pub struct Guard {
    /// GCRA theoretical arrival time of each class, in 1/256 ticks.
    tat: [u64; CLASSES],
    window_start: u32,
    counts: RejectCounts,
    /// [`FlagKind`] bits already raised in this window.
    raised: u8,
}

impl Guard {
    pub const NEW: Guard = Guard {
        tat: [0; CLASSES],
        window_start: 0,
        counts: [0; REJECT_REASONS],
        raised: 0,
    };

    /// Takes one token of `class` (a rate [`Reject`]) at `tick`; false = over the rate.
    pub fn allow(&mut self, class: Reject, tick: u32, hz: u32) -> bool {
        let i = class as usize;
        let Some(&(rate, burst)) = RATES.get(i) else {
            return true;
        };
        let interval = u64::from(hz) * SCALE / u64::from(rate);
        let now = u64::from(tick) * SCALE;
        if self.tat[i] > now + interval * u64::from(burst - 1) {
            return false;
        }
        self.tat[i] = self.tat[i].max(now) + interval;
        true
    }

    /// Counts a rejection into the current window.
    pub fn strike(&mut self, reason: Reject, tick: u32, hz: u32) {
        if tick.wrapping_sub(self.window_start) >= FLAG_WINDOW_S * hz {
            self.window_start = tick;
            self.counts = [0; REJECT_REASONS];
            self.raised = 0;
        }
        let c = &mut self.counts[reason as usize];
        *c = c.saturating_add(1);
    }

    /// A flag this window owes and has not raised yet.
    pub fn due(&self) -> Option<FlagKind> {
        let spam: u32 = self.counts[..Reject::InputFlood as usize].iter().sum();
        let flood = self.counts[Reject::InputFlood as usize];
        [
            (FlagKind::ActionSpam, spam >= SPAM_STRIKES),
            (FlagKind::InputFlood, flood >= FLOOD_STRIKES),
        ]
        .into_iter()
        .find(|(k, over)| *over && self.raised & k.bit() == 0)
        .map(|(k, _)| k)
    }

    pub fn raise(&mut self, kind: FlagKind) {
        self.raised |= kind.bit();
    }

    /// The counts of the current window.
    pub fn counts(&self) -> RejectCounts {
        self.counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bucket_allows_its_burst_then_its_rate() {
        let mut g = Guard::NEW;
        let burst = (0..100)
            .filter(|_| g.allow(Reject::RateCast, 100, 20))
            .count();
        assert_eq!(burst, 15);
        // Ten a second from then on: one every two ticks at 20 Hz.
        let later = (101..=140)
            .filter(|&t| g.allow(Reject::RateCast, t, 20))
            .count();
        assert_eq!(later, 20);
    }

    #[test]
    fn a_held_click_never_trips_the_move_bucket() {
        let mut g = Guard::NEW;
        // One every 3 ticks (0.15 s) for ten minutes.
        assert!((0..4000).all(|k| g.allow(Reject::RateMove, k * 3, 20)));
    }

    #[test]
    fn a_flag_is_due_once_a_window() {
        let mut g = Guard::NEW;
        for _ in 0..SPAM_STRIKES - 1 {
            g.strike(Reject::RateEvade, 5, 20);
        }
        assert_eq!(g.due(), None);
        g.strike(Reject::Invalid, 6, 20);
        assert_eq!(g.due(), Some(FlagKind::ActionSpam));
        g.raise(FlagKind::ActionSpam);
        g.strike(Reject::RateEvade, 7, 20);
        assert_eq!(g.due(), None);
        for i in 0..SPAM_STRIKES {
            g.strike(Reject::RateEvade, 5000 + i, 20);
        }
        assert_eq!(g.due(), Some(FlagKind::ActionSpam));
    }
}
