// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::ids::ParamId;

use crate::zone::systems::glyphs::{self};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::{CastCtx, foe};
use crate::zone::systems::{combat, pvp, status, tether};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn nova(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    // `barrierPerFoe` counts those the pulse reaches and leaves Frozen.
    let per_foe = ctx.val(k.barrier_per_foe);
    let mut reached = MonsterSet::EMPTY;
    if per_foe > 0.0 {
        let mv = w.avatars.mv[a];
        let r = ctx.or(k.radius, 3.0);
        for m in 0..w.monsters.used.len() {
            if near(w, ctx.owner, m, mv.x, mv.z, r) {
                reached.insert(m);
            }
        }
    }
    // `speak`: the caster's Words go off. A reading with no `coef` has no pulse of its own.
    if ctx.val(k.speak) > 0.0 {
        glyphs::speak(w, ctx);
    }
    if ctx.val(k.speak) <= 0.0 || ctx.val(k.coef) != 0.0 {
        pulse(w, ctx, 1.0);
    }
    refill(w, ctx);
    // After the pulse, whose hits draw threat of their own.
    if ctx.val(k.drop_threat) > 0.0 {
        combat::forget_avatar(w, ctx.owner);
    }
    let echo = ctx.val(k.echo);
    if echo != 0.0 {
        later(w, 0.35, ctx, PendingKind::Pulse { mult: echo });
    }
    let mut barrier = ctx.val(k.barrier_pct);
    if per_foe > 0.0 {
        let frozen = (0..w.monsters.used.len())
            .filter(|&m| {
                reached.has(m)
                    && !w.monsters.life[m].dead
                    && w.monsters.statuses[m].has(w.keys.s.freeze)
            })
            .count();
        barrier += per_foe * frozen.min(FROZEN_BARRIER_FOES) as f32;
    }
    if barrier != 0.0 {
        let duration = ctx.or(k.barrier_dur, 5.0);
        combat::barrier_avatar(w, a, barrier, duration);
        set_reflect(w, ctx, duration, true);
    }
    haste_self(w, ctx);
}

/// `hasteSelf`: the caster runs that much faster for `hasteDur`.
pub(super) fn haste_self(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let haste = ctx.val(k.haste_self);
    if haste != 0.0 {
        let id = w.skills.haste;
        status::apply_avatar(
            w,
            ctx.owner as usize,
            id,
            ctx.or(k.haste_dur, 3.0),
            haste,
            1,
        );
    }
}

/// `refill`: the skill gives this much resource back (Smoke Pouch, Hook and Line's landing).
pub(super) fn refill(w: &mut ZoneWorld, ctx: &CastCtx) {
    let amount = ctx.val(w.skills.keys.refill);
    if amount > 0.0 {
        combat::gain(w, ctx.owner as usize, amount, false);
    }
}

pub(super) fn pulse(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) {
    let k = w.skills.keys;
    let mv = w.avatars.mv[ctx.owner as usize];
    let column = ctx.val(k.column);
    if column > 0.0 {
        column_strike(w, ctx, column, mult);
        return;
    }
    let r = ctx.or(k.radius, 3.0);
    let (x, z) = tether::centre(w, ctx).unwrap_or((mv.x, mv.z));
    hit_around(w, ctx, x, z, r, k.coef, mult, None);
}

/// A nova's `column`: in place of the ring, a straight line that long toward the aim, `width`
/// to each side (Chimney). Blasts along it mark where it fell.
pub(super) fn column_strike(w: &mut ZoneWorld, ctx: &CastCtx, length: f32, mult: f32) {
    let k = w.skills.keys;
    let half = ctx.or(k.width, COLUMN_WIDTH);
    lane_strike(w, ctx, ctx, length, half, k.coef, mult);
}

/// Every foe along a line `length` long from the caster toward the aim, `half` to each side, takes
/// the blow of `ctx` (of `burning` when it is a Burning monster) with the coefficient `coef` names.
pub(crate) fn lane_strike(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    burning: &CastCtx,
    length: f32,
    half: f32,
    coef: ParamId,
    mult: f32,
) {
    let a = ctx.owner as usize;
    let mv = w.avatars.mv[a];
    let from = (mv.x, mv.z);
    let to = (mv.x + ctx.aim.dir_x * length, mv.z + ctx.aim.dir_z * length);
    let in_line = |x: f32, z: f32, radius: f32| {
        let reach = half + radius;
        segment_distance2(from, to, (x, z)) < reach * reach
    };
    let marks = (length / (half * 2.0)).ceil().clamp(1.0, 8.0) as u32;
    for i in 0..marks {
        let f = (i as f32 + 0.5) / marks as f32;
        let (x, z) = (from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f);
        blast_event(w, ctx.owner, x, z, half, ctx.element, 0);
    }
    for m in 0..w.monsters.used.len() {
        let p = w.monsters.pos[m];
        if foe(w, ctx.owner, m) && in_line(p.x, p.z, w.monsters.info[m].radius) {
            let cast = if w.monsters.statuses[m].has(w.keys.s.burn) {
                burning
            } else {
                ctx
            };
            hit(w, cast, m, coef, mult, None, false);
        }
    }
    for b in 0..w.avatars.used.len() {
        let p = w.avatars.mv[b];
        if b != a
            && w.avatars.used[b]
            && !w.avatars.life[b].dead
            && in_line(p.x, p.z, AVATAR_RADIUS)
            && pvp::can_damage(w, a, b)
        {
            hit_player(w, ctx, b, coef, mult, false);
        }
    }
    for q in 0..w.pets.companion_base() {
        let pet = &w.pets.list[q];
        if pet.live() && usize::from(pet.owner) != a && in_line(pet.x, pet.z, pet.radius) {
            hit_pet(w, ctx, q, coef, mult);
        }
    }
}
