// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md

use rb_sim_content::common::Element;
use rb_sim_content::ids::SkillId;
use rb_sim_math::{len2, sqrt};

use crate::rpg::build::CompiledParams;
use crate::zone::state::AiState;
use crate::zone::systems::glyphs::{self, Word};
use crate::zone::systems::movement::{AVATAR_RADIUS, AvatarMove};
use crate::zone::systems::skills::{
    Aim, CastCtx, ROLLBACK_MIN, SkillKeys, dir_from_yaw, foe, ticks,
};
use crate::zone::systems::{
    monster_ref_live, openings, pets, placed, pvp, quarry, resource, riders, rods, skills, status,
    tally, tether, wave,
};
use crate::zone::terrain::ZoneTerrain;
use crate::zone::world::ZoneWorld;

use super::*;

/// The motion of a dash: a straight line at a fixed speed for `left` seconds.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct DashMove {
    pub dir_x: f32,
    pub dir_z: f32,
    pub speed: f32,
    pub left: f32,
}

/// Moves `mv` along `dash` for one tick over the collision grid. True when the dash is over. The
/// server and the client's own-avatar prediction both can run it.
pub fn step_dash(terrain: &ZoneTerrain, mv: &mut AvatarMove, dash: &mut DashMove, dt: f32) -> bool {
    let time = dash.left.min(dt).max(0.0);
    let length = dash.speed * time;
    let n = (length / DASH_STEP).ceil().clamp(1.0, 32.0);
    let step = length / n;
    for _ in 0..n as u32 {
        (mv.x, mv.z) =
            terrain.move_circle(mv.x, mv.z, dash.dir_x * step, dash.dir_z * step, mv.radius);
    }
    dash.left -= time;
    dash.left <= EPSILON
}

/// An avatar's dash: an evade, a charge or a leap.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dash {
    pub motion: DashMove,
    /// The cast that started it; evading has none.
    pub(super) ctx: Option<CastCtx>,
    /// A leap lands with a blow and does not hit on the way.
    pub(super) leap: bool,
    pub(super) hit: MonsterSet,
    /// Avatars it already hit (a skill with `players`), by slot bit.
    pub(super) hit_av: u128,
    /// Foes it struck, against its `targets`.
    pub(super) count: u8,
    /// Units run since the last patch of the movement trail.
    pub(super) run: f32,
}

impl Dash {
    pub(crate) fn line(dir_x: f32, dir_z: f32, speed: f32, distance: f32) -> Self {
        Self {
            motion: DashMove {
                dir_x,
                dir_z,
                speed,
                left: distance / speed,
            },
            ctx: None,
            leap: false,
            hit: MonsterSet::EMPTY,
            hit_av: 0,
            count: 0,
            run: 0.0,
        }
    }
}

/// The dashing part of the movement step. False when avatar `a` is not dashing.
pub(crate) fn run_dash(w: &mut ZoneWorld, a: usize) -> bool {
    let Some(mut dash) = w.skills.avatars[a].dash else {
        return false;
    };
    let from = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    let over = step_dash(&w.terrain, &mut w.avatars.mv[a], &mut dash.motion, w.dt);
    let to = (w.avatars.mv[a].x, w.avatars.mv[a].z);
    if let Some(ctx) = dash.ctx
        && !dash.leap
        && (ctx.val(w.skills.keys.coef) > 0.0
            || ctx.val(w.keys.p.knock) != 0.0
            || ctx.val(w.keys.p.taunt) != 0.0
            || ctx.val(w.skills.keys.cash) > 0.0
            || ctx.val(w.skills.keys.tally_new) > 0.0)
    {
        let width = ctx.or(w.skills.keys.width, 1.2);
        let coef = w.skills.keys.coef;
        // `targets`: it strikes that many foes at most, and keeps one for the foe it aimed at.
        let cap = ctx.val(w.skills.keys.targets).round().max(0.0) as u8;
        let aimed = ctx.aim.target.filter(|&t| monster_ref_live(w, t));
        // `slipFoes`: such a dash strikes no more than that many.
        let most = ctx.val(w.skills.keys.slip_foes).round() as u32;
        for m in 0..w.monsters.used.len() {
            if !foe(w, a as u16, m) || dash.hit.has(m) || most > 0 && dash.hit.len() >= most {
                continue;
            }
            let held = aimed.map_or(0, |t| {
                let t = usize::from(t.slot);
                u8::from(t != m && !dash.hit.has(t))
            });
            if cap > 0 && dash.count + held >= cap {
                continue;
            }
            let p = w.monsters.pos[m];
            let reach = width + w.monsters.info[m].radius;
            if segment_distance2(from, to, (p.x, p.z)) < reach * reach {
                dash.hit.insert(m);
                dash.count = dash.count.saturating_add(1);
                hit(w, &ctx, m, coef, 1.0, None, false);
            }
        }
        if ctx.val(w.skills.keys.carry) != 0.0 {
            carry(w, a as u16, &dash.hit, to.0 - from.0, to.1 - from.1);
        }
    }
    if let Some(ctx) = dash.ctx
        && !dash.leap
    {
        if riders::on(w, &ctx) {
            dash_players(w, &ctx, &mut dash.hit_av, &mut dash.count, from, to);
        }
        if ctx.val(w.skills.keys.kind_clear) > 0.0 {
            tally::wipe(w, &ctx);
        }
        lay_trail(w, &ctx, &mut dash.run, from, to);
        rods::dashed(w, &ctx, from, to);
        // `pickUp`: the caster's marks it runs over go out, and load a wave each.
        if ctx.val(w.skills.keys.pick_up) > 0.0 {
            let n = placed::pick_up(w, a, from, to, ctx.or(w.skills.keys.width, 1.2));
            if n > 0 {
                wave::load(w, &ctx, n);
            }
        }
    }
    if over {
        w.skills.avatars[a].dash = None;
        if let Some(ctx) = dash.ctx {
            if dash.leap {
                land_leap(w, &ctx);
            } else {
                quick_shots(w, &ctx);
                rods::arrive(w, &ctx);
            }
        }
    } else {
        w.skills.avatars[a].dash = Some(dash);
    }
    true
}

/// The players a dash runs into on `from → to`, each once (a skill with `players`): its blow and
/// its statuses. They are not carried.
fn dash_players(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    struck: &mut u128,
    count: &mut u8,
    from: (f32, f32),
    to: (f32, f32),
) {
    let cap = ctx.val(w.skills.keys.targets).round().max(0.0) as u8;
    let a = usize::from(ctx.owner);
    let reach = ctx.or(w.skills.keys.width, 1.2) + AVATAR_RADIUS;
    for b in 0..w.avatars.used.len().min(128) {
        if b == a || *struck & (1 << b) != 0 || !w.avatars.used[b] || w.avatars.life[b].dead {
            continue;
        }
        let p = w.avatars.mv[b];
        if (cap == 0 || *count < cap)
            && segment_distance2(from, to, (p.x, p.z)) < reach * reach
            && pvp::can_damage(w, a, b)
        {
            *struck |= 1 << b;
            *count = count.saturating_add(1);
            hit_player(w, ctx, b, w.skills.keys.coef, 1.0, false);
        }
    }
}

/// Foes the dash struck move with it by `(dx, dz)` (`carry`). What cannot be knocked back
/// cannot be carried.
fn carry(w: &mut ZoneWorld, a: u16, struck: &MonsterSet, dx: f32, dz: f32) {
    for m in 0..w.monsters.used.len() {
        if !struck.has(m) || !foe(w, a, m) || rooted(w, m) {
            continue;
        }
        let info = w.monsters.info[m];
        let p = w.monsters.pos[m];
        let (x, z) = w.terrain.move_circle(p.x, p.z, dx, dz, info.radius);
        w.monsters.pos[m].x = x;
        w.monsters.pos[m].z = z;
        let ai = &mut w.monsters.ai[m];
        ai.push_x = 0.0;
        ai.push_z = 0.0;
    }
}

/// Monster `m` cannot be moved: a boss, a guard, Stonehide, or in the middle of a special (as
/// with knockback).
pub(crate) fn rooted(w: &ZoneWorld, m: usize) -> bool {
    let info = &w.monsters.info[m];
    info.boss()
        || info.affix_mask & w.keys.a.stonehide != 0
        || w.monsters.life[m].guard
        || w.monsters.ai[m].state == AiState::Special
}

/// Lays the patches of a movement trail along `from → to`, one every two radii.
fn lay_trail(w: &mut ZoneWorld, ctx: &CastCtx, run: &mut f32, from: (f32, f32), to: (f32, f32)) {
    let k = w.skills.keys;
    let r = ctx.val(k.trail);
    if r <= 0.0 {
        return;
    }
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let length = sqrt(len2(dx, dz));
    let gap = (r * 2.0).max(0.5);
    let before = *run;
    *run += length;
    let mut at = gap - before;
    while *run >= gap && length > 0.0 {
        let t = (at / length).clamp(0.0, 1.0);
        trail_patch(w, ctx, from.0 + dx * t, from.1 + dz * t);
        *run -= gap;
        at += gap;
    }
}

fn trail_patch(w: &mut ZoneWorld, ctx: &CastCtx, x: f32, z: f32) {
    let k = w.skills.keys;
    add_area(
        w,
        Area {
            x,
            z,
            r: ctx.val(k.trail),
            left: ctx.or(k.trail_dur, 3.0),
            element: ctx.element,
            follow: false,
            tick: 0.4,
            next: 0.05,
            damage: ctx.val(k.trail_coef) != 0.0,
            slow: ctx.val(k.trail_slow),
            volley: false,
            fired: 0,
            trail: true,
            drained: 0.0,
            ctx: *ctx,
        },
    );
}

/// Squared distance from `p` to the segment `a → b`.
pub(crate) fn segment_distance2(a: (f32, f32), b: (f32, f32), p: (f32, f32)) -> f32 {
    let (sx, sz) = (b.0 - a.0, b.1 - a.1);
    let l2 = len2(sx, sz);
    let t = if l2 > 0.0 {
        (((p.0 - a.0) * sx + (p.1 - a.1) * sz) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    len2(p.0 - a.0 - sx * t, p.1 - a.1 - sz * t)
}

/// Where along `a → b` (0..=1) a point first comes within `reach` of `p`: 0 when it starts
/// there, `None` when it never does.
pub(super) fn entry_time(a: (f32, f32), b: (f32, f32), p: (f32, f32), reach: f32) -> Option<f32> {
    let (sx, sz) = (b.0 - a.0, b.1 - a.1);
    let (fx, fz) = (a.0 - p.0, a.1 - p.1);
    let outside = len2(fx, fz) - reach * reach;
    if outside < 0.0 {
        return Some(0.0);
    }
    let qa = len2(sx, sz);
    let half_b = fx * sx + fz * sz;
    let disc = half_b * half_b - qa * outside;
    if qa <= 0.0 || disc <= 0.0 {
        return None;
    }
    let t = (-half_b - sqrt(disc)) / qa;
    (0.0..=1.0).contains(&t).then_some(t)
}

/// Where a dash with `rollback` seconds ends: where the caster stood then, when it has left that
/// spot ([`ROLLBACK_MIN`] metres at least); else `distance` ahead as aimed. The cast made it the
/// aim point, so the dash runs to its aim, as far as that is, and what it leaves points that way.
pub(crate) fn rollback_aim(
    w: &ZoneWorld,
    a: usize,
    params: &CompiledParams,
    k: &SkillKeys,
    aim: Aim,
) -> Aim {
    let mv = w.avatars.mv[a];
    let window = ticks(w, params.get(k.rollback).unwrap_or(0.0));
    let end = w.skills.paths[a]
        .back(w.tick, window)
        .filter(|&(x, z)| len2(x - mv.x, z - mv.z) >= ROLLBACK_MIN * ROLLBACK_MIN)
        .unwrap_or_else(|| {
            let d = params.get(k.distance).unwrap_or(6.0);
            (mv.x + aim.dir_x * d, mv.z + aim.dir_z * d)
        });
    let (dx, dz) = (end.0 - mv.x, end.1 - mv.z);
    let d = sqrt(len2(dx, dz)).max(1.0e-3);
    Aim {
        x: end.0,
        z: end.1,
        dir_x: dx / d,
        dir_z: dz / d,
        target: aim.target,
    }
}

pub(super) fn dash(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    // Tumble moves the Mark to the foe the roll faces, read from where it starts.
    let mark_move = ctx.val(k.mark_move);
    if mark_move > 0.0 {
        quarry::move_to_faced(w, ctx, mark_move);
    }
    let speed = ctx.or(k.speed, 26.0).max(1.0);
    // `dogEar`: the trail is a Word of Night, written halfway along.
    if ctx.val(k.dog_ear) > 0.0 {
        let mv = w.avatars.mv[a];
        let half = ctx.or(k.distance, 6.0) * 0.5;
        let (x, z) = (mv.x + ctx.aim.dir_x * half, mv.z + ctx.aim.dir_z * half);
        let (x, z) = if w.terrain.is_line_walkable(mv.x, mv.z, x, z) {
            (x, z)
        } else {
            (mv.x, mv.z)
        };
        glyphs::write(w, ctx, x, z, Word::Night);
    }
    // A dash with `rollback` runs to its aim point, which is where the caster stood; one with
    // `toRod` to its rod.
    let distance = if ctx.val(k.rollback) > 0.0 || ctx.val(k.to_rod) > 0.0 {
        let mv = w.avatars.mv[a];
        sqrt(len2(ctx.aim.x - mv.x, ctx.aim.z - mv.z))
    } else {
        ctx.or(k.distance, 6.0)
    };
    rods::depart(w, ctx);
    let mut motion = Dash::line(ctx.aim.dir_x, ctx.aim.dir_z, speed, distance);
    motion.ctx = Some(*ctx);
    w.skills.avatars[a].dash = Some(motion);
    // A dash's own status holds while it runs (Charge: Unstoppable).
    if let Some(id) = w.db.skills.get(ctx.skill.index()).and_then(|d| d.status) {
        status::apply_avatar(w, a, id, motion.motion.left + 0.1, 0.0, 1);
    }
    if ctx.val(k.trail) > 0.0 {
        let mv = w.avatars.mv[a];
        trail_patch(w, ctx, mv.x, mv.z);
        trail_back(w, ctx, mv.x, mv.z);
    }
    // Tumble: Steady for a while, and the next missile goes through more foes.
    let steady = ctx.val(k.steady);
    if steady > 0.0 {
        resource::make_steady(w, a, steady);
    }
    let nock = ctx.val(k.nock);
    if nock > 0.0 {
        let id = w.skills.nocked;
        status::apply_avatar(w, a, id, nock, 0.0, 1);
    }
    let duration = ctx.val(k.zone_dur);
    if duration != 0.0 {
        let mv = w.avatars.mv[a];
        add_area(
            w,
            Area {
                x: mv.x,
                z: mv.z,
                r: ctx.or(k.radius, 2.2),
                left: duration,
                element: Element::Physical,
                follow: false,
                tick: 0.4,
                next: 0.05,
                damage: false,
                slow: ctx.or(k.zone_slow, 0.4),
                volley: false,
                fired: 0,
                trail: false,
                drained: 0.0,
                ctx: *ctx,
            },
        );
    }
}

/// `trailLength`: the movement trail is this many dashes long. What the dash itself does not
/// cover lies behind its start, up to the first wall.
fn trail_back(w: &mut ZoneWorld, ctx: &CastCtx, x: f32, z: f32) {
    let k = w.skills.keys;
    let gap = (ctx.val(k.trail) * 2.0).max(0.5);
    let extra = (ctx.or(k.trail_length, 1.0) - 1.0).clamp(0.0, 4.0) * ctx.or(k.distance, 6.0);
    let patches = (extra / gap).round() as u32;
    for i in 1..=patches.min(16) {
        let d = gap * i as f32;
        let (px, pz) = (x - ctx.aim.dir_x * d, z - ctx.aim.dir_z * d);
        if !w.terrain.is_line_walkable(x, z, px, pz) {
            break;
        }
        trail_patch(w, ctx, px, pz);
    }
}

/// The free Quick Shots at the end of a roll: one at every foe within `quickAll` (Doubling
/// Back), else one at the foe nearest within `quickAt` (Doubleback).
fn quick_shots(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let (at, all) = (ctx.val(k.quick_at), ctx.val(k.quick_all));
    let a = ctx.owner;
    if (at <= 0.0 && all <= 0.0) || w.avatars.life[a as usize].dead {
        return;
    }
    let mv = w.avatars.mv[a as usize];
    let (mut foes, mut n) = if all > 0.0 {
        nearest_foes(w, a, mv.x, mv.z, all)
    } else {
        ([0; STRUCK_FOES], 0)
    };
    if n == 0
        && at > 0.0
        && let Some(m) = closest(w, a, mv.x, mv.z, |w, m, _| near(w, a, m, mv.x, mv.z, at))
    {
        (foes[0], n) = (m as u16, 1);
    }
    for &m in &foes[..n] {
        loose_at(w, a, w.skills.quickshot, m);
    }
}

/// A free shot of the `projectile` skill `skill` of avatar `a` at monster `m`.
fn loose_at(w: &mut ZoneWorld, a: u16, skill: SkillId, m: u16) {
    let mv = w.avatars.mv[usize::from(a)];
    let p = w.monsters.pos[usize::from(m)];
    let (dx, dz) = (p.x - mv.x, p.z - mv.z);
    let d = sqrt(len2(dx, dz)).max(1.0e-4);
    let aim = Aim {
        x: p.x,
        z: p.z,
        dir_x: dx / d,
        dir_z: dz / d,
        target: w.monster_ref(m),
    };
    if let Some(shot) = skills::free_ctx(w, a, skill, aim) {
        volley(w, &shot, 1.0);
    }
}

/// [`loose_at`] the foe nearest within the skill's range. False without one.
pub(crate) fn loose_nearest(w: &mut ZoneWorld, a: usize, skill: SkillId) -> bool {
    let Some(range) = w.db.skills.get(skill.index()).map(|d| d.range) else {
        return false;
    };
    let mv = w.avatars.mv[a];
    let a = a as u16;
    let found = closest(w, a, mv.x, mv.z, |w, m, _| near(w, a, m, mv.x, mv.z, range));
    if let Some(m) = found {
        loose_at(w, a, skill, m as u16);
    }
    found.is_some()
}

/// `reel`: instead of leaping to the foe it hooks, the caster drags it over and lands the blow
/// where it stands. False when there is nothing it can pull: no foe at the aim in reach and in
/// clear line, or one that cannot be moved. It leaps then.
fn reel(w: &mut ZoneWorld, ctx: &CastCtx) -> bool {
    let a = ctx.owner;
    let k = w.skills.keys;
    let mv = w.avatars.mv[a as usize];
    let reach = ctx.or(k.distance, 8.0);
    let hooked = ctx
        .aim
        .target
        .filter(|&t| monster_ref_live(w, t) && foe(w, a, t.slot as usize))
        .map(|t| t.slot as usize)
        .or_else(|| {
            let (x, z) = (ctx.aim.x, ctx.aim.z);
            closest(w, a, x, z, |w, m, _| near(w, a, m, x, z, CHAIN_SEEK))
        });
    let Some(m) = hooked else {
        return false;
    };
    let p = w.monsters.pos[m];
    if !near(w, a, m, mv.x, mv.z, reach)
        || w.monsters.life[m].under
        || rooted(w, m)
        || !w.terrain.is_line_walkable(mv.x, mv.z, p.x, p.z)
    {
        return false;
    }
    chain_event(w, a, m as u16, (mv.x, mv.z), (p.x, p.z));
    drag(w, m, mv.x, mv.z);
    let ai = &mut w.monsters.ai[m];
    ai.push_x = 0.0;
    ai.push_z = 0.0;
    ai.provoked = true;
    w.monsters.threat[m].add(a, 1.0);
    land_leap(w, ctx);
    true
}

pub(super) fn leap(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    if ctx.val(k.reel) > 0.0 && reel(w, ctx) {
        return;
    }
    let mv = w.avatars.mv[a];
    let (dx, dz) = (ctx.aim.x - mv.x, ctx.aim.z - mv.z);
    let l = sqrt(len2(dx, dz));
    let d = ctx.or(k.distance, 8.0).min(l);
    let air = ctx.or(k.air, 0.5).max(w.dt);
    let (ux, uz) = if l > 0.0 {
        (dx / l, dz / l)
    } else {
        dir_from_yaw(mv.yaw)
    };
    w.skills.avatars[a].dash = Some(Dash {
        motion: DashMove {
            dir_x: ux,
            dir_z: uz,
            speed: d / air,
            left: air,
        },
        ctx: Some(*ctx),
        leap: true,
        hit: MonsterSet::EMPTY,
        hit_av: 0,
        count: 0,
        run: 0.0,
    });
    let life = &mut w.avatars.life[a];
    life.invuln = life.invuln.max(air + 0.05);
}

pub(super) fn land_leap(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let mv = w.avatars.mv[ctx.owner as usize];
    let r = ctx.or(k.radius, 2.6);
    blast_event(w, ctx.owner, mv.x, mv.z, r, ctx.element, 0);
    // `pull`: the pack within it is dragged to the landing point before the blow.
    let pull = ctx.val(w.keys.p.pull);
    if pull > 0.0 {
        gather(w, ctx.owner, mv.x, mv.z, pull);
    }
    hit_around(w, ctx, mv.x, mv.z, r, k.coef, 1.0, None);
    refill(w, ctx);
    haste_self(w, ctx);
    tether::landed(w, ctx);
    // Bound: the companions land with the caster; Scatter Ink leaves a blot there.
    if ctx.val(k.pet_follow) > 0.0 {
        pets::follow_leap(w, ctx.owner as usize);
    }
    if ctx.val(k.trail) > 0.0 {
        trail_patch(w, ctx, mv.x, mv.z);
    }
    let duration = ctx.val(k.zone_dur);
    if duration != 0.0 {
        add_area(
            w,
            Area {
                x: mv.x,
                z: mv.z,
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
    openings::forks::landed(w, ctx);
}

/// Drags the foes of `a` within `r` of `(x, z)` to [`GATHER_GAP`] from it. What cannot be
/// knocked back stays.
fn gather(w: &mut ZoneWorld, a: u16, x: f32, z: f32, r: f32) {
    for m in 0..w.monsters.used.len() {
        if !near(w, a, m, x, z, r) || w.monsters.life[m].under || rooted(w, m) {
            continue;
        }
        drag(w, m, x, z);
    }
}

/// Moves monster `m` toward `(x, z)` until it is [`GATHER_GAP`] from it, round the walls.
pub(super) fn drag(w: &mut ZoneWorld, m: usize, x: f32, z: f32) {
    drag_to(w, m, x, z, GATHER_GAP);
}

/// [`drag`] that stops `short` of the point.
pub(crate) fn drag_to(w: &mut ZoneWorld, m: usize, x: f32, z: f32, short: f32) {
    let p = w.monsters.pos[m];
    let (dx, dz) = (x - p.x, z - p.z);
    let d = sqrt(len2(dx, dz));
    if d > short {
        let step = (d - short) / d;
        let radius = w.monsters.info[m].radius;
        let to = w
            .terrain
            .move_circle(p.x, p.z, dx * step, dz * step, radius);
        (w.monsters.pos[m].x, w.monsters.pos[m].z) = to;
    }
}

#[cfg(test)]
mod tests {
    use super::entry_time;

    #[test]
    fn entry_time_orders_by_first_contact() {
        let (from, to) = ((0.0, 0.0), (10.0, 0.0));
        // Already in reach, ahead or behind: both count as reached at once.
        assert_eq!(entry_time(from, to, (3.0, 0.0), 10.0), Some(0.0));
        assert_eq!(entry_time(from, to, (-4.0, 0.0), 5.0), Some(0.0));
        // A small circle is entered at its near edge, before the closest approach.
        assert_eq!(entry_time(from, to, (5.0, 0.0), 1.0), Some(0.4));
        // Beside the path, beyond its end, behind its start, and a missile that does not move.
        assert_eq!(entry_time(from, to, (5.0, 2.0), 1.0), None);
        assert_eq!(entry_time(from, to, (12.0, 0.0), 1.0), None);
        assert_eq!(entry_time(from, to, (-3.0, 0.0), 1.0), None);
        assert_eq!(entry_time(from, from, (3.0, 0.0), 1.0), None);
    }
}
