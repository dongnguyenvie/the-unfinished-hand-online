// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::SkillDef;
use rb_sim_math::{len2, sqrt};

use crate::rpg::build::CompiledParams;
use crate::zone::state::MonsterRef;
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::{Aim, CastCtx, foe};
use crate::zone::systems::{monster_ref_live, pets, status};
use crate::zone::world::ZoneWorld;

use super::*;

/// Whom a `swap` trades places with.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Partner {
    #[default]
    None,
    /// A creature of the caster, by its pet pool slot.
    Pet(u16),
    Monster(MonsterRef),
}

/// `with` from which a swap also takes a sketch soldier (0: only a companion).
const WITH_SOLDIER: f32 = 1.0;
/// `with` from which a swap also takes a monster. Below it only a creature of the caster; a
/// swap with a foe takes one of those too.
const WITH_FOE: f32 = 2.0;

/// The partner of a `swap` cast and the cast's aim turned onto where it stands: of those within
/// `range` that no wall hides, the one nearest the aim point (ties: the first in pool order,
/// the caster's creatures before monsters). Players are never swapped, and neither is a monster
/// that cannot be moved or is under the ground. `None`: nobody, so the skill is not cast.
pub(crate) fn swap_partner(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &CompiledParams,
    aim: &Aim,
) -> Option<(Partner, Aim)> {
    let k = &w.skills.keys;
    let range = params.get(k.swap_range).unwrap_or(def.range);
    let with = params.get(k.swap_with).unwrap_or(0.0);
    let mv = w.avatars.mv[a];
    let mut best: Option<(f32, Partner, f32, f32)> = None;
    let mut offer = |partner: Partner, x: f32, z: f32, radius: f32| {
        let reach = range + radius;
        let score = len2(x - aim.x, z - aim.z);
        if len2(x - mv.x, z - mv.z) <= reach * reach
            && best.is_none_or(|(s, ..)| score < s)
            && w.terrain.is_line_walkable(mv.x, mv.z, x, z)
        {
            best = Some((score, partner, x, z));
        }
    };
    // The roster slots come first among a caster's own, then the soldiers'. The story
    // companion's slot is not among them.
    let mine = if with >= WITH_SOLDIER {
        pets::POOL_PER_AVATAR
    } else {
        pets::PET_SLOTS
    };
    for i in 0..mine {
        let p = w.pets.owned_slot(a, i);
        let pet = &w.pets.list[p];
        if pet.live() {
            offer(Partner::Pet(p as u16), pet.x, pet.z, pet.radius);
        }
    }
    if with >= WITH_FOE {
        for m in 0..w.monsters.used.len() {
            if !foe(w, a as u16, m) || w.monsters.life[m].under || rooted(w, m) {
                continue;
            }
            let Some(r) = w.monster_ref(m as u16) else {
                continue;
            };
            let p = &w.monsters.pos[m];
            offer(Partner::Monster(r), p.x, p.z, w.monsters.info[m].radius);
        }
    }
    let (_, partner, x, z) = best?;
    let (dx, dz) = (x - mv.x, z - mv.z);
    let d = sqrt(len2(dx, dz));
    let (dir_x, dir_z) = if d > 1.0e-3 {
        (dx / d, dz / d)
    } else {
        (aim.dir_x, aim.dir_z)
    };
    let target = match partner {
        Partner::Monster(r) => Some(r),
        _ => None,
    };
    Some((
        partner,
        Aim {
            x,
            z,
            dir_x,
            dir_z,
            target,
        },
    ))
}

/// `swap`: the caster and its partner trade places. Around where the partner arrives, foes are
/// thrown back (`knock`) and hurt (`coef`); a creature of the caster then taunts them
/// (`taunt`), a swapped monster is Stunned (`stun`).
pub(super) fn swap(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let from = w.avatars.mv[a];
    let (to, radius) = match ctx.partner {
        Partner::None => return,
        Partner::Pet(p) => match w.pets.list.get(p as usize) {
            Some(pet) if pet.live() => ((pet.x, pet.z), pet.radius),
            _ => return,
        },
        Partner::Monster(r) => {
            if !monster_ref_live(w, r) {
                return;
            }
            let m = r.slot as usize;
            let p = &w.monsters.pos[m];
            ((p.x, p.z), w.monsters.info[m].radius)
        }
    };
    // Each takes the other's spot, pushed off a wall its own body would overlap.
    let mine = w.terrain.move_circle(to.0, to.1, 0.0, 0.0, AVATAR_RADIUS);
    let theirs = w.terrain.move_circle(from.x, from.z, 0.0, 0.0, radius);
    (w.avatars.mv[a].x, w.avatars.mv[a].z) = mine;
    match ctx.partner {
        Partner::Pet(p) => {
            let pet = &mut w.pets.list[p as usize];
            (pet.x, pet.z) = theirs;
            pet.target = pets::PetTarget::None;
            pet.state = pets::PetState::Follow;
            pet.action = false;
        }
        Partner::Monster(r) => {
            let m = r.slot as usize;
            (w.monsters.pos[m].x, w.monsters.pos[m].z) = theirs;
            let ai = &mut w.monsters.ai[m];
            ai.push_x = 0.0;
            ai.push_z = 0.0;
            // Being moved angers it.
            ai.provoked = true;
            w.monsters.threat[m].add(ctx.owner, 1.0);
        }
        Partner::None => {}
    }
    swap_wake(w, ctx, theirs);
    if let Partner::Monster(r) = ctx.partner {
        let stun = ctx.val(w.keys.p.stun);
        if stun > 0.0 && monster_ref_live(w, r) {
            let dur = stun * w.avatars.build[a].derived.status_duration;
            let id = w.keys.s.stun;
            status::apply_monster(w, r.slot as usize, id, dur, 0.0, 1, Some(ctx.owner));
        }
    }
}

/// What a swap does to the foes around where its partner arrives (the swapped monster aside).
fn swap_wake(w: &mut ZoneWorld, ctx: &CastCtx, at: (f32, f32)) {
    let k = w.skills.keys;
    let r = ctx.val(k.radius);
    if r <= 0.0 {
        return;
    }
    let (knock, taunt) = (ctx.val(w.keys.p.knock), ctx.val(w.keys.p.taunt));
    let moved = match ctx.partner {
        Partner::Monster(m) => Some(m.slot as usize),
        _ => None,
    };
    let mut near_it = MonsterSet::EMPTY;
    for m in 0..w.monsters.used.len() {
        if Some(m) != moved && near(w, ctx.owner, m, at.0, at.1, r) {
            near_it.insert(m);
        }
    }
    // A blow carries the knock with it; the taunt and the stun are the swap's own.
    let blow = ctx.val(k.coef) != 0.0;
    let mut struck = *ctx;
    struck.params.set(w.keys.p.taunt, 0.0);
    struck.params.set(w.keys.p.stun, 0.0);
    for m in 0..w.monsters.used.len() {
        if !near_it.has(m) {
            continue;
        }
        if blow {
            hit(w, &struck, m, k.coef, 1.0, Some(at), false);
        } else if knock != 0.0 && !rooted(w, m) {
            let p = w.monsters.pos[m];
            let (dx, dz) = (p.x - at.0, p.z - at.1);
            let d = sqrt(len2(dx, dz));
            let (dx, dz) = if d > 1.0e-3 {
                (dx / d, dz / d)
            } else {
                (ctx.aim.dir_x, ctx.aim.dir_z)
            };
            let ai = &mut w.monsters.ai[m];
            ai.push_x = dx * knock;
            ai.push_z = dz * knock;
        }
        if let Partner::Pet(p) = ctx.partner
            && taunt > 0.0
        {
            status::taunt(w, m, ctx.owner, Some(p as usize), taunt);
        }
    }
}
