//! Quest events from the zone's own (`docs/specs/mmo.md` §12.5) and world events (§12.6): the
//! zone runs each `EventDef` of its zone on its schedule; avatars in the area join its quest,
//! the quest's stages are the event's phases (shared by everyone in it), contributions earn
//! score, and the score tiers pay at the end.

use rb_sim_content::events::{EventDef, Schedule, ScoreOn, Weekday};
use rb_sim_content::ids::EventId;
use rb_sim_content::quests::{Next, Objective, StageMode};

use crate::zone::state::NONE;
use crate::zone::systems::discover::found;
use crate::zone::systems::stakes;
use crate::zone::world::{MAX_AVATARS, ZoneEventKind, ZoneWorld, event_flags};

use super::log::{AvatarBits, OBJECTIVES, QuestSlot};
use super::{
    EVADED, Ev, FELL, QuestEvent, act, areas, cond, engine, instances, note, now_ms, push,
    quest_code,
};

/// A world event of this zone and its run.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EventRun {
    pub event: u16,
    pub quest: u16,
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
}

impl EventRun {
    const fn new(event: u16, quest: u16) -> Self {
        Self {
            event,
            quest,
            running: false,
            stage: 0,
            counters: [0; OBJECTIVES],
            done: 0,
            started_ms: 0,
            ends_ms: 0,
            joined: AvatarBits::new(),
            score: [0.0; MAX_AVATARS],
            last_start: u64::MAX,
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
                push(
                    w,
                    QuestEvent {
                        b: rank as u16,
                        c: e.other,
                        x: e.x,
                        z: e.z,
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

/// Loads the events of `zone`.
pub(crate) fn load(w: &mut ZoneWorld, zone: rb_sim_content::ids::ZoneId) {
    w.quests.runs.clear();
    for (i, e) in w.db.events.rows().iter().enumerate() {
        if e.zone == zone && w.quests.runs.len() < w.quests.runs.capacity() {
            w.quests.runs.push(EventRun::new(i as u16, e.quest.0));
        }
    }
}

#[inline]
fn def(w: &ZoneWorld, r: usize) -> Option<&'static EventDef> {
    w.db.events.get(usize::from(w.quests.runs.get(r)?.event))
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

/// Starts event `e` if it is one of this zone's and not running.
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
    let now = now_ms(w);
    let run = &mut w.quests.runs[r];
    let (event, quest) = (run.event, run.quest);
    *run = EventRun {
        running: true,
        started_ms: now,
        ends_ms: now + u64::from(d.duration_s) * 1000,
        last_start: now / 60_000,
        ..EventRun::new(event, quest)
    };
    note(w, NONE, quest_code::EVENT_START, event, 0, 0);
    enter(w, r, 0);
    true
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

/// Ends run `r`: tiers pay by score and rank, members' slots free, the flag is set on success.
fn end(w: &mut ZoneWorld, r: usize, success: bool) {
    let Some(d) = def(w, r) else {
        return;
    };
    let run = w.quests.runs[r];
    let level = engine::def(w, run.quest).map_or(1, |q| q.level);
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
            for rw in &t.rewards {
                act::reward(w, a, rw, level, 0);
            }
        }
        if let Some(s) = w.quests.logs[a].slot_of(run.quest) {
            let l = &mut w.quests.logs[a];
            l.slots[s] = QuestSlot::EMPTY;
            l.version = l.version.wrapping_add(1);
        }
        let code = if success {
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
    }
    instances::end_run(w, r);
    act::despawn_quest(w, NONE, run.quest);
    let ev = run.event;
    w.quests.runs[r] = EventRun {
        last_start: run.last_start,
        ..EventRun::new(ev, run.quest)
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
                if e.subject != NONE {
                    score(w, r, a, ScoreOn::Objective, 1.0);
                }
                let v = match p {
                    engine::Progress::Add(n) => (cur.counters[o] + n).min(goal),
                    engine::Progress::Set(n) => u32::from(n).min(goal),
                };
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
    for r in 0..w.quests.runs.len() {
        let Some(d) = def(w, r) else {
            continue;
        };
        let run = w.quests.runs[r];
        if run.running {
            let late = now >= run.ends_ms;
            let hour_over =
                matches!(d.schedule, Schedule::WorldHour { to, .. } if new_hour && hour == to);
            if late || hour_over {
                end(w, r, false);
            } else {
                second(w, r, d);
            }
            continue;
        }
        let due = match d.schedule {
            Schedule::Every { minutes, offset } => {
                let m = (minute % 1440) as u16;
                new_minute && minutes > 0 && m >= offset && (m - offset).is_multiple_of(minutes)
            }
            Schedule::Daily { at } => new_minute && (minute % 1440) as u16 == at,
            Schedule::Weekly { day, at } => {
                let wd = ((minute / 1440 + 3) % 7) as usize;
                new_minute && Weekday::ALL.get(wd) == Some(&day) && (minute % 1440) as u16 == at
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
        if !areas::inside(w, a, d.area.0)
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
        let (area, on) = match obj.kind {
            Objective::Hold => (obj.area, Some(ScoreOn::Capture)),
            Objective::Survive => (obj.area, None),
            Objective::Defend { .. } => (obj.area.or(Some(d.area)), Some(ScoreOn::Defend)),
            _ => continue,
        };
        let Some(area) = area else {
            continue;
        };
        let mut present = false;
        for a in 0..w.avatars.used.len() {
            if w.quests.runs[r].joined.has(a)
                && w.avatars.used[a]
                && !w.avatars.life[a].dead
                && areas::inside(w, a, area.0)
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
