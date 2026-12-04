//! Quest events from the zone's own (`docs/specs/mmo.md` §12.5) and world events (§12.6): the
//! zone runs each `EventDef` of its zone on its schedule; avatars in the area join its quest,
//! the quest's stages are the event's phases (shared by everyone in it), contributions earn
//! score, and the score tiers pay at the end.

use rb_sim_content::endgame::BossRule;
use rb_sim_content::events::{EventDef, Schedule, ScoreOn, Weekday, ZonePick};
use rb_sim_content::ids::EventId;
use rb_sim_content::quests::{Next, Objective, StageMode};

use crate::zone::state::NONE;
use crate::zone::systems::discover::found;
use crate::zone::systems::{flood, golden_hour, stakes, zones};
use crate::zone::world::{MAX_AVATARS, ZoneEventKind, ZoneWorld, event_flags};

use super::log::{AvatarBits, OBJECTIVES, QuestSlot};
use super::{
    EVADED, Ev, FELL, QuestEvent, act, areas, cond, earn_cup, engine, instances, note, now_ms,
    push, quest_code, war,
};

/// A world event of this zone and its run.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EventRun {
    pub event: u16,
    pub quest: u16,
    /// `AreaId` of this event in this zone, or [`NONE`] inside a dedicated event instance.
    pub area: u16,
    pub place_idx: u8,
    pub place_count: u8,
    pub running: bool,
    /// The current phase (its quest's stage).
    pub stage: u8,
    /// Shared progress per objective of the phase.
    pub counters: [u32; OBJECTIVES],
    pub done: u8,
    pub started_ms: u64,
    pub ends_ms: u64,
    /// Avatars in the run.
    pub joined: AvatarBits,
    pub score: [f32; MAX_AVATARS],
    /// The minute it last started (a schedule fires once per minute).
    pub last_start: u64,
    /// Inside an event instance: the minute (unix ms / 60 000) the run starts at, until it has
    /// started once; 0 after that and everywhere else.
    pub opens_min: u32,
}

impl EventRun {
    const fn new(event: u16, quest: u16) -> Self {
        Self {
            event,
            quest,
            area: NONE,
            place_idx: 0,
            place_count: 1,
            running: false,
            stage: 0,
            counters: [0; OBJECTIVES],
            done: 0,
            started_ms: 0,
            ends_ms: 0,
            joined: AvatarBits::new(),
            score: [0.0; MAX_AVATARS],
            last_start: u64::MAX,
            opens_min: 0,
        }
    }

    const fn with_place(event: u16, quest: u16, area: u16, place_idx: u8, place_count: u8) -> Self {
        Self {
            area,
            place_idx,
            place_count,
            ..Self::new(event, quest)
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Zone events → quest events

/// Turns this tick's zone events into quest events (kills, pickups, finds, levels, casts) and
/// scores damage for world events.
pub(crate) fn translate(w: &mut ZoneWorld) {
    let n = w.events.as_slice().len();
    for i in 0..n {
        let e = w.events.as_slice()[i];
        let a = e.actor;
        let avatar = usize::from(a) < w.avatars.used.len();
        match e.kind {
            ZoneEventKind::Kill if avatar => {
                let m = usize::from(e.other);
                let rank = w
                    .monsters
                    .info
                    .get(m)
                    .map_or(0, |inf| crate::zone::world::rank_index(inf.rank));
                // The slot still holds the corpse this tick: its home is where it was spawned.
                let (hx, hz) = w
                    .monsters
                    .ai
                    .get(m)
                    .map_or((f32::NAN, f32::NAN), |ai| (ai.hx, ai.hz));
                push(
                    w,
                    QuestEvent {
                        b: rank as u16,
                        c: e.other,
                        x: e.x,
                        z: e.z,
                        hx,
                        hz,
                        ..QuestEvent::new(Ev::Killed, a, e.value as u16)
                    },
                );
                score_all(w, usize::from(a), ScoreOn::Kill, 1.0);
            }
            ZoneEventKind::Pickup | ZoneEventKind::OpResult if avatar => {
                push(w, QuestEvent::new(Ev::Inventory, a, 0));
            }
            ZoneEventKind::Trade => {
                for s in [e.actor, e.other] {
                    if usize::from(s) < w.avatars.used.len() {
                        push(w, QuestEvent::new(Ev::Inventory, s, 0));
                    }
                }
            }
            ZoneEventKind::Found if avatar => {
                let site = if e.value == found::SITE {
                    w.terrain
                        .sites()
                        .iter()
                        .position(|s| (s.x - e.x).abs() < 0.01 && (s.z - e.z).abs() < 0.01)
                        .map_or(NONE, |s| s as u16)
                } else {
                    NONE
                };
                push(
                    w,
                    QuestEvent {
                        b: site,
                        x: e.x,
                        z: e.z,
                        ..QuestEvent::new(Ev::Discovered, a, e.value as u16)
                    },
                );
            }
            ZoneEventKind::LevelUp if avatar => {
                push(w, QuestEvent::new(Ev::LevelUp, a, e.value as u16));
            }
            ZoneEventKind::MasteryUp if avatar => {
                push(
                    w,
                    QuestEvent {
                        b: 1,
                        ..QuestEvent::new(Ev::LevelUp, a, e.value as u16)
                    },
                );
            }
            ZoneEventKind::SkillCast if avatar => {
                push(w, QuestEvent::new(Ev::Cast, a, e.value as u16));
            }
            ZoneEventKind::Damage
                if avatar
                    && e.flags & event_flags::FROM_MONSTER == 0
                    && e.flags & event_flags::TO_MONSTER != 0 =>
            {
                score_all(w, usize::from(a), ScoreOn::Damage, e.value as f32);
            }
            ZoneEventKind::AvatarDied if avatar => w.quests.fell[usize::from(a)] |= FELL,
            ZoneEventKind::Evade if avatar => w.quests.fell[usize::from(a)] |= EVADED,
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Runs

/// Loads the events of `zone` (including multi-zone events naming `zone`, P23).
pub(crate) fn load(w: &mut ZoneWorld, zone: rb_sim_content::ids::ZoneId) {
    w.quests.runs.clear();
    for (i, e) in w.db.events.rows().iter().enumerate() {
        let count = (1 + e.zones.len()).min(255) as u8;
        if let Some((idx, p)) = e.places().enumerate().find(|(_, p)| p.zone == zone)
            && w.quests.runs.len() < w.quests.runs.capacity()
        {
            w.quests.runs.push(EventRun::with_place(
                i as u16,
                e.quest.0,
                p.area.0,
                idx.min(255) as u8,
                count,
            ));
        }
    }
}

/// Loads the one event of a dedicated `ev:<zx>:<zz>:…` room. The run starts on the first
/// scheduler second at or after minute `opens_min`, and happens once. (The room builds the world
/// before it has set the clock, so nothing may start here.)
pub(crate) fn load_instance(w: &mut ZoneWorld, e: EventId, opens_min: u32) {
    w.quests.runs.clear();
    if let Some(d) = w.db.events.get(e.index())
        && w.quests.runs.len() < w.quests.runs.capacity()
    {
        w.quests.runs.push(EventRun {
            opens_min: opens_min.max(1),
            ..EventRun::new(e.0, d.quest.0)
        });
    }
}

#[inline]
fn def(w: &ZoneWorld, r: usize) -> Option<&'static EventDef> {
    w.db.events.get(usize::from(w.quests.runs.get(r)?.event))
}

#[inline]
fn is_overworld_portal(w: &ZoneWorld, d: &EventDef) -> bool {
    d.instance.is_some() && w.quests.event_instance.is_none()
}

#[inline]
fn inside_run_area(w: &ZoneWorld, a: usize, run: &EventRun) -> bool {
    if run.area == NONE {
        true
    } else {
        areas::inside(w, a, run.area)
    }
}

/// Adds score to avatar `a` in every running event it joined, by each rule on `on`.
fn score_all(w: &mut ZoneWorld, a: usize, on: ScoreOn, units: f32) {
    for r in 0..w.quests.runs.len() {
        if w.quests.runs[r].running && w.quests.runs[r].joined.has(a) {
            score(w, r, a, on, units);
        }
    }
}

/// Adds the points of `units` of `on` to avatar `a` in run `r`; `contribute` objectives count
/// every point anyone earns.
pub(crate) fn score(w: &mut ZoneWorld, r: usize, a: usize, on: ScoreOn, units: f32) {
    let Some(d) = def(w, r) else {
        return;
    };
    let pts: f32 = d
        .scoring
        .iter()
        .filter(|s| s.on == on)
        .map(|s| s.points * units)
        .sum();
    if pts <= 0.0 || a >= MAX_AVATARS {
        return;
    }
    w.quests.runs[r].score[a] += pts;
    let e = QuestEvent {
        amount: pts.max(0.0) as u32,
        c: r as u16,
        ..QuestEvent::new(Ev::EventScore, NONE, w.quests.runs[r].event)
    };
    push(w, e);
}

/// Starts event `e` if it is one of this zone's and not running. An instanced event has no run
/// in the overworld (only its gate), so it cannot be started there.
pub(crate) fn start(w: &mut ZoneWorld, e: EventId) -> bool {
    let Some(r) = w.quests.runs.iter().position(|r| r.event == e.0) else {
        return false;
    };
    if w.quests.runs[r].running {
        return false;
    }
    let Some(d) = def(w, r) else {
        return false;
    };
    if is_overworld_portal(w, d) {
        return false;
    }
    let now = now_ms(w);
    begin(w, r, d, now);
    true
}

/// Starts event `e` for scheduled `minute` if it is one of this zone's, not running, and has not
/// already started on `minute`.
pub(crate) fn start_scheduled(w: &mut ZoneWorld, e: EventId, minute: u64) -> bool {
    let Some(r) = w.quests.runs.iter().position(|r| r.event == e.0) else {
        return false;
    };
    if w.quests.runs[r].running || w.quests.runs[r].last_start == minute {
        return false;
    }
    let Some(d) = def(w, r) else {
        return false;
    };
    if is_overworld_portal(w, d) {
        return false;
    }
    let now = now_ms(w);
    begin(w, r, d, now);
    true
}

/// Starts run `r` as of `started_ms` and enters its first phase.
fn begin(w: &mut ZoneWorld, r: usize, d: &EventDef, started_ms: u64) {
    let run = &mut w.quests.runs[r];
    let (event, quest, area, place_idx, place_count) = (
        run.event,
        run.quest,
        run.area,
        run.place_idx,
        run.place_count,
    );
    *run = EventRun {
        running: true,
        started_ms,
        ends_ms: started_ms + u64::from(d.duration_s) * 1000,
        last_start: started_ms / 60_000,
        ..EventRun::with_place(event, quest, area, place_idx, place_count)
    };
    note(w, NONE, quest_code::EVENT_START, event, 0, 0);
    if d.war.is_some() {
        war::begin(
            w,
            r,
            started_ms,
            started_ms + u64::from(d.duration_s) * 1000,
        );
    }
    enter(w, r, 0);
}

fn enter(w: &mut ZoneWorld, r: usize, stage: u8) {
    let quest = w.quests.runs[r].quest;
    let Some(q) = engine::def(w, quest) else {
        return;
    };
    let Some(st) = q.stages.get(usize::from(stage)) else {
        return;
    };
    {
        let run = &mut w.quests.runs[r];
        run.stage = stage;
        run.counters = [0; OBJECTIVES];
        run.done = 0;
    }
    instances::end_run(w, r);
    act::run(w, NONE, quest, None, &st.on_enter);
    for o in 0..st.objectives.len().min(OBJECTIVES) {
        if matches!(
            st.objectives[o].kind,
            Objective::Defend { .. } | Objective::Puzzle(_)
        ) {
            instances::start_for_run(w, r, quest, stage, o);
        }
    }
    mirror(w, r);
}

/// Copies the run's phase and progress into its members' slots (the journal shows them).
fn mirror(w: &mut ZoneWorld, r: usize) {
    let run = w.quests.runs[r];
    for a in 0..w.avatars.used.len() {
        if !run.joined.has(a) || !w.avatars.used[a] {
            continue;
        }
        let Some(s) = w.quests.logs[a].slot_of(run.quest) else {
            continue;
        };
        let mut counters = [0u16; OBJECTIVES];
        for (c, v) in counters.iter_mut().zip(run.counters) {
            *c = v.min(u32::from(u16::MAX)) as u16;
        }
        let l = &mut w.quests.logs[a];
        let sl = &mut l.slots[s];
        if sl.stage != run.stage || sl.counters != counters || sl.done != run.done {
            sl.stage = run.stage;
            sl.counters = counters;
            sl.done = run.done;
            l.version = l.version.wrapping_add(1);
        }
    }
}

/// Ends run `r`: tiers pay by score and rank (plus `time_left_mul`), members' slots free, the
/// flag is set on success.
fn end(w: &mut ZoneWorld, r: usize, success: bool) {
    let Some(d) = def(w, r) else {
        return;
    };
    let run = w.quests.runs[r];
    let now = now_ms(w);
    let dur_ms = run.ends_ms.saturating_sub(run.started_ms);
    let left_frac = if success && dur_ms > 0 && run.ends_ms > now {
        (run.ends_ms - now) as f64 / dur_ms as f64
    } else {
        0.0
    };
    let (level, kind) =
        engine::def(w, run.quest).map_or((1, 0), |q| (q.level, engine::kind_index(q.kind) as u16));
    for a in 0..w.avatars.used.len() {
        if !run.joined.has(a) || !w.avatars.used[a] {
            continue;
        }
        let mine = run.score[a];
        let rank = 1
            + (0..MAX_AVATARS)
                .filter(|b| *b != a && run.joined.has(*b) && run.score[*b] > mine)
                .count() as u16;
        let tier = d
            .tiers
            .iter()
            .rev()
            .find(|t| mine >= t.min as f32 && t.rank_le.is_none_or(|n| rank <= n));
        if let Some(t) = tier {
            let mul_pct = if success && t.time_left_mul > 0.0 {
                (100.0 + f64::from(t.time_left_mul) * left_frac * 100.0).round() as u64
            } else {
                100
            };
            // World events come back: their xp falls by level band like every repeatable's.
            let xp_mul = w.db.progression.repeat_xp_mul(w.avatars.sheet[a].level);
            for rw in &t.rewards {
                act::reward_scaled(w, a, rw, level, 0, mul_pct, xp_mul);
            }
        }
        // An event counts as done (`quests_done`) for a member who earned a tier or saw it
        // succeed.
        if success || tier.is_some() {
            push(w, QuestEvent::new(Ev::QuestDone, a as u16, kind));
        }
        if tier.is_some() {
            let pts = w.db.progression.cup.event;
            earn_cup(w, a, pts);
        }
        if let Some(s) = w.quests.logs[a].slot_of(run.quest) {
            let l = &mut w.quests.logs[a];
            l.slots[s] = QuestSlot::EMPTY;
            l.version = l.version.wrapping_add(1);
        }
        // A war always ends at its time: that is its normal end, not a failure.
        let code = if success || d.war.is_some() {
            quest_code::DONE
        } else {
            quest_code::FAILED
        };
        note(
            w,
            a as u16,
            code,
            run.quest,
            u16::from(run.stage),
            mine as u32,
        );
    }
    if success && let Some(f) = d.success_flag {
        w.quests.world_flags.set(f.index());
        w.quests.world_version = w.quests.world_version.wrapping_add(1);
    }
    war::end(w, r);
    instances::end_run(w, r);
    act::despawn_quest(w, NONE, run.quest);
    let ev = run.event;
    w.quests.runs[r] = EventRun {
        last_start: run.last_start,
        ..EventRun::with_place(ev, run.quest, run.area, run.place_idx, run.place_count)
    };
    w.quests.listen_dirty = true;
    note(w, NONE, quest_code::EVENT_END, ev, 0, u32::from(success));
}

fn stage_done(mode: StageMode, done: u8, n: usize) -> bool {
    let all = ((1u16 << n) - 1) as u8;
    match mode {
        StageMode::All | StageMode::InOrder => done & all == all,
        StageMode::Any => done & all != 0,
    }
}

/// The quest events `from..to` move the running events' shared objectives.
pub(crate) fn run(w: &mut ZoneWorld, from: usize, to: usize) {
    for r in 0..w.quests.runs.len() {
        if !w.quests.runs[r].running {
            continue;
        }
        let run = w.quests.runs[r];
        let Some(q) = engine::def(w, run.quest) else {
            continue;
        };
        let Some(st) = q.stages.get(usize::from(run.stage)) else {
            continue;
        };
        for i in from..to {
            let e = w.quests.events[i];
            let a = usize::from(e.subject);
            // Score another system reports (a capture, a delivery) for one member.
            if e.kind == Ev::EventScore
                && e.subject != NONE
                && e.a == run.event
                && a < MAX_AVATARS
                && run.joined.has(a)
            {
                w.quests.runs[r].score[a] += e.amount as f32;
                push(
                    w,
                    QuestEvent {
                        c: r as u16,
                        amount: e.amount,
                        ..QuestEvent::new(Ev::EventScore, NONE, run.event)
                    },
                );
                continue;
            }
            let mine = if e.subject == NONE {
                // Instance events and score name their run.
                e.c == r as u16
            } else {
                a < w.avatars.used.len() && run.joined.has(a)
            };
            if !mine {
                continue;
            }
            if e.kind == Ev::PvpKill && e.subject != NONE {
                if def(w, r).is_some_and(|d| d.war.is_some()) {
                    // War kills score for the house too, once per victim per window; each one
                    // that counts is cup points (§11.4).
                    if war::kill(w, a, usize::from(e.a)) {
                        let pts = w.db.progression.cup.war_kill;
                        earn_cup(w, a, pts);
                    }
                } else {
                    score(w, r, a, ScoreOn::PlayerKill, 1.0);
                }
            }
            for (o, obj) in st.objectives.iter().enumerate().take(OBJECTIVES) {
                let cur = w.quests.runs[r];
                if st.mode == StageMode::InOrder && cur.done & ((1u8 << o) - 1) != (1u8 << o) - 1 {
                    break;
                }
                let goal = u32::from(engine::target(obj, &super::Fill::NONE));
                let who = if e.subject == NONE { 0 } else { a };
                let progress = match (&obj.kind, e.kind) {
                    // Shared phases: what any member does counts once, for everyone.
                    (Objective::Hold | Objective::Survive, Ev::Second) => None,
                    _ if e.subject == NONE => match (&obj.kind, e.kind) {
                        (Objective::Defend { .. }, Ev::WaveCleared)
                        | (Objective::Puzzle(_), Ev::PuzzleSolved) => (e.a == run.quest
                            || matches!(obj.kind, Objective::Puzzle(p) if p.0 == e.a))
                        .then_some(engine::Progress::Add(1)),
                        (Objective::Contribute { event }, Ev::EventScore) => {
                            let total: f32 = w.quests.runs[r].score.iter().sum();
                            (event.0 == e.a).then_some(engine::Progress::Set(
                                total.clamp(0.0, f32::from(u16::MAX)) as u16,
                            ))
                        }
                        _ => None,
                    },
                    _ => engine::matches(w, who, run.quest, q, obj, &super::Fill::NONE, &e),
                };
                let Some(p) = progress else {
                    continue;
                };
                let v = match p {
                    engine::Progress::Add(n) => (cur.counters[o] + n).min(goal),
                    engine::Progress::Set(n) => u32::from(n).min(goal),
                };
                if e.subject != NONE && v > cur.counters[o] {
                    match &obj.kind {
                        Objective::Deliver { item, .. } => {
                            act::take(w, a, *item, u32::from(obj.count));
                            score(w, r, a, ScoreOn::Deliver, 1.0);
                        }
                        Objective::Carry { cargo, .. } => {
                            act::take(w, a, *cargo, 1);
                            score(w, r, a, ScoreOn::Deliver, 1.0);
                        }
                        _ => {}
                    }
                    score(w, r, a, ScoreOn::Objective, 1.0);
                }
                // A puzzle or a wave is solved by the run: every member earns it.
                if e.subject == NONE
                    && v > cur.counters[o]
                    && matches!(obj.kind, Objective::Puzzle(_) | Objective::Defend { .. })
                {
                    for b in 0..w.avatars.used.len() {
                        if w.avatars.used[b] && cur.joined.has(b) {
                            score(w, r, b, ScoreOn::Objective, 1.0);
                        }
                    }
                }
                let run = &mut w.quests.runs[r];
                run.counters[o] = run.counters[o].max(v);
                if run.counters[o] >= goal {
                    run.done |= 1 << o;
                }
            }
        }
        advance(w, r);
    }
}

fn advance(w: &mut ZoneWorld, r: usize) {
    let run = w.quests.runs[r];
    // A war has one phase and ends at its time, whatever the score.
    if def(w, r).is_some_and(|d| d.war.is_some()) {
        mirror(w, r);
        return;
    }
    let Some(q) = engine::def(w, run.quest) else {
        return;
    };
    let Some(st) = q.stages.get(usize::from(run.stage)) else {
        return;
    };
    if !stage_done(st.mode, run.done, st.objectives.len().min(OBJECTIVES)) {
        mirror(w, r);
        return;
    }
    act::run(w, NONE, run.quest, None, &st.on_complete);
    match &st.next {
        Next::Stage(n) => enter(w, r, n.0),
        Next::ByChoice(b) => match b.first() {
            Some(b) => enter(w, r, b.stage.0),
            None => end(w, r, true),
        },
        Next::Done => end(w, r, true),
    }
}

pub(crate) fn minute_due(schedule: Schedule, minute: u64) -> bool {
    let m = (minute % 1440) as u16;
    match schedule {
        Schedule::Every { minutes, offset } => {
            minutes > 0 && m >= offset && (m - offset).is_multiple_of(minutes)
        }
        Schedule::Daily { at } => m == at,
        Schedule::Weekly { day, at } => {
            let wd = ((minute / 1440 + 3) % 7) as usize;
            Weekday::ALL.get(wd) == Some(&day) && m == at
        }
        _ => false,
    }
}

fn zone_active_for_minute(d: &EventDef, run: &EventRun, minute: u64) -> bool {
    match d.zone_pick {
        ZonePick::All => true,
        ZonePick::ByHour => {
            let n = u64::from(run.place_count.max(1));
            (minute / 60) % n == u64::from(run.place_idx)
        }
    }
}

/// A world boss's warning (§14.4): `warn_min` before a scheduled start of its event here.
fn warn_boss(w: &mut ZoneWorld, d: &EventDef, run: &EventRun, minute: u64) {
    let db = w.db;
    for (row, boss) in db.bosses.rows().iter().enumerate() {
        let BossRule::World {
            event, warn_min, ..
        } = boss.rule
        else {
            continue;
        };
        let starts = minute + u64::from(warn_min);
        if event.0 == run.event
            && minute_due(d.schedule, starts)
            && zone_active_for_minute(d, run, starts)
        {
            note(
                w,
                NONE,
                quest_code::BOSS_WARN,
                run.quest,
                row as u16,
                u32::from(warn_min),
            );
        }
    }
}

/// When `d` is an instanced event, returns the upcoming scheduled minute whose gate window
/// (`gate_s` before the start) is open, if any: the gate closes at the start (events.md E8).
fn gate_bucket(d: &EventDef, run: &EventRun, now_ms: u64) -> Option<u32> {
    if d.gate_s == 0 {
        return None;
    }
    let minute = now_ms / 60_000;
    let horizon_ms = now_ms.saturating_add(u64::from(d.gate_s.min(1800)) * 1000);
    let max_m = horizon_ms / 60_000;
    for m in (minute + 1)..=max_m {
        if m * 60_000 <= horizon_ms
            && minute_due(d.schedule, m)
            && zone_active_for_minute(d, run, m)
        {
            return Some(m as u32);
        }
    }
    None
}

/// Transfers qualifying avatars standing in the overworld portal area into the event instance.
fn portal_second(w: &mut ZoneWorld, r: usize, d: &'static EventDef, bucket: u32) {
    let Some(inst) = d.instance else {
        return;
    };
    let run = w.quests.runs[r];
    let Some(q) = engine::def(w, run.quest) else {
        return;
    };
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        if w.avatars.life[a].dead
            || !inside_run_area(w, a, &run)
            || w.quests.logs[a].free_slot().is_none()
            || !cond::eval(w, a, &d.requires, None)
            || !cond::eval(w, a, &q.requires, None)
        {
            zones::leave_gate(w, a, r as u16);
            continue;
        }
        // Only an avatar that stands still in the gate goes in: one walking past, or stopping
        // to talk to an NPC nearby, is told and can step out (§12.6c).
        if zones::wait_in_gate(w, a, r as u16) {
            zones::request_event(w, a, run.event, bucket, inst.theme, inst.max_players);
        }
    }
}

/// The gate of run `r` is shut: nobody waits in it any more.
fn shut_gate(w: &mut ZoneWorld, r: usize) {
    for a in 0..w.avatars.used.len() {
        if w.avatars.used[a] {
            zones::leave_gate(w, a, r as u16);
        }
    }
}

/// Once a second: the schedule, the end of time, joins, and the seconds of hold, survive and
/// defend phases.
pub(crate) fn schedule(w: &mut ZoneWorld) {
    let now = now_ms(w);
    let minute = now / 60_000;
    let new_minute = minute != w.quests.minute;
    w.quests.minute = minute;
    let hour = stakes::world_hour(now) as u8;
    let new_hour = hour != w.quests.hour;
    w.quests.hour = hour;
    let in_event_instance = w.quests.event_instance.is_some();
    flood::schedule(w, now, new_minute);
    golden_hour::schedule(w, now, new_minute);
    for r in 0..w.quests.runs.len() {
        let Some(d) = def(w, r) else {
            continue;
        };
        let run = w.quests.runs[r];
        if new_minute && !in_event_instance {
            warn_boss(w, d, &run, minute);
        }
        if is_overworld_portal(w, d) {
            if let Some(bucket) = gate_bucket(d, &run, now) {
                portal_second(w, r, d, bucket);
            } else {
                shut_gate(w, r);
            }
            continue;
        }
        if run.running {
            let late = now >= run.ends_ms;
            let hour_over = !in_event_instance
                && matches!(d.schedule, Schedule::WorldHour { to, .. } if new_hour && hour == to);
            if late || hour_over {
                end(w, r, false);
                if !new_minute || in_event_instance {
                    continue;
                }
            } else {
                second(w, r, d);
                continue;
            }
        }
        let run = w.quests.runs[r];
        if in_event_instance {
            // Its one run, at the scheduled minute; a room built after it is over stays idle.
            let opens_ms = u64::from(run.opens_min) * 60_000;
            if run.opens_min != 0 && now >= opens_ms {
                if now < opens_ms + u64::from(d.duration_s) * 1000 {
                    begin(w, r, d, opens_ms);
                } else {
                    w.quests.runs[r].opens_min = 0;
                }
            }
            continue;
        }
        // A channel made while a war is on takes it up at its scheduled start (§15.7: wars run
        // on every channel of the zone).
        if d.war.is_some() && !matches!(d.schedule, Schedule::Trigger) {
            if new_minute {
                let back = u64::from(d.duration_s.div_ceil(60));
                let due = (minute.saturating_sub(back)..=minute)
                    .rev()
                    .find(|m| minute_due(d.schedule, *m));
                if let Some(m) = due
                    && run.last_start != m
                    && now < m * 60_000 + u64::from(d.duration_s) * 1000
                {
                    begin(w, r, d, m * 60_000);
                }
            }
            continue;
        }
        if !zone_active_for_minute(d, &run, minute) {
            continue;
        }
        let due = match d.schedule {
            Schedule::Every { .. } | Schedule::Daily { .. } | Schedule::Weekly { .. } => {
                new_minute && minute_due(d.schedule, minute)
            }
            Schedule::WorldHour { from, .. } => new_hour && hour == from,
            Schedule::Trigger => false,
            Schedule::Counter { counter, at } => {
                cond::counter(w, 0, counter.index()) >= at
                    && w.db.counters.get(counter.index()).is_some()
            }
        };
        if due && run.last_start != minute {
            if let Schedule::Counter { counter, .. } = d.schedule {
                let c = counter.index();
                if c < w.quests.world_counters.len() {
                    w.quests.world_counters[c] = 0;
                    w.quests.world_version = w.quests.world_version.wrapping_add(1);
                }
            }
            start(w, EventId(run.event));
        }
    }
}

/// A running event's second: joins, and hold, survive and defend time.
fn second(w: &mut ZoneWorld, r: usize, d: &'static EventDef) {
    let run = w.quests.runs[r];
    let Some(q) = engine::def(w, run.quest) else {
        return;
    };
    // Joins: alive in the area, the event's and the quest's conditions hold, a slot free.
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] || w.avatars.life[a].dead || run.joined.has(a) {
            continue;
        }
        if !inside_run_area(w, a, &run)
            || (d.war.is_some() && !war::may_join(w, a))
            || !cond::eval(w, a, &d.requires, None)
            || !cond::eval(w, a, &q.requires, None)
        {
            continue;
        }
        let Some(s) = w.quests.logs[a].free_slot() else {
            continue;
        };
        let l = &mut w.quests.logs[a];
        l.slots[s] = QuestSlot {
            quest: run.quest,
            stage: run.stage,
            started_ms: run.started_ms,
            ..QuestSlot::EMPTY
        };
        l.version = l.version.wrapping_add(1);
        w.quests.runs[r].joined.set(a);
        w.quests.runs[r].score[a] = 0.0;
        if let Some(st0) = q.stages.first() {
            for act in &st0.on_enter {
                match act {
                    rb_sim_content::quests::Action::TakeItem { item, count } => {
                        act::take(w, a, *item, u32::from(*count));
                    }
                    rb_sim_content::quests::Action::CounterAdd { counter, n }
                        if w.db.counters.get(counter.index()).is_some_and(|c| {
                            c.scope != rb_sim_content::world::FlagScope::World
                        }) =>
                    {
                        act::counter_add(w, a as u16, counter.index(), *n);
                    }
                    _ => {}
                }
            }
        }
        note(
            w,
            a as u16,
            quest_code::EVENT_JOIN,
            run.event,
            u16::from(run.stage),
            0,
        );
    }
    let Some(st) = q.stages.get(usize::from(run.stage)) else {
        return;
    };
    if d.war.is_some() {
        war::second(w);
    }
    let total: f32 = w.quests.runs[r].score.iter().sum();
    for (o, obj) in st.objectives.iter().enumerate().take(OBJECTIVES) {
        // A contribute phase counts the score earned so far (phases before it too).
        if let Objective::Contribute { .. } = obj.kind {
            let goal = u32::from(obj.count.max(1));
            let run = &mut w.quests.runs[r];
            run.counters[o] = run.counters[o].max((total.max(0.0) as u32).min(goal));
            if run.counters[o] >= goal {
                run.done |= 1 << o;
            }
            continue;
        }
        let default_area = (run.area != NONE)
            .then_some(rb_sim_content::ids::AreaId(run.area))
            .or(Some(d.area));
        let (area, on) = match obj.kind {
            Objective::Hold => (obj.area, Some(ScoreOn::Capture)),
            Objective::Survive => (obj.area, None),
            Objective::Defend { .. } => (obj.area.or(default_area), Some(ScoreOn::Defend)),
            _ => continue,
        };
        let mut present = false;
        for a in 0..w.avatars.used.len() {
            let in_area = match area {
                Some(ar)
                    if w.quests.area_local.get(ar.index()).copied().unwrap_or(NONE) != NONE =>
                {
                    areas::inside(w, a, ar.0)
                }
                _ => inside_run_area(w, a, &run),
            };
            if w.quests.runs[r].joined.has(a)
                && w.avatars.used[a]
                && !w.avatars.life[a].dead
                && in_area
            {
                present = true;
                if let Some(on) = on {
                    score(w, r, a, on, 1.0);
                }
            }
        }
        if present && matches!(obj.kind, Objective::Hold | Objective::Survive) {
            let goal = u32::from(obj.count.max(1));
            let run = &mut w.quests.runs[r];
            run.counters[o] = (run.counters[o] + 1).min(goal);
            if run.counters[o] >= goal {
                run.done |= 1 << o;
            }
        }
    }
    advance(w, r);
}

/// The avatar left: it leaves every run.
pub(crate) fn forget(w: &mut ZoneWorld, a: usize) {
    for r in &mut w.quests.runs {
        r.joined.clear(a);
        if a < MAX_AVATARS {
            r.score[a] = 0.0;
        }
    }
}
