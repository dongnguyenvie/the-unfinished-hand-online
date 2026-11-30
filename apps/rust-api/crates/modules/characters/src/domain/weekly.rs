//! The weekly rift's ladder and rewards (#198): `content/rifts.json` `weekly` as data the API reads
//! without the sim's `ContentDb` (the test below keeps it in step), the ISO week, and when a week's
//! board closes and its titles go out.
//!
//! Week `w` starts Monday 00:00 UTC (the sim's `week_of`, which weekly counters reset by too). Its
//! board is [`super::Board::Weekly`]. A run's result counts on it until [`GRACE_MS`] after the
//! week ends; after that the board is closed and job `rift.weekly-rewards` mails its top
//! [`WEEKLY_TOP`] the title [`WEEKLY_TITLE`], once per realm and week (`season_rewards`, reward
//! [`weekly_reward`]).

/// The top of each realm's overall weekly board who get the title (`weekly.top`).
pub const WEEKLY_TOP: u16 = 10;
/// The title they get (`weekly.title`, a `titles` key).
pub const WEEKLY_TITLE: &str = "weekly_riftwalker";

const DAY_MS: i64 = 86_400_000;
/// A week, in ms.
pub const WEEK_MS: i64 = 7 * DAY_MS;
/// How long after a week's end its runs still rank: a rift opened just before Monday 00:00 runs
/// up to `rifts.json` `max_s` (30 min), and its job lands after. Then the board is closed and its
/// rewards go out.
pub const GRACE_MS: i64 = 40 * 60 * 1000;
/// Closed weeks one run of the reward job looks at: a job that was down for up to this many
/// weeks still pays them.
pub const REWARD_WEEKS: u16 = 4;

/// The week of a Unix time in ms (Monday 00:00 UTC; 1970-01-01 is a Thursday of week 0). The
/// same number as the sim's `quests::log::week_of`.
pub fn week_of(unix_ms: i64) -> u16 {
    let days = unix_ms.max(0) / DAY_MS;
    u16::try_from((days + 3) / 7).unwrap_or(u16::MAX)
}

/// Whether a run of week `week` still ranks at `now_ms`: its week, or the grace after it.
pub fn week_open(week: u16, now_ms: i64) -> bool {
    week != 0 && week >= week_of(now_ms - GRACE_MS)
}

/// The closed weeks whose rewards are due at `now_ms`, oldest first (at most [`REWARD_WEEKS`]).
pub fn closed_weeks(now_ms: i64) -> std::ops::RangeInclusive<u16> {
    let open = week_of(now_ms - GRACE_MS);
    let last = open.saturating_sub(1);
    // `1..=0` is empty: nothing before week 1.
    let first = last.saturating_sub(REWARD_WEEKS - 1).max(1);
    first..=last
}

/// `season_rewards.reward` of week `week`'s title (the realm goes in `season`).
pub fn weekly_reward(week: u16) -> String {
    format!("weekly:{week}")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use serde_json::Value;

    /// The consts above match `content/rifts.json` `weekly`.
    #[test]
    fn weekly_matches_content() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../../content/rifts.json");
        let Ok(text) = std::fs::read_to_string(&p) else {
            eprintln!("skipped: content/ not found");
            return;
        };
        let rules: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(rules["weekly"]["top"], WEEKLY_TOP);
        assert_eq!(rules["weekly"]["title"], WEEKLY_TITLE);
    }

    /// 2026-11-30 (a Monday) 00:00 UTC.
    const MONDAY: i64 = 1_795_996_800_000;

    #[test]
    fn weeks_start_on_monday() {
        let w = week_of(MONDAY);
        assert_eq!(week_of(MONDAY - 1), w - 1);
        assert_eq!(week_of(MONDAY + WEEK_MS - 1), w);
        assert_eq!(week_of(MONDAY + WEEK_MS), w + 1);
        assert_eq!(week_of(0), 0);
        assert_eq!(week_of(-5), 0);
    }

    #[test]
    fn a_week_ranks_until_its_grace_ends() {
        let w = week_of(MONDAY);
        assert!(week_open(w, MONDAY));
        assert!(week_open(w - 1, MONDAY + GRACE_MS - 1));
        assert!(!week_open(w - 1, MONDAY + GRACE_MS));
        assert!(!week_open(0, MONDAY));
        // Its rewards are due exactly when it stops ranking, never before.
        assert!(!closed_weeks(MONDAY + GRACE_MS - 1).contains(&(w - 1)));
        assert!(closed_weeks(MONDAY + GRACE_MS).contains(&(w - 1)));
        assert!(!closed_weeks(MONDAY + GRACE_MS).contains(&w));
        for k in 0..20 {
            let now = MONDAY + k * 3_600_000 * 13;
            for week in closed_weeks(now) {
                assert!(!week_open(week, now), "week {week} at {now}");
            }
        }
    }

    #[test]
    fn the_job_looks_back_a_few_weeks() {
        let w = week_of(MONDAY);
        let weeks: Vec<u16> = closed_weeks(MONDAY + GRACE_MS).collect();
        assert_eq!(weeks, [w - 4, w - 3, w - 2, w - 1]);
        assert_eq!(closed_weeks(0).count(), 0);
        assert_eq!(weekly_reward(2970), "weekly:2970");
    }
}
