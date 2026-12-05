// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::combat::Behavior;
use rb_sim_content::common::Element;
use rb_sim_math::{len2, sqrt};

use crate::zone::systems::glyphs::{self};
use crate::zone::systems::movement::{AVATAR_RADIUS, yaw_from_dir};
use crate::zone::systems::skills::{CastCtx, foe};
use crate::zone::systems::{placed, resource, rods, switches, tally};
use crate::zone::world::ZoneWorld;

use super::*;

pub(super) fn beam(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    w.avatars.mv[ctx.owner as usize].yaw = yaw_from_dir(ctx.aim.dir_x, ctx.aim.dir_z);
    let count = count_of(ctx, k.ticks, 1.0);
    let gap = ctx.or(k.gap, 0.1);
    firebreak(w, ctx);
    if ctx.val(k.line_dur) > 0.0 {
        beam_lines(w, ctx);
    }
    burn_beam(w, ctx);
    for i in 1..count {
        later(w, gap * i as f32, ctx, PendingKind::Beam);
    }
    let last = gap * (count - 1) as f32;
    // `twice`: the whole line is struck out again.
    let twice = ctx.val(k.twice) > 0.0;
    if twice {
        for i in 0..count {
            later(w, last + AGAIN + gap * i as f32, ctx, PendingKind::Beam);
        }
    }
    // `kindClear`: what it spent goes when its last tick has struck.
    if ctx.val(k.kind_clear) > 0.0 {
        if count == 1 && !twice {
            tally::wipe(w, ctx);
        } else {
            let end = if twice { last * 2.0 + AGAIN } else { last };
            later(w, end, ctx, PendingKind::Wipe);
        }
    }
    // A finisher's Blot lands where the line was aimed.
    if ctx.val(k.blot) > 0.0 {
        let mv = w.avatars.mv[ctx.owner as usize];
        let from = muzzle(&mv);
        let length = ctx.or(
            k.length,
            w.db.skills.get(ctx.skill.index()).map_or(0.0, |d| d.range),
        );
        let reach = sqrt(len2(ctx.aim.x - from.0, ctx.aim.z - from.1)).min(length);
        let (x, z) = (
            from.0 + ctx.aim.dir_x * reach,
            from.1 + ctx.aim.dir_z * reach,
        );
        glyphs::blot(w, ctx, x, z, last);
    }
}

/// One tick of a `rime` beam with `left` to go, this one counted: it vents its share of the
/// skill's `vent` (down to `bank`) and is `perUnit` harder for each point the ticks have taken.
pub(super) fn rime(w: &mut ZoneWorld, ctx: &CastCtx, left: u32) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let mut ctx = *ctx;
    let share = ctx.val(k.vent) / ctx.or(k.ticks, 1.0).round().max(1.0);
    let spare = (w.avatars.life[a].resource - ctx.val(k.bank)).max(0.0);
    let took = resource::vent(w, a, share.min(spare));
    switches::on_vent(w, a, ctx.element, took);
    ctx.more += ctx.val(k.per_unit) * took;
    burn_beam(w, &ctx);
    if left > 1 {
        let gap = ctx.or(k.gap, 0.1);
        later(w, gap, &ctx, PendingKind::Rime { left: left - 1 });
    }
}

/// A beam's `zoneDur`: its line stays that long as a wall of fire, a row of patches as wide
/// as the beam that hit for `zoneCoef` (Firebreak).
fn firebreak(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let duration = ctx.val(k.zone_dur);
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    if duration <= 0.0 {
        return;
    }
    let length = ctx.or(k.length, def.range);
    let r = ctx.or(k.width, 1.0).max(0.5);
    let from = muzzle(&w.avatars.mv[ctx.owner as usize]);
    let patches = (length / (r * 2.0)).ceil().clamp(1.0, 8.0) as u32;
    for i in 0..patches {
        let d = r * (2 * i + 1) as f32;
        add_area(
            w,
            Area {
                x: from.0 + ctx.aim.dir_x * d,
                z: from.1 + ctx.aim.dir_z * d,
                r,
                left: duration,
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

/// A beam's `lineDur`: each head leaves a mark where it burned ([`placed`]).
fn beam_lines(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    let length = ctx.or(k.length, def.range);
    let heads = count_of(ctx, k.heads, 1.0);
    let from = muzzle(&w.avatars.mv[ctx.owner as usize]);
    for head in 0..heads {
        let (dx, dz) = turned(ctx, (head as f32 - (heads - 1) as f32 / 2.0) * BEAM_SPLAY);
        let to = (from.0 + dx * length, from.1 + dz * length);
        placed::lay(w, ctx, from, to);
    }
}

/// One tick of a beam: every foe along each head is hit.
pub(super) fn burn_beam(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    let length = ctx.or(k.length, def.range);
    let width = ctx.or(k.width, 1.0);
    let heads = count_of(ctx, k.heads, 1.0);
    let from = muzzle(&w.avatars.mv[a]);
    for head in 0..heads {
        let (dx, dz) = turned(ctx, (head as f32 - (heads - 1) as f32 / 2.0) * BEAM_SPLAY);
        for m in 0..w.monsters.used.len() {
            if !foe(w, ctx.owner, m) {
                continue;
            }
            let p = w.monsters.pos[m];
            let radius = w.monsters.info[m].radius;
            let (rx, rz) = (p.x - from.0, p.z - from.1);
            let along = rx * dx + rz * dz;
            if along < -radius
                || along > length + radius
                || (rx * dz - rz * dx).abs() > width + radius
            {
                continue;
            }
            hit(w, ctx, m, k.coef, 1.0, Some(from), false);
        }
        // A beam whose row has `players` strikes them too. A `beam` that only lays lines
        // reaches them by its lines.
        if !def.players || (def.behavior == Behavior::Beam && ctx.val(k.line_dur) > 0.0) {
            continue;
        }
        for b in 0..w.avatars.used.len() {
            let p = w.avatars.mv[b];
            let (rx, rz) = (p.x - from.0, p.z - from.1);
            let along = rx * dx + rz * dz;
            if along >= -AVATAR_RADIUS
                && along <= length + AVATAR_RADIUS
                && (rx * dz - rz * dx).abs() <= width + AVATAR_RADIUS
                && avatar_near(w, a, b, p.x, p.z, 1.0)
            {
                hit_player(w, ctx, b, k.coef, 1.0, false);
            }
        }
    }
    // `rodFork`: a beam that touches a rod forks to the other.
    rods::fork(w, ctx, from, (ctx.aim.dir_x, ctx.aim.dir_z), length, width);
}
