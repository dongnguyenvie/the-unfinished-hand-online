//! Soldier formations, soldier erasure and standing-soldier rules (Sketch-Guard, P8).
//!
//! - Formation toggle (`formation`): `Wall` places melee soldiers in a line between the caster
//!   and the target with `wallTough` extra life; `Volley` fires ranged soldiers together every
//!   `volleyEvery` seconds.
//! - Erase (`erase`): removes the weakest live soldier, grants `eraseGen` resource scaled by its
//!   remaining life fraction, bursts at its position (`radius`, `coef`), and when `eraseSketch`
//!   is set drafts a soldier where each foe killed by the burst stood.
//! - Standing rules: `StatId::SoldiersHold` stops soldiers from fading with time (and dismisses
//!   them if the rule is lost); [`standing_soldiers`] counts live soldiers for resource rules.

use rb_sim_content::combat::{PetAttack, PetDef, SkillDef};
use rb_sim_math::{len2, sin_cos, sqrt};

use crate::rpg::stats::StatId;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::{self, MonsterSet};
use crate::zone::systems::movement::{AVATAR_RADIUS, yaw_from_dir};
use crate::zone::systems::pets::{
    self, DraftSource, Pet, PetOrder, PetState, PetTarget, SKETCH_SLOTS, Soldier,
};
use crate::zone::systems::skills::CastCtx;
use crate::zone::systems::{combat, monster_ref_live};
use crate::zone::world::ZoneWorld;

/// Distance between adjacent melee soldiers in a Wall line.
const WALL_SPACING: f32 = 1.2;
/// Default distance in front of the caster when no target is chosen.
const WALL_FRONT: f32 = 2.5;
/// Minimum / maximum distance of the Wall line from the caster toward the target.
const WALL_MIN_DIST: f32 = 1.5;
const WALL_MAX_DIST: f32 = 6.0;

/// Active soldier formation of an avatar.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Formation {
    /// Default behaviour: no formation active.
    #[default]
    None = 0,
    /// Swordsmen (melee soldiers) stand in a line between caster and target and are tougher.
    Wall = 1,
    /// Archers (ranged soldiers) fire together on a shared volley timer.
    Volley = 2,
}

/// Fade decision for a sketch soldier in one tick.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum FadeOutcome {
    Keep,
    NormalFade,
    RuleLost,
}

/// Number of live sketch soldiers owned by avatar `a`.
pub(crate) fn standing_soldiers(w: &ZoneWorld, a: usize) -> usize {
    (0..SKETCH_SLOTS)
        .filter(|&j| {
            let pet = &w.pets.list[w.pets.sketch_slot(a, j)];
            pet.live() && pet.soldier.is_some()
        })
        .count()
}

/// Toggles avatar `a`'s soldier formation between `Wall` and `Volley` (starting at `Wall`).
pub(crate) fn toggle(w: &mut ZoneWorld, a: usize, wall_tough: f32, volley_every: f32) {
    let o = &mut w.pets.owners[a];
    o.wall_tough = wall_tough.max(0.0);
    o.volley_every = volley_every.max(0.0);
    o.formation = match o.formation {
        Formation::None | Formation::Volley => Formation::Wall,
        Formation::Wall => {
            if o.volley_t <= 0.0 {
                o.volley_t = o.volley_every;
            }
            Formation::Volley
        }
    };
}

/// Extra life multiplier for a soldier in `Wall` formation (`1.0` otherwise).
pub(crate) fn wall_tough_mul(w: &ZoneWorld, a: usize, d: &PetDef, soldier: Option<Soldier>) -> f32 {
    let o = &w.pets.owners[a];
    if o.formation == Formation::Wall && soldier.is_some() && d.attack == PetAttack::Melee {
        1.0 + o.wall_tough
    } else {
        1.0
    }
}

/// Target for the Wall line: the avatar's target, focus, pointed foe, or any live target of
/// its melee soldiers.
fn wall_target(w: &ZoneWorld, a: usize) -> Option<MonsterRef> {
    let ok = |t: MonsterRef| monster_ref_live(w, t) && pets::monster_ok(w, a, t);
    if let Some(t) = w.avatars.act[a].target.filter(|&t| ok(t)) {
        return Some(t);
    }
    let o = &w.pets.owners[a];
    if let Some(t) = o.focus.filter(|&t| ok(t)) {
        return Some(t);
    }
    if let Some(t) = o.point.filter(|&t| ok(t)) {
        return Some(t);
    }
    for j in 0..SKETCH_SLOTS {
        let p = w.pets.sketch_slot(a, j);
        let pet = &w.pets.list[p];
        if pet.live()
            && let PetTarget::Monster(t) = pet.target
            && ok(t)
        {
            return Some(t);
        }
    }
    None
}

/// Goal `(x, z, stop)` for melee soldier `p` when `Wall` formation is active.
pub(crate) fn wall_goal(w: &ZoneWorld, a: usize, p: usize) -> Option<(f32, f32, f32)> {
    if w.pets.owners[a].formation != Formation::Wall {
        return None;
    }
    let pet = w.pets.list[p];
    if !pet.live() || pet.soldier.is_none() {
        return None;
    }
    let d = pets::def(w, pet.kind)?;
    if d.attack != PetAttack::Melee {
        return None;
    }
    let mut index = 0usize;
    let mut total = 0usize;
    for j in 0..SKETCH_SLOTS {
        let q = w.pets.sketch_slot(a, j);
        let other = &w.pets.list[q];
        if other.live()
            && other.soldier.is_some()
            && pets::def(w, other.kind).is_some_and(|od| od.attack == PetAttack::Melee)
        {
            if q == p {
                index = total;
            }
            total += 1;
        }
    }
    if total == 0 {
        return None;
    }
    let mv = w.avatars.mv[a];
    let (ux, uz, dist) = if let Some(t) = wall_target(w, a) {
        let mp = w.monsters.pos[t.slot as usize];
        let (dx, dz) = (mp.x - mv.x, mp.z - mv.z);
        let l = sqrt(len2(dx, dz));
        if l > 0.05 {
            (
                dx / l,
                dz / l,
                (l * 0.5).clamp(WALL_MIN_DIST, WALL_MAX_DIST),
            )
        } else {
            let (s, c) = sin_cos(mv.yaw);
            (s, c, WALL_FRONT)
        }
    } else {
        let (s, c) = sin_cos(mv.yaw);
        (s, c, WALL_FRONT)
    };
    let (cx, cz) = (mv.x + ux * dist, mv.z + uz * dist);
    let (px, pz) = (-uz, ux);
    let offset = (index as f32 - (total - 1) as f32 * 0.5) * WALL_SPACING;
    let (gx, gz) = w.terrain.move_circle(
        cx,
        cz,
        px * offset,
        pz * offset,
        pet.radius.min(AVATAR_RADIUS),
    );
    Some((gx, gz, 0.25))
}

/// True when `pet` is a ranged soldier whose firing cadence is controlled by `Volley`.
pub(crate) fn is_volley_controlled(w: &ZoneWorld, a: usize, d: &PetDef, pet: &Pet) -> bool {
    let o = &w.pets.owners[a];
    o.formation == Formation::Volley
        && o.volley_every > 0.0
        && pet.soldier.is_some()
        && d.attack == PetAttack::Ranged
}

/// Advances the `Volley` timer for avatar `a` and fires all ranged soldiers together when ready.
pub(crate) fn tick_volley(w: &mut ZoneWorld, a: usize) {
    let o = &mut w.pets.owners[a];
    if o.formation != Formation::Volley || o.volley_every <= 0.0 {
        return;
    }
    o.volley_t -= w.dt;
    if o.volley_t > 0.0 {
        return;
    }
    let every = o.volley_every;
    while w.pets.owners[a].volley_t <= 0.0 {
        w.pets.owners[a].volley_t += every;
    }
    for j in 0..SKETCH_SLOTS {
        let p = w.pets.sketch_slot(a, j);
        let pet = w.pets.list[p];
        if !pet.live() || pet.soldier.is_none() || pet.action {
            continue;
        }
        let (Some(d), Some(n)) = (pets::def(w, pet.kind), pets::numbers(w, a, p, pet.kind)) else {
            continue;
        };
        if d.attack != PetAttack::Ranged {
            continue;
        }
        let mut t = pet.target;
        if pets::target_pos(w, a, t).is_none() {
            t = PetTarget::None;
        }
        if let Some(r) = pets::pointed_target(w, a, p) {
            t = PetTarget::Monster(r);
        }
        if t == PetTarget::None && w.pets.owners[a].order != PetOrder::Heel {
            t = pets::pick(w, a, p);
        }
        let Some((tx, tz, tr)) = pets::target_pos(w, a, t) else {
            continue;
        };
        let reach = pets::range_of(d, &pet) + tr + pet.radius;
        if len2(tx - pet.x, tz - pet.z) > reach * reach {
            continue;
        }
        let q = &mut w.pets.list[p];
        q.target = t;
        q.state = PetState::Attack;
        q.yaw = yaw_from_dir(tx - q.x, tz - q.z);
        q.cd = d.cooldown;
        pets::show_strike(w, p, d, n.haste);
        pets::land_attack(w, a, p, d, &n);
    }
}

/// Checks whether soldier `p` of avatar `a` should fade or be dismissed for losing `SoldiersHold`.
pub(crate) fn check_soldier_fade(w: &mut ZoneWorld, a: usize, p: usize) -> FadeOutcome {
    let hold = w.avatars.build[a].totals.add_of(StatId::SoldiersHold) > 0.0;
    let Some(s) = &mut w.pets.list[p].soldier else {
        return FadeOutcome::Keep;
    };
    if hold {
        s.held = true;
        return FadeOutcome::Keep;
    }
    if s.held {
        return FadeOutcome::RuleLost;
    }
    s.left = s.left.saturating_sub(1);
    if s.left == 0 {
        FadeOutcome::NormalFade
    } else {
        FadeOutcome::Keep
    }
}

/// Erases the weakest live soldier of `ctx.owner`, grants `eraseGen` resource scaled by its
/// remaining life fraction, bursts at its position (`radius`, `coef`), and if `eraseSketch > 0`
/// drafts a soldier where each monster killed by the burst stood.
pub(crate) fn erase_weakest(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner as usize;
    let mut weakest: Option<(f32, f32, usize)> = None;
    for j in 0..SKETCH_SLOTS {
        let p = w.pets.sketch_slot(a, j);
        let pet = &w.pets.list[p];
        if !pet.live() || pet.soldier.is_none() {
            continue;
        }
        let better = match weakest {
            None => true,
            Some((best_hp, best_max, _)) => {
                pet.hp < best_hp || (pet.hp == best_hp && pet.max_hp < best_max)
            }
        };
        if better {
            weakest = Some((pet.hp, pet.max_hp, p));
        }
    }
    let Some((_, _, p)) = weakest else {
        return;
    };
    let pet = w.pets.list[p];
    let k = w.skills.keys;
    let frac = (pet.hp / pet.max_hp.max(1.0)).clamp(0.0, 1.0);
    let gained = ctx.val(k.erase_gen) * frac;
    if gained > 0.0 {
        combat::gain(w, a, gained, false);
    }
    let (sx, sz) = (pet.x, pet.z);
    let erased_kind = pet.kind;
    pets::despawn(w, p);

    let r = ctx.or(k.radius, 3.0);
    let mut alive_before = MonsterSet::EMPTY;
    let sketch_on_kill = ctx.val(k.erase_sketch) > 0.0;
    if sketch_on_kill {
        for m in 0..w.monsters.used.len() {
            if behaviors::near(w, ctx.owner, m, sx, sz, r) {
                alive_before.insert(m);
            }
        }
    }
    behaviors::blast_event(w, ctx.owner, sx, sz, r, ctx.element, 0);
    behaviors::hit_around(w, ctx, sx, sz, r, k.coef, 1.0, None);

    if sketch_on_kill {
        let draft_kind = def.pet.unwrap_or(erased_kind);
        let cap =
            w.db.pets
                .get(draft_kind.index())
                .map_or(0, |d| usize::from(d.cap));
        let source = if ctx.val(k.outside) > 0.0 {
            DraftSource::Extra
        } else {
            DraftSource::Skill
        };
        let seconds = ctx.val(k.duration);
        let soldier = Soldier::plain(source);
        for m in 0..w.monsters.used.len() {
            if alive_before.has(m) && w.monsters.life[m].dead {
                let mp = w.monsters.pos[m];
                pets::draft(
                    w,
                    a,
                    draft_kind,
                    1,
                    cap,
                    seconds,
                    soldier,
                    Some((mp.x, mp.z)),
                );
            }
        }
    }
}
