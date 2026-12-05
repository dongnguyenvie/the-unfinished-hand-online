// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_math::len2;

use crate::zone::state::NONE;
use crate::zone::systems::skills::{CastCtx, MAX_TRAPS};
use crate::zone::systems::{laid, placed, quarry, riders, switches, tally};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn trap(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    // `count` traps `line` apart, laid across the aim and centred on its point (Noose Line).
    let count = count_of(ctx, k.count, 1.0);
    let gap = ctx.val(k.line);
    for i in 0..count {
        switches::before_lay_trap(w, ctx.owner as usize);
        let off = (i as f32 - (count - 1) as f32 / 2.0) * gap;
        let trap = Trap {
            x: ctx.aim.x - ctx.aim.dir_z * off,
            z: ctx.aim.z + ctx.aim.dir_x * off,
            r: ctx.or(k.radius, 2.4),
            arm: ctx.or(k.arm, 0.6),
            left: ctx.or(k.duration, 15.0),
            ctx: *ctx,
        };
        let s = &mut w.skills;
        push(&mut s.traps, MAX_TRAPS, &mut s.dropped, trap);
    }
    switches::clamp_resource(w, ctx.owner as usize);
}

/// How near its centre a foe springs trap `t`; anywhere in it with `asTrap`.
#[inline]
fn spring_reach(w: &ZoneWorld, t: &Trap) -> f32 {
    if t.ctx.val(w.skills.keys.as_trap) > 0.0 {
        t.r
    } else {
        t.r * 0.6
    }
}

/// Trap `t` springs. With `layAgain` it is laid again, with `layUnder` under a foe it did not catch:
/// what lies there afterwards.
fn sprang(w: &mut ZoneWorld, mut t: Trap) -> Option<Trap> {
    let a = usize::from(t.ctx.owner);
    let caught = spring_trap(w, &t);
    laid::sprang(w, a, (t.x, t.z));
    if !laid::again(w, a) {
        return None;
    }
    let k = w.skills.keys;
    t.arm = t.ctx.or(k.arm, 0.6).max(laid::AGAIN_ARM);
    t.left = t.ctx.or(k.duration, 15.0);
    if let Some(m) = laid::under(w, a, (t.x, t.z), |m| caught.has(m)) {
        (t.x, t.z) = (w.monsters.pos[m].x, w.monsters.pos[m].z);
        t.arm = laid::UNDER_ARM;
    }
    Some(t)
}

/// Springs the trap at `i` now. False when nothing is laid in its place. It gives back resource as
/// one a foe sprang, with `held` only what it held back.
fn spring_at(w: &mut ZoneWorld, i: usize, held: bool) -> bool {
    let t = w.skills.traps[i];
    let a = usize::from(t.ctx.owner);
    let again = if let Some(t) = sprang(w, t) {
        w.skills.traps[i] = t;
        true
    } else {
        w.skills.traps.remove(i);
        false
    };
    switches::on_sprung(w, a, held);
    again
}

/// `springs`: a blast springs at once the traps and cords of its caster that its circle
/// `(x, z, r)` touches, that many at most.
pub(super) fn spring_all(w: &mut ZoneWorld, ctx: &CastCtx, x: f32, z: f32, r: f32) {
    let most = ctx.val(w.skills.keys.springs).round().clamp(0.0, 64.0) as u32;
    if most == 0 {
        return;
    }
    let held = ctx.val(w.skills.keys.spring_held) > 0.0;
    let mut n = 0;
    let (mut i, mut end) = (0, w.skills.traps.len());
    while i < end && n < most {
        let t = w.skills.traps[i];
        let reach = r + spring_reach(w, &t);
        if t.ctx.owner == ctx.owner && len2(t.x - x, t.z - z) <= reach * reach {
            n += 1;
            if spring_at(w, i, held) {
                i += 1;
            } else {
                end -= 1;
            }
        } else {
            i += 1;
        }
    }
    placed::spring_cords(w, usize::from(ctx.owner), (x, z, r), most - n, held);
}

/// `snagPull`: every monster within that range of `(x, z)` is dragged there, as far as it can be
/// moved. What is dragged over an armed trap of the caster springs it, and its marks count the way.
/// Players are never moved.
pub(crate) fn snag(w: &mut ZoneWorld, ctx: &CastCtx, (x, z): (f32, f32)) {
    let a = ctx.owner;
    if w.avatars.life[usize::from(a)].dead {
        return;
    }
    let reach = ctx.val(w.skills.keys.snag_pull);
    for m in 0..w.monsters.used.len() {
        if !near(w, a, m, x, z, reach) || w.monsters.life[m].under || rooted(w, m) {
            continue;
        }
        let was = w.monsters.pos[m];
        drag(w, m, x, z);
        let (from, to) = ((was.x, was.z), (w.monsters.pos[m].x, w.monsters.pos[m].z));
        if from == to {
            continue;
        }
        let ai = &mut w.monsters.ai[m];
        ai.push_x = 0.0;
        ai.push_z = 0.0;
        let body = w.monsters.info[m].radius;
        let over = w.skills.traps.iter().position(|t| {
            let r = spring_reach(w, t) + body;
            t.ctx.owner == a && t.arm <= EPSILON && segment_distance2(from, to, (t.x, t.z)) < r * r
        });
        if let Some(i) = over {
            // It passes over the trap, and is there when that springs.
            (w.monsters.pos[m].x, w.monsters.pos[m].z) = (w.skills.traps[i].x, w.skills.traps[i].z);
            spring_at(w, i, false);
            if !w.monsters.life[m].dead {
                (w.monsters.pos[m].x, w.monsters.pos[m].z) = to;
            }
        }
        placed::swept(w, m, from, to);
    }
}

/// Returns the monsters it caught.
fn spring_trap(w: &mut ZoneWorld, t: &Trap) -> MonsterSet {
    let ctx = t.ctx;
    let k = w.skills.keys;
    blast_event(w, ctx.owner, t.x, t.z, t.r, ctx.element, 0);
    // `snare`: it holds one foe, the nearest of those that sprang it, and with `mark` Marks it.
    let a = usize::from(ctx.owner);
    if ctx.val(k.snare) <= 0.0 {
        // The doses waiting on who it catches land before its blow.
        let mut all = MonsterSet::EMPTY;
        for m in 0..w.monsters.used.len() {
            if near(w, ctx.owner, m, t.x, t.z, t.r) {
                all.insert(m);
                laid::step_monster(w, a, m);
            }
        }
        for b in 0..w.avatars.used.len() {
            if avatar_near(w, a, b, t.x, t.z, t.r) {
                laid::step(w, a, tally::Debtor::Avatar(b as u16));
            }
        }
        hit_around(w, &ctx, t.x, t.z, t.r, k.coef, 1.0, Some((t.x, t.z)));
        return all;
    }
    let reach = spring_reach(w, t);
    let mut one = MonsterSet::EMPTY;
    let caught = closest(w, ctx.owner, t.x, t.z, |w, m, _| {
        near(w, ctx.owner, m, t.x, t.z, reach)
    });
    if riders::on(w, &ctx)
        && let Some((b, d2)) = riders::nearest(w, a, t.x, t.z, reach)
        && caught.is_none_or(|m| {
            let p = &w.monsters.pos[m];
            d2 < len2(p.x - t.x, p.z - t.z)
        })
    {
        laid::step(w, a, tally::Debtor::Avatar(b as u16));
        hit_player(w, &ctx, b, k.coef, 1.0, false);
        let potency = ctx.val(k.mark);
        if potency > 0.0 {
            let (id, seconds) = (w.skills.marked, ctx.or(k.mark_dur, 8.0));
            riders::afflict(w, a, b, id, seconds, potency, 1);
        }
        return one;
    }
    if let Some(m) = caught {
        one.insert(m);
        laid::step_monster(w, a, m);
        hit(w, &ctx, m, k.coef, 1.0, Some((t.x, t.z)), false);
        let potency = ctx.val(k.mark);
        if potency > 0.0 {
            quarry::mark(w, ctx.owner as usize, m, potency, &ctx.params);
        }
    }
    one
}

pub(super) fn run_traps(w: &mut ZoneWorld) {
    let dt = w.dt;
    let mut keep = 0;
    let mut sprung_owners = [NONE; MAX_TRAPS];
    let mut sprung_len = 0;
    for i in 0..w.skills.traps.len() {
        let mut t = w.skills.traps[i];
        t.left -= dt;
        t.arm -= dt;
        let reach = spring_reach(w, &t);
        let touched = t.arm <= EPSILON
            && ((0..w.monsters.used.len()).any(|m| near(w, t.ctx.owner, m, t.x, t.z, reach))
                || riders::on(w, &t.ctx) && {
                    let a = usize::from(t.ctx.owner);
                    (0..w.avatars.used.len()).any(|b| avatar_near(w, a, b, t.x, t.z, reach))
                });
        if touched {
            if sprung_len < MAX_TRAPS {
                sprung_owners[sprung_len] = t.ctx.owner;
                sprung_len += 1;
            }
            // `layAgain`: a fresh one may lie there afterwards.
            let Some(fresh) = sprang(w, t) else {
                continue;
            };
            t = fresh;
        }
        if t.left > EPSILON {
            w.skills.traps[keep] = t;
            keep += 1;
        }
    }
    w.skills.traps.truncate(keep);
    for &owner in &sprung_owners[..sprung_len] {
        switches::on_trap_sprung(w, usize::from(owner));
    }
}
