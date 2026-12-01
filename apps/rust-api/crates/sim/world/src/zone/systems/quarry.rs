//! The Strider's Mark (issue #262, `docs/content/classes.md` §5): the `marked` status an avatar
//! laid, followed past the cast that laid it. A new Hunter's Mark lifts the old one ([`lift`]),
//! the Mark of a foe that dies jumps to the nearest foe (`markJump`, [`jump`]), Tumble moves it
//! to the foe the roll faces (`markMove`, [`move_to_faced`]), and the crits on it that give
//! Breath back (Deep Mark, `critRefill`). Hawk's Eye's crits Mark through its status's
//! effects, in content.
//!
//! A rule that outlives its cast is read from the build: the first learned skill that has the
//! parameter ([`learned`]).
//!
//! No allocation: the monsters and the build's skills are walked in place.

use rb_sim_content::ids::ParamId;
use rb_sim_math::sqrt;

use crate::rpg::build::CompiledParams;
use crate::rpg::damage::StatusInstance;
use crate::zone::state::{MonsterRef, Statuses};
use crate::zone::systems::behaviors::{chain_event, closest, near};
use crate::zone::systems::skills::{CastCtx, foe};
use crate::zone::systems::{combat, monster_ref_live, status};
use crate::zone::world::ZoneWorld;

/// The least cosine between the roll and a foe it faces when none is targeted.
const FACE_COS: f32 = 0.5;

/// The mark avatar `a` laid on monster `m`.
fn own(w: &ZoneWorld, a: usize, m: usize) -> Option<StatusInstance> {
    let src = Some(a as u16);
    w.monsters.statuses[m]
        .get(w.skills.marked)
        .filter(|s| s.src == src)
        .copied()
}

/// Monster `m` holds a mark of avatar `a`.
#[inline]
pub(crate) fn marked_by(w: &ZoneWorld, m: usize, a: usize) -> bool {
    own(w, a, m).is_some()
}

/// `key` on the first skill of avatar `a`'s build that holds it, with that skill's parameters.
fn learned(w: &ZoneWorld, a: usize, key: ParamId) -> Option<(f32, &CompiledParams)> {
    w.avatars.build[a].skills().iter().find_map(|s| {
        let v = s.params.get(key).filter(|v| *v > 0.0)?;
        Some((v, &s.params))
    })
}

/// Every mark avatar `a` laid is gone: the quarry changes.
pub(crate) fn lift(w: &mut ZoneWorld, a: usize) {
    let id = w.skills.marked;
    for m in 0..w.monsters.used.len() {
        if w.monsters.used[m] && marked_by(w, m, a) {
            w.monsters.statuses[m].remove(id);
        }
    }
}

fn lay(w: &mut ZoneWorld, a: usize, m: usize, seconds: f32, potency: f32) {
    let id = w.skills.marked;
    status::apply_monster(w, m, id, seconds, potency, 1, Some(a as u16));
}

/// A snare Marks monster `m`: for the `markDur` of its cast, at `potency`.
pub(crate) fn mark(w: &mut ZoneWorld, a: usize, m: usize, potency: f32, params: &CompiledParams) {
    let seconds = params.get(w.skills.keys.mark_dur).unwrap_or(8.0);
    lay(w, a, m, seconds, potency);
}

/// The Mark of dead monster `dead`, which held the statuses `had`, jumps to the nearest foe of
/// the avatar that laid it that has none of its marks, within that avatar's `markJump`. It
/// keeps its potency and the time it had left.
pub(crate) fn jump(w: &mut ZoneWorld, dead: usize, had: &Statuses) {
    let Some(mark) = had.get(w.skills.marked).copied() else {
        return;
    };
    let Some(a) = mark.src.map(usize::from) else {
        return;
    };
    if mark.left <= 0.0 || !w.avatars.used.get(a).copied().unwrap_or(false) {
        return;
    }
    if w.avatars.life[a].dead {
        return;
    }
    let Some((reach, _)) = learned(w, a, w.skills.keys.mark_jump) else {
        return;
    };
    let at = w.monsters.pos[dead];
    let next = closest(w, a as u16, at.x, at.z, |w, m, _| {
        near(w, a as u16, m, at.x, at.z, reach) && !marked_by(w, m, a)
    });
    let Some(m) = next else {
        return;
    };
    lay(w, a, m, mark.left, mark.potency);
    let to = w.monsters.pos[m];
    chain_event(w, a as u16, m as u16, (at.x, at.z), (to.x, to.z));
}

/// The foe a cast faces within `range`: its target, else the foe nearest the avatar in front
/// of the aim.
fn faced(w: &ZoneWorld, ctx: &CastCtx, range: f32) -> Option<usize> {
    let a = ctx.owner;
    let mv = w.avatars.mv[a as usize];
    let target = ctx
        .aim
        .target
        .filter(|&t| monster_ref_live(w, t) && foe(w, a, t.slot as usize))
        .map(|t: MonsterRef| t.slot as usize)
        .filter(|&m| near(w, a, m, mv.x, mv.z, range));
    target.or_else(|| {
        closest(w, a, mv.x, mv.z, |w, m, d2| {
            let p = &w.monsters.pos[m];
            let along = (p.x - mv.x) * ctx.aim.dir_x + (p.z - mv.z) * ctx.aim.dir_z;
            along >= FACE_COS * sqrt(d2) && near(w, a, m, mv.x, mv.z, range)
        })
    })
}

/// `markMove`: the caster's Mark with the most time left moves to the foe it faces. With no
/// Mark out, or one on that foe already, nothing changes.
pub(crate) fn move_to_faced(w: &mut ZoneWorld, ctx: &CastCtx, range: f32) {
    let a = ctx.owner as usize;
    let Some(to) = faced(w, ctx, range) else {
        return;
    };
    if marked_by(w, to, a) {
        return;
    }
    let mut best: Option<(usize, StatusInstance)> = None;
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        if let Some(s) = own(w, a, m)
            && best.is_none_or(|(_, b)| s.left > b.left)
        {
            best = Some((m, s));
        }
    }
    let Some((from, mark)) = best else {
        return;
    };
    w.monsters.statuses[from].remove(mark.id);
    lay(w, a, to, mark.left, mark.potency);
    let (p, q) = (w.monsters.pos[from], w.monsters.pos[to]);
    chain_event(w, ctx.owner, to as u16, (p.x, p.z), (q.x, q.z));
}

/// Avatar `a` crit monster `m`, which held its Mark when struck: `critRefill` gives resource
/// back (Deep Mark).
pub(crate) fn on_marked_crit(w: &mut ZoneWorld, a: usize) {
    if let Some((amount, _)) = learned(w, a, w.skills.keys.crit_refill) {
        combat::gain(w, a, amount, false);
    }
}
