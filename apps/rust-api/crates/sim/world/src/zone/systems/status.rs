// Ported from Brushwild (MIT) src/game/systems/status.ts — see THIRD_PARTY_NOTICES.md
//! Statuses (`docs/specs/mmo.md` §8.3 step 6): apply rules, DoT ticks, expiry.

use rb_sim_content::combat::{Stacking, StatusDef};
use rb_sim_content::common::Element;
use rb_sim_content::ids::StatusId;

use crate::rpg::damage::StatusInstance;
use crate::rpg::stats::StatId;
use crate::zone::state::{STATUS_SLOTS, Statuses};
use crate::zone::systems::shell;
use crate::zone::systems::{combat, riders, soak};
use crate::zone::world::{Keys, ZoneEvent, ZoneEventKind, ZoneWorld, event_flags, miss};

/// DoT tick interval (`TICK`).
pub const TICK: f32 = 0.5;
/// Chill potency that turns into a freeze on a monster (`FREEZE_AT`).
pub const FREEZE_AT: f32 = 1.0;
/// Default `max_stacks`.
const MAX_STACKS: u8 = 99;

/// Stunned or frozen (`stopped`).
#[inline]
pub(crate) fn stopped(s: &Statuses, k: &Keys) -> bool {
    s.has(k.s.stun) || s.has(k.s.freeze)
}

/// Cannot walk or evade: [`stopped`], or rooted (which leaves casting free).
#[inline]
pub(crate) fn pinned(s: &Statuses, k: &Keys) -> bool {
    stopped(s, k) || s.has(k.s.rooted)
}

/// Walking speed factor from chill, slow and root (`speedMul`).
pub(crate) fn speed_mul(s: &Statuses, k: &Keys) -> f32 {
    let mut m = 1.0;
    for st in s.as_slice() {
        if st.id == k.s.rooted {
            return 0.0;
        } else if st.id == k.s.chill {
            m *= 1.0 - st.potency.min(0.6);
        } else if st.id == k.s.slow {
            m *= 1.0 - st.potency.min(0.7);
        }
    }
    m
}

#[inline]
fn is_cc(k: &Keys, id: StatusId) -> bool {
    id == k.s.stun || id == k.s.freeze || id == k.s.chill || id == k.s.slow || id == k.s.rooted
}

/// A status the avatar's build reads: gaining or losing it compiles the build again.
#[inline]
fn changes_build(def: &StatusDef) -> bool {
    !def.mods.is_empty() || !def.effects.is_empty()
}

/// Adds `id` to `list` or merges it into the entry `same` picks (the shared part of `apply`).
#[allow(clippy::too_many_arguments)]
fn merge(
    w: &ZoneWorld,
    list: &mut Statuses,
    same: impl Fn(&StatusInstance) -> bool,
    id: StatusId,
    dur: f32,
    potency: f32,
    stacks: u8,
    src: Option<u16>,
) {
    let Some(def) = w.db.statuses.get(id.index()) else {
        return;
    };
    let mut max = def.max_stacks.unwrap_or(MAX_STACKS);
    // Venomous: the avatar that applies a Poison may stack it higher.
    if id == w.keys.s.poison
        && let Some(build) = src.and_then(|a| w.avatars.build.get(usize::from(a)))
    {
        let more = build.totals.add_of(StatId::PoisonStacks).max(0.0) as u8;
        max = max.saturating_add(more);
    }
    if let Some(s) = list.as_mut_slice().iter_mut().find(|s| same(s)) {
        match def.stacking {
            Stacking::Stack => {
                if s.stacks < max {
                    s.stacks = max.min(s.stacks.saturating_add(stacks));
                    s.potency += potency;
                } else {
                    s.potency += potency * 0.2;
                }
                s.left = s.left.max(dur);
                s.dur = s.dur.max(dur);
            }
            Stacking::Refresh => {
                s.potency = s.potency.max(potency);
                s.stacks = s.stacks.max(stacks);
                s.left = s.left.max(dur);
                s.dur = s.dur.max(s.left);
            }
        }
        if src.is_some() {
            s.src = src;
        }
        return;
    }
    let mut s = StatusInstance::new(id, dur, potency, stacks.min(max));
    s.tick = TICK;
    s.src = src;
    list.push(s);
}

/// `apply` on an avatar.
pub(crate) fn apply_avatar(
    w: &mut ZoneWorld,
    a: usize,
    id: StatusId,
    mut dur: f32,
    mut potency: f32,
    stacks: u8,
) {
    if w.avatars.life[a].dead || dur <= 0.0 {
        return;
    }
    let k = w.keys;
    if is_cc(&k, id) && w.avatars.statuses[a].has(k.s.unstoppable) {
        return;
    }
    if id == k.s.stun || id == k.s.freeze {
        dur = (dur * w.avatars.build[a].derived.cc_taken).min(1.0);
    }
    if id == k.s.chill {
        potency = potency.min(0.6);
    }
    let mut list = w.avatars.statuses[a];
    if id == k.s.unstoppable {
        let before = list.len();
        list.retain(|s| !is_cc(&k, s.id));
        if list.len() != before {
            w.avatars.dirty[a] = true;
        }
    }
    // What players put on it (`riders`) keeps its own entry, so nobody is credited with the
    // damage of a monster's status; a slow or a hold is one entry whoever it is from.
    let same = |s: &StatusInstance| s.id == id && (s.src.is_none() || is_cc(&k, id));
    if list.len() == STATUS_SLOTS && !list.as_slice().iter().any(same) && give_way(&mut list) {
        w.avatars.dirty[a] = true;
    }
    merge(w, &mut list, same, id, dur, potency, stacks, None);
    w.avatars.statuses[a] = list;
    if w.db.statuses.get(id.index()).is_some_and(changes_build) {
        w.avatars.dirty[a] = true;
    }
}

/// In a full list the player-put status with the least time left makes room; false without one.
fn give_way(list: &mut Statuses) -> bool {
    let least = list
        .as_slice()
        .iter()
        .filter(|s| s.src.is_some())
        .min_by(|x, y| x.left.total_cmp(&y.left))
        .map(|s| (s.id, s.src));
    let Some(gone) = least else {
        return false;
    };
    list.retain(|s| (s.id, s.src) != gone);
    true
}

/// The slot part of [`riders::afflict`], which has the gate and the caps: avatar `src` puts `id`
/// on avatar `b`. Each source has its own entry of a mark or damage over time. Slows and holds are
/// one entry: the stronger slow holds and an equal one renews it, so slows never add up. A full
/// list takes nothing new. False when nothing changed.
pub(crate) fn apply_from_player(
    w: &mut ZoneWorld,
    b: usize,
    id: StatusId,
    dur: f32,
    potency: f32,
    stacks: u8,
    src: u16,
) -> bool {
    let k = w.keys;
    let mut list = w.avatars.statuses[b];
    if dur <= 0.0 || is_cc(&k, id) && list.has(k.s.unstoppable) {
        return false;
    }
    let by = Some(src);
    let same = |s: &StatusInstance| s.id == id && (s.src == by || is_cc(&k, id));
    let held = list.as_slice().iter().find(|s| same(s)).copied();
    match held {
        None if list.len() == STATUS_SLOTS => return false,
        Some(s) if is_cc(&k, id) => {
            if s.potency > potency || s.potency == potency && s.left >= dur {
                return false;
            }
            if let Some(s) = list.find_mut(id) {
                (s.left, s.dur, s.potency, s.src) = (dur, dur, potency, by);
            }
        }
        _ => merge(w, &mut list, same, id, dur, potency, stacks, by),
    }
    w.avatars.statuses[b] = list;
    if held.is_none_or(|s| s.potency != potency)
        && w.db.statuses.get(id.index()).is_some_and(changes_build)
    {
        w.avatars.dirty[b] = true;
    }
    true
}

/// Ends the stun, freeze, chill, slow and root on avatar `a` (`cleanse`).
pub(crate) fn cleanse_avatar(w: &mut ZoneWorld, a: usize) {
    let k = w.keys;
    let before = w.avatars.statuses[a].len();
    w.avatars.statuses[a].retain(|s| !is_cc(&k, s.id));
    if w.avatars.statuses[a].len() != before {
        w.avatars.dirty[a] = true;
    }
}

/// Removes one harmful effect (slow, chill, root, burn, bleed, or poison) from avatar `a`.
pub(crate) fn cleanse_one_harmful(w: &mut ZoneWorld, a: usize) -> bool {
    let s = &w.keys.s;
    let harmful = [s.slow, s.chill, s.rooted, s.burn, s.bleed, s.poison];
    let list = &mut w.avatars.statuses[a];
    if let Some(id) = list
        .as_slice()
        .iter()
        .find(|inst| harmful.contains(&inst.id))
        .map(|inst| inst.id)
    {
        list.remove(id);
        w.avatars.dirty[a] = true;
        return true;
    }
    false
}

/// Monster `m` attacks avatar `a` for `dur` seconds, or with `pet` (a pool index) that
/// companion of `a`. The latest taunt wins. Players are never taunted.
pub(crate) fn taunt(w: &mut ZoneWorld, m: usize, a: u16, pet: Option<usize>, dur: f32) {
    if w.monsters.life[m].dead || dur <= 0.0 {
        return;
    }
    let id = w.keys.s.taunted;
    w.monsters.statuses[m].remove(id);
    // The potency carries the companion's pool index plus one; 0 is the avatar itself.
    let by = pet.map_or(0.0, |p| (p + 1) as f32);
    apply_monster(w, m, id, dur, by, 1, Some(a));
    w.monsters.threat[m].add(a, 1.0);
    w.monsters.ai[m].provoked = true;
}

/// `apply` on a monster; `src` is the avatar that applied it (DoT kill credit).
pub(crate) fn apply_monster(
    w: &mut ZoneWorld,
    m: usize,
    id: StatusId,
    mut dur: f32,
    potency: f32,
    stacks: u8,
    src: Option<u16>,
) {
    if w.monsters.life[m].dead || dur <= 0.0 {
        return;
    }
    let k = w.keys;
    if id == k.s.stun || id == k.s.freeze || id == k.s.rooted {
        let info = &w.monsters.info[m];
        if info.boss() {
            dur *= 0.35;
        } else if info.elite() {
            dur *= 0.6;
        }
    }
    let mut list = w.monsters.statuses[m];
    merge(w, &mut list, |s| s.id == id, id, dur, potency, stacks, src);
    let freeze = id == k.s.chill && list.get(id).is_some_and(|s| s.potency >= FREEZE_AT);
    w.monsters.statuses[m] = list;
    if freeze {
        w.monsters.statuses[m].remove(k.s.chill);
        apply_monster(w, m, k.s.freeze, 1.5, 0.0, 1, src);
        let p = w.monsters.pos[m];
        w.events.push(
            ZoneEvent::new(ZoneEventKind::Miss, crate::zone::state::NONE, m as u16)
                .at(p.x, p.z)
                .value(miss::FROZEN)
                .flags(event_flags::TO_MONSTER),
        );
    }
}

/// `applyDot` on a monster: potency from the hit and the avatar's damage-over-time stats.
pub(crate) fn apply_dot_monster(
    w: &mut ZoneWorld,
    m: usize,
    a: usize,
    id: StatusId,
    hit: f32,
    fraction: f32,
    dur: f32,
) {
    if fraction <= 0.0 || dur <= 0.0 {
        return;
    }
    let potency = dot_potency(w, a, id, hit, fraction, dur);
    apply_monster(w, m, id, dur, potency, 1, Some(a as u16));
}

/// Damage per second of a status that deals `fraction` of `hit` over `dur` seconds, with the
/// damage-over-time stats of avatar `a`.
pub(crate) fn dot_potency(
    w: &ZoneWorld,
    a: usize,
    id: StatusId,
    hit: f32,
    fraction: f32,
    dur: f32,
) -> f32 {
    let k = w.keys;
    let totals = &w.avatars.build[a].totals;
    let bonus = 1.0 + totals.add_of(StatId::DmgDot);
    let el = if id == k.s.poison {
        Element::Poison
    } else if id == k.s.burn {
        Element::Fire
    } else {
        Element::Physical
    };
    let elem_more = totals.more_of(StatId::element_damage(el));
    hit * fraction / dur * bonus * elem_more
}

/// Monster resist to `el` (`def.resist`, capped at 0.7 for DoTs).
pub(crate) fn monster_resist(w: &ZoneWorld, m: usize, el: Element) -> f32 {
    w.db.monsters
        .get(w.monsters.info[m].def.index())
        .and_then(|d| d.resist.iter().find(|r| r.0 == el))
        .map_or(0.0, |r| r.1)
}

/// The status system: avatars first, then monsters (`update`).
pub fn run(w: &mut ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if w.avatars.used[a] && !w.avatars.life[a].dead {
            run_avatar(w, a);
        }
    }
    for m in 0..w.monsters.used.len() {
        if w.monsters.used[m] && !w.monsters.life[m].dead {
            run_monster(w, m);
        }
    }
}

fn run_avatar(w: &mut ZoneWorld, a: usize) {
    let dt = w.dt;
    let db = w.db;
    let k = w.keys;
    let mut list = w.avatars.statuses[a];
    if list.is_empty() {
        return;
    }
    let vuln = if list.has(k.s.vulnerable) { 1.2 } else { 1.0 };
    for i in 0..list.len() {
        let s = &mut list.as_mut_slice()[i];
        s.left -= dt;
        let id = s.id;
        let potency = s.potency;
        let dot = db.statuses.get(id.index()).and_then(|d| d.dot);
        if let Some(by) = s.src {
            s.tick -= dt;
            while list.as_slice()[i].tick <= 0.0 && !w.avatars.life[a].dead {
                list.as_mut_slice()[i].tick += TICK;
                let blow = dot.filter(|_| potency > 0.0).map(|el| (el, potency * TICK));
                if !riders::tick(w, usize::from(by), a, blow) {
                    // The gate is shut: all that source put on ends with this tick.
                    for s in list.as_mut_slice().iter_mut().filter(|s| s.src == Some(by)) {
                        (s.left, s.tick) = (0.0, TICK);
                    }
                }
            }
        } else if let Some(el) = dot
            && potency > 0.0
        {
            s.tick -= dt;
            while list.as_slice()[i].tick <= 0.0 && !w.avatars.life[a].dead {
                list.as_mut_slice()[i].tick += TICK;
                let resist = w.avatars.build[a].derived.resist.get(el);
                let amount = dot_amount(potency * TICK * (1.0 - resist) * vuln);
                combat::damage_avatar(w, a, amount, crate::zone::state::NONE, el, event_flags::DOT);
            }
        }
        if id == k.s.mending {
            combat::heal_avatar(w, a, potency * dt, true);
        }
    }
    if w.avatars.life[a].dead {
        return;
    }
    // A Barrier that adds up does not time out (`barrierAdds`).
    if w.avatars.life[a].barrier > 0.0
        && soak::barrier_cap(w, a) > 0.0
        && let Some(s) = list.find_mut(k.s.warded)
        && s.left <= 0.0
    {
        s.left = s.dur.max(dt);
    }
    let mut barrier_off = false;
    let mut mods_off = false;
    list.retain(|s| {
        if s.left > 0.0 {
            return true;
        }
        barrier_off |= s.id == k.s.warded;
        mods_off |= db.statuses.get(s.id.index()).is_some_and(changes_build);
        false
    });
    w.avatars.statuses[a] = list;
    if barrier_off {
        w.avatars.life[a].barrier = 0.0;
        shell::expired(w, a);
    }
    if mods_off {
        w.avatars.dirty[a] = true;
    }
}

fn run_monster(w: &mut ZoneWorld, m: usize) {
    let dt = w.dt;
    let db = w.db;
    let k = w.keys;
    let mut list = w.monsters.statuses[m];
    if list.is_empty() {
        return;
    }
    let vuln = if list.has(k.s.vulnerable) { 1.2 } else { 1.0 };
    let dr = w.monsters.info[m].dr;
    for i in 0..list.len() {
        let s = &mut list.as_mut_slice()[i];
        s.left -= dt;
        let potency = s.potency;
        let src = s.src;
        let dot = db.statuses.get(s.id.index()).and_then(|d| d.dot);
        if let Some(el) = dot
            && potency > 0.0
        {
            s.tick -= dt;
            while list.as_slice()[i].tick <= 0.0 && !w.monsters.life[m].dead {
                list.as_mut_slice()[i].tick += TICK;
                let resist = monster_resist(w, m, el).min(0.7);
                let amount = dot_amount(potency * TICK * (1.0 - resist) * vuln * (1.0 - dr));
                combat::damage_monster(w, m, amount, src, el, event_flags::DOT);
            }
        }
    }
    if w.monsters.life[m].dead {
        w.monsters.statuses[m].clear();
        return;
    }
    let mut barrier_off = false;
    list.retain(|s| {
        if s.left > 0.0 {
            return true;
        }
        barrier_off |= s.id == k.s.warded;
        false
    });
    w.monsters.statuses[m] = list;
    if barrier_off {
        w.monsters.life[m].barrier = 0.0;
    }
}

#[inline]
pub(crate) fn dot_amount(v: f32) -> u32 {
    let r = v.round();
    if r >= 1.0 { r as u32 } else { 1 }
}
