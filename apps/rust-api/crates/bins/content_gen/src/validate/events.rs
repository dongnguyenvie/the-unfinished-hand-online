//! Zone events, Ink Flood, Golden Hour, bounties, puzzles, daily pools, seasons, and register.

use std::collections::{BTreeMap, BTreeSet};

use rb_sim_content::common::{ItemKind, PvpPolicy};
use rb_sim_content::events::{
    BountyTarget, INK_CHESTS_MAX, PuzzleKind, REGISTER_BOXES, RegisterBox, RegisterReward,
    Schedule, Solution, ZonePick,
};
use rb_sim_content::ids::Kind;
use rb_sim_content::quests::{Giver, MAX_PUZZLE_ELEMENTS, Repeat};
use rb_sim_content::seasons::{LADDER_REWARD_TOP_MAX, SEASON_GOALS_MAX};
use rb_sim_content::world::{CounterReset, FlagScope};

use super::Ctx;

pub(super) fn events(cx: &mut Ctx) {
    let db = cx.db;
    let mut owner = BTreeMap::new();
    for (i, e) in db.events.rows().iter().enumerate() {
        if let Some(prev) = owner.insert(e.quest.index(), i) {
            let other = db.events.rows()[prev].key.clone();
            cx.err(
                Kind::Event,
                i,
                &e.key,
                format!("shares its quest with `{other}`"),
            );
        }
        let mut seen_zones = BTreeSet::new();
        for p in e.places() {
            if !seen_zones.insert(p.zone.index()) {
                cx.err(Kind::Event, i, &e.key, "lists the same zone twice");
            }
            if db
                .areas
                .get(p.area.index())
                .is_some_and(|a| a.zone != p.zone)
            {
                cx.err(Kind::Event, i, &e.key, "its area is in another zone");
            }
        }
        if e.zone_pick == ZonePick::ByHour && e.zones.is_empty() {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "`by_hour` needs at least one extra entry in `zones`",
            );
        }
        if let Some(inst) = e.instance {
            if inst.theme > 1 || !(1..=20).contains(&inst.max_players) {
                cx.err(
                    Kind::Event,
                    i,
                    &e.key,
                    "`instance` needs theme 0..=1 and max_players 1..=20",
                );
            }
            let clocked = matches!(
                e.schedule,
                Schedule::Every { .. } | Schedule::Daily { .. } | Schedule::Weekly { .. }
            );
            if !clocked || !(1..=1800).contains(&e.gate_s) || !e.zones.is_empty() {
                cx.err(
                    Kind::Event,
                    i,
                    &e.key,
                    "an instanced event needs an `every`, `daily` or `weekly` schedule, `gate_s` 1..=1800 and one zone",
                );
            }
            // An instance saves no zone state, so a world flag set there would be lost.
            if e.success_flag.is_some() {
                cx.err(
                    Kind::Event,
                    i,
                    &e.key,
                    "an instanced event cannot have a `success_flag`",
                );
            }
        }
        if e.gate_s > 0 && e.instance.is_none() {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "`gate_s` is only for instanced events",
            );
        }
        if e.duration_s == 0 || e.tiers.is_empty() {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "needs a duration and at least one score tier",
            );
        }
        if let Schedule::Counter { counter, at } = e.schedule
            && (at == 0
                || db
                    .counters
                    .get(counter.index())
                    .is_some_and(|c| c.scope != FlagScope::World))
        {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "a `counter` schedule needs a world counter and `at` ≥ 1",
            );
        }
        if !e.tiers.windows(2).all(|w| w[0].min <= w[1].min) {
            cx.err(Kind::Event, i, &e.key, "score tiers rise by `min`");
        }
        if e.tiers
            .iter()
            .any(|t| !(0.0..=5.0).contains(&t.time_left_mul))
        {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "a score tier's `time_left_mul` is 0..=5",
            );
        }
        if db
            .quests
            .get(e.quest.index())
            .is_some_and(|q| !matches!(q.giver, Giver::Event(g) if g.index() == i))
        {
            cx.err(
                Kind::Event,
                i,
                &e.key,
                "its quest's giver is `{ \"event\": <this event> }`",
            );
        }
    }
}

/// The ink flood (mmo.md §14.11). Two floods never run at once, so a flood's start minute names
/// it (the saved ink purse is keyed by it).
pub(super) fn ink_flood(cx: &mut Ctx) {
    let db = cx.db;
    let r = &db.ink_flood;
    if r.floods.is_empty() {
        return;
    }
    let mut bad = |what: &str| cx.errs.push(format!("content/ink_flood.json: {what}"));
    let d = &r.density;
    let c = &r.chests;
    if r.duration_s < 60 || r.warn_min == 0 {
        bad("`duration_s` is at least 60 and `warn_min` at least 1");
    }
    if !(1.0..=2.0).contains(&d.ambient_cap_mul)
        || d.ambient_pack_add > 4
        || d.spot_pack_add > 4
        || d.spot_extra_packs > 4
        || !(0.0..=0.5).contains(&d.elite_chance)
    {
        bad("a `density` value is out of range");
    }
    if r.ink.normal == 0 || r.ink.elite < r.ink.normal || r.ink.boss < r.ink.elite {
        bad("`ink` pays at least 1, and no rank less than the one below it");
    }
    if !(1..=INK_CHESTS_MAX).contains(&usize::from(c.count))
        || c.cost == 0
        || !(1.0..=8.0).contains(&c.range)
        || !(c.gap >= 0.0 && c.gap <= 200.0)
        || c.legendary_chance < 0.0
        || c.rare_chance < 0.0
        || c.legendary_chance + c.rare_chance > 1.0
    {
        bad("a `chests` value is out of range");
    }
    let mut period = None;
    let mut zones = Vec::new();
    let mut offsets = Vec::new();
    for f in &r.floods {
        match f.schedule {
            Schedule::Every { minutes, offset }
                if minutes > 0 && 1440 % minutes == 0 && offset < minutes =>
            {
                if period.is_some_and(|p| p != minutes) {
                    bad("every flood has the same `minutes`");
                }
                period = Some(minutes);
                offsets.push(u32::from(offset));
            }
            _ => bad("a schedule is `every`, `minutes` divides a day and `offset` is below it"),
        }
        if f.zones.is_empty() {
            bad("a flood names at least one zone");
        }
        for &z in &f.zones {
            let open = db
                .zones
                .get(z.index())
                .is_some_and(|d| d.pvp != PvpPolicy::Safe);
            let spots = db.spots.rows().iter().any(|s| s.zone == z);
            if !open || !spots || zones.contains(&z) {
                bad("a zone floods in one band only, is not `safe` and has training spots");
            }
            zones.push(z);
        }
    }
    if let Some(p) = period {
        let p = u32::from(p);
        let minutes = r.duration_s.div_ceil(60);
        offsets.sort_unstable();
        let overlap = (0..offsets.len()).any(|i| {
            let next = offsets.get(i + 1).copied().unwrap_or(offsets[0] + p);
            next - offsets[i] < minutes
        });
        if overlap {
            bad("two floods would run at once: space the offsets by `duration_s`");
        }
        if u32::from(r.warn_min) >= p {
            bad("`warn_min` is below the schedule's `minutes`");
        }
    }
}

/// Daily golden hour (mmo.md §14.12): daily schedule, duration, XP multiplier and world-boss
/// appearances inside the hour in open normal-PK zones reachable from level 10.
pub(super) fn golden_hour(cx: &mut Ctx) {
    let db = cx.db;
    let r = &db.golden_hour;
    if r.duration_s == 0 && r.bosses.is_empty() {
        return;
    }
    let mut bad = |what: &str| cx.errs.push(format!("content/golden_hour.json: {what}"));
    let start_min = match r.schedule {
        Schedule::Daily { at } if at < 1440 => Some(u32::from(at)),
        _ => {
            bad("`schedule` must be `daily` with `at` in 0..1440");
            None
        }
    };
    if !(60..86_400).contains(&r.duration_s) {
        bad("`duration_s` must be between 60 and 86399");
    }
    if !(1..=60).contains(&r.warn_min) {
        bad("`warn_min` must be between 1 and 60");
    }
    if !r.xp_mul.is_finite() || !(r.xp_mul > 1.0 && r.xp_mul <= 5.0) {
        bad("`xp_mul` must be finite and in (1.0, 5.0]");
    }
    let dur_min = r.duration_s / 60;
    let mut seen = Vec::new();
    for b in &r.bosses {
        let Some(ev) = db.events.get(b.event.index()) else {
            bad("a boss `event` does not exist");
            continue;
        };
        if ev.instance.is_some() {
            bad("a boss `event` must be in an open zone, not an instance");
        }
        let zone_ok = db
            .zones
            .get(ev.zone.index())
            .is_some_and(|z| z.pvp == PvpPolicy::Normal && z.min_level <= 10);
        let pvp_ok = ev.pvp.is_none_or(|p| p == PvpPolicy::Normal);
        if !zone_ok || !pvp_ok {
            bad("a boss `event` must be in a normal-PK zone reachable from level 10");
        }
        match b.schedule {
            Schedule::Daily { at } if at < 1440 => {
                if let Some(s) = start_min {
                    let offset = (u32::from(at) + 1440 - s) % 1440;
                    if offset >= dur_min {
                        bad("a boss `schedule` must fall inside the golden hour window");
                    }
                }
                let key = (b.event.0, at);
                if seen.contains(&key) {
                    bad("duplicate boss schedule for the same event and minute");
                }
                seen.push(key);
            }
            _ => bad("a boss `schedule` must be `daily` with `at` in 0..1440"),
        }
    }
}

pub(super) fn bounties(cx: &mut Ctx) {
    let db = cx.db;
    for (i, b) in db.bounties.rows().iter().enumerate() {
        let empty = match &b.target {
            BountyTarget::Monsters { pool, pick } => {
                pool.is_empty() || pick.width == 0 || usize::from(pick.back) >= pool.len()
            }
            BountyTarget::Materials { pool, pick } => {
                pool.is_empty() || pick.width == 0 || usize::from(pick.back) >= pool.len()
            }
            BountyTarget::Sites(s) => s.radius <= 0.0,
        };
        if empty {
            cx.err(
                Kind::Bounty,
                i,
                &b.key,
                "the target pool is empty (or `back` ≥ its size, or `width` 0)",
            );
        }
        if !(0.0..=db.progression.quest_xp_k).contains(&b.xp_pct) {
            cx.err(
                Kind::Bounty,
                i,
                &b.key,
                format!("xp_pct {} is not in 0..=quest_xp_k", b.xp_pct),
            );
        }
    }
    if db.board.iter().any(|s| s.rotate.is_empty()) {
        cx.errs
            .push("content/board.json: every slot rotates at least one bounty".to_owned());
    }
}

pub(super) fn puzzles(cx: &mut Ctx) {
    let db = cx.db;
    for (i, p) in db.puzzles.rows().iter().enumerate() {
        let n = p.elements.len();
        let ok = match &p.solution {
            Solution::Fixed(steps) => {
                !steps.is_empty() && steps.iter().all(|s| usize::from(*s) < n)
            }
            Solution::Seeded { len } => *len > 0 && n > 0,
        };
        let steps = match &p.solution {
            Solution::Fixed(s) => s.len(),
            Solution::Seeded { len } => usize::from(*len),
        };
        if n == 0 || n > MAX_PUZZLE_ELEMENTS || steps > MAX_PUZZLE_ELEMENTS || !ok {
            cx.err(
                Kind::Puzzle,
                i,
                &p.key,
                format!(
                    "1..={MAX_PUZZLE_ELEMENTS} elements, and a solution of at most \
                     {MAX_PUZZLE_ELEMENTS} element indexes"
                ),
            );
        }
        if p.kind == PuzzleKind::Match && matches!(&p.solution, Solution::Fixed(s) if s.len() != n)
        {
            cx.err(
                Kind::Puzzle,
                i,
                &p.key,
                "a fixed `match` answer names one state per element",
            );
        }
        if p.kind == PuzzleKind::Quiz {
            if p.bell_s == 0 || !matches!(p.solution, Solution::Fixed(_)) {
                cx.err(
                    Kind::Puzzle,
                    i,
                    &p.key,
                    "a quiz has a `bell_s` and a fixed answer per question",
                );
            }
            for q in 0..steps {
                let k = format!("puzzle.{}.q.{q}", p.key);
                if !cx.loaded.text.contains_key(&k) {
                    cx.err(
                        Kind::Puzzle,
                        i,
                        &p.key,
                        format!("text key `{k}` is missing"),
                    );
                }
            }
        } else if p.bell_s != 0 {
            cx.err(Kind::Puzzle, i, &p.key, "only a quiz has a `bell_s`");
        }
    }
}

pub(super) fn daily_pools(cx: &mut Ctx) {
    let db = cx.db;
    for (i, p) in db.daily_pools.rows().iter().enumerate() {
        if !matches!(p.period, Repeat::Daily | Repeat::Weekly) {
            cx.err(Kind::DailyPool, i, &p.key, "period is daily or weekly");
        }
        if p.pick == 0 || usize::from(p.pick) > p.quests.len() {
            cx.err(Kind::DailyPool, i, &p.key, "pick is 1..=the pool size");
        }
        for q in &p.quests {
            if db
                .quests
                .get(q.index())
                .is_some_and(|d| d.repeat != p.period)
            {
                let k = db.quests.rows()[q.index()].key.clone();
                cx.err(
                    Kind::DailyPool,
                    i,
                    &p.key,
                    format!("quest `{k}` repeats on another period"),
                );
            }
        }
    }
}

/// `YYYY-MM-DDTHH:MM:SSZ` with a real month, day and time: such strings sort as their times.
fn utc_time(t: &str) -> bool {
    let b = t.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<u32> {
        t.get(r)
            .filter(|d| d.bytes().all(|c| c.is_ascii_digit()))?
            .parse()
            .ok()
    };
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return false;
    }
    matches!(
        (num(0..4), num(5..7), num(8..10), num(11..13), num(14..16), num(17..19)),
        (Some(y), Some(m), Some(d), Some(h), Some(mi), Some(s))
            if (2000..=2999).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d)
                && h < 24 && mi < 60 && s < 60
    )
}

/// Seasons (§14.5, P26): numbered 1, 2, … in row order, in time order without overlap, goals
/// unique and rewarded, ladder rewards one per board.
pub(super) fn seasons(cx: &mut Ctx) {
    let db = cx.db;
    let mut last_end: Option<&str> = None;
    for (i, s) in db.seasons.rows().iter().enumerate() {
        if usize::from(s.number) != i + 1 {
            cx.err(
                Kind::Season,
                i,
                &s.key,
                "`number` is the row's position plus one",
            );
        }
        if !utc_time(&s.starts) || !utc_time(&s.ends) {
            cx.err(
                Kind::Season,
                i,
                &s.key,
                "`starts` and `ends` are YYYY-MM-DDTHH:MM:SSZ",
            );
        } else if s.starts >= s.ends {
            cx.err(Kind::Season, i, &s.key, "`starts` is before `ends`");
        } else if last_end.is_some_and(|e| s.starts.as_str() < e) {
            cx.err(Kind::Season, i, &s.key, "seasons overlap");
        }
        last_end = Some(&s.ends);
        if s.journey.len() > SEASON_GOALS_MAX {
            cx.err(
                Kind::Season,
                i,
                &s.key,
                format!("at most {SEASON_GOALS_MAX} journey goals"),
            );
        }
        let mut goals = BTreeSet::new();
        for g in &s.journey {
            let key_ok = g.id.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && g.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !key_ok || !goals.insert(g.id.as_str()) {
                cx.err(
                    Kind::Season,
                    i,
                    &s.key,
                    format!("journey goal `{}`: a unique key", g.id),
                );
            }
            if g.gold == 0 && g.title.is_none() {
                cx.err(
                    Kind::Season,
                    i,
                    &s.key,
                    format!("journey goal `{}` has no reward", g.id),
                );
            }
        }
        let mut boards = BTreeSet::new();
        for l in &s.ladder {
            if !boards.insert(format!("{:?}", l.board)) {
                cx.err(Kind::Season, i, &s.key, "one ladder reward per board");
            }
            if let Some(item) = l.item
                && !db
                    .item_bases
                    .get(item.index())
                    .is_some_and(|b| b.kind == ItemKind::Mount)
            {
                cx.err(Kind::Season, i, &s.key, "a ladder `item` is a mount base");
            }
            if !(1..=LADDER_REWARD_TOP_MAX).contains(&l.top) {
                cx.err(
                    Kind::Season,
                    i,
                    &s.key,
                    format!("ladder `top` is 1..={LADDER_REWARD_TOP_MAX}"),
                );
            }
        }
    }
}

pub(super) fn register(cx: &mut Ctx) {
    let db = cx.db;
    let r = &db.register;
    let mut err = |msg: String| cx.errs.push(format!("content/register.json: {msg}"));
    if r.active_seconds == 0 || r.active_seconds > 3600 {
        err("`active_seconds` must be in 1..=3600".into());
    }
    if r.grace_seconds == 0 || r.grace_seconds > 300 {
        err("`grace_seconds` must be in 1..=300".into());
    }
    let check_counter = |id: Option<rb_sim_content::ids::CounterId>,
                         field: &str,
                         reset: CounterReset,
                         min_max: u16,
                         errs: &mut Vec<String>| {
        let Some(c) = id.and_then(|id| db.counters.get(id.index())) else {
            errs.push(format!("content/register.json: `{field}` is not a counter"));
            return;
        };
        if c.scope != FlagScope::Character {
            errs.push(format!(
                "content/register.json: `{field}` counter `{}` must have character scope",
                c.key
            ));
        }
        if c.reset != reset {
            errs.push(format!(
                "content/register.json: `{field}` counter `{}` has wrong reset",
                c.key
            ));
        }
        if c.max < min_max {
            errs.push(format!(
                "content/register.json: `{field}` counter `{}` max {} < {min_max}",
                c.key, c.max
            ));
        }
    };
    check_counter(
        r.present_counter,
        "present_counter",
        CounterReset::Daily,
        1,
        &mut cx.errs,
    );
    check_counter(
        r.box_counter,
        "box_counter",
        CounterReset::Never,
        REGISTER_BOXES as u16,
        &mut cx.errs,
    );
    check_counter(
        r.active_counter,
        "active_counter",
        CounterReset::Daily,
        r.active_seconds.max(1),
        &mut cx.errs,
    );
    let check_sheet = |name: &str, boxes: &[RegisterBox], errs: &mut Vec<String>| {
        if boxes.len() != REGISTER_BOXES {
            errs.push(format!(
                "content/register.json: `{name}` must have {REGISTER_BOXES} boxes, found {}",
                boxes.len()
            ));
        }
        for (i, b) in boxes.iter().enumerate() {
            let day = i + 1;
            if b.rewards.is_empty() {
                errs.push(format!(
                    "content/register.json: `{name}` box {day} has no rewards"
                ));
            }
            for rw in &b.rewards {
                match rw {
                    RegisterReward::Gold { amount, .. } => {
                        if *amount == 0 {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: gold amount must be > 0"
                            ));
                        }
                    }
                    RegisterReward::Material {
                        count,
                        at_level,
                        high_material,
                        high_count,
                        ..
                    } => {
                        if *count == 0 {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: material count must be > 0"
                            ));
                        }
                        let any_high =
                            at_level.is_some() || high_material.is_some() || high_count.is_some();
                        let all_high =
                            at_level.is_some() && high_material.is_some() && high_count.is_some();
                        if any_high && !all_high {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: `at_level`, `high_material`, and `high_count` must all be set together"
                            ));
                        }
                        if high_count == &Some(0) {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: `high_count` must be > 0"
                            ));
                        }
                    }
                    RegisterReward::Gem { grade, count } => {
                        if *count == 0 {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: gem count must be > 0"
                            ));
                        }
                        if !db.gems.rows().iter().any(|g| g.grade == *grade) {
                            errs.push(format!(
                                "content/register.json: `{name}` box {day}: no gem of grade {grade}"
                            ));
                        }
                    }
                    RegisterReward::Roll { .. }
                    | RegisterReward::Boon(_)
                    | RegisterReward::Title(_) => {}
                }
            }
        }
    };
    check_sheet("first_sheet", &r.first_sheet, &mut cx.errs);
    check_sheet("repeat_sheet", &r.repeat_sheet, &mut cx.errs);
    if let Some(last) = r.first_sheet.last()
        && !last
            .rewards
            .iter()
            .any(|rw| matches!(rw, RegisterReward::Title(_)))
    {
        cx.errs
            .push("content/register.json: `first_sheet` box 28 must grant a title".into());
    }
}

#[cfg(test)]
mod golden_hour_tests {
    use std::path::Path;

    use rb_sim_content::events::{GoldenHourBoss, Schedule};
    use rb_sim_content::ids::EventId;

    use crate::{load, validate};

    fn load_content() -> load::Loaded {
        let root = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content"
        ));
        load::load(root).expect("shipped content loads")
    }

    fn gh_errors(loaded: &load::Loaded) -> Vec<String> {
        validate::validate(loaded)
            .err()
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.starts_with("content/golden_hour.json:"))
            .collect()
    }

    #[test]
    fn golden_hour_validation_accepts_shipped_and_refuses_bad_rows() {
        let base = load_content();
        assert!(
            gh_errors(&base).is_empty(),
            "shipped golden_hour.json must be valid: {:?}",
            gh_errors(&base)
        );

        // Bad multiplier (<= 1.0 or > 5.0 or NaN)
        for bad_mul in [0.0, 1.0, -1.5, 6.0, f32::NAN] {
            let mut l = load_content();
            l.db.golden_hour.xp_mul = bad_mul;
            assert!(
                !gh_errors(&l).is_empty(),
                "expected xp_mul={bad_mul} to be refused"
            );
        }

        // Bad duration (< 60 or >= 86400)
        for bad_dur in [30, 86_400] {
            let mut l = load_content();
            l.db.golden_hour.duration_s = bad_dur;
            assert!(
                !gh_errors(&l).is_empty(),
                "expected duration_s={bad_dur} to be refused"
            );
        }

        // Bad schedule (at >= 1440 or non-Daily)
        let mut l = load_content();
        l.db.golden_hour.schedule = Schedule::Daily { at: 1440 };
        assert!(!gh_errors(&l).is_empty(), "at=1440 must be refused");

        let mut l = load_content();
        l.db.golden_hour.schedule = Schedule::Every {
            minutes: 60,
            offset: 0,
        };
        assert!(
            !gh_errors(&l).is_empty(),
            "non-daily schedule must be refused"
        );

        // Boss outside the golden hour window
        let mut l = load_content();
        l.db.golden_hour.bosses[0].schedule = Schedule::Daily { at: 900 };
        assert!(
            !gh_errors(&l).is_empty(),
            "boss outside golden hour window must be refused"
        );

        // Duplicate boss minute
        let mut l = load_content();
        l.db.golden_hour.bosses[1].schedule = l.db.golden_hour.bosses[0].schedule;
        assert!(
            !gh_errors(&l).is_empty(),
            "duplicate boss schedule must be refused"
        );

        // Safe-PK event refused
        let mut l = load_content();
        let safe_ev =
            l.db.events
                .find("grandmother_blot_event")
                .expect("grandmother_blot_event");
        l.db.golden_hour.bosses = vec![GoldenHourBoss {
            event: EventId(safe_ev as u16),
            schedule: Schedule::Daily { at: 795 },
        }];
        assert!(
            !gh_errors(&l).is_empty(),
            "safe-PK boss event must be refused"
        );
    }

    #[test]
    fn season_ladder_item_must_be_a_mount_base() {
        let base = load_content();
        assert!(
            validate::validate(&base).is_ok(),
            "shipped seasons.json with quillwing must validate"
        );
        let mut bad = load_content();
        let sword =
            rb_sim_content::ids::ItemBaseId(bad.db.item_bases.find("sword").expect("sword") as u16);
        let mut rows = bad.db.seasons.rows().to_vec();
        rows[0].ladder[0].item = Some(sword);
        bad.db.seasons = rb_sim_content::Table::new(rows);
        let errs = validate::validate(&bad).err().unwrap_or_default();
        assert!(
            errs.iter()
                .any(|e| e.contains("a ladder `item` is a mount base")),
            "non-mount ladder item must be refused: {errs:?}"
        );
    }

    #[test]
    fn achievements_validation_refuses_bad_rows() {
        use rb_sim_content::Table;
        use rb_sim_content::world::{
            ACHIEVEMENT_GOLD_MAX, AchievementDef, AchievementGoal, AchievementGoalKind,
        };

        let ach_errors = |l: &load::Loaded| -> Vec<String> {
            validate::validate(l)
                .err()
                .unwrap_or_default()
                .into_iter()
                .filter(|e| e.contains("achievement"))
                .collect()
        };

        let with_row = |row: AchievementDef| -> crate::load::Loaded {
            let mut l = load_content();
            let mut rows = l.db.achievements.rows().to_vec();
            rows.push(row);
            l.db.achievements = Table::new(rows);
            l
        };

        let l = load_content();
        assert!(ach_errors(&l).is_empty(), "shipped achievements are valid");

        // Zero target refused.
        let l = with_row(AchievementDef {
            key: "bad_zero".to_owned(),
            goal: AchievementGoal {
                kind: AchievementGoalKind::Level,
                target: 0,
            },
            title: None,
            gold: 100,
        });
        assert!(!ach_errors(&l).is_empty(), "target=0 must be refused");

        // No reward refused.
        let l = with_row(AchievementDef {
            key: "bad_unrewarded".to_owned(),
            goal: AchievementGoal {
                kind: AchievementGoalKind::Level,
                target: 5,
            },
            title: None,
            gold: 0,
        });
        assert!(!ach_errors(&l).is_empty(), "no reward must be refused");

        // Excessive gold refused.
        let l = with_row(AchievementDef {
            key: "bad_gold".to_owned(),
            goal: AchievementGoal {
                kind: AchievementGoalKind::Level,
                target: 5,
            },
            title: None,
            gold: ACHIEVEMENT_GOLD_MAX + 1,
        });
        assert!(!ach_errors(&l).is_empty(), "excess gold must be refused");
    }
}
