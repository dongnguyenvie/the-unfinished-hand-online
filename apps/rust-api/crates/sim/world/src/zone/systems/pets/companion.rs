use rb_sim_content::combat::{Behavior, PetDef, SkillDef};
use rb_sim_content::ids::{ParamId, PetId};
use rb_sim_math::{len2, sin_cos};

use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::movement::{AVATAR_RADIUS, yaw_from_dir};
use crate::zone::systems::{behaviors, monster_ref_live, skills, status, vendors};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld, pack_sign};

use super::*;

// ---------------------------------------------------------------------------------------------
// Skills

/// A `summon` skill: sketch `count` of `kind`. A kind at its cap re-sketches its weakest; a
/// full roster gives up its oldest entry of another kind.
pub(crate) fn summon(w: &mut ZoneWorld, a: usize, kind: PetId, count: u32) {
    let Some(d) = def(w, kind) else {
        return;
    };
    let cap = usize::from(d.cap).min(PET_SLOTS);
    let open = slots(w, a);
    let count = orders::make_room(w, a, kind, count);
    for _ in 0..count.min(PET_SLOTS as u32) {
        let o = &w.pets.owners[a];
        let same: usize = o.roster[..open]
            .iter()
            .filter(|e| e.kind == Some(kind))
            .count();
        let pick = if same >= cap {
            // The weakest of this kind (a fallen one first).
            (0..open)
                .filter(|&i| o.roster[i].kind == Some(kind))
                .min_by(|&x, &y| {
                    let hx = frac_of(w, Pets::slot_of(a, x));
                    let hy = frac_of(w, Pets::slot_of(a, y));
                    hx.total_cmp(&hy)
                })
        } else if let Some(i) = (0..open).find(|&i| o.roster[i].kind.is_none()) {
            Some(i)
        } else {
            (0..open)
                .filter(|&i| o.roster[i].kind != Some(kind))
                .min_by_key(|&i| o.roster[i].born)
        };
        let Some(i) = pick else {
            return;
        };
        despawn(w, Pets::slot_of(a, i));
        w.pets.owners[a].roster[i] = RosterEntry {
            kind: Some(kind),
            respawn: 0,
            town: 0,
            born: w.tick,
            restore_hp: 1.0,
        };
        sketch(w, a, i);
    }
}

pub(in crate::zone::systems) fn frac_of(w: &ZoneWorld, p: usize) -> f32 {
    let x = &w.pets.list[p];
    if x.live() {
        x.hp / x.max_hp.max(1.0)
    } else {
        -1.0
    }
}

/// A `command` skill or a HUD order. `focus` is the cast's target (`Attack`).
pub(crate) fn order(w: &mut ZoneWorld, a: usize, order: PetOrder, focus: Option<MonsterRef>) {
    if order == PetOrder::Town {
        if w.pets.owners[a].roster.iter().any(|e| e.town > 0) || !vendors::has_junk(w, a) {
            return;
        }
        let Some(i) = (0..PET_SLOTS).find(|&i| w.pets.list[Pets::slot_of(a, i)].live()) else {
            return;
        };
        let p = Pets::slot_of(a, i);
        let pet = w.pets.list[p];
        let hp_frac = (pet.hp / pet.max_hp.max(1.0)).clamp(0.01, 1.0);
        let ticks = skills::ticks(w, TOWN_TIME).max(1) as u32;
        w.pets.owners[a].roster[i].restore_hp = hp_frac;
        w.pets.owners[a].roster[i].town = ticks;
        despawn(w, p);
        w.events.push(
            ZoneEvent::new(ZoneEventKind::PetOrder, a as u16, NONE)
                .at(w.avatars.mv[a].x, w.avatars.mv[a].z)
                .value(order as u32),
        );
        return;
    }
    let o = &mut w.pets.owners[a];
    o.order = order;
    match order {
        PetOrder::Attack => {
            o.focus = focus.or(w.avatars.act[a].target);
            let f = o.focus;
            for i in 0..POOL_PER_AVATAR {
                let p = w.pets.owned_slot(a, i);
                let x = &mut w.pets.list[p];
                if x.live()
                    && let Some(t) = f
                {
                    x.target = PetTarget::Monster(t);
                    x.state = PetState::Chase;
                }
            }
        }
        PetOrder::Guard | PetOrder::Heel => {
            o.focus = None;
            for i in 0..POOL_PER_AVATAR {
                let p = w.pets.owned_slot(a, i);
                let x = &mut w.pets.list[p];
                if x.live() {
                    x.target = PetTarget::None;
                    x.action = false;
                    if order == PetOrder::Heel {
                        x.state = PetState::Return;
                    }
                }
            }
        }
        PetOrder::Town => {}
    }
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetOrder, a as u16, NONE)
            .at(w.avatars.mv[a].x, w.avatars.mv[a].z)
            .value(order as u32),
    );
}

/// Latches a HUD order for the next tick.
pub(crate) fn want_order(w: &mut ZoneWorld, a: usize, o: PetOrder) {
    if let Some(x) = w.pets.owners.get_mut(a) {
        x.wanted = Some(o);
    }
}

/// Heals every live companion of `a` by `pct` of its life; with `barrier_pct`, a barrier.
pub(crate) fn mend_all(w: &mut ZoneWorld, a: usize, pct: f32, barrier_pct: f32, barrier_s: f32) {
    let heal_mul = w.avatars.build[a].derived.healing;
    for i in 0..PET_SLOTS {
        let x = &mut w.pets.list[Pets::slot_of(a, i)];
        if !x.live() {
            continue;
        }
        if pct > 0.0 {
            x.hp = (x.hp + x.max_hp * pct * heal_mul).min(x.max_hp);
        }
        if barrier_pct > 0.0 {
            x.barrier = x.barrier.max(x.max_hp * barrier_pct);
            x.barrier_t = x.barrier_t.max(barrier_s.max(1.0));
        }
    }
}

/// Monster `m` fights companion `p`, which taunted it.
pub(crate) fn taunted_to(w: &mut ZoneWorld, m: usize, p: usize) -> Option<(f32, f32, f32)> {
    let pet = w.pets.list.get(p).copied()?;
    let ai = &mut w.monsters.ai[m];
    ai.pet = p as u16 + 1;
    ai.pet_gen = pet.generation;
    Some((pet.x, pet.z, pet.radius))
}

/// Draws live companion `p` (pool slot `i` of avatar `a`) again at its owner's side.
pub(in crate::zone::systems) fn redraw_at_side(w: &mut ZoneWorld, a: usize, i: usize, p: usize) {
    let (x, z) = beside(w, a, i, 1.6, w.pets.list[p].radius);
    let q = &mut w.pets.list[p];
    q.x = x;
    q.z = z;
    q.target = PetTarget::None;
    q.state = PetState::Follow;
    q.action = false;
    forget_pet(w, p);
}

/// Every live companion of `a` jumps to its side (`recall`). With `taunt` seconds, the foes
/// within `radius` of where one arrives attack that companion.
pub(crate) fn recall(w: &mut ZoneWorld, a: usize, taunt: f32, radius: f32) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        if !w.pets.list[p].live() {
            continue;
        }
        redraw_at_side(w, a, i, p);
        if taunt <= 0.0 {
            continue;
        }
        let pet = w.pets.list[p];
        for m in 0..w.monsters.used.len() {
            if behaviors::near(w, a as u16, m, pet.x, pet.z, radius) {
                status::taunt(w, m, a as u16, Some(p), taunt);
            }
        }
    }
}

/// Sketches every fallen companion of `a` at once (Redraw, Crowded Margin).
pub(crate) fn revive_all(w: &mut ZoneWorld, a: usize) {
    for i in 0..slots(w, a) {
        let e = w.pets.owners[a].roster[i];
        if e.kind.is_some() && e.town == 0 && !w.pets.list[Pets::slot_of(a, i)].live() {
            sketch(w, a, i);
        }
    }
}

/// A timed boost (`solo`: the first live companion only).
pub(crate) fn boost(w: &mut ZoneWorld, a: usize, more: f32, haste: f32, seconds: f32, solo: bool) {
    if seconds <= 0.0 {
        return;
    }
    let o = &mut w.pets.owners[a];
    let b = if solo { &mut o.solo } else { &mut o.boost };
    b.more = b.more.max(more);
    b.haste = b.haste.max(haste);
    b.left = b.left.max(seconds);
}

/// Sic's rush on every companion: `haste` attack speed, and with `slow` a slow on their hits.
pub(crate) fn rush(
    w: &mut ZoneWorld,
    a: usize,
    haste: f32,
    slow: f32,
    slow_dur: f32,
    seconds: f32,
) {
    if seconds <= 0.0 {
        return;
    }
    let r = &mut w.pets.owners[a].rush;
    r.haste = r.haste.max(haste);
    r.slow = r.slow.max(slow);
    r.slow_dur = r.slow_dur.max(slow_dur);
    r.left = r.left.max(seconds);
}

// ---------------------------------------------------------------------------------------------
// Call and Answer (#263)

/// Makes monster `m` avatar `a`'s Pointed foe for `seconds`: every companion switches to it,
/// hits it [`POINTED_MORE`] harder and earns [`POINTED_RAPPORT`] more resource a hit.
pub(crate) fn point(w: &mut ZoneWorld, a: usize, m: usize, seconds: f32) {
    if seconds <= 0.0 {
        return;
    }
    let Some(r) = w.monster_ref(m as u16) else {
        return;
    };
    let id = w.keys.s.pointed;
    let o = &mut w.pets.owners[a];
    let old = o.point;
    if old == Some(r) {
        o.point_t = o.point_t.max(seconds);
    } else {
        o.point = Some(r);
        o.point_t = seconds;
    }
    // One Pointed foe an owner: the mark leaves the last one, unless another Tamer set it since.
    if let Some(old) = old.filter(|&t| t != r && monster_ref_live(w, t)) {
        let list = &mut w.monsters.statuses[usize::from(old.slot)];
        if list.get(id).is_some_and(|s| s.src == Some(a as u16)) {
            list.remove(id);
        }
    }
    status::apply_monster(w, m, id, seconds, 0.0, 1, Some(a as u16));
    let again = skills::ticks(w, POINT_RETOLD);
    if old != Some(r) || w.tick >= w.pets.owners[a].point_told + again {
        w.pets.owners[a].point_told = w.tick;
        let at = w.monsters.pos[m];
        w.events.push(
            ZoneEvent::new(ZoneEventKind::PackSign, a as u16, m as u16)
                .at(at.x, at.z)
                .ab(w.pets.owners[a].point_t, 0.0)
                .value(pack_sign::POINT),
        );
    }
}

/// Monster `m` is avatar `a`'s Pointed foe.
pub(crate) fn pointed(w: &ZoneWorld, a: usize, m: usize) -> bool {
    let o = &w.pets.owners[a];
    o.point_t > 0.0
        && o.point
            .is_some_and(|r| usize::from(r.slot) == m && monster_ref_live(w, r))
}

/// The Pointed foe pet `p` of owner `a` goes for: while it may fight at all, and the foe is in
/// the order's reach of the owner.
pub(in crate::zone::systems) fn pointed_target(
    w: &ZoneWorld,
    a: usize,
    p: usize,
) -> Option<MonsterRef> {
    let o = &w.pets.owners[a];
    if w.pets.is_companion(p) || !matches!(o.order, PetOrder::Attack | PetOrder::Guard) {
        return None;
    }
    let range = if o.order == PetOrder::Guard {
        GUARD
    } else {
        ASSIST
    };
    o.point.filter(|&t| {
        o.point_t > 0.0 && monster_ok(w, a, t) && {
            let mp = &w.monsters.pos[t.slot as usize];
            near_owner(w, a, mp.x, mp.z, range)
        }
    })
}

/// Pack Leader (`commandThrift`): a cast's `cost` is this much less per companion out.
pub(crate) fn thrift(w: &ZoneWorld, a: usize, params: &mut CompiledParams, cost: ParamId) {
    let per = owner_stat(w, a, StatId::CommandThrift);
    let base = params.get(cost).unwrap_or(0.0);
    if per > 0.0 && base > 0.0 {
        let less = (per * live_count(w, a) as f32).min(0.9);
        params.set(cost, base * (1.0 - less));
    }
}

/// Companions and sketch soldiers of `a` that are out.
pub(in crate::zone::systems) fn live_owned(w: &ZoneWorld, a: usize) -> usize {
    (0..POOL_PER_AVATAR)
        .filter(|&i| w.pets.list[w.pets.owned_slot(a, i)].live())
        .count()
}

/// A pounce (`command`, `order` 2) with no foe in its range or no companion to leap.
pub(crate) fn pounce_needs_target(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &CompiledParams,
    aim: &skills::Aim,
) -> bool {
    let k = w.skills.keys;
    if def.behavior != Behavior::Command
        || !(1.5..2.5).contains(&params.get(k.order).unwrap_or(0.0))
    {
        return false;
    }
    let Some(t) = aim.target.filter(|&t| monster_ok(w, a, t)) else {
        return true;
    };
    let m = t.slot as usize;
    let mp = &w.monsters.pos[m];
    let reach = def.range + w.monsters.info[m].radius + 1.0;
    !near_owner(w, a, mp.x, mp.z, reach) || live_owned(w, a) == 0
}

/// Starts the strike animation of companion `p`, for a blow that has already landed.
pub(in crate::zone::systems) fn show_strike(w: &mut ZoneWorld, p: usize, d: &PetDef, haste: f32) {
    let x = &mut w.pets.list[p];
    if !x.action {
        x.action = true;
        x.struck = true;
        x.action_t = 0.0;
        x.action_dur = (d.attack_time / haste.max(0.3)).max(0.15);
    }
}

/// Pounce: every companion and soldier leaps to monster `m` and strikes it for `coef` of a hit,
/// `pile_on` more for each one beside the first. A kind with `pounceStun` stuns it.
pub(crate) fn pounce(w: &mut ZoneWorld, a: usize, t: MonsterRef, coef: f32, pile_on: f32) {
    order(w, a, PetOrder::Attack, Some(t));
    let count = live_owned(w, a);
    if count == 0 {
        return;
    }
    let mult = coef * (1.0 + pile_on * (count - 1) as f32);
    let m = t.slot as usize;
    let mut j = 0;
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let pet = w.pets.list[p];
        if !pet.live() || !monster_ok(w, a, t) {
            continue;
        }
        let (Some(d), Some(n)) = (def(w, pet.kind), numbers(w, a, p, pet.kind)) else {
            continue;
        };
        // Around the foe, evenly, each at its own side of it.
        let (s, c) = sin_cos(core::f32::consts::TAU * j as f32 / count as f32);
        j += 1;
        let mp = w.monsters.pos[m];
        let off = w.monsters.info[m].radius + pet.radius + 0.2;
        let (nx, nz) =
            w.terrain
                .move_circle(mp.x, mp.z, c * off, s * off, pet.radius.min(AVATAR_RADIUS));
        let x = &mut w.pets.list[p];
        x.x = nx;
        x.z = nz;
        x.yaw = yaw_from_dir(mp.x - nx, mp.z - nz);
        x.target = PetTarget::Monster(t);
        x.state = PetState::Chase;
        x.action = false;
        show_strike(w, p, d, n.haste);
        strike_monster(w, p, a, m, &n, d.element, mult);
        let stun = kind_param(w, a, pet.kind, w.skills.keys.pounce_stun);
        if stun > 0.0 && monster_ok(w, a, t) {
            let id = w.keys.s.stun;
            status::apply_monster(w, m, id, stun, 0.0, 1, Some(a as u16));
        }
    }
}

/// `petStrike` (Whipcrack): each companion and soldier with a struck foe in its reach (the
/// first one before the nearest) strikes it for `coef` of a hit. Returns how many struck.
pub(crate) fn pet_strike(
    w: &mut ZoneWorld,
    a: usize,
    struck: &behaviors::MonsterSet,
    first: usize,
    coef: f32,
) -> u32 {
    let mut count = 0;
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let pet = w.pets.list[p];
        if !pet.live() {
            continue;
        }
        let (Some(d), Some(n)) = (def(w, pet.kind), numbers(w, a, p, pet.kind)) else {
            continue;
        };
        let reach = range_of(d, &pet) + pet.radius + PET_STRIKE_SLACK;
        // The squared distance to a struck foe in this one's reach.
        let in_reach = |w: &ZoneWorld, m: usize| {
            if !struck.has(m) || !skills::foe(w, a as u16, m) {
                return None;
            }
            let mp = &w.monsters.pos[m];
            let d2 = len2(mp.x - pet.x, mp.z - pet.z);
            let r = reach + w.monsters.info[m].radius;
            (d2 <= r * r).then_some(d2)
        };
        let target = if in_reach(w, first).is_some() {
            Some(first)
        } else {
            let mut best = None;
            let mut best_d = f32::MAX;
            for m in 0..w.monsters.used.len() {
                if let Some(d2) = in_reach(w, m)
                    && d2 < best_d
                {
                    best = Some(m);
                    best_d = d2;
                }
            }
            best
        };
        let Some(m) = target else {
            continue;
        };
        let mp = w.monsters.pos[m];
        w.pets.list[p].yaw = yaw_from_dir(mp.x - pet.x, mp.z - pet.z);
        show_strike(w, p, d, n.haste);
        strike_monster(w, p, a, m, &n, d.element, coef);
        count += 1;
    }
    count
}

/// `petFollow` on a leap (Bound): every companion and soldier lands at the owner's side. Unlike
/// a recall it keeps the foes it holds.
pub(crate) fn follow_leap(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let pet = w.pets.list[p];
        if !pet.live() {
            continue;
        }
        let (x, z) = beside(w, a, i, 1.6, pet.radius);
        let q = &mut w.pets.list[p];
        q.x = x;
        q.z = z;
        q.state = if q.target == PetTarget::None {
            PetState::Follow
        } else {
            PetState::Chase
        };
        q.action = false;
    }
}

/// Records a hit on monster `m` by the owner, or with `by_pet` by a companion. True when the
/// other side hit it within [`TANDEM_WINDOW`]: both marks are spent on a Tandem strike.
pub(crate) fn tandem_mark(w: &mut ZoneWorld, a: usize, m: usize, by_pet: bool) -> bool {
    let Some(r) = w.monster_ref(m as u16) else {
        return false;
    };
    let o = &mut w.pets.owners[a];
    let (mine, other) = if by_pet {
        (&mut o.pet_marks, &mut o.own_marks)
    } else {
        (&mut o.own_marks, &mut o.pet_marks)
    };
    if let Some(x) = other.iter_mut().find(|x| x.foe == Some(r)) {
        *x = TandemMark::default();
        if let Some(y) = mine.iter_mut().find(|y| y.foe == Some(r)) {
            *y = TandemMark::default();
        }
        return true;
    }
    // This foe's mark again, else the one that runs out first.
    let slot = mine
        .iter()
        .position(|x| x.foe == Some(r))
        .or_else(|| (0..TANDEM_MARKS).min_by(|&x, &y| mine[x].left.total_cmp(&mine[y].left)));
    if let Some(i) = slot {
        mine[i] = TandemMark {
            foe: Some(r),
            left: TANDEM_WINDOW,
        };
    }
    false
}
