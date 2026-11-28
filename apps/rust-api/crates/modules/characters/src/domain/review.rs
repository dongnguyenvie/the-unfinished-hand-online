//! The thresholds of the hourly review (§16.4, P31). A flag is a reason to look, not a
//! verdict: nothing is taken away. The numbers are tuning values.

use uuid::Uuid;

/// What one character gained in one hour.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HourGain {
    pub xp: u64,
    pub levels: u64,
    pub gold: u64,
    pub items: u64,
    pub kills: u64,
    pub pvp_kills: u64,
    pub trade_gold: u64,
}

impl HourGain {
    pub fn is_zero(&self) -> bool {
        *self == Self::default()
    }
}

/// The most an hour may bring before it is flagged.
struct Limits {
    xp: u64,
    levels: u64,
    gold: u64,
}

/// By level band: `xp_to_next(L)` grows as `46 * L^1.55`, so low levels gain many levels and
/// little xp.
const fn limits(level: u16) -> Limits {
    match level {
        0..=19 => Limits {
            xp: 150_000,
            levels: 15,
            gold: 60_000,
        },
        20..=39 => Limits {
            xp: 600_000,
            levels: 8,
            gold: 250_000,
        },
        _ => Limits {
            xp: 2_000_000,
            levels: 8,
            gold: 1_000_000,
        },
    }
}

const ITEMS_LIMIT: u64 = 400;
/// More than a kill every 1.5 s for the whole hour.
const KILLS_LIMIT: u64 = 2500;
const PVP_KILLS_LIMIT: u64 = 60;
const TRADE_GOLD_LIMIT: u64 = 500_000;

/// A trade that brings at least this much gold goes to the audit log (§16.4).
pub const TRADE_AUDIT_GOLD: u64 = 10_000;

/// The `(flag reason, value, limit)` of each threshold the hour is over.
pub fn over_limits(level: u16, g: &HourGain) -> Vec<(&'static str, u64, u64)> {
    let l = limits(level);
    [
        ("hourly_xp", g.xp, l.xp),
        ("hourly_levels", g.levels, l.levels),
        ("hourly_gold", g.gold, l.gold),
        ("hourly_items", g.items, ITEMS_LIMIT),
        ("hourly_kills", g.kills, KILLS_LIMIT),
        ("hourly_pvp", g.pvp_kills, PVP_KILLS_LIMIT),
        ("hourly_trade_gold", g.trade_gold, TRADE_GOLD_LIMIT),
    ]
    .into_iter()
    .filter(|(_, value, limit)| value > limit)
    .collect()
}

/// Kills between one pair, in a row with alternating winners, that make kill trading.
pub const KILL_TRADE_RUN: usize = 5;

/// The longest run of kills with alternating winners; `killers` is one pair's kills in order.
pub fn alternating_run(killers: &[Uuid]) -> usize {
    let (mut best, mut run) = (0, 0);
    for (i, killer) in killers.iter().enumerate() {
        run = if i > 0 && killers[i - 1] != *killer {
            run + 1
        } else {
            1
        };
        best = best.max(run);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_is_flagged_only_over_a_limit() {
        let ok = HourGain {
            xp: 150_000,
            kills: 900,
            ..HourGain::default()
        };
        assert!(over_limits(10, &ok).is_empty());
        let fast = HourGain { xp: 150_001, ..ok };
        assert_eq!(
            over_limits(10, &fast),
            vec![("hourly_xp", 150_001, 150_000)]
        );
        // The same hour is ordinary at a higher level.
        assert!(over_limits(40, &fast).is_empty());
    }

    #[test]
    fn only_alternating_kills_count_as_a_run() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        assert_eq!(alternating_run(&[a, b, a, b, a]), 5);
        assert_eq!(alternating_run(&[a, a, a, a, a, a]), 1);
        assert_eq!(alternating_run(&[a, b, b, a, b]), 3);
        assert_eq!(alternating_run(&[]), 0);
    }
}
