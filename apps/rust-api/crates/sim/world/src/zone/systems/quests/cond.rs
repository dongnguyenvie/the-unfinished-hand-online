//! Conditions (`docs/specs/mmo.md` §12.1): a walk over the content tree, reading avatar, party,
//! zone and world state. Recursive over `&'static` data; no allocation.

use rb_sim_content::quests::{Condition, QuestState};
use rb_sim_content::world::FlagScope;

use crate::zone::state::NONE;
use crate::zone::systems::stakes;
use crate::zone::world::ZoneWorld;

use super::{item_count, now_ms};

/// Avatars of `a`'s party in this zone (1 without a party).
pub(crate) fn party_size(w: &ZoneWorld, a: usize) -> u8 {
    let p = w.avatars.party[a];
    if p == 0 {
        return 1;
    }
    let mut n = 0u8;
    for b in 0..w.avatars.used.len() {
        if w.avatars.used[b] && w.avatars.party[b] == p {
            n = n.saturating_add(1);
        }
    }
    n
}

/// The flag's value for avatar `a` (world flags live in the zone).
pub(crate) fn flag(w: &ZoneWorld, a: usize, f: usize) -> bool {
    let world =
        w.db.flags
            .get(f)
            .is_some_and(|d| d.scope == FlagScope::World);
    if world {
        w.quests.world_flags.has(f)
    } else {
        w.quests.logs[a].flags.has(f)
    }
}

/// A counter's value for avatar `a` (world counters live in the zone).
pub(crate) fn counter(w: &ZoneWorld, a: usize, c: usize) -> u16 {
    let Some(d) = w.db.counters.get(c) else {
        return 0;
    };
    let now = now_ms(w);
    if d.scope == FlagScope::World {
        if c < w.quests.world_counters.len()
            && w.quests.world_counter_period[c] == super::log::period_of(d.reset, now)
        {
            w.quests.world_counters[c]
        } else {
            0
        }
    } else {
        w.quests.logs[a].counter(c, d.reset, now)
    }
}

/// The state of quest `q` for avatar `a`.
pub(crate) fn quest_state(w: &ZoneWorld, a: usize, q: u16) -> QuestState {
    let log = &w.quests.logs[a];
    if log.slot_of(q).is_some() {
        QuestState::Active
    } else if log.done.has(usize::from(q)) || log.repeat(q).is_some_and(|r| r.completions > 0) {
        QuestState::Done
    } else if log.failed.has(usize::from(q)) {
        QuestState::Failed
    } else {
        QuestState::NotStarted
    }
}

/// Does `c` hold for avatar `a`? `slot` is the quest slot it is asked for (`escort_lost`).
pub(crate) fn eval(w: &ZoneWorld, a: usize, c: &Condition, slot: Option<usize>) -> bool {
    let log = &w.quests.logs[a];
    let sheet = &w.avatars.sheet[a];
    match c {
        Condition::Always => true,
        Condition::All(list) => list.iter().all(|c| eval(w, a, c, slot)),
        Condition::Any(list) => list.iter().any(|c| eval(w, a, c, slot)),
        Condition::Not(c) => !eval(w, a, c, slot),
        Condition::LevelGe(l) => sheet.level >= *l,
        Condition::ClassIs(k) => sheet.class_id == *k,
        Condition::HouseIs(h) => log.house == h.0,
        Condition::RealmIs(r) => log.realm == *r,
        Condition::WorldTierGe(t) => log.world_tier >= *t,
        Condition::ChapterGe(ch) => {
            let Some(def) = w.db.chapters.get(ch.index()) else {
                return false;
            };
            def.number <= 1
                || w.db
                    .chapters
                    .rows()
                    .iter()
                    .any(|p| p.number + 1 == def.number && flag(w, a, p.done_flag.index()))
        }
        Condition::QuestState { quest, state } => quest_state(w, a, quest.0) == *state,
        Condition::Flag(f) => flag(w, a, f.index()),
        Condition::ItemCountGe { item, count } => item_count(w, a, *item) >= u32::from(*count),
        Condition::PartySizeGe(n) => party_size(w, a) >= *n,
        Condition::InArea(area) => super::areas::inside(w, a, area.0),
        Condition::WorldHourIn([from, to]) => {
            let h = stakes::world_hour(now_ms(w)) as u8;
            if from <= to {
                h >= *from && h < *to
            } else {
                h >= *from || h < *to
            }
        }
        Condition::PkPointsLe(n) => log.pk_points.max(0) as u16 <= *n,
        Condition::GuildRankGe(r) => log.guild_rank >= *r,
        Condition::EventPhase { event, phase } => w
            .quests
            .runs
            .iter()
            .any(|r| r.event == event.0 && r.running && r.stage == *phase),
        Condition::RepGe(l) => log.rep_level() >= *l,
        Condition::EscortLost => slot.is_some_and(|s| {
            let i = log.slots[s].instance;
            i != NONE
                && w.quests
                    .instances
                    .get(usize::from(i))
                    .is_some_and(|inst| inst.used && inst.lost)
        }),
        Condition::CounterGe { counter: k, n } => counter(w, a, k.index()) >= *n,
        Condition::CounterLt { counter: k, n } => counter(w, a, k.index()) < *n,
    }
}
