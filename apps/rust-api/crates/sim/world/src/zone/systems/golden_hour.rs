//! Daily golden hour (`docs/specs/mmo.md` §14.12): every day on a content-defined schedule
//! (`content/golden_hour.json`), kills pay multiplied XP to everyone at every level, and a world
//! boss appears at content-defined times inside the hour.
//!
//! The schedule is a pure function of the clock and content (`active_at`, `xp_mul_at`), so every
//! room and channel agrees and a room created in the middle of the hour takes it up immediately.
//! Boss appearances use the world events' [`events::minute_due`]. Heap-free.

use rb_sim_content::ContentDb;
use rb_sim_content::events::Schedule;

use crate::StateHasher;
use crate::zone::state::NONE;
use crate::zone::systems::quests::{self, events, quest_code};
use crate::zone::world::{ZoneKind, ZoneWorld};

/// What a [`quest_code::GOLDEN_HOUR`] note says (its `other` field). Every note is zone-wide.
pub mod step {
    /// Golden hour starts in `b` minutes.
    pub const WARN: u16 = 0;
    /// Golden hour started; `b` seconds left.
    pub const STARTED: u16 = 1;
    /// Golden hour ended.
    pub const ENDED: u16 = 2;
    /// A golden hour world boss appeared: `a` event id, `b` zone id.
    pub const BOSS: u16 = 3;
}

/// The golden hour running on this room's clock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GoldenHourRun {
    /// The minute (unix ms / 60 000) it started: the same on every channel.
    pub start_min: u32,
    pub ends_ms: u64,
    /// The tick it ends on, fixed when this room took it up.
    pub end_tick: u64,
}

/// The golden hour state of this room.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GoldenHourState {
    run: Option<GoldenHourRun>,
}

impl GoldenHourState {
    #[inline]
    pub fn run(&self) -> Option<GoldenHourRun> {
        self.run
    }
}

/// The golden hour on this room, if it is active.
#[inline]
pub fn status(w: &ZoneWorld) -> Option<GoldenHourRun> {
    w.golden_hour.run
}

/// The last minute at or before `minute` when daily minute `at` occurred.
#[inline]
fn last_daily_start(at: u16, minute: u64) -> Option<u64> {
    let at = u64::from(at);
    let day = minute / 1440;
    let m = minute % 1440;
    if m >= at {
        Some(day * 1440 + at)
    } else {
        day.checked_sub(1).map(|prev| prev * 1440 + at)
    }
}

/// The golden hour active at `now_ms`, if any: `(start_min, ends_ms)`.
/// Pure function of the clock and content: every room and channel agrees, and a room made
/// mid-hour takes it up immediately.
pub fn active_at(db: &ContentDb, now_ms: u64) -> Option<(u32, u64)> {
    let rules = &db.golden_hour;
    if rules.duration_s == 0 {
        return None;
    }
    let Schedule::Daily { at } = rules.schedule else {
        return None;
    };
    let start = last_daily_start(at, now_ms / 60_000)?;
    let start_ms = start * 60_000;
    let ends_ms = start_ms + u64::from(rules.duration_s) * 1000;
    (now_ms >= start_ms && now_ms < ends_ms).then_some((start as u32, ends_ms))
}

/// The kill XP multiplier at `now_ms` (`1.0` outside golden hour).
#[inline]
pub fn xp_mul_at(db: &ContentDb, now_ms: u64) -> f32 {
    if active_at(db, now_ms).is_some() {
        db.golden_hour.xp_mul.max(1.0)
    } else {
        1.0
    }
}

/// Once a second, with the world events: every room announces the pre-start warning, start, end
/// and world-boss appearances, and the boss's open overworld zone spawns it via `minute_due`.
pub(crate) fn schedule(w: &mut ZoneWorld, now_ms: u64, new_minute: bool) {
    let db = w.db;
    let rules = &db.golden_hour;
    if rules.duration_s == 0 {
        return;
    }
    if new_minute {
        let minute = now_ms / 60_000;
        let warn_target = minute + u64::from(rules.warn_min);
        if events::minute_due(rules.schedule, warn_target) {
            quests::note(
                w,
                NONE,
                quest_code::GOLDEN_HOUR,
                step::WARN,
                0,
                u32::from(rules.warn_min),
            );
        }
        let open_world = w.cfg.kind == ZoneKind::Overworld
            && w.cfg.rift.is_none()
            && !quests::in_event_instance(w);
        for boss in &rules.bosses {
            if !events::minute_due(boss.schedule, minute) {
                continue;
            }
            let Some(ev) = db.events.get(boss.event.index()) else {
                continue;
            };
            quests::note(
                w,
                NONE,
                quest_code::GOLDEN_HOUR,
                step::BOSS,
                boss.event.0,
                u32::from(ev.zone.0),
            );
            if open_world && w.quests.zone == Some(ev.zone) {
                events::start_scheduled(w, boss.event, minute);
            }
        }
    }
    let want = active_at(db, now_ms);
    let have = w.golden_hour.run.map(|r| r.start_min);
    if have == want.map(|(start, _)| start) {
        return;
    }
    if have.is_some() {
        w.golden_hour = GoldenHourState::default();
        quests::note(w, NONE, quest_code::GOLDEN_HOUR, step::ENDED, 0, 0);
    }
    if let Some((start_min, ends_ms)) = want {
        let left_ms = ends_ms.saturating_sub(now_ms);
        w.golden_hour = GoldenHourState {
            run: Some(GoldenHourRun {
                start_min,
                ends_ms,
                end_tick: w.tick + left_ms * u64::from(w.cfg.tick_hz.max(1)) / 1000,
            }),
        };
        if now_ms < u64::from(start_min) * 60_000 + 60_000 {
            let secs = (left_ms / 1000) as u32;
            quests::note(w, NONE, quest_code::GOLDEN_HOUR, step::STARTED, 0, secs);
        }
    }
}

/// Hashes the golden hour state.
pub(crate) fn hash_state(h: &mut StateHasher, w: &ZoneWorld) {
    if let Some(run) = w.golden_hour.run {
        h.u32(run.start_min);
    }
}
