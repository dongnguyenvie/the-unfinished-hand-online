//! Quest slots (`docs/specs/mmo.md` §12.1, §12.5): taking, progressing, finishing, failing and
//! abandoning quests; the listener index and the event dispatch.

use rb_sim_content::common::MonsterRank;
use rb_sim_content::dialogue::TALK_RANGE;
use rb_sim_content::events::BountyKind;
use rb_sim_content::quests::{
    Giver, Group, KillTarget, Next, Objective, ObjectiveDef, QuestDef, QuestKind, Repeat, StageMode,
};
use rb_sim_math::len2;

use crate::zone::state::NONE;
use crate::zone::world::{ZoneWorld, rank_index};

use super::log::{Fill, OBJECTIVES, QUEST_SLOTS, QuestSlot, SlotState, next_day_ms, next_week_ms};
use super::{
    EV_KINDS, Ev, Listener, QuestEvent, QuestOp, SHARE_RANGE, act, areas, bounty, cond, dialogue,
    earn_cup, instances, item_count, note, now_ms, push, quest_code, refuse, refused, war,
};

#[inline]
pub(crate) fn def(w: &ZoneWorld, q: u16) -> Option<&'static QuestDef> {
    w.db.quests.get(usize::from(q))
}

/// An event quest's slot mirrors its run: the engine's own listeners leave it alone.
#[inline]
fn event_owned(d: &QuestDef) -> bool {
    matches!(d.giver, Giver::Event(_))
}

/// The objective's goal: `count`, a defend's waves or a bounty's filled need.
pub(crate) fn target(obj: &ObjectiveDef, fill: &Fill) -> u16 {
    match &obj.kind {
        Objective::Defend { waves } => waves.len().max(1) as u16,
        Objective::Bounty => fill.need.max(1),
        _ => obj.count.max(1),
    }
}

/// The bounty template kind of quest `d`.
fn bounty_kind(w: &ZoneWorld, d: &QuestDef) -> Option<BountyKind> {
    d.bounty
        .and_then(|b| w.db.bounties.get(b.index()))
        .map(|b| b.kind)
}

/// The event kind an objective listens to (§12.1 table).
pub(crate) fn listens(w: &ZoneWorld, d: &QuestDef, obj: &ObjectiveDef) -> Ev {
    match &obj.kind {
        Objective::Kill(_) => Ev::Killed,
        Objective::KillPlayer { .. } => Ev::PvpKill,
        Objective::Collect { .. } => Ev::Inventory,
        Objective::Deliver { .. } | Objective::Talk(_) => Ev::Talked,
        Objective::Signal => Ev::Signaled,
        Objective::Reach | Objective::Carry { .. } => Ev::Entered,
        Objective::Discover(_) => Ev::Discovered,
        Objective::Interact { .. } => Ev::Interacted,
        Objective::Puzzle(_) => Ev::PuzzleSolved,
        Objective::Escort { .. } => Ev::EscortArrived,
        Objective::Defend { .. } => Ev::WaveCleared,
        Objective::Survive | Objective::Hold => Ev::Second,
        Objective::ClearDungeon { .. } => Ev::DungeonCleared,
        Objective::ClearRift { .. } => Ev::RiftCleared,
        Objective::Craft { .. } => Ev::Crafted,
        Objective::ReachLevel { .. } => Ev::LevelUp,
        Objective::UseSkill { .. } => Ev::Cast,
        Objective::Contribute { .. } => Ev::EventScore,
        Objective::Reputation { .. } => Ev::RepChanged,
        Objective::QuestsDone { .. } => Ev::QuestDone,
        Objective::Bounty => match bounty_kind(w, d) {
            Some(BountyKind::Gather) => Ev::Inventory,
            Some(BountyKind::Scout) => Ev::Discovered,
            Some(BountyKind::Delve) => Ev::DungeonCleared,
            _ => Ev::Killed,
        },
    }
}

/// How an event moves an objective.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Progress {
    Add(u32),
    /// A count read from the world (inventory, level).
    Set(u16),
}

/// The site an `interact` needs, if any, is near `a`.
fn near_site(w: &ZoneWorld, a: usize, kind: rb_sim_content::ids::SiteKindId) -> bool {
    let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    w.terrain.sites().iter().any(|s| {
        let r = s.plaza.max(6.0) + 3.0;
        areas::site_is(w, s, kind) && len2(s.x - x, s.z - z) <= r * r
    })
}

/// Another house stands in `area` (a `hold` is broken while it does).
fn contested(w: &ZoneWorld, a: usize, area: u16) -> bool {
    let mine = w.quests.logs[a].house;
    (0..w.avatars.used.len()).any(|b| {
        w.avatars.used[b]
            && !w.avatars.life[b].dead
            && w.quests.logs[b].house != NONE
            && w.quests.logs[b].house != mine
            && areas::inside(w, b, area)
    })
}

/// What event `e` does to objective `obj` of quest `d` for avatar `a` (`None`: nothing).
pub(crate) fn matches(
    w: &ZoneWorld,
    a: usize,
    q: u16,
    d: &QuestDef,
    obj: &ObjectiveDef,
    fill: &Fill,
    e: &QuestEvent,
) -> Option<Progress> {
    let in_area = |x: f32, z: f32| obj.area.is_none_or(|ar| areas::contains(w, ar.0, x, z));
    let me_in = || obj.area.is_none_or(|ar| areas::inside(w, a, ar.0));
    let one = Some(Progress::Add(1));
    match (&obj.kind, e.kind) {
        (Objective::Kill(t), Ev::Killed) => {
            let ok = match t {
                // A world boss's half-life summons are of its own kind: only the boss ends its event.
                KillTarget::Monster(m) => {
                    e.a == m.0
                        && (d.kind != QuestKind::WorldBoss
                            || usize::from(e.b) == rank_index(MonsterRank::Boss))
                }
                KillTarget::Tag(tag) => {
                    w.db.monsters
                        .get(usize::from(e.a))
                        .is_some_and(|m| m.tags.contains(tag))
                }
                KillTarget::Rank(r) => usize::from(e.b) == rank_index(*r),
            };
            // Died in the area, or was spawned there and the fight drifted out (a boss chases).
            (ok && (in_area(e.x, e.z) || in_area(e.hx, e.hz))).then_some(Progress::Add(1))
        }
        (Objective::KillPlayer { enemy_house }, Ev::PvpKill) => {
            ((!enemy_house || e.b == 1) && me_in()).then_some(Progress::Add(1))
        }
        (Objective::Collect { item, .. }, Ev::Inventory) => Some(Progress::Set(
            item_count(w, a, *item).min(u32::from(u16::MAX)) as u16,
        )),
        (Objective::Deliver { item, npc }, Ev::Talked) => (e.a == npc.0
            && item_count(w, a, *item) >= u32::from(obj.count))
        .then_some(Progress::Set(obj.count)),
        (Objective::Talk(npc), Ev::Talked) => (e.a == npc.0 && me_in()).then_some(Progress::Add(1)),
        (Objective::Signal, Ev::Signaled) => (e.a == q).then_some(Progress::Add(1)),
        (Objective::Reach, Ev::Entered) => obj
            .area
            .is_some_and(|ar| ar.0 == e.a)
            .then_some(Progress::Add(1)),
        (Objective::Carry { cargo, .. }, Ev::Entered) => (obj.area.is_some_and(|ar| ar.0 == e.a)
            && item_count(w, a, *cargo) > 0)
            .then_some(Progress::Add(1)),
        (Objective::Discover(kind), Ev::Discovered) => {
            let ok = match w.quests.sites.get(kind.index()) {
                Some(super::SiteMatch::Found(code)) => u32::from(e.a) == *code,
                Some(super::SiteMatch::None) | None => false,
                Some(_) => {
                    u32::from(e.a) == crate::zone::systems::discover::found::SITE
                        && w.terrain
                            .sites()
                            .get(usize::from(e.b))
                            .is_some_and(|s| areas::site_is(w, s, *kind))
                }
            };
            (ok && in_area(e.x, e.z)).then_some(Progress::Add(1))
        }
        (Objective::Interact { object, site }, Ev::Interacted) => {
            let ok = usize::from(e.a) == object_index(*object)
                && me_in()
                && site.is_none_or(|k| near_site(w, a, k));
            ok.then_some(Progress::Add(1))
        }
        (Objective::Puzzle(p), Ev::PuzzleSolved) => {
            (e.a == p.0).then_some(Progress::Add(e.amount.max(1)))
        }
        (Objective::Escort { .. }, Ev::EscortArrived)
        | (Objective::Defend { .. }, Ev::WaveCleared) => (e.a == q).then_some(Progress::Add(1)),
        (Objective::Survive, Ev::Second) => me_in().then_some(Progress::Add(1)),
        (Objective::Hold, Ev::Second) => {
            let held = obj
                .area
                .is_some_and(|ar| areas::inside(w, a, ar.0) && !contested(w, a, ar.0));
            held.then_some(Progress::Add(1))
        }
        (
            Objective::ClearDungeon {
                site,
                tier_ge,
                key_affixes_ge,
            },
            Ev::DungeonCleared,
        ) => (site.is_none_or(|s| s.0 == e.a)
            && e.b != NONE
            && e.b >= u16::from(*tier_ge)
            && (e.c == NONE && *key_affixes_ge == 0
                || e.c != NONE && e.c >= u16::from(*key_affixes_ge)))
        .then_some(Progress::Add(1)),
        (
            Objective::ClearRift {
                level_ge,
                time_le_s,
            },
            Ev::RiftCleared,
        ) => (e.a >= u16::from(*level_ge) && time_le_s.is_none_or(|t| e.b <= t))
            .then_some(Progress::Add(1)),
        (Objective::Craft { what, level_ge }, Ev::Crafted) => {
            (usize::from(e.a) == craft_index(*what) && e.b >= u16::from(*level_ge))
                .then_some(Progress::Add(1))
        }
        (Objective::ReachLevel { level, mastery }, Ev::LevelUp) => (e.b == u16::from(*mastery)
            && e.a >= u16::from(*level))
        .then_some(Progress::Set(obj.count)),
        (Objective::UseSkill { skill, tag }, Ev::Cast) => {
            let def = w.db.skills.get(usize::from(e.a));
            let ok = skill.is_none_or(|s| s.0 == e.a)
                && tag.is_none_or(|t| def.is_some_and(|d| d.tags.contains(&t)));
            ok.then_some(Progress::Add(1))
        }
        (Objective::Contribute { event }, Ev::EventScore) => {
            (e.a == event.0).then_some(Progress::Add(e.amount))
        }
        (Objective::Reputation { level_ge }, Ev::RepChanged) => {
            (e.a >= u16::from(*level_ge)).then_some(Progress::Set(obj.count))
        }
        (Objective::QuestsDone { kind }, Ev::QuestDone) => kind
            .is_none_or(|k| usize::from(e.a) == kind_index(k))
            .then_some(Progress::Add(1)),
        (Objective::Bounty, _) => match (bounty_kind(w, d)?, e.kind) {
            (BountyKind::Cull, Ev::Killed) => (e.a == fill.target).then_some(Progress::Add(1)),
            (BountyKind::Elder, Ev::Killed) => {
                let site = w.terrain.sites().get(usize::from(fill.site))?;
                (e.b != 0 && len2(e.x - site.x, e.z - site.z) <= 40.0 * 40.0)
                    .then_some(Progress::Add(1))
            }
            (BountyKind::Gather, Ev::Inventory) => Some(Progress::Set(
                crate::rpg::inventory::material_count(
                    &w.avatars.sheet[a].inventory.materials,
                    rb_sim_content::ids::MaterialId(fill.target),
                )
                .min(u32::from(u16::MAX)) as u16,
            )),
            (BountyKind::Scout, Ev::Discovered) => {
                (u32::from(e.a) == crate::zone::systems::discover::found::SITE && e.b == fill.site)
                    .then_some(Progress::Add(1))
            }
            (BountyKind::Delve, Ev::DungeonCleared) => one,
            _ => None,
        },
        _ => None,
    }
}

#[inline]
pub(crate) fn object_index(o: rb_sim_content::quests::ObjectKind) -> usize {
    rb_sim_content::quests::ObjectKind::ALL
        .iter()
        .position(|k| *k == o)
        .unwrap_or(0)
}

#[inline]
fn craft_index(c: rb_sim_content::quests::CraftKind) -> usize {
    rb_sim_content::quests::CraftKind::ALL
        .iter()
        .position(|k| *k == c)
        .unwrap_or(0)
}

#[inline]
pub(crate) fn kind_index(k: QuestKind) -> usize {
    QuestKind::ALL.iter().position(|x| *x == k).unwrap_or(0)
}

/// Party gate of a co-op or raid quest (§12.4): progress and acceptance need the party.
fn party_ok(w: &ZoneWorld, a: usize, d: &QuestDef, accepting: bool) -> bool {
    match d.group {
        Group::Solo => true,
        Group::Party { min, max, .. } => {
            let n = cond::party_size(w, a);
            n >= min && (!accepting || n <= max.max(min))
        }
        Group::Raid { min } => cond::party_size(w, a) >= min,
    }
}

/// Applies `p` to objective `o` of slot `s`; marks the slot touched when it moved.
fn bump(w: &mut ZoneWorld, a: usize, s: usize, o: usize, p: Progress) {
    let Some(d) = def(w, w.quests.logs[a].slots[s].quest) else {
        return;
    };
    let slot = w.quests.logs[a].slots[s];
    let Some(stage) = d.stages.get(usize::from(slot.stage)) else {
        return;
    };
    let Some(obj) = stage.objectives.get(o) else {
        return;
    };
    // In order: a later objective waits for every earlier one.
    if stage.mode == StageMode::InOrder && slot.done & ((1u8 << o) - 1) != (1u8 << o) - 1 {
        return;
    }
    let goal = target(obj, &slot.fill);
    let old = slot.counters[o];
    let new = match p {
        Progress::Add(n) => (u32::from(old) + n).min(u32::from(goal)) as u16,
        Progress::Set(n) => n.min(goal),
    };
    if new == old {
        return;
    }
    let l = &mut w.quests.logs[a];
    l.slots[s].counters[o] = new;
    if new >= goal {
        l.slots[s].done |= 1 << o;
    } else {
        l.slots[s].done &= !(1 << o);
    }
    l.version = l.version.wrapping_add(1);
    w.quests.touched[a] |= 1 << s;
    note(
        w,
        a as u16,
        quest_code::PROGRESS,
        slot.quest,
        u16::from(slot.stage),
        o as u32,
    );
}

// ---------------------------------------------------------------------------------------------
// Listener index and dispatch

/// Rebuilds the listener index: a counting sort of every active objective by event kind, each
/// kind's run in avatar order (§12.5). Only after an accept, advance or drop.
pub(crate) fn rebuild_listeners(w: &mut ZoneWorld) {
    w.quests.listen_dirty = false;
    w.quests.scratch.clear();
    let mut count = [0u32; EV_KINDS];
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        for s in 0..QUEST_SLOTS {
            let slot = w.quests.logs[a].slots[s];
            if slot.is_free() || slot.state != SlotState::Active {
                continue;
            }
            let Some(d) = def(w, slot.quest) else {
                continue;
            };
            if event_owned(d) {
                continue;
            }
            let Some(stage) = d.stages.get(usize::from(slot.stage)) else {
                continue;
            };
            for (o, obj) in stage.objectives.iter().enumerate().take(OBJECTIVES) {
                let k = listens(w, d, obj) as u8;
                count[usize::from(k)] += 1;
                w.quests.scratch.push(Listener {
                    avatar: a as u8,
                    slot: s as u8,
                    obj: o as u8,
                    stage: k,
                    quest: slot.quest,
                });
            }
        }
    }
    let mut at = 0u32;
    for k in 0..EV_KINDS {
        w.quests.ranges[k] = (at, at);
        at += count[k];
    }
    let q = &mut w.quests;
    q.listeners.clear();
    q.listeners.resize(
        q.scratch.len(),
        Listener {
            avatar: 0,
            slot: 0,
            obj: 0,
            stage: 0,
            quest: NONE,
        },
    );
    for i in 0..q.scratch.len() {
        let mut l = q.scratch[i];
        let k = usize::from(l.stage);
        let end = &mut q.ranges[k].1;
        // `stage` carried the kind through the sort; the slot's stage is checked on use.
        l.stage = q.logs[usize::from(l.avatar)].slots[usize::from(l.slot)].stage;
        q.listeners[*end as usize] = l;
        *end += 1;
    }
}

/// Kinds whose progress a `shared_credit` party shares (kills are shared by kill credit).
#[inline]
fn shareable(k: Ev) -> bool {
    matches!(
        k,
        Ev::Interacted
            | Ev::Discovered
            | Ev::PuzzleSolved
            | Ev::DungeonCleared
            | Ev::RiftCleared
            | Ev::PvpKill
            | Ev::Entered
    )
}

/// Moves the objectives that listen to event `e` of avatar `a`. `shared`: only quests with
/// `shared_credit`.
fn deliver(w: &mut ZoneWorld, a: usize, e: &QuestEvent, shared: bool) {
    let (lo, hi) = w.quests.ranges[e.kind as usize];
    let (lo, hi) = (lo as usize, hi as usize);
    let start = lo + w.quests.listeners[lo..hi].partition_point(|l| usize::from(l.avatar) < a);
    let mut i = start;
    while i < hi {
        let l = w.quests.listeners[i];
        i += 1;
        if usize::from(l.avatar) != a {
            break;
        }
        let slot = w.quests.logs[a].slots[usize::from(l.slot)];
        if slot.quest != l.quest || slot.stage != l.stage || slot.state != SlotState::Active {
            continue;
        }
        let Some(d) = def(w, l.quest) else {
            continue;
        };
        if shared
            && !matches!(
                d.group,
                Group::Party {
                    shared_credit: true,
                    ..
                }
            )
        {
            continue;
        }
        if !party_ok(w, a, d, false) {
            continue;
        }
        let Some(obj) = d
            .stages
            .get(usize::from(l.stage))
            .and_then(|st| st.objectives.get(usize::from(l.obj)))
        else {
            continue;
        };
        if let Some(p) = matches(w, a, l.quest, d, obj, &slot.fill, e) {
            // A delivery hands the goods over now; a carry hands over one piece of cargo.
            if slot.done & (1 << l.obj) == 0 {
                match &obj.kind {
                    Objective::Deliver { item, .. } => act::take(w, a, *item, u32::from(obj.count)),
                    Objective::Carry { cargo, .. } => act::take(w, a, *cargo, 1),
                    _ => {}
                }
            }
            bump(w, a, usize::from(l.slot), usize::from(l.obj), p);
        }
    }
}

/// Runs the quest events `from..to` against the listener index.
pub(crate) fn dispatch(w: &mut ZoneWorld, from: usize, to: usize) {
    let mut i = from;
    while i < to {
        let e = w.quests.events[i];
        i += 1;
        let a = usize::from(e.subject);
        if a >= w.avatars.used.len() || !w.avatars.used[a] {
            continue;
        }
        if e.kind == Ev::Entered {
            area_givers(w, a, e.a);
        }
        deliver(w, a, &e, false);
        let party = w.avatars.party[a];
        if party != 0 && shareable(e.kind) {
            let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
            for b in 0..w.avatars.used.len() {
                if b == a || !w.avatars.used[b] || w.avatars.party[b] != party {
                    continue;
                }
                let v = &w.avatars.mv[b];
                if len2(v.x - x, v.z - z) <= SHARE_RANGE * SHARE_RANGE {
                    deliver(w, b, &e, true);
                }
            }
        }
    }
}

/// Checks every touched stage; completes, advances, finishes.
pub(crate) fn settle(w: &mut ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        let mut mask = w.quests.touched[a];
        if mask == 0 {
            continue;
        }
        w.quests.touched[a] = 0;
        if !w.avatars.used[a] {
            continue;
        }
        while mask != 0 {
            let s = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            check_stage(w, a, s);
        }
    }
}

fn stage_complete(mode: StageMode, done: u8, n: usize) -> bool {
    let all = if n >= 8 { 0xFF } else { (1u8 << n) - 1 };
    match mode {
        StageMode::All | StageMode::InOrder => done & all == all,
        StageMode::Any => done & all != 0,
    }
}

fn check_stage(w: &mut ZoneWorld, a: usize, s: usize) {
    let slot = w.quests.logs[a].slots[s];
    if slot.is_free() || slot.state != SlotState::Active {
        return;
    }
    let Some(d) = def(w, slot.quest) else {
        return;
    };
    if event_owned(d) {
        return;
    }
    let Some(stage) = d.stages.get(usize::from(slot.stage)) else {
        return;
    };
    if !stage_complete(
        stage.mode,
        slot.done,
        stage.objectives.len().min(OBJECTIVES),
    ) {
        return;
    }
    if !cond::eval(w, a, &stage.requires, Some(s)) {
        return;
    }
    let next = match &stage.next {
        Next::Stage(id) => Some(id.0),
        Next::ByChoice(branches) => {
            let Some(b) = branches.iter().find(|b| b.choice == slot.branch) else {
                // Waits for the `choose` action.
                return;
            };
            Some(b.stage.0)
        }
        Next::Done => None,
    };
    // Goods a `collect` takes on completion.
    for obj in &stage.objectives {
        if let Objective::Collect {
            item,
            consume: true,
        } = obj.kind
        {
            act::take(w, a, item, u32::from(obj.count));
        }
    }
    if let Objective::Bounty = stage
        .objectives
        .first()
        .map_or(&Objective::Signal, |o| &o.kind)
        && w.db
            .bounties
            .get(d.bounty.map_or(usize::MAX, |b| b.index()))
            .is_some_and(|b| b.consume && b.kind == BountyKind::Gather)
    {
        act::take(
            w,
            a,
            rb_sim_content::quests::ItemRef::Material(rb_sim_content::ids::MaterialId(
                slot.fill.target,
            )),
            u32::from(slot.fill.need),
        );
    }
    instances::end_slot(w, a, s);
    act::run(w, a as u16, slot.quest, Some(s), &stage.on_complete);
    // The actions may have finished or failed the slot.
    if w.quests.logs[a].slots[s].quest != slot.quest {
        return;
    }
    match next {
        Some(n) => enter_stage(w, a, s, n),
        None if d.turn_in.is_some() => {
            let l = &mut w.quests.logs[a];
            l.slots[s].state = SlotState::Ready;
            l.version = l.version.wrapping_add(1);
            w.quests.listen_dirty = true;
            note(
                w,
                a as u16,
                quest_code::READY,
                slot.quest,
                u16::from(slot.stage),
                0,
            );
        }
        None => finish(w, a, s, 0),
    }
}

/// Starts objectives that need the world: instances, counts read from the inventory and level.
fn start_objectives(w: &mut ZoneWorld, a: usize, s: usize, fresh: bool) {
    let slot = w.quests.logs[a].slots[s];
    let Some(d) = def(w, slot.quest) else {
        return;
    };
    let Some(stage) = d.stages.get(usize::from(slot.stage)) else {
        return;
    };
    for (o, obj) in stage.objectives.iter().enumerate().take(OBJECTIVES) {
        match &obj.kind {
            Objective::Escort { .. } | Objective::Puzzle(_) | Objective::Defend { .. } => {
                if slot.done & (1 << o) == 0 {
                    instances::start(w, a, s, o, fresh);
                }
            }
            Objective::Collect { .. } => {
                let e = QuestEvent::new(Ev::Inventory, a as u16, 0);
                if let Some(p) = matches(w, a, slot.quest, d, obj, &slot.fill, &e) {
                    bump(w, a, s, o, p);
                }
            }
            Objective::ReachLevel { level, mastery } => {
                let sheet = &w.avatars.sheet[a];
                let have = if *mastery {
                    sheet.mastery_level
                } else {
                    u16::from(sheet.level)
                };
                if have >= u16::from(*level) {
                    bump(w, a, s, o, Progress::Set(obj.count));
                }
            }
            Objective::Reputation { level_ge } => {
                if w.quests.logs[a].rep_level() >= *level_ge {
                    bump(w, a, s, o, Progress::Set(obj.count));
                }
            }
            Objective::Bounty if matches!(bounty_kind(w, d), Some(BountyKind::Gather)) => {
                let e = QuestEvent::new(Ev::Inventory, a as u16, 0);
                if let Some(p) = matches(w, a, slot.quest, d, obj, &slot.fill, &e) {
                    bump(w, a, s, o, p);
                }
            }
            _ => {}
        }
    }
    w.quests.touched[a] |= 1 << s;
}

/// Enters stage `n` of slot `s`: resets progress, runs `on_enter`, starts the objectives.
pub(crate) fn enter_stage(w: &mut ZoneWorld, a: usize, s: usize, n: u8) {
    let quest = w.quests.logs[a].slots[s].quest;
    let Some(d) = def(w, quest) else {
        return;
    };
    let Some(stage) = d.stages.get(usize::from(n)) else {
        return;
    };
    {
        let l = &mut w.quests.logs[a];
        let sl = &mut l.slots[s];
        sl.stage = n;
        sl.counters = [0; OBJECTIVES];
        sl.done = 0;
        sl.branch = 0xFF;
        l.version = l.version.wrapping_add(1);
    }
    w.quests.listen_dirty = true;
    note(w, a as u16, quest_code::STAGE, quest, u16::from(n), 0);
    act::run(w, a as u16, quest, Some(s), &stage.on_enter);
    if w.quests.logs[a].slots[s].quest == quest && w.quests.logs[a].slots[s].stage == n {
        start_objectives(w, a, s, true);
    }
}

/// A loaded slot: spawns its stage needs again (no items or gold are given twice).
pub(crate) fn resume_stage(w: &mut ZoneWorld, a: usize, s: usize) {
    let slot = w.quests.logs[a].slots[s];
    let Some(d) = def(w, slot.quest) else {
        w.quests.logs[a].slots[s] = QuestSlot::EMPTY;
        return;
    };
    if event_owned(d) {
        // Event slots belong to a run of the zone they were in.
        w.quests.logs[a].slots[s] = QuestSlot::EMPTY;
        return;
    }
    if slot.state != SlotState::Active {
        return;
    }
    if let Some(stage) = d.stages.get(usize::from(slot.stage)) {
        act::respawn(w, a as u16, slot.quest, &stage.on_enter);
    }
    start_objectives(w, a, s, false);
}

// ---------------------------------------------------------------------------------------------
// Taking and ending quests

/// The world clock time quest `q` may be taken again after a turn-in now.
fn available_after(d: &QuestDef, now: u64) -> Option<u64> {
    match d.repeat {
        Repeat::Once => None,
        Repeat::Daily => Some(next_day_ms(now)),
        Repeat::Weekly => Some(next_week_ms(now)),
        Repeat::Cooldown(s) => Some(now + u64::from(s) * 1000),
    }
}

/// Why avatar `a` may not take quest `q` now (`None`: it may).
pub(crate) fn refusal(w: &ZoneWorld, a: usize, q: u16) -> Option<u8> {
    let d = def(w, q)?;
    let log = &w.quests.logs[a];
    if log.slot_of(q).is_some() {
        return Some(refused::ACTIVE);
    }
    match d.repeat {
        Repeat::Once if log.done.has(usize::from(q)) => return Some(refused::DONE),
        Repeat::Once => {}
        _ => {
            if log.repeat(q).is_some_and(|r| r.available_ms > now_ms(w)) {
                return Some(refused::COOLDOWN);
            }
        }
    }
    if !cond::eval(w, a, &d.requires, None) {
        return Some(refused::REQUIREMENTS);
    }
    if !party_ok(w, a, d, true) {
        return Some(refused::PARTY);
    }
    if !bounty::in_pool_today(w, a, q) {
        return Some(refused::NOT_OFFERED);
    }
    if log.free_slot().is_none() {
        return Some(refused::FULL);
    }
    None
}

/// Debug kit: every objective of the current stage of slot `s` is met; the next quest step
/// advances the stage or readies the quest as for a played one.
#[cfg(feature = "debug-tools")]
pub(crate) fn debug_complete_stage(w: &mut ZoneWorld, a: usize, s: usize) {
    let slot = w.quests.logs[a].slots[s];
    let Some(d) = def(w, slot.quest) else {
        return;
    };
    let Some(stage) = d.stages.get(usize::from(slot.stage)) else {
        return;
    };
    for (o, obj) in stage.objectives.iter().enumerate() {
        let goal = target(obj, &slot.fill);
        bump(w, a, s, o, Progress::Set(goal));
    }
    w.quests.touched[a] |= 1 << s;
}

/// Takes quest `q` into a free slot (the giver was checked by the caller).
pub(crate) fn accept(w: &mut ZoneWorld, a: usize, q: u16, fill: Fill) -> Result<usize, u8> {
    if let Some(why) = refusal(w, a, q) {
        return Err(why);
    }
    let d = def(w, q).ok_or(refused::UNKNOWN)?;
    let s = w.quests.logs[a].free_slot().ok_or(refused::FULL)?;
    let now = now_ms(w);
    {
        let l = &mut w.quests.logs[a];
        l.slots[s] = QuestSlot {
            quest: q,
            started_ms: now,
            timer_until_ms: d.timer_s.map_or(0, |t| now + u64::from(t) * 1000),
            fill,
            ..QuestSlot::EMPTY
        };
        l.failed.clear(usize::from(q));
        for o in &mut w.quests.offered[a] {
            if *o == q {
                *o = NONE;
            }
        }
    }
    note(w, a as u16, quest_code::ACCEPTED, q, 0, 0);
    enter_stage(w, a, s, 0);
    Ok(s)
}

/// Pays the rewards, records the turn-in and frees the slot.
pub(crate) fn finish(w: &mut ZoneWorld, a: usize, s: usize, pick: u8) {
    let slot = w.quests.logs[a].slots[s];
    let Some(d) = def(w, slot.quest) else {
        return;
    };
    let now = now_ms(w);
    instances::end_slot(w, a, s);
    {
        let l = &mut w.quests.logs[a];
        l.slots[s] = QuestSlot::EMPTY;
        match available_after(d, now) {
            None => l.done.set(usize::from(slot.quest)),
            Some(t) => l.set_repeat(slot.quest, t),
        }
        if d.bounty.is_some() {
            l.bounties_done = l.bounties_done.wrapping_add(1);
        }
        l.version = l.version.wrapping_add(1);
    }
    w.quests.listen_dirty = true;
    let level = w.avatars.sheet[a].level;
    let xp_mul = match d.repeat {
        Repeat::Once => w.db.progression.once_xp_mul(level),
        _ => w.db.progression.repeat_xp_mul(level),
    };
    for r in &d.rewards {
        act::reward_scaled(w, a, r, d.level, pick, 100, xp_mul);
    }
    if let Some(b) = d.bounty.and_then(|b| w.db.bounties.get(b.index())) {
        let xp = bounty::xp_now(w, a, b, slot.fill.xp);
        crate::zone::systems::progression::grant_xp(w, a, u64::from(xp), 0);
        act::gold(w, a, slot.fill.gold);
        bounty::count_paid(w, a);
    }
    note(
        w,
        a as u16,
        quest_code::DONE,
        slot.quest,
        u16::from(slot.stage),
        0,
    );
    crate::zone::systems::book::on_progress(w, a);
    push(
        w,
        QuestEvent::new(Ev::QuestDone, a as u16, kind_index(d.kind) as u16),
    );
    let cup = w.db.progression.cup.quest;
    earn_cup(w, a, cup);
    act::despawn_quest(w, a as u16, slot.quest);
    touch_all(w, a);
}

/// Fails slot `s` (timer, `fail_if`, a `fail_quest` action, a broken cargo).
pub(crate) fn fail(w: &mut ZoneWorld, a: usize, s: usize) {
    drop_slot(w, a, s, quest_code::FAILED);
}

fn drop_slot(w: &mut ZoneWorld, a: usize, s: usize, code: u32) {
    let slot = w.quests.logs[a].slots[s];
    if slot.is_free() {
        return;
    }
    instances::end_slot(w, a, s);
    {
        let l = &mut w.quests.logs[a];
        l.slots[s] = QuestSlot::EMPTY;
        if code == quest_code::FAILED {
            l.failed.set(usize::from(slot.quest));
        }
        l.version = l.version.wrapping_add(1);
    }
    w.quests.listen_dirty = true;
    note(w, a as u16, code, slot.quest, u16::from(slot.stage), 0);
    act::despawn_quest(w, a as u16, slot.quest);
    touch_all(w, a);
}

/// Conditions of `a` changed (flags, quest states): every waiting stage is checked again.
pub(crate) fn touch_all(w: &mut ZoneWorld, a: usize) {
    if a < w.quests.touched.len() {
        w.quests.touched[a] = (1u32 << QUEST_SLOTS) - 1;
    }
}

/// Once a second: timers and `fail_if`, auto-given quests, `survive` and `hold` seconds.
pub(crate) fn each_second(w: &mut ZoneWorld) {
    let now = now_ms(w);
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        for s in 0..QUEST_SLOTS {
            let slot = w.quests.logs[a].slots[s];
            if slot.is_free() {
                continue;
            }
            let Some(d) = def(w, slot.quest) else {
                continue;
            };
            if event_owned(d) {
                continue;
            }
            let timed_out = slot.timer_until_ms != 0 && now >= slot.timer_until_ms;
            let failing = d
                .fail_if
                .as_ref()
                .is_some_and(|c| slot.state == SlotState::Active && cond::eval(w, a, c, Some(s)));
            if timed_out || failing {
                fail(w, a, s);
            }
        }
        auto_givers(w, a);
        area_givers_inside(w, a);
        push(w, QuestEvent::new(Ev::Second, a as u16, 0));
        touch_all(w, a);
    }
}

/// Quests given as soon as their condition holds (tutorial, the Long Walk).
fn auto_givers(w: &mut ZoneWorld, a: usize) {
    for i in 0..w.quests.autos.len() {
        let q = w.quests.autos[i];
        let Some(Giver::Auto(c)) = def(w, q).map(|d| &d.giver) else {
            continue;
        };
        if refusal(w, a, q).is_none() && cond::eval(w, a, c, None) {
            let _ = accept(w, a, q, Fill::NONE);
        }
    }
}

/// Quests given in an area `a` already stands in: one that opens there (a level reached, a quest
/// handed in) is given without walking out and back in.
fn area_givers_inside(w: &mut ZoneWorld, a: usize) {
    for i in 0..w.quests.area_givers.len() {
        let (area, q) = w.quests.area_givers[i];
        if areas::inside(w, a, area) && refusal(w, a, q).is_none() {
            let _ = accept(w, a, q, Fill::NONE);
        }
    }
}

/// Quests given on entering area `area` (the index is sorted by area).
fn area_givers(w: &mut ZoneWorld, a: usize, area: u16) {
    let mut i = w.quests.area_givers.partition_point(|(ar, _)| *ar < area);
    while i < w.quests.area_givers.len() && w.quests.area_givers[i].0 == area {
        let q = w.quests.area_givers[i].1;
        i += 1;
        if refusal(w, a, q).is_none() {
            let _ = accept(w, a, q, Fill::NONE);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Commands

/// NPC slot `n` stands within talk range of `a` and `a` may see it.
pub(crate) fn npc_near(w: &ZoneWorld, a: usize, n: usize) -> bool {
    let Some(npc) = w.npcs.list.get(n) else {
        return false;
    };
    if npc.npc.is_none() {
        return false;
    }
    if npc.owner != NONE
        && usize::from(npc.owner) != a
        && !(npc.party != 0 && w.avatars.party[a] == npc.party)
    {
        return false;
    }
    let v = &w.avatars.mv[a];
    len2(npc.x - v.x, npc.z - v.z) <= TALK_RANGE * TALK_RANGE
}

/// Some NPC of def `npc` is in talk range of `a`.
pub(crate) fn npc_def_near(w: &ZoneWorld, a: usize, npc: u16) -> bool {
    (0..w.npcs.list.len())
        .any(|n| w.npcs.list[n].npc.is_some_and(|d| d.0 == npc) && npc_near(w, a, n))
}

/// The giver of `q` lets `a` take it here.
fn giver_ok(w: &ZoneWorld, a: usize, q: u16) -> bool {
    let Some(d) = def(w, q) else {
        return false;
    };
    if w.quests.offered[a].contains(&q) {
        return true;
    }
    match &d.giver {
        Giver::Npc(n) => npc_def_near(w, a, n.0),
        Giver::Board(k) => bounty::near_board(w, a, *k, d),
        Giver::Item(r) => item_count(w, a, *r) > 0,
        Giver::Area(ar) => areas::inside(w, a, ar.0),
        Giver::Auto(c) => cond::eval(w, a, c, None),
        Giver::Event(_) => false,
    }
}

pub(crate) fn op(w: &mut ZoneWorld, a: usize, op: QuestOp) {
    if a >= w.avatars.used.len() || !w.avatars.used[a] || w.avatars.life[a].dead {
        return;
    }
    match op {
        QuestOp::Talk { npc } => talk(w, a, usize::from(npc)),
        QuestOp::Choose { node, choice } => dialogue::choose(w, a, node, choice),
        QuestOp::CloseDialogue => dialogue::close(w, a),
        QuestOp::Use { object, element } => {
            // A war's capture points are banners (§15.7).
            if object == rb_sim_content::quests::ObjectKind::Banner {
                war::use_point(w, a);
            }
            push(
                w,
                QuestEvent {
                    x: w.avatars.mv[a].x,
                    z: w.avatars.mv[a].z,
                    b: if element == 0xFF {
                        NONE
                    } else {
                        u16::from(element)
                    },
                    ..QuestEvent::new(Ev::Interacted, a as u16, object_index(object) as u16)
                },
            );
            instances::use_object(w, a, object, element);
        }
        QuestOp::Accept { quest } => {
            let q = quest.0;
            if def(w, q).is_some_and(|d| d.bounty.is_some()) {
                refuse(w, a as u16, q, refused::NOT_OFFERED);
            } else if !giver_ok(w, a, q) {
                refuse(w, a as u16, q, refused::FAR);
            } else if let Err(why) = accept(w, a, q, Fill::NONE) {
                refuse(w, a as u16, q, why);
            }
        }
        QuestOp::AcceptBounty { slot } => bounty::accept(w, a, slot),
        QuestOp::Abandon { quest } => match w.quests.logs[a].slot_of(quest.0) {
            Some(s) if def(w, quest.0).is_some_and(|d| !event_owned(d)) => {
                drop_slot(w, a, s, quest_code::ABANDONED)
            }
            _ => refuse(w, a as u16, quest.0, refused::UNKNOWN),
        },
        QuestOp::TurnIn { quest, pick } => {
            let Some(s) = w.quests.logs[a].slot_of(quest.0) else {
                refuse(w, a as u16, quest.0, refused::UNKNOWN);
                return;
            };
            let Some(d) = def(w, quest.0) else {
                return;
            };
            if w.quests.logs[a].slots[s].state != SlotState::Ready {
                refuse(w, a as u16, quest.0, refused::NOT_READY);
            } else if !d.turn_in.is_some_and(|n| npc_def_near(w, a, n.0)) {
                refuse(w, a as u16, quest.0, refused::FAR);
            } else {
                finish(w, a, s, pick);
            }
        }
    }
}

/// `Talk`: turn in what this NPC takes, count the talk, open the NPC's dialogue.
fn talk(w: &mut ZoneWorld, a: usize, n: usize) {
    if !npc_near(w, a, n) {
        refuse(w, a as u16, NONE, refused::FAR);
        return;
    }
    let Some(def_id) = w.npcs.list[n].npc else {
        return;
    };
    for s in 0..QUEST_SLOTS {
        let slot = w.quests.logs[a].slots[s];
        if slot.state != SlotState::Ready {
            continue;
        }
        let Some(d) = def(w, slot.quest) else {
            continue;
        };
        let picks = d
            .rewards
            .iter()
            .any(|r| matches!(r, rb_sim_content::quests::Reward::Choose(_)));
        if d.turn_in == Some(def_id) && !picks {
            finish(w, a, s, 0);
        }
    }
    let v = &w.avatars.mv[a];
    push(
        w,
        QuestEvent {
            b: n as u16,
            x: v.x,
            z: v.z,
            ..QuestEvent::new(Ev::Talked, a as u16, def_id.0)
        },
    );
    if let Some(d) = w.db.npcs.get(def_id.index()).and_then(|d| d.dialogue) {
        dialogue::open(w, a, d.0, n as u16);
    }
}

/// Fails the slot of a fragile cargo whose carrier evaded, and drops cargo where it fell.
pub(crate) fn cargo(w: &mut ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        let f = w.quests.fell[a];
        if f == 0 || !w.avatars.used[a] {
            continue;
        }
        for s in 0..QUEST_SLOTS {
            let slot = w.quests.logs[a].slots[s];
            let Some(d) = def(w, slot.quest) else {
                continue;
            };
            let Some(stage) = d.stages.get(usize::from(slot.stage)) else {
                continue;
            };
            for obj in &stage.objectives {
                let Objective::Carry { cargo, fragile } = obj.kind else {
                    continue;
                };
                if item_count(w, a, cargo) == 0 {
                    continue;
                }
                if f & super::FELL != 0 {
                    act::drop_cargo(w, a, cargo);
                } else if fragile && f & super::EVADED != 0 {
                    act::take(w, a, cargo, 1);
                    fail(w, a, s);
                }
            }
        }
    }
}
