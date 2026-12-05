use rb_sim_content::combat::{PetPerk, PetPool};
use rb_sim_content::common::Element;
use rb_sim_content::ids::PetId;
use rb_sim_math::sin_cos;

use crate::zone::state::NONE;
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::{behaviors, companion, minions, skills};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld};

use super::*;

// ---------------------------------------------------------------------------------------------
// Lifecycle hooks

/// A fresh avatar in slot `a`: no companions, default order, bonds from the save (set later).
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let g = w.pets.list[p].generation;
        w.pets.list[p] = Pet {
            generation: g,
            ..Pet::EMPTY
        };
    }
    let c = w.pets.companion_slot(a);
    // The story companion shares its wire id with the first roster slot (a class has one or
    // the other): both go on from the higher generation, so the next body in either is new.
    let first = Pets::slot_of(a, 0);
    let g = w.pets.list[c].generation.max(w.pets.list[first].generation);
    w.pets.list[first].generation = g;
    w.pets.list[c] = Pet {
        generation: g,
        ..Pet::EMPTY
    };
    w.pets.owners[a] = PetOwner::NEW;
    orders::reset(w, a);
    companion::reset(w, a);
}

/// Avatar `a` left: its companions go with it.
pub(crate) fn leave(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        despawn(w, p);
    }
    despawn(w, w.pets.companion_slot(a));
    w.pets.owners[a] = PetOwner::NEW;
    orders::reset(w, a);
    companion::reset(w, a);
    // Nobody keeps fighting what is gone.
    forget_owner(w, a as u16);
}

/// Avatar `a` fell: its companions fall with it and come back on their timers; its sketch
/// soldiers are gone.
pub(crate) fn owner_fell(w: &mut ZoneWorld, a: usize) {
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        if w.pets.list[p].live() {
            fall(w, p, false);
        }
    }
    // The story companion falls with its avatar too.
    fall(w, w.pets.companion_slot(a), false);
    orders::owner_fell(w, a);
}

/// Restores a save onto joined avatar `a` (§4.3): companions are drawn at its side at once
/// (those that were down come back on their timers).
pub(crate) fn restore(w: &mut ZoneWorld, a: usize, save: &PetSave) {
    let n = w.pets.owners.len();
    if a >= n {
        return;
    }
    let ticks = |s: f32| skills::ticks(w, s.max(0.0)) as u32;
    let mut owner = PetOwner::NEW;
    owner.order = save.order;
    owner.bonds = save.bonds;
    for (e, s) in owner.roster.iter_mut().zip(save.roster.iter()) {
        if let Some((kind, hp, left)) = *s
            && def(w, kind).is_some()
        {
            *e = RosterEntry {
                kind: Some(kind),
                respawn: if hp > 0.0 { 0 } else { ticks(left).max(1) },
                town: 0,
                born: w.tick,
                restore_hp: if hp > 0.0 { hp.clamp(0.01, 1.0) } else { 1.0 },
            };
        }
    }
    w.pets.owners[a] = owner;
    for i in 0..PET_SLOTS {
        despawn(w, Pets::slot_of(a, i));
    }
    orders::restore(w, a, save);
    for i in 0..slots(w, a) {
        if w.pets.owners[a].roster[i].kind.is_some() && w.pets.owners[a].roster[i].respawn == 0 {
            sketch(w, a, i);
        }
    }
}

/// What a save keeps of avatar `a`'s companions.
pub(crate) fn save(w: &ZoneWorld, a: usize) -> PetSave {
    let Some(o) = w.pets.owners.get(a) else {
        return PetSave::EMPTY;
    };
    let mut s = PetSave {
        order: if o.order == PetOrder::Heel {
            PetOrder::Guard
        } else {
            o.order
        },
        bonds: o.bonds,
        ..PetSave::EMPTY
    };
    orders::save(w, a, &mut s);
    let open = slots(w, a);
    for (i, e) in o.roster.iter().enumerate() {
        let Some(kind) = e.kind else {
            continue;
        };
        let p = &w.pets.list[Pets::slot_of(a, i)];
        s.roster[i] = Some(if p.live() {
            (kind, (p.hp / p.max_hp.max(1.0)).clamp(0.01, 1.0), 0.0)
        } else if e.town > 0 || (i >= open && e.respawn == 0) {
            (kind, e.restore_hp.clamp(0.01, 1.0), 0.0)
        } else {
            (kind, 0.0, e.respawn as f32 * w.dt)
        });
    }
    s
}

/// Avatar `a` shares a kill of a monster of `level`: each kind it has out gains bond xp.
pub(crate) fn on_kill(w: &mut ZoneWorld, a: usize, level: u8) {
    if a >= w.pets.owners.len() {
        return;
    }
    let gain = 2 + u32::from(level) / 4;
    for i in 0..PET_SLOTS {
        let p = Pets::slot_of(a, i);
        if !w.pets.list[p].live() {
            continue;
        }
        let k = w.pets.list[p].kind.index();
        let Some(b) = w.pets.owners[a].bonds.get_mut(k) else {
            continue;
        };
        if b.level >= BOND_CAP {
            continue;
        }
        b.xp += gain;
        while b.level < BOND_CAP && b.xp >= bond_to_next(b.level) {
            b.xp -= bond_to_next(b.level);
            b.level += 1;
        }
        let level = b.level;
        w.pets.list[p].bond = level;
    }
}

/// Monsters fighting pet `p` drop it.
pub(in crate::zone::systems) fn forget_pet(w: &mut ZoneWorld, p: usize) {
    let tag = p as u16 + 1;
    for m in 0..w.monsters.used.len() {
        if w.monsters.used[m] && w.monsters.ai[m].pet == tag {
            let ai = &mut w.monsters.ai[m];
            ai.pet = 0;
            ai.pet_threat = 0.0;
            ai.on_pet = false;
        }
    }
}

pub(in crate::zone::systems) fn forget_owner(w: &mut ZoneWorld, a: u16) {
    for o in &mut w.pets.owners {
        if o.foe == a {
            o.foe = NONE;
            o.foe_t = 0.0;
        }
    }
}

/// Empties pool slot `p` (no corpse).
pub(in crate::zone::systems) fn despawn(w: &mut ZoneWorld, p: usize) {
    if p >= w.pets.list.len() {
        return;
    }
    if w.pets.list[p].used {
        forget_pet(w, p);
    }
    let g = w.pets.list[p].generation;
    w.pets.list[p] = Pet {
        generation: g,
        ..Pet::EMPTY
    };
}

/// Companion `p` falls (a soldier also when its time is up): a corpse for a moment; a
/// companion's entry starts its timer.
pub(in crate::zone::systems) fn fall(w: &mut ZoneWorld, p: usize, event: bool) {
    let pet = w.pets.list[p];
    if !pet.live() {
        return;
    }
    let a = pet.owner as usize;
    // Its numbers while it still stands (a burst is a share of its own hit).
    let burst = if event {
        let v = match pet.soldier {
            Some(s) => s.burst,
            None => perk(w, a, pet.kind, PetPerk::Burst),
        };
        numbers(w, a, p, pet.kind)
            .filter(|_| v > 0.0)
            .map(|n| (v, n))
    } else {
        None
    };
    if pet.soldier.is_none() {
        let resummon = def(w, pet.kind).map_or(10.0, |d| d.resummon);
        let ticks = skills::ticks(w, resummon) as u32;
        if w.pets.is_companion(p) {
            companion::fell(w, a, ticks);
        } else if let Some(e) = w
            .pets
            .owners
            .get_mut(a)
            .and_then(|o| o.roster.get_mut(p - Pets::slot_of(a, 0)))
        {
            e.respawn = ticks.max(1);
            e.restore_hp = 1.0;
        }
    }
    let x = &mut w.pets.list[p];
    x.dead = true;
    x.death_t = 0.0;
    x.hp = 0.0;
    x.action = false;
    x.target = PetTarget::None;
    forget_pet(w, p);
    if event {
        w.events.push(
            ZoneEvent::new(ZoneEventKind::PetFell, a as u16, p as u16)
                .at(pet.x, pet.z)
                .value(u32::from(pet.kind.0)),
        );
    }
    if let Some((v, n)) = burst {
        burst_on_fall(w, p, a, &n, v);
    }
}

/// A fallen companion with the `burst` perk (#203), or a Rough Edges soldier that fades or
/// falls (#189), bursts in its element: every foe of its
/// owner within [`BURST_RADIUS`] takes a minion hit of `v` times its own hit (no threat: it is
/// gone). Monsters only.
fn burst_on_fall(w: &mut ZoneWorld, p: usize, a: usize, n: &PetNumbers, v: f32) {
    let pet = w.pets.list[p];
    let el = def(w, pet.kind).map_or(Element::Poison, |d| d.element);
    behaviors::blast_event(w, a as u16, pet.x, pet.z, BURST_RADIUS, el, 0);
    let base = minions::base(w, a, n.damage * v, n.weapon);
    for m in 0..w.monsters.used.len() {
        if behaviors::near(w, a as u16, m, pet.x, pet.z, BURST_RADIUS) {
            hit_monster(w, p, a, m, base, el, n.damage * 0.1, false);
        }
    }
}

/// Where pool slot `i` of an owner (`0..POOL_PER_AVATAR`) is drawn and waits, from behind the
/// owner: `(angle, distance)`. The soldiers fan out in two rows past the companions.
pub(in crate::zone::systems) fn spot(i: usize) -> (f32, f32) {
    if i < PET_SLOTS {
        ((i as f32 - 1.0) * 0.8, 1.8 + 0.5 * i as f32)
    } else {
        let j = i - PET_SLOTS;
        let mid = (SKETCH_SLOTS - 1) as f32 * 0.5;
        ((j as f32 - mid) * 0.42, 2.3 + 0.8 * (j % 2) as f32)
    }
}

/// A free place at the owner's side for pool slot `i` of avatar `a`, `r` away.
pub(in crate::zone::systems) fn beside(
    w: &ZoneWorld,
    a: usize,
    i: usize,
    r: f32,
    radius: f32,
) -> (f32, f32) {
    let mv = w.avatars.mv[a];
    let ang = mv.yaw + core::f32::consts::PI + spot(i).0;
    let (s, c) = sin_cos(ang);
    w.terrain
        .move_circle(mv.x, mv.z, -s * r, c * r, radius.min(AVATAR_RADIUS))
}

/// Draws entry `i` of avatar `a` into its pool slot, next to the owner.
pub(in crate::zone::systems) fn sketch(w: &mut ZoneWorld, a: usize, i: usize) {
    let Some(kind) = w.pets.owners[a].roster[i].kind else {
        return;
    };
    if def(w, kind).is_none() || orders::held(w, a, i) {
        return;
    }
    let bond = w.pets.owners[a]
        .bonds
        .get(kind.index())
        .map_or(1, |b| b.level);
    let restore = w.pets.owners[a].roster[i].restore_hp;
    spawn_body(w, a, Pets::slot_of(a, i), kind, i, bond, restore);
    let e = &mut w.pets.owners[a].roster[i];
    e.respawn = 0;
    e.restore_hp = 1.0;
}

/// Puts a body of `kind` of avatar `a` into pool slot `p` behind it, in formation place `i`,
/// with `restore` of its life.
pub(in crate::zone::systems) fn spawn_body(
    w: &mut ZoneWorld,
    a: usize,
    p: usize,
    kind: PetId,
    i: usize,
    bond: u8,
    restore: f32,
) {
    appear(w, a, i, p, kind, bond, None, restore, None);
}

/// Puts a new `kind` into pool slot `p`, formation place `i`, with `hp_frac` of its life; at
/// `at`, or else beside its owner.
#[allow(clippy::too_many_arguments)]
pub(in crate::zone::systems) fn appear(
    w: &mut ZoneWorld,
    a: usize,
    i: usize,
    p: usize,
    kind: PetId,
    bond: u8,
    soldier: Option<Soldier>,
    hp_frac: f32,
    at: Option<(f32, f32)>,
) {
    let Some(d) = def(w, kind) else {
        return;
    };
    let (x, z) = at.unwrap_or_else(|| beside(w, a, i, 1.6, d.radius));
    let generation = w.pets.list[p].generation.wrapping_add(1);
    let radius = d.radius * d.scale.max(0.5) * orders::bulk(w, a, kind);
    w.pets.list[p] = Pet {
        used: true,
        generation,
        owner: a as u16,
        kind,
        bond,
        x,
        z,
        yaw: w.avatars.mv[a].yaw,
        radius,
        hp: 1.0,
        max_hp: 1.0,
        cd: 0.4,
        soldier,
        ..Pet::EMPTY
    };
    if let Some(n) = numbers(w, a, p, kind) {
        let x = &mut w.pets.list[p];
        x.max_hp = n.max_hp;
        x.hp = (n.max_hp * hp_frac).max(1.0);
    }
    orders::joined(w, p);
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetSummoned, a as u16, p as u16)
            .at(x, z)
            .value(u32::from(kind.0)),
    );
}

// ---------------------------------------------------------------------------------------------
// Sketch soldiers (#189)

/// The pool slot a new soldier of `kind` from `source` takes. Under a cap (`source` other than
/// [`DraftSource::Extra`]) with `cap` of its kind and source out, the one nearest its fade is
/// drawn again. Else a free slot, then a corpse; a skill's soldier then takes a weak one's
/// place, or last the place of its own kind of draft nearest its fade. `None`: no room.
fn draft_slot(
    w: &ZoneWorld,
    a: usize,
    kind: PetId,
    cap: usize,
    source: DraftSource,
) -> Option<usize> {
    let slots = || (0..SKETCH_SLOTS).map(|j| w.pets.sketch_slot(a, j));
    let live = |p: usize, from: DraftSource| {
        let x = &w.pets.list[p];
        x.soldier.filter(|s| x.live() && s.source == from)
    };
    let oldest = |from: DraftSource, of: Option<PetId>| {
        slots()
            .filter_map(|p| {
                let s = live(p, from)?;
                of.is_none_or(|k| w.pets.list[p].kind == k)
                    .then_some((s.left, p))
            })
            .min()
            .map(|(_, p)| p)
    };
    if source != DraftSource::Extra {
        let same = slots()
            .filter(|&p| live(p, source).is_some() && w.pets.list[p].kind == kind)
            .count();
        if same >= cap {
            return oldest(source, Some(kind));
        }
    }
    slots()
        .find(|&p| !w.pets.list[p].used)
        .or_else(|| slots().find(|&p| w.pets.list[p].dead))
        .or_else(|| {
            (source != DraftSource::Aspect)
                .then(|| oldest(DraftSource::Aspect, None).or_else(|| oldest(source, None)))
                .flatten()
        })
}

/// Draws `count` sketch soldiers of `kind` for avatar `a`, as `soldier`, for `seconds` (0: the
/// kind's `fade`), at most `cap` of the kind from this source (a draft outside the cap takes
/// none). They appear at `at`, or else beside the avatar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draft(
    w: &mut ZoneWorld,
    a: usize,
    kind: PetId,
    count: u32,
    cap: usize,
    seconds: f32,
    soldier: Soldier,
    at: Option<(f32, f32)>,
) {
    let guest = soldier.source == DraftSource::Guest;
    let Some(d) = def(w, kind).filter(|d| d.pool == PetPool::Sketch || guest) else {
        return;
    };
    if !w.avatars.used.get(a).copied().unwrap_or(false) || w.avatars.life[a].dead {
        return;
    }
    let seconds = if seconds > 0.0 { seconds } else { d.fade };
    let left = skills::ticks(w, seconds).max(1) as u32;
    for _ in 0..count.min(SKETCH_SLOTS as u32) {
        let Some(p) = draft_slot(w, a, kind, cap, soldier.source) else {
            return;
        };
        despawn(w, p);
        let i = PET_SLOTS + (p - w.pets.sketch_slot(a, 0));
        appear(
            w,
            a,
            i,
            p,
            kind,
            1,
            Some(Soldier { left, ..soldier }),
            1.0,
            at,
        );
    }
    crate::zone::systems::switches::clamp_resource(w, a);
}
