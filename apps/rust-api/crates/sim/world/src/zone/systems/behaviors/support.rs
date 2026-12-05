// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::SkillDef;
use rb_sim_content::common::Element;
use rb_sim_math::len2;

use crate::zone::systems::glyphs::{self, Pen, Word};
use crate::zone::systems::skills::{CastCtx, Reflect, Undying, dir_from_yaw, ticks};
use crate::zone::systems::{ally_effects, combat, pvp, resource, status, wave};
use crate::zone::world::ZoneWorld;

use super::*;

/// `buff`: the skill's status for `duration`, on the caster and (`allies`) the party near.
/// `drum` gives War Drum's attack speed in its place, `allyHeal` also heals them that share of
/// their life, and `undying` keeps the caster standing for the duration.
pub(super) fn buff(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let duration = ctx.or(k.duration, 6.0);
    wave::arm(w, ctx, duration);
    let drum = ctx.val(k.drum);
    let (status, potency) = if drum > 0.0 {
        (Some(w.skills.wardrum), drum)
    } else {
        (def.status, ctx.val(k.potency))
    };
    let (radius, heal) = (ctx.val(k.allies), ctx.val(k.ally_heal));
    let least_reach = ctx.val(k.least_life);
    let least_target = (least_reach > 0.0).then(|| ally_effects::least_life(w, a, least_reach));
    let cleanse = ctx.val(k.cleanse) > 0.0;
    for b in 0..w.avatars.used.len() {
        let hit = match least_target {
            Some(t) => b == t,
            None => b == a || ally_near(w, a, b, radius),
        };
        if !hit {
            continue;
        }
        if let Some(id) = status {
            status::apply_avatar(w, b, id, duration, potency, 1);
        }
        if heal > 0.0 {
            let max = w.avatars.life[b].max_hp;
            combat::heal_avatar(w, b, max * heal, true);
        }
        if cleanse && least_target.is_some() {
            status::cleanse_avatar(w, b);
        }
    }
    // The Red Pen's forks hold as long as its status does.
    if let Some(id) = status {
        let (extra_jumps, kill_refill) = (ctx.val(k.extra_jumps), ctx.val(k.kill_refill));
        let pen = &mut w.skills.avatars[a].pen;
        if extra_jumps > 0.0 || kill_refill > 0.0 {
            *pen = Some(Pen {
                status: id,
                extra_jumps,
                kill_refill,
            });
        } else if pen.is_some_and(|p| p.status == id) {
            *pen = None;
        }
    }
    // Hawk's Eye: Steady for as long as the buff.
    if ctx.val(k.always_steady) > 0.0 {
        resource::make_steady(w, a, duration);
    }
    if ctx.val(k.undying) > 0.0 {
        let until = w.tick + ticks(w, duration);
        w.skills.avatars[a].undying = Undying {
            until,
            held: 0.0,
            heal: ctx.val(k.undying_heal),
        };
    }
}

/// Avatar `b` is a living party member of `a` within `radius` (0: nobody).
pub(crate) fn ally_near(w: &ZoneWorld, a: usize, b: usize, radius: f32) -> bool {
    let party = w.avatars.party[a];
    if radius <= 0.0
        || party == 0
        || !w.avatars.used[b]
        || w.avatars.life[b].dead
        || w.avatars.party[b] != party
    {
        return false;
    }
    let (mv, at) = (w.avatars.mv[a], w.avatars.mv[b]);
    len2(at.x - mv.x, at.z - mv.z) <= radius * radius
}

pub(super) fn heal(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let target = ally_effects::least_life(w, a, ctx.val(k.least_life));
    let duration = ctx.or(k.duration, 3.0).max(w.dt);
    let pct = ctx.or(k.pct, 0.3);
    // A heal bought with vented Heat heals nothing when there was none.
    if pct > 0.0 {
        let potency = w.avatars.life[target].max_hp * pct / duration;
        let mending = w.keys.s.mending;
        status::apply_avatar(w, target, mending, duration, potency, 1);
    }
    // Checkpoint Restore: the life lost in the last `rewind` seconds comes back at once.
    let rewind = ctx.val(k.rewind);
    if rewind > 0.0 {
        rewind_life(w, target, rewind);
    }
    if ctx.val(k.least_life) > 0.0 && ctx.val(k.cleanse) > 0.0 {
        status::cleanse_avatar(w, target);
    }
    if ctx.val(k.coef_word) > 0.0 {
        let t_mv = w.avatars.mv[target];
        let word = w.skills.avatars[a].last_word;
        glyphs::write(w, ctx, t_mv.x, t_mv.z, word);
    }
    let echo_reach = ctx.val(k.echo_reach);
    if echo_reach > 0.0 {
        glyphs::echo_within(w, ctx, echo_reach, ctx.or(k.echo_share, 1.0));
    }
    // A heal with a blow of its own (Searing).
    let r = ctx.val(k.radius);
    if r > 0.0 && ctx.val(k.coef) != 0.0 {
        let mv = w.avatars.mv[a];
        hit_around(w, ctx, mv.x, mv.z, r, k.coef, 1.0, None);
    }
}

pub(super) fn barrier(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let mv = w.avatars.mv[a];
    let r = ctx.or(k.radius, 3.0);
    // The blow comes first: the barrier may grow with the foes it taunts.
    if ctx.val(k.coef) != 0.0 {
        hit_around(w, ctx, mv.x, mv.z, r, k.coef, 1.0, None);
    }
    let target = ally_effects::least_life(w, a, ctx.val(k.least_life));
    let rewind = ctx.val(k.rewind);
    if rewind > 0.0 {
        rewind_life(w, target, rewind);
    }
    // A rewind raises no barrier of its own unless a `pct` says so.
    let mut pct = ctx.or(k.pct, if rewind > 0.0 { 0.0 } else { 0.25 });
    let per_foe = ctx.val(k.pct_per_foe);
    if per_foe != 0.0 {
        let taunted = (0..w.monsters.used.len())
            .filter(|&m| near(w, ctx.owner, m, mv.x, mv.z, r) && taunted_by(w, m, ctx.owner))
            .count();
        pct += per_foe * taunted.min(TAUNT_BARRIER_FOES) as f32;
    }
    // `barrierPerHeld`: more for each point of resource held; `barrierAtMore` at `barrierAt`.
    let held = w.avatars.life[a].resource;
    pct += ctx.val(k.barrier_per_held) * held;
    let at = ctx.val(k.barrier_at);
    if at > 0.0 && held >= at {
        pct *= 1.0 + ctx.val(k.barrier_at_more);
    }
    let duration = ctx.or(k.duration, 5.0);
    if pct > 0.0 {
        combat::barrier_avatar(w, target, pct, duration);
        if target == a {
            set_reflect(w, ctx, duration, false);
        }
    }
    if ctx.val(k.least_life) > 0.0 && ctx.val(k.cleanse) > 0.0 {
        status::cleanse_avatar(w, target);
    }
    if ctx.val(k.coef_word) > 0.0 {
        let t_mv = w.avatars.mv[target];
        // A fixed `word` (Margin Note: the plain Word of Mending) wins over the last basic's ink.
        let word = Word::named(ctx.val(k.word)).unwrap_or(w.skills.avatars[a].last_word);
        glyphs::write(w, ctx, t_mv.x, t_mv.z, word);
    }
    let echo_reach = ctx.val(k.echo_reach);
    if echo_reach > 0.0 {
        glyphs::echo_within(w, ctx, echo_reach, ctx.or(k.echo_share, 1.0));
    }
    let allies = ctx.val(k.allies);
    if allies > 0.0 {
        cover_party(w, ctx, allies, pct, duration);
    }
    // Burn-In: the ring stays alight where the wall was raised.
    let burning = ctx.val(k.zone_dur);
    if burning > 0.0 {
        add_area(
            w,
            Area {
                x: mv.x,
                z: mv.z,
                r,
                left: burning,
                element: Element::Fire,
                follow: false,
                tick: 0.5,
                next: 0.5,
                damage: true,
                slow: 0.0,
                volley: false,
                fired: 0,
                trail: false,
                drained: 0.0,
                ctx: *ctx,
            },
        );
    }
}

/// What the barrier a cast just raised for `duration` sends back (`reflect`): the latest cast
/// decides. With `cold` (a nova's barrier) it comes back as the cast's element and Chills by
/// `reflectChill`; else it is physical.
pub(super) fn set_reflect(w: &mut ZoneWorld, ctx: &CastCtx, duration: f32, cold: bool) {
    let k = w.skills.keys;
    let until = w.tick + ticks(w, duration);
    w.skills.avatars[ctx.owner as usize].reflect = Reflect {
        share: ctx.val(k.reflect),
        // A nova's `taunt` is on what its pulse hits, not on what strikes the barrier.
        taunt: if cold { 0.0 } else { ctx.val(w.keys.p.taunt) },
        until,
        radius: ctx.val(k.reflect_radius),
        element: cold.then_some(ctx.element),
        chill: ctx.val(k.reflect_chill),
    };
}

/// Monster `m` is under a taunt of avatar `a`.
pub(super) fn taunted_by(w: &ZoneWorld, m: usize, a: u16) -> bool {
    let id = w.keys.s.taunted;
    w.monsters.statuses[m]
        .as_slice()
        .iter()
        .any(|s| s.id == id && s.src == Some(a))
}

/// Restores the life avatar `a` lost in the last `seconds` (`rewind`).
fn rewind_life(w: &mut ZoneWorld, a: usize, seconds: f32) {
    let window = ticks(w, seconds);
    let lost = w.skills.rewind[a].take(w.tick, window);
    let heal_mul = w.endgame.heal_mul * pvp::heal_share(w, a);
    let l = &mut w.avatars.life[a];
    l.hp = l.max_hp.min(l.hp + lost * heal_mul);
}

/// The caster's party within `radius` shares the barrier (`allies`); with `shelter` seconds,
/// those behind the caster also take less damage.
fn cover_party(w: &mut ZoneWorld, ctx: &CastCtx, radius: f32, pct: f32, duration: f32) {
    let a = ctx.owner as usize;
    let shelter = ctx.val(w.skills.keys.shelter);
    let mv = w.avatars.mv[a];
    let (face_x, face_z) = dir_from_yaw(mv.yaw);
    for b in 0..w.avatars.used.len() {
        if b == a || !ally_near(w, a, b, radius) {
            continue;
        }
        let at = w.avatars.mv[b];
        let (dx, dz) = (at.x - mv.x, at.z - mv.z);
        if pct > 0.0 {
            combat::barrier_avatar(w, b, pct, duration);
        }
        if shelter > 0.0 && dx * face_x + dz * face_z < 0.0 {
            let id = w.keys.s.sheltered;
            status::apply_avatar(w, b, id, shelter, 0.0, 1);
        }
    }
}
