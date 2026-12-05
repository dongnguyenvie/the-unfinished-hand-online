// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::{Behavior, SkillDef, Targeting};
use rb_sim_content::common::Element;
use rb_sim_math::{TAU, cos, len2, sin, sqrt};

use crate::zone::systems::movement::AvatarMove;
use crate::zone::systems::skills::{CastCtx, MAX_TRAPS};
use crate::zone::systems::{laid, resource, riders, rods, status, switches};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn zone(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let k = w.skills.keys;
    let mv = w.avatars.mv[ctx.owner as usize];
    let follow = ctx.val(k.follow) != 0.0 || def.targeting == Targeting::Own;
    // A channel cast again takes the place of the one running.
    if ctx.val(k.drain) > 0.0 {
        let (owner, skill) = (ctx.owner, ctx.skill);
        w.skills
            .areas
            .retain(|z| z.trail || z.ctx.owner != owner || z.ctx.skill != skill);
    }
    let r = ctx.or(k.radius, 4.0);
    // `eachRod`, `eachLaid`: it goes down on each of those in its place.
    if let Some((spots, n)) = rods::spots(w, ctx) {
        let r = ctx.or(k.each_radius, r);
        for &(x, z) in &spots[..n] {
            lie(w, ctx, (x, z, r), false);
        }
        return;
    }
    // `atFeet`: it is dropped where the caster stands (Caltrops).
    let (x, z) = if follow || ctx.val(k.at_feet) > 0.0 {
        (mv.x, mv.z)
    } else {
        (ctx.aim.x, ctx.aim.z)
    };
    // `rodSnap`: cast beside a rod, it stays on the rod.
    let pin = rods::snap(w, ctx, (x, z));
    let (x, z) = pin.unwrap_or((x, z));
    if ctx.val(k.as_trap) > 0.0 {
        lie_in_wait(w, ctx, (x, z, r));
        return;
    }
    lie(w, ctx, (x, z, r), follow && pin.is_none());
}

/// `asTrap`: the zone lies in wait: a trap as wide as its circle for `duration`, one of the skill at
/// a time.
fn lie_in_wait(w: &mut ZoneWorld, ctx: &CastCtx, (x, z, r): (f32, f32, f32)) {
    let k = w.skills.keys;
    let (owner, skill) = (ctx.owner, ctx.skill);
    w.skills
        .traps
        .retain(|t| t.ctx.owner != owner || t.ctx.skill != skill);
    switches::before_lay_trap(w, usize::from(owner));
    let trap = Trap {
        x,
        z,
        r,
        arm: ctx.or(k.arm, 0.6),
        left: ctx.or(k.duration, 10.0),
        ctx: *ctx,
    };
    let s = &mut w.skills;
    push(&mut s.traps, MAX_TRAPS, &mut s.dropped, trap);
    switches::clamp_resource(w, usize::from(owner));
}

/// The area of a `zone` cast on the circle `(x, z, r)`.
fn lie(w: &mut ZoneWorld, ctx: &CastCtx, (x, z, r): (f32, f32, f32), follow: bool) {
    let k = w.skills.keys;
    let is_laid = !follow && ctx.val(k.laid) > 0.0;
    if is_laid {
        switches::before_lay_trap(w, usize::from(ctx.owner));
    }
    if ctx.val(k.laid) > 0.0 {
        laid::dropped(w, usize::from(ctx.owner), (x, z, r));
    }
    add_area(
        w,
        Area {
            x,
            z,
            r,
            left: ctx.or(k.duration, 4.0),
            element: ctx.element,
            follow,
            tick: ctx.or(k.tick, 0.5),
            next: 0.05,
            damage: true,
            slow: 0.0,
            volley: ctx.val(k.volley) != 0.0,
            fired: 0,
            trail: false,
            drained: 0.0,
            ctx: *ctx,
        },
    );
    if is_laid {
        switches::clamp_resource(w, usize::from(ctx.owner));
    }
}

/// Whether avatar `a` is in a channel: a zone of its own drains its resource.
pub(crate) fn channeling(w: &ZoneWorld, a: usize) -> bool {
    let drain = w.skills.keys.drain;
    w.skills
        .areas
        .iter()
        .any(|z| usize::from(z.ctx.owner) == a && !z.trail && z.ctx.val(drain) > 0.0)
}

/// Pays for one tick of a channel; false when the resource is gone and the zone ends. With
/// `perUnit` the zone hits harder for every point it has drained.
fn drain_tick(w: &mut ZoneWorld, area: &mut Area) -> bool {
    let k = w.skills.keys;
    let rate = area.ctx.val(k.drain);
    if rate <= 0.0 || area.trail {
        return true;
    }
    let took = resource::channel(w, area.ctx.owner as usize, rate, area.drained);
    area.drained += took;
    area.ctx.more += area.ctx.val(k.per_unit) * took;
    took > 0.0
}

/// Where drone `i` of `n` circles its owner (`dronePos`): `(x, height above the ground, z)`.
fn drone_pos(i: u32, n: u32, mv: &AvatarMove, time: f32) -> (f32, f32, f32) {
    let angle = time * 2.2 + (i as f32 / n as f32) * TAU;
    (
        mv.x + cos(angle) * 1.2,
        1.9 + 0.14 * sin(time * 5.0 + i as f32 * 1.7),
        mv.z + sin(angle) * 1.2,
    )
}

/// One shot from a volley area, aimed at a random foe inside it. As in the reference, the
/// missile's hit radius is the skill's `radius`, which is the area's: it strikes the first foes
/// in slot order within that distance, whichever one it was aimed at.
fn area_volley(w: &mut ZoneWorld, area: &mut Area) {
    let ctx = area.ctx;
    let k = w.skills.keys;
    let inside = (0..w.monsters.used.len())
        .filter(|&m| near(w, ctx.owner, m, area.x, area.z, area.r))
        .count();
    if inside == 0 {
        return;
    }
    let pick = w.rng_combat.below(inside as u32) as usize;
    let Some(m) = (0..w.monsters.used.len())
        .filter(|&m| near(w, ctx.owner, m, area.x, area.z, area.r))
        .nth(pick)
    else {
        return;
    };
    let mv = w.avatars.mv[ctx.owner as usize];
    let p = w.monsters.pos[m];
    let drones = ctx.val(k.drones).round().max(0.0) as u32;
    if drones > 0 {
        area.fired = area.fired.wrapping_add(1);
        let time = w.tick as f32 * w.dt;
        let (x, height, z) = drone_pos(area.fired % drones, drones, &mv, time);
        let (dx, dz) = (p.x - x, p.z - z);
        let d = sqrt(len2(dx, dz)).max(1.0e-4);
        let y = w.terrain.surface_at(mv.x, mv.z) + height - 0.45;
        launch(w, &ctx, (x, z), (dx / d, dz / d), 1.0, Some(y));
    } else {
        let (dx, dz) = (p.x - mv.x, p.z - mv.z);
        let d = sqrt(len2(dx, dz)).max(1.0e-4);
        let (dx, dz) = (dx / d, dz / d);
        let from = (mv.x + dx * 0.6, mv.z + dz * 0.6);
        launch(w, &ctx, from, (dx, dz), 1.0, None);
    }
}

fn area_tick(w: &mut ZoneWorld, area: &mut Area) {
    if area.volley {
        area_volley(w, area);
        return;
    }
    let ctx = area.ctx;
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    // `trailHaste`: the caster is faster while on its own trail.
    let tailwind = ctx.val(k.trail_haste);
    if area.trail && tailwind > 0.0 {
        let mv = w.avatars.mv[a];
        if len2(mv.x - area.x, mv.z - area.z) < area.r * area.r {
            let id = w.skills.haste;
            status::apply_avatar(w, a, id, area.tick * 2.0, tailwind, 1);
        }
    }
    // A zone skill is the whole effect; a patch left by another behaviour hits plainly.
    let own = def.behavior == Behavior::Zone;
    let pull = if own { ctx.val(w.keys.p.pull) } else { 0.0 };
    if pull != 0.0 {
        for m in 0..w.monsters.used.len() {
            if !near(w, ctx.owner, m, area.x, area.z, area.r) {
                continue;
            }
            let p = w.monsters.pos[m];
            let (dx, dz) = (area.x - p.x, area.z - p.z);
            let d = sqrt(len2(dx, dz));
            if d > 0.5 {
                let step = (d - 0.45).min(pull * area.tick);
                let radius = w.monsters.info[m].radius;
                let (x, z) = w
                    .terrain
                    .move_circle(p.x, p.z, dx / d * step, dz / d * step, radius);
                w.monsters.pos[m].x = x;
                w.monsters.pos[m].z = z;
            }
        }
    }
    let coef = if area.trail {
        k.trail_coef
    } else if !own && ctx.val(k.zone_coef) != 0.0 {
        k.zone_coef
    } else {
        k.coef
    };
    // `eye`: what stands that near the centre of the zone takes `eyeMore` more.
    let eye = if own { ctx.val(k.eye) } else { 0.0 };
    // `tallyEvery`: only every that many turns writes (Whirl).
    let every = ctx.val(k.tally_every).round() as u32;
    let mut ctx = ctx;
    if own && every > 1 {
        area.fired = area.fired.wrapping_add(1);
        if !area.fired.is_multiple_of(every) {
            ctx.params.set(k.tally, 0.0);
        }
    }
    let mut centre = ctx;
    centre.more += ctx.val(k.eye_more);
    for m in 0..w.monsters.used.len() {
        if !near(w, ctx.owner, m, area.x, area.z, area.r) {
            continue;
        }
        if area.damage {
            let inner = eye > 0.0 && near(w, ctx.owner, m, area.x, area.z, eye);
            let cast = if inner { &centre } else { &ctx };
            hit(w, cast, m, coef, 1.0, Some((area.x, area.z)), !own);
        }
        if area.slow != 0.0 {
            let id = w.keys.s.slow;
            status::apply_monster(w, m, id, 0.6, area.slow, 1, Some(ctx.owner));
        }
        if area.element == Element::Fire && !own {
            let id = w.keys.s.burn;
            let potency = w.avatars.build[a].derived.weapon.max * 0.3;
            status::apply_monster(w, m, id, 1.5, potency, 1, Some(ctx.owner));
        }
    }
    let burns = area.element == Element::Fire && !own;
    if area.damage || (def.players && (area.slow != 0.0 || burns)) {
        for b in 0..w.avatars.used.len() {
            if !avatar_near(w, a, b, area.x, area.z, area.r) {
                continue;
            }
            if area.damage {
                let inner = eye > 0.0 && avatar_near(w, a, b, area.x, area.z, eye);
                let cast = if inner { &centre } else { &ctx };
                hit_player(w, cast, b, coef, 1.0, !own);
            }
            if def.players && area.slow != 0.0 {
                riders::afflict(w, a, b, w.keys.s.slow, 0.6, area.slow, 1);
            }
            if def.players && burns {
                let potency = w.avatars.build[a].derived.weapon.max * 0.3;
                riders::afflict(w, a, b, w.keys.s.burn, 1.5, potency, 1);
            }
        }
    }
}

fn end_area(w: &mut ZoneWorld, area: &Area) {
    let ctx = area.ctx;
    let k = w.skills.keys;
    if ctx.val(k.implode) == 0.0 {
        return;
    }
    blast_event(w, ctx.owner, area.x, area.z, area.r, ctx.element, 0);
    hit_around(
        w,
        &ctx,
        area.x,
        area.z,
        area.r,
        k.implode_coef,
        1.0,
        Some((area.x, area.z)),
    );
}

pub(super) fn run_areas(w: &mut ZoneWorld) {
    let dt = w.dt;
    let mut keep = 0;
    for i in 0..w.skills.areas.len() {
        let mut area = w.skills.areas[i];
        area.left -= dt;
        if area.follow {
            let a = area.ctx.owner as usize;
            if w.avatars.life[a].dead {
                continue;
            }
            area.x = w.avatars.mv[a].x;
            area.z = w.avatars.mv[a].z;
        }
        area.next -= dt;
        while area.next <= EPSILON && area.left > EPSILON {
            area.next += area.tick.max(0.02);
            if !drain_tick(w, &mut area) {
                area.left = 0.0;
                break;
            }
            area_tick(w, &mut area);
        }
        if area.left <= EPSILON {
            end_area(w, &area);
            continue;
        }
        w.skills.areas[keep] = area;
        keep += 1;
    }
    w.skills.areas.truncate(keep);
}
