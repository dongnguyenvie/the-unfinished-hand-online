// Ported from Brushwild (MIT) src/game/systems/behaviors.ts and skills.ts (missiles, blasts,
// areas, traps) — see THIRD_PARTY_NOTICES.md
//! The 22 skill behaviours (`docs/specs/mmo.md` §8.1, M4). A cast fires its behaviour once; what
//! happens later is a [`Pending`] action (the reference's timer closures) or a [`Shot`],
//! [`Blast`], [`Area`], [`Trap`] or [`glyphs`] entry that carries the cast with it. Dashes move in the movement
//! step ([`run_dash`]).

use rb_sim_content::combat::{Behavior, PetPool, SkillDef, Targeting, TriggerOn};
use rb_sim_content::common::{Element, SkillTag};
use rb_sim_content::ids::{ParamId, PetId, SkillId};
use rb_sim_math::{TAU, cos, len2, sin, sin_cos, sqrt};

use crate::rpg::build::CompiledParams;
use crate::rpg::damage::StatusInstance;
use crate::zone::state::{AiState, MonsterRef, NONE};
use crate::zone::systems::ember;
use crate::zone::systems::glyphs::{self, Pen, Word, Wording};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::movement::{AvatarMove, yaw_from_dir};
use crate::zone::systems::skills::{
    Aim, CastCtx, MAX_AREAS, MAX_BLASTS, MAX_PENDING, MAX_SHOTS, MAX_TRAPS, ROLLBACK_MIN, Reflect,
    SkillKeys, Undying, dir_from_yaw, foe, ticks,
};
use crate::zone::systems::{
    ally_effects, combat, formations, laid, monster_ref_live, openings, pets, placed, pvp, quarry,
    resource, riders, rods, scrapers, shell, skills, soak, status, switches, tally, tether, wave,
};
use crate::zone::terrain::ZoneTerrain;
use crate::zone::world::{
    MAX_MONSTERS, ZoneEvent, ZoneEventKind, ZoneKind, ZoneWorld, event_flags,
};

/// A dash moves in steps no longer than this, so it cannot jump through an obstacle.
const DASH_STEP: f32 = 0.4;
/// Seconds before a beam cast twice starts over.
const AGAIN: f32 = 0.35;
/// Missiles check the ground at least this often along their path.
const SHOT_STEP: f32 = 1.0;
/// A missile's radius when the skill names none.
const SHOT_RADIUS: f32 = 0.45;
/// How far ahead of its owner a missile leaves, a little more than which still counts as there.
const MUZZLE_REACH: f32 = 0.65;
/// A foe this far behind an archer is behind it, not on its spot.
const BEHIND_BOW: f32 = 0.25;
/// Monsters one missile can reach in one tick.
const SHOT_CONTACTS: usize = 48;
/// Words of a shot's companion bitset: every pet slot of a full zone.
const PET_WORDS: usize = crate::zone::world::MAX_AVATARS * pets::POOL_PER_AVATAR / 64;
/// A missile contact that is an avatar slot, not a monster (monster slots stay below it).
const AVATAR_CONTACT: u16 = 0x8000;
/// A shot contact on an enemy tamer companion: `PET_CONTACT | pet slot` (PvP).
const PET_CONTACT: u16 = 0x4000;
/// How far a missile's chain jumps (`chain` upgrades).
const SHOT_CHAIN_RANGE: f32 = 6.0;
/// A chain with no target under the cursor takes the nearest foe this close to it.
const CHAIN_SEEK: f32 = 4.0;
/// Most foes `pctPerFoe` counts.
const TAUNT_BARRIER_FOES: usize = 5;
/// How far to each side of a split missile its two new ones leave, in radians.
const SPLIT_TURN: f32 = 0.5;
/// Most frozen foes `barrierPerFoe` counts.
const FROZEN_BARRIER_FOES: usize = 5;
/// Most foes an `onFoes` blast spreads its strikes over: the nearest.
const STRUCK_FOES: usize = 16;
/// The half width of a nova's `column` when the skill names no `width`.
const COLUMN_WIDTH: f32 = 1.2;
/// Seconds a frost reflection's Chill is applied for (`reflectChill`).
pub(crate) const REFLECT_CHILL_S: f32 = 3.0;
/// The most tags a cast carries ([`cast_tags`]).
pub(crate) const MAX_CAST_TAGS: usize = 8;
/// How near a foe the caster Taunted must be for `genPerTaunted` to count it.
const TAUNTED_SEEK: f32 = 8.0;
/// The seconds a leap beside the companions takes (Leap With Them).
const POUNCE_AIR: f32 = 0.35;
/// Where that leap ends, short of the foe's edge.
pub(crate) const POUNCE_GAP: f32 = 1.2;
/// A `pull` landing drags a foe to this far from the landing point.
const GATHER_GAP: f32 = 1.0;
/// Turn between two heads of a beam, in radians.
const BEAM_SPLAY: f32 = 0.26;
/// Slack for timers that reach zero through repeated `f32` steps.
const EPSILON: f32 = 1.0e-4;

mod returning;
pub(crate) use returning::Back;

/// A set of monster slots (the reference's `Set<number>` of struck ids).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct MonsterSet([u64; MAX_MONSTERS.div_ceil(64)]);

impl MonsterSet {
    pub(crate) const EMPTY: Self = Self([0; MAX_MONSTERS.div_ceil(64)]);

    #[inline]
    pub(crate) fn has(&self, m: usize) -> bool {
        self.0[m / 64] & (1 << (m % 64)) != 0
    }

    #[inline]
    pub(crate) fn insert(&mut self, m: usize) {
        self.0[m / 64] |= 1 << (m % 64);
    }

    pub(crate) fn remove_all(&mut self, other: &Self) {
        for (x, y) in self.0.iter_mut().zip(&other.0) {
            *x &= !y;
        }
    }

    /// How many it holds.
    pub(crate) fn len(&self) -> u32 {
        self.0.iter().map(|w| w.count_ones()).sum()
    }
}

// ---------------------------------------------------------------------------------------------
// Dashes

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
    ctx: Option<CastCtx>,
    /// A leap lands with a blow and does not hit on the way.
    leap: bool,
    hit: MonsterSet,
    /// Avatars it already hit (a skill with `players`), by slot bit.
    hit_av: u128,
    /// Foes it struck, against its `targets`.
    count: u8,
    /// Units run since the last patch of the movement trail.
    run: f32,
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
fn entry_time(a: (f32, f32), b: (f32, f32), p: (f32, f32), reach: f32) -> Option<f32> {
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

// ---------------------------------------------------------------------------------------------
// Pools

/// What a pending action does when it is due.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum PendingKind {
    /// The second cut of a swing with `strokeJump`.
    Flick { first: MonsterRef },
    /// The last strikes of a `melee` with `finals`.
    Finals,
    /// The end of a finisher that took more than one tick (`kindClear`).
    Wipe,
    /// A further melee swing, at `mult` damage.
    Swing { mult: f32 },
    /// A further volley of missiles.
    Volley { mult: f32 },
    /// A further nova pulse.
    Pulse { mult: f32 },
    /// One jump of a chain, from `x, z` to `target`.
    Hop {
        target: MonsterRef,
        mult: f32,
        x: f32,
        z: f32,
        /// A jump from one foe to another, not the first strike.
        jumped: bool,
    },
    /// One more tick of a beam.
    Beam,
    /// One more tick of a `rime` beam, `left` of them to go, this one counted.
    Rime { left: u32 },
    /// A chain's arc to or between rods, as the clients see it.
    Arc { from: (f32, f32), to: (f32, f32) },
    /// The lightning between a caster and two rods ([`rods::triangle`]).
    Triangle,
    /// A Barrier that broke bursts ([`shell::burst`]).
    Burst,
    /// A missile that passed through a Frozen foe splits (`frozenSplit`).
    Split {
        at: (f32, f32),
        dir: (f32, f32),
        foe: u16,
        mult: f32,
    },
    /// A mark laid again under a foe is armed ([`placed::catch`]).
    Catch {
        mark: u16,
        seq: u32,
        foe: MonsterRef,
    },
}

/// An entry of the pending-action queue (§8.1): due tick, kind, caster and its cast.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pending {
    pub due: u64,
    pub kind: PendingKind,
    pub ctx: CastCtx,
}

/// An avatar's missile.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    /// Seconds of flight left.
    pub left: f32,
    pub radius: f32,
    pub element: Element,
    /// An arrow flies in an arc; other missiles are straight bolts.
    pub arrow: bool,
    y0: f32,
    life: f32,
    /// How far behind its start the first step still looks: a missile leaves ahead of its archer, and
    /// a foe on the archer's own spot is not past it.
    lead: f32,
    pierce: i32,
    mult: f32,
    /// No statuses, explosion or chain.
    plain: bool,
    hit: MonsterSet,
    /// Avatars it already hit (PvP, P27), by slot bit.
    hit_av: u128,
    /// Enemy companions it already hit (PvP), by pet slot bit.
    hit_pet: [u64; PET_WORDS],
    pub(crate) ctx: CastCtx,
    /// Its way back (`returnAfter`).
    pub(crate) back: Back,
}

/// A blast on its way down.
#[derive(Clone, Copy, Debug)]
pub struct Blast {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    /// Seconds since the cast; it lands at `delay`.
    pub t: f32,
    pub delay: f32,
    pub(crate) mult: f32,
    echo: bool,
    /// It lands on a foe (`onFoes`): on `prey`, or another when that fell.
    seeks: bool,
    prey: Option<MonsterRef>,
    /// It is a written Word going off ([`glyphs::land`]).
    pub(crate) word: Option<Wording>,
    pub(crate) ctx: CastCtx,
}

impl Blast {
    /// A circle `(x, z, r)` that lands after `delay` seconds.
    pub(crate) fn plain((x, z, r): (f32, f32, f32), delay: f32, ctx: CastCtx) -> Self {
        Self {
            x,
            z,
            r,
            t: 0.0,
            delay,
            mult: 1.0,
            echo: false,
            seeks: false,
            prey: None,
            word: None,
            ctx,
        }
    }

    /// A Word going off at `mult` of its damage.
    pub(crate) fn worded(
        circle: (f32, f32, f32),
        delay: f32,
        mult: f32,
        wording: Wording,
        ctx: CastCtx,
    ) -> Self {
        Self {
            mult,
            word: Some(wording),
            ..Self::plain(circle, delay, ctx)
        }
    }
}

/// A lingering area (the reference's `Zone`).
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    /// Seconds left.
    pub left: f32,
    pub element: Element,
    /// It moves with its caster.
    pub follow: bool,
    tick: f32,
    next: f32,
    damage: bool,
    slow: f32,
    /// It shoots one foe inside it per tick instead of hurting all of them.
    volley: bool,
    /// Volleys fired so far (which drone shoots next).
    fired: u32,
    /// A patch of a movement trail: it hits with `trailCoef`.
    pub(crate) trail: bool,
    /// The resource a channel (`drain`) has taken from its caster so far.
    drained: f32,
    pub(crate) ctx: CastCtx,
}

/// A trap waiting for a foe.
#[derive(Clone, Copy, Debug)]
pub struct Trap {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    /// Seconds until it is armed.
    pub arm: f32,
    /// Seconds until it fades.
    pub left: f32,
    pub(crate) ctx: CastCtx,
}

macro_rules! owned {
    ($($t:ty),+) => {
        $(impl $t {
            /// The avatar slot that cast it.
            #[inline]
            pub fn owner(&self) -> u16 {
                self.ctx.owner
            }
        })+
    };
}

owned!(Shot, Blast, Area, Trap);

/// Pushes into a fixed pool; a full pool drops the entry and counts it.
pub(crate) fn push<T>(list: &mut Vec<T>, cap: usize, dropped: &mut u32, item: T) {
    if list.len() < cap {
        list.push(item);
    } else {
        *dropped = dropped.saturating_add(1);
    }
}

pub(crate) fn later(w: &mut ZoneWorld, seconds: f32, ctx: &CastCtx, kind: PendingKind) {
    let due = w.tick + ticks(w, seconds);
    let s = &mut w.skills;
    push(
        &mut s.pending,
        MAX_PENDING,
        &mut s.dropped,
        Pending {
            due,
            kind,
            ctx: *ctx,
        },
    );
}

pub(crate) fn add_blast(w: &mut ZoneWorld, blast: Blast) {
    let s = &mut w.skills;
    push(&mut s.blasts, MAX_BLASTS, &mut s.dropped, blast);
}

fn add_area(w: &mut ZoneWorld, area: Area) {
    let s = &mut w.skills;
    push(&mut s.areas, MAX_AREAS, &mut s.dropped, area);
}

// ---------------------------------------------------------------------------------------------
// Hits

/// Monster `m` is a foe of `a` within `r` of `(x, z)`, counting its radius.
#[inline]
pub(crate) fn near(w: &ZoneWorld, a: u16, m: usize, x: f32, z: f32, r: f32) -> bool {
    if !foe(w, a, m) {
        return false;
    }
    let p = &w.monsters.pos[m];
    let reach = r + w.monsters.info[m].radius;
    len2(p.x - x, p.z - z) < reach * reach
}

/// The foe closest to `(x, z)` among those `keep` accepts.
pub(crate) fn closest(
    w: &ZoneWorld,
    a: u16,
    x: f32,
    z: f32,
    keep: impl Fn(&ZoneWorld, usize, f32) -> bool,
) -> Option<usize> {
    let mut best = None;
    let mut best_d2 = f32::MAX;
    for m in 0..w.monsters.used.len() {
        if !foe(w, a, m) {
            continue;
        }
        let p = &w.monsters.pos[m];
        let d2 = len2(p.x - x, p.z - z);
        if d2 < best_d2 && keep(w, m, d2) {
            best = Some(m);
            best_d2 = d2;
        }
    }
    best
}

/// One hit of a cast on monster `m`, with the coefficient `coef` names (`Skills.hit`). `plain`
/// leaves the skill's statuses and knock out.
pub(crate) fn hit(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    m: usize,
    coef: ParamId,
    mult: f32,
    from: Option<(f32, f32)>,
    plain: bool,
) {
    let a = ctx.owner as usize;
    if w.monsters.life[m].dead {
        return;
    }
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    // `consumeChill`: what the blow eats goes first.
    let mult = if plain {
        mult
    } else {
        mult * ember::eat_monster(w, ctx, m)
    };
    // `heldCut` reads the foe before the blow.
    if !plain {
        let held = laid::holds(w, &w.monsters.statuses[m]);
        laid::held_cut(w, ctx, held);
    }
    // What the caster wrote on the foe is collected before the blow: a death would pass it on.
    let had = !plain && tally::wrote_on_monster(w, a, m);
    let mut cashed = 0.0;
    if had && ctx.val(w.skills.keys.cash) > 0.0 && !w.monsters.life[m].under {
        let Some(who) = w.monster_ref(m as u16) else {
            return;
        };
        let (points, raw) = tally::collect(w, ctx, tally::Debtor::Monster(who));
        cashed = points;
        tally::splash(w, ctx, m, points);
        if raw > 0.0 && land_raw(w, ctx, m, def, raw, ctx.element) {
            return;
        }
    }
    let Some(who) = w.monster_ref(m as u16) else {
        return;
    };
    // The kinds it wrote there decide the blow before it lands.
    let finish = if plain {
        tally::Finish::NONE
    } else {
        tally::finish(w, ctx, tally::Debtor::Monster(who))
    };
    // Read before the blow: what it leaves opens nothing for itself.
    let struck_in = openings::blow(w, ctx, tally::Debtor::Monster(who));
    let coef = openings::coef(w, ctx, &struck_in, coef);
    let base = combat::weapon_roll(w, a)
        * ctx.val(coef)
        * mult
        * finish.mul
        * openings::more(w, ctx, &struck_in);
    if base <= 0.0 {
        if !plain {
            touch(w, ctx, m);
            tally::touch_monster(w, a, m);
            tally::struck(w, ctx, m, had, cashed);
        }
        return;
    }
    // The damage over time the foe already holds goes first, so the blow's own stays on it.
    if !plain
        && let Some(dots) = consumed(w, ctx, m)
        && consume_dots(w, ctx, m, def, dots)
    {
        return;
    }
    // Quarry's End reads the Mark before the blow: a death clears it.
    let refunds = ctx.val(w.skills.keys.mark_refund) > 0.0 && quarry::marked_by(w, m, a);
    let (from_x, from_z) = from.unwrap_or((w.avatars.mv[a].x, w.avatars.mv[a].z));
    let mut tags = [SkillTag::Basic; MAX_CAST_TAGS];
    let blow = combat::HeroHit {
        skill: Some(ctx.skill),
        element: ctx.element,
        tags: cast_tags(def, ctx.element, &mut tags),
        base,
        more: ctx.more,
        crit_bonus: struck_in.crit,
        crit_more: struck_in.crit_more,
        from_x,
        from_z,
        params: (!plain).then_some(&ctx.params),
        triggers: true,
    };
    openings::take(w, ctx, &struck_in);
    combat::hero_hit(w, a, m, &blow);
    if finish.twice && !w.monsters.life[m].dead {
        combat::hero_hit(w, a, m, &blow);
    }
    if !plain {
        tally::struck(w, ctx, m, had, cashed);
    }
    if refunds && w.monsters.life[m].dead {
        let owed = core::mem::take(&mut w.skills.avatars[a].owed);
        combat::gain(w, a, owed, false);
    }
}

/// The damage over time a blow on monster `m` consumes first: `consumeDot` takes the Bleed
/// and the Poison (Red Harvest), `consumeMarkedPoison` the Poison of a Marked foe (Venom
/// Burst).
fn consumed(w: &ZoneWorld, ctx: &CastCtx, m: usize) -> Option<Dots> {
    let k = w.skills.keys;
    if ctx.val(k.consume_dot) > 0.0 {
        Some(Dots::All)
    } else if ctx.val(k.consume_marked_poison) > 0.0 && w.monsters.statuses[m].has(w.skills.marked)
    {
        Some(Dots::Poison)
    } else {
        None
    }
}

/// What [`consume_dots`] takes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dots {
    All,
    Poison,
}

/// What is left of the bleed and the poison on monster `m` (or, with [`Dots::Poison`], of the
/// poison only) lands at once. True when that killed it (the cast's kill triggers then fire
/// here).
fn consume_dots(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    m: usize,
    def: &'static SkillDef,
    dots: Dots,
) -> bool {
    let k = w.keys;
    // Under the ground it takes no damage, and keeps what it holds.
    if w.monsters.life[m].under {
        return false;
    }
    for (id, element) in [
        (k.s.bleed, Element::Physical),
        (k.s.poison, Element::Poison),
    ] {
        if dots == Dots::Poison && element != Element::Poison {
            continue;
        }
        let Some(dot) = w.monsters.statuses[m].get(id).copied() else {
            continue;
        };
        let rest = dot.potency * dot.left.max(0.0);
        if rest <= 0.0 {
            continue;
        }
        // It is still on the foe while the damage lands, so a death can spread it.
        if land_raw(w, ctx, m, def, rest, element) {
            return true;
        }
        w.monsters.statuses[m].remove(id);
    }
    false
}

/// [`land_raw`] in the element of `ctx`: waiting doses that landed ([`laid`]).
pub(crate) fn payout(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, raw: f32) {
    if let Some(def) = w.db.skills.get(ctx.skill.index())
        && raw > 0.0
    {
        land_raw(w, ctx, m, def, raw, ctx.element);
    }
}

/// A payout of `raw` damage on monster `m`, as damage over time lands it: past its resistance, not
/// its armor, and never a crit. True when that killed it (the cast's kill triggers then fire here).
fn land_raw(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    m: usize,
    def: &'static SkillDef,
    raw: f32,
    element: Element,
) -> bool {
    let resist = status::monster_resist(w, m, element).min(0.7);
    let vuln = if w.monsters.statuses[m].has(w.keys.s.vulnerable) {
        1.2
    } else {
        1.0
    };
    let amount = (raw * (1.0 - resist) * vuln * (1.0 - w.monsters.info[m].dr))
        .round()
        .max(1.0) as u32;
    let target = w.monster_ref(m as u16);
    combat::damage_monster(w, m, amount, Some(ctx.owner), element, event_flags::DOT);
    let dead = w.monsters.life[m].dead;
    if dead {
        let a = ctx.owner as usize;
        let mut tags = [SkillTag::Basic; MAX_CAST_TAGS];
        let tags = cast_tags(def, ctx.element, &mut tags);
        skills::fire_triggers(w, a, TriggerOn::Kill, Some(ctx.skill), tags, target);
    }
    dead
}

/// Copies the status `from` of the dead monster `dead` onto the `count` foes of avatar `a`
/// nearest it within `radius` (`spread`).
pub(crate) fn spread(
    w: &mut ZoneWorld,
    a: usize,
    dead: usize,
    from: &StatusInstance,
    count: u8,
    radius: f32,
) {
    let at = w.monsters.pos[dead];
    let mut taken = MonsterSet::EMPTY;
    taken.insert(dead);
    for _ in 0..count {
        let Some(m) = closest(w, a as u16, at.x, at.z, |w, m, _| {
            !taken.has(m) && near(w, a as u16, m, at.x, at.z, radius)
        }) else {
            break;
        };
        taken.insert(m);
        // A copy, never a sum: a foe that holds the status keeps the stronger of the two, so
        // a pack passing it round does not grow it.
        if let Some(held) = w.monsters.statuses[m].find_mut(from.id) {
            held.potency = held.potency.max(from.potency);
            held.stacks = held.stacks.max(from.stacks);
            held.left = held.left.max(from.dur);
            held.dur = held.dur.max(held.left);
            held.src = Some(a as u16);
        } else {
            let (dur, potency, stacks) = (from.dur, from.potency, from.stacks);
            status::apply_monster(w, m, from.id, dur, potency, stacks, Some(a as u16));
        }
    }
}

/// A skill without damage still angers its victim and leaves its statuses (`touch`).
fn touch(w: &mut ZoneWorld, ctx: &CastCtx, m: usize) {
    let a = ctx.owner;
    let was_chilled = w.monsters.statuses[m].has(w.keys.s.chill);
    provoke(w, a, m);
    combat::leave_statuses(w, a as usize, m, &ctx.params, 0.0, was_chilled);
}

/// Monster `m` turns on avatar `a`.
pub(crate) fn provoke(w: &mut ZoneWorld, a: u16, m: usize) {
    w.monsters.threat[m].add(a, 1.0);
    let ai = &mut w.monsters.ai[m];
    ai.target = a;
    ai.provoked = true;
}

/// Hits every foe within `r` of `(x, z)`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn hit_around(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    x: f32,
    z: f32,
    r: f32,
    coef: ParamId,
    mult: f32,
    from: Option<(f32, f32)>,
) {
    for m in 0..w.monsters.used.len() {
        if near(w, ctx.owner, m, x, z, r) {
            hit(w, ctx, m, coef, mult, from, false);
        }
    }
    for b in 0..w.avatars.used.len() {
        if avatar_near(w, ctx.owner as usize, b, x, z, r) {
            hit_player(w, ctx, b, coef, mult, false);
        }
    }
    for p in 0..w.pets.list.len() {
        if pet_near(w, ctx.owner as usize, p, x, z, r) {
            hit_pet(w, ctx, p, coef, mult);
        }
    }
}

/// Companion `p` of another avatar is within `r` of `(x, z)` (PvP: the owner's rules decide
/// in [`pets::hit_by_avatar`]).
pub(crate) fn pet_near(w: &ZoneWorld, a: usize, p: usize, x: f32, z: f32, r: f32) -> bool {
    let pet = &w.pets.list[p];
    if !pet.live() || pet.owner as usize == a || w.pets.is_companion(p) {
        return false;
    }
    let reach = r + pet.radius;
    len2(pet.x - x, pet.z - z) < reach * reach
}

/// One hit of a cast on another avatar's companion (PvP): damage only.
fn hit_pet(w: &mut ZoneWorld, ctx: &CastCtx, p: usize, coef: ParamId, mult: f32) {
    let a = ctx.owner as usize;
    let base = combat::weapon_roll(w, a) * ctx.val(coef) * mult;
    pets::hit_by_avatar(w, a, p, base, ctx.element);
}

/// Avatar `b` is within `r` of `(x, z)` and avatar `a` may hurt it (PvP, P27).
pub(crate) fn avatar_near(w: &ZoneWorld, a: usize, b: usize, x: f32, z: f32, r: f32) -> bool {
    if b == a || !w.avatars.used[b] || w.avatars.life[b].dead {
        return false;
    }
    let mv = &w.avatars.mv[b];
    let reach = r + AVATAR_RADIUS;
    len2(mv.x - x, mv.z - z) < reach * reach && pvp::can_damage(w, a, b)
}

/// One hit of a cast on avatar `b` (PvP, P27): damage only, no knock or triggers. A skill with
/// `players` leaves its statuses too ([`riders`]), without damage as well; not when `plain`.
pub(crate) fn hit_player(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    b: usize,
    coef: ParamId,
    mult: f32,
    plain: bool,
) {
    hit_player_part(w, ctx, b, coef, mult, plain, 1);
}

/// [`hit_player`] for a hit that is one of `of` parts of one blow: it takes at most that share of
/// the most a blow may (`riders::blow_max`).
fn hit_player_part(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    b: usize,
    coef: ParamId,
    mult: f32,
    plain: bool,
    of: u32,
) {
    let a = ctx.owner as usize;
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    let finish = if def.players && !plain && pvp::can_damage(w, a, b) {
        tally::finish(w, ctx, tally::Debtor::Avatar(b as u16))
    } else {
        tally::Finish::NONE
    };
    let eaten = if plain {
        1.0
    } else {
        ember::eat_avatar(w, ctx, b)
    };
    let struck_in = openings::blow(w, ctx, tally::Debtor::Avatar(b as u16));
    let coef = openings::coef(w, ctx, &struck_in, coef);
    let base = combat::weapon_roll(w, a)
        * ctx.val(coef)
        * mult
        * finish.mul
        * eaten
        * openings::more(w, ctx, &struck_in);
    let mut tags = [SkillTag::Basic; MAX_CAST_TAGS];
    let tags = cast_tags(def, ctx.element, &mut tags);
    let most = match riders::blow_max(w, b, def) {
        u32::MAX => u32::MAX,
        most => (most / of.max(1)).max(1),
    };
    let held = laid::holds(w, &w.avatars.statuses[b]);
    // A player takes the crit damage an opening makes, not the cast's own bonus to it.
    let crit_more = (1.0 + struck_in.crit_more) / (1.0 + ctx.crit_more) - 1.0;
    let (el, more, crit) = (ctx.element, ctx.more, struck_in.crit);
    let landed = pvp::hit_avatar_up_to(w, a, b, base, el, tags, more, crit, crit_more, most);
    if finish.twice && landed.is_some() && !w.avatars.life[b].dead {
        pvp::hit_avatar_up_to(w, a, b, base, el, tags, more, crit, crit_more, most);
    }
    if landed.is_some() {
        openings::take(w, ctx, &struck_in);
    }
    if !def.players || plain {
        return;
    }
    if let Some(amount) = landed {
        laid::held_cut(w, ctx, held);
        riders::struck(w, ctx, b, amount);
    } else if base <= 0.0 {
        riders::leave(w, a, b, &ctx.params, 0.0);
    } else {
        return;
    }
    tally::struck_player(w, ctx, b);
}

/// A Blast event with `flags` ([`crate::zone::world::blast_flags`]): a blow of the caster's that
/// is not a Word going off carries 0.
pub(crate) fn blast_event(
    w: &mut ZoneWorld,
    a: u16,
    x: f32,
    z: f32,
    r: f32,
    el: Element,
    flags: u8,
) {
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Blast, a, crate::zone::state::NONE)
            .at(x, z)
            .ab(r, 0.0)
            .value(el as u32)
            .flags(flags),
    );
}

pub(crate) fn chain_event(w: &mut ZoneWorld, a: u16, other: u16, from: (f32, f32), to: (f32, f32)) {
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Chain, a, other)
            .at(from.0, from.1)
            .ab(to.0, to.1),
    );
}

#[inline]
pub(crate) const fn element_tag(el: Element) -> SkillTag {
    match el {
        Element::Physical => SkillTag::Physical,
        Element::Fire => SkillTag::Fire,
        Element::Frost => SkillTag::Frost,
        Element::Storm => SkillTag::Storm,
        Element::Poison => SkillTag::Poison,
        Element::Shadow => SkillTag::Shadow,
    }
}

/// The tags of a cast of `def` that deals `element`: the skill's own, with its element tag
/// swapped for that element's when a build converts it. `buf` holds the swapped copy.
pub(crate) fn cast_tags<'a>(
    def: &'a SkillDef,
    element: Element,
    buf: &'a mut [SkillTag; MAX_CAST_TAGS],
) -> &'a [SkillTag] {
    if element == def.element {
        return &def.tags;
    }
    let n = def.tags.len().min(MAX_CAST_TAGS);
    let own = element_tag(def.element);
    for (into, &tag) in buf.iter_mut().zip(&def.tags) {
        *into = if tag == own {
            element_tag(element)
        } else {
            tag
        };
    }
    &buf[..n]
}

/// The `explode` trigger action: a burst on the target (or the avatar) that fires no triggers.
pub(crate) fn explode(
    w: &mut ZoneWorld,
    a: usize,
    target: Option<MonsterRef>,
    radius: f32,
    coef: f32,
    element: Element,
) {
    let (x, z) = match target {
        Some(t) => {
            let p = &w.monsters.pos[t.slot as usize];
            (p.x, p.z)
        }
        None => (w.avatars.mv[a].x, w.avatars.mv[a].z),
    };
    blast_event(w, a as u16, x, z, radius, element, 0);
    let base = combat::weapon_roll(w, a) * coef;
    let tags = [SkillTag::Area, element_tag(element)];
    for m in 0..w.monsters.used.len() {
        if near(w, a as u16, m, x, z, radius) {
            combat::hero_hit(
                w,
                a,
                m,
                &combat::HeroHit {
                    skill: None,
                    element,
                    tags: &tags,
                    base,
                    more: 0.0,
                    crit_bonus: 0.0,
                    crit_more: 0.0,
                    from_x: x,
                    from_z: z,
                    params: None,
                    triggers: false,
                },
            );
        }
    }
    for b in 0..w.avatars.used.len() {
        if avatar_near(w, a, b, x, z, radius) {
            pvp::hit_avatar(w, a, b, base, element, &tags, 0.0, 0.0);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Firing

/// These behaviours fire when the cast starts, not at its hit point.
#[inline]
pub(crate) const fn instant(behavior: Behavior) -> bool {
    matches!(
        behavior,
        Behavior::Dash | Behavior::Leap | Behavior::Swap | Behavior::Brace
    )
}

/// The hit point of a cast.
pub(crate) fn fire(w: &mut ZoneWorld, ctx: &CastCtx, def: &'static SkillDef) {
    run_behavior(w, ctx, def);
    openings::forks::fired(w, ctx, def);
}

fn run_behavior(w: &mut ZoneWorld, ctx: &CastCtx, def: &'static SkillDef) {
    // `layAgain`: what springs from now on is laid again.
    laid::open(w, ctx);
    tether::gather(w, ctx);
    match def.behavior {
        Behavior::Melee => melee(w, ctx),
        Behavior::Projectile => projectile(w, ctx),
        Behavior::Nova => nova(w, ctx),
        Behavior::Blast => blast(w, ctx, def),
        Behavior::Zone => zone(w, ctx, def),
        Behavior::Dash => dash(w, ctx),
        Behavior::Leap => leap(w, ctx),
        Behavior::Buff => buff(w, ctx, def),
        Behavior::Heal => heal(w, ctx),
        Behavior::Barrier => barrier(w, ctx),
        Behavior::Chain => chain(w, ctx, def),
        Behavior::Trap => trap(w, ctx),
        Behavior::Mark => mark(w, ctx, def),
        Behavior::Beam => beam(w, ctx),
        Behavior::Summon => summon(w, ctx, def),
        Behavior::Command => command(w, ctx, def),
        Behavior::Rally => rally(w, ctx, def),
        Behavior::Swap => swap(w, ctx),
        Behavior::Inscribe => glyphs::inscribe(w, ctx, def),
        Behavior::Brace => soak::start(w, ctx),
        Behavior::Place => placed::place(w, ctx, def),
        Behavior::Tether => tether::fire(w, ctx, def),
    }
    shell::arm(w, ctx);
}

// ---------------------------------------------------------------------------------------------
// Swap (`docs/content/classes.md` §2.2)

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
fn swap(w: &mut ZoneWorld, ctx: &CastCtx) {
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

// ---------------------------------------------------------------------------------------------
// The tamer's companion behaviours (`pets`, `docs/content/variety.md`)

/// `summon`: sketch `count` of the skill's `pet`. A `sketch` pet is a soldier (#189), with
/// `escorts` of the skill's `escort` beside it.
fn summon(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let Some(kind) = def.pet else {
        return;
    };
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let n = count_of(ctx, k.count, 1.0);
    if !is_soldier(w, kind) {
        if pets::orders::sketch_roster(w, ctx) {
            return;
        }
        pets::summon(w, a, kind, n);
        return;
    }
    let source = if ctx.val(k.outside) > 0.0 {
        pets::DraftSource::Extra
    } else {
        pets::DraftSource::Skill
    };
    let soldier = pets::Soldier {
        life: 1.0 + ctx.val(k.toughness),
        threat: ctx.or(k.threat, 1.0),
        reach: ctx.or(k.pet_range, 1.0),
        slow: ctx.val(w.keys.p.slow),
        slow_dur: ctx.val(w.keys.p.slow_dur),
        burst: ctx.val(k.ink_burst),
        ..pets::Soldier::plain(source)
    };
    let seconds = ctx.val(k.duration);
    let escorts = ctx.val(k.escorts).round().max(0.0) as u32;
    for (kind, n) in [(Some(kind), n), (def.escort, escorts)] {
        if let Some(kind) = kind
            && n > 0
        {
            let cap =
                w.db.pets
                    .get(kind.index())
                    .map_or(0, |d| usize::from(d.cap));
            pets::draft(w, a, kind, n, cap, seconds, soldier, None);
        }
    }
    // A finisher's Blot lands at the drawer's feet.
    if ctx.val(k.blot) > 0.0 {
        let mv = w.avatars.mv[a];
        glyphs::blot(w, ctx, mv.x, mv.z, 0.0);
    }
}

fn is_soldier(w: &ZoneWorld, kind: PetId) -> bool {
    w.db.pets
        .get(kind.index())
        .is_some_and(|d| d.pool == PetPool::Sketch)
}

/// `command`: `order` 0 sends the companions at the cast's target, with `potency` attack speed
/// (and `perOut` more for each companion out) and `slow` on their hits for `duration`; 1 calls
/// them back to guard; 2 is a [`pounce`]. `pct` mends them, `barrierPct` shields them for
/// `barrierDur`.
fn command(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    if pets::orders::command(w, ctx) {
        return;
    }
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    if ctx.val(k.formation) > 0.0 {
        formations::toggle(w, ctx);
        return;
    }
    if ctx.val(k.erase) > 0.0 {
        formations::erase_weakest(w, ctx, def);
        return;
    }
    let order = ctx.val(k.order);
    if order >= 1.5 {
        pounce(w, ctx);
        return;
    }
    let order = if order >= 0.5 {
        pets::PetOrder::Heel
    } else {
        pets::PetOrder::Attack
    };
    let target = ctx.aim.target.filter(|&t| monster_ref_live(w, t));
    pets::order(w, a, order, target);
    if order == pets::PetOrder::Attack {
        let haste = ctx.val(k.potency) + ctx.val(k.per_out) * pets::live_count(w, a) as f32;
        let (slow, slow_dur) = (ctx.val(w.keys.p.slow), ctx.val(w.keys.p.slow_dur));
        pets::rush(w, a, haste, slow, slow_dur, ctx.val(k.duration));
    }
    pets::mend_all(
        w,
        a,
        ctx.val(k.pct),
        ctx.val(k.barrier_pct),
        ctx.val(k.barrier_dur),
    );
    if ctx.val(k.recall) > 0.0 {
        let taunt = ctx.val(w.keys.p.taunt);
        pets::recall(w, a, taunt, ctx.or(k.radius, 3.0));
        // The owner shares the companions' shield.
        let barrier = ctx.val(k.barrier_pct);
        if barrier > 0.0 {
            combat::barrier_avatar(w, a, barrier, ctx.or(k.barrier_dur, 4.0));
        }
    }
}

/// Pounce: the companions leap on the target for `petStrike` of their blow (`pileOn` more for
/// each beyond the first); with `petFollow` the caster leaps in beside them. A target that fell
/// during the cast takes nothing.
fn pounce(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let Some(t) = ctx.aim.target.filter(|&t| monster_ref_live(w, t)) else {
        return;
    };
    let at = w.monsters.pos[usize::from(t.slot)];
    let edge = w.monsters.info[usize::from(t.slot)].radius;
    pets::pounce(w, a, t, ctx.val(k.pet_strike), ctx.val(k.pile_on));
    if ctx.val(k.pet_follow) > 0.0 {
        leap_beside(w, a, at.x, at.z, edge + POUNCE_GAP);
    }
}

/// A leap of avatar `a` toward `(x, z)` that stops `gap` short of it and lands no blow.
pub(crate) fn leap_beside(w: &mut ZoneWorld, a: usize, x: f32, z: f32, gap: f32) {
    let mv = w.avatars.mv[a];
    let (dx, dz) = (x - mv.x, z - mv.z);
    let l = sqrt(len2(dx, dz));
    let d = l - gap;
    if d <= 0.0 {
        return;
    }
    let (ux, uz) = (dx / l, dz / l);
    w.avatars.mv[a].yaw = yaw_from_dir(ux, uz);
    let mut motion = Dash::line(ux, uz, d / POUNCE_AIR, d);
    motion.leap = true;
    w.skills.avatars[a].dash = Some(motion);
    let life = &mut w.avatars.life[a];
    life.invuln = life.invuln.max(POUNCE_AIR + 0.05);
}

/// `rally`: `revive` sketches the fallen at once, then every companion (with `solo`, only the
/// first) gets `more` damage and `potency` attack speed for `duration`, `pct` mending and a
/// `barrierPct` shield. With `consume` the Rapport it spent is more damage too (`perUnit`), and
/// the caster gets `share` of all of it. `escorts` draws the skill's `escort` for the same time.
fn rally(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    if ctx.val(k.revive) > 0.0 {
        pets::revive_all(w, a);
    }
    let solo = ctx.val(k.solo) > 0.0;
    let spent = if ctx.val(k.consume) > 0.0 {
        ctx.ink
    } else {
        0.0
    };
    let more = ctx.val(w.keys.p.more) + spent;
    let duration = ctx.val(k.duration);
    pets::boost(w, a, more, ctx.val(k.potency), duration, solo);
    let share = ctx.val(k.share);
    if share > 0.0 && more > 0.0 {
        let id = w.keys.s.boldstrokes;
        status::apply_avatar(w, a, id, duration, more * share, 1);
    }
    pets::mend_all(
        w,
        a,
        ctx.val(k.pct),
        ctx.val(k.barrier_pct),
        ctx.val(k.barrier_dur),
    );
    let escorts = ctx.val(k.escorts).round().max(0.0) as u32;
    if let Some(kind) = def.escort
        && escorts > 0
    {
        let guest = pets::Soldier::plain(pets::DraftSource::Guest);
        let cap = escorts as usize;
        pets::draft(w, a, kind, escorts, cap, duration, guest, None);
    }
}

/// A whole number of at least one (`Math.max(1, Math.round(P.x ?? 1))`).
#[inline]
fn count_of(ctx: &CastCtx, key: ParamId, or: f32) -> u32 {
    ctx.or(key, or).round().clamp(1.0, 64.0) as u32
}

fn melee(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    w.avatars.mv[a].yaw = yaw_from_dir(ctx.aim.dir_x, ctx.aim.dir_z);
    // `lineDur`: no swing, it lands as a mark where it was aimed, within its reach (Blotch).
    if ctx.val(k.line_dur) > 0.0 {
        puddle(w, ctx);
        return;
    }
    let hits = count_of(ctx, k.hits, 1.0);
    // `tallySpill` is the last cut's.
    let mut cut = *ctx;
    if hits > 1 && ctx.val(k.tally_spill) > 0.0 {
        cut.params.set(k.tally_spill, 0.0);
    }
    let (struck, first) = strike(w, &cut, 1.0);
    if let Some(first) = first {
        pack_strike(w, ctx, &struck, first);
        tally::copy(w, ctx, first);
    }
    tally::double(w, ctx);
    wave::throw(w, ctx);
    torn(w, ctx);
    rebuke(w, ctx);
    let jumps = first.filter(|_| ctx.val(k.stroke_jump) > 0.0);
    for i in 1..hits {
        let swing = if i + 1 < hits { &cut } else { ctx };
        let kind = match jumps.and_then(|m| w.monster_ref(m as u16)) {
            Some(first) => PendingKind::Flick { first },
            None => PendingKind::Swing { mult: 1.0 },
        };
        later(w, 0.09 * i as f32, swing, kind);
    }
    let echo = ctx.val(k.echo);
    if echo != 0.0 {
        later(w, 0.22, ctx, PendingKind::Swing { mult: echo });
    }
    if ctx.val(k.finals) > 0.0 {
        later(w, FINALS_AFTER, ctx, PendingKind::Finals);
    }
}

/// `strokeJump`: the second cut leaves the foe `first` for the nearest one within that many metres
/// of it that lacks the cut's kind. With none it stays.
fn flick(w: &mut ZoneWorld, ctx: &CastCtx, first: MonsterRef) {
    let k = w.skills.keys;
    let a = ctx.owner as usize;
    if !monster_ref_live(w, first) {
        strike(w, ctx, 1.0);
        return;
    }
    let from = w.monsters.pos[usize::from(first.slot)];
    let reach = ctx.val(k.stroke_jump);
    let bit = 1_u8 << (ctx.val(k.tally_kind).round().clamp(1.0, 3.0) as u8 - 1);
    let next = closest(w, ctx.owner, from.x, from.z, |w, m, _| {
        if m == usize::from(first.slot) || !near(w, ctx.owner, m, from.x, from.z, reach) {
            return false;
        }
        w.monster_ref(m as u16)
            .is_some_and(|who| tally::kinds_on(w, a, tally::Debtor::Monster(who)) & bit == 0)
    });
    let m = next.unwrap_or(usize::from(first.slot));
    if next.is_some() {
        let to = w.monsters.pos[m];
        chain_event(w, ctx.owner, m as u16, (from.x, from.z), (to.x, to.z));
    }
    hit(w, ctx, m, k.coef, 1.0, None, false);
}

/// The seconds between a sweep and its last strikes.
const FINALS_AFTER: f32 = 0.35;
/// `finalOne`: the strikes on the one foe before what the other corrected ones add, and the most.
const FINAL_ONE: usize = 3;
const FINAL_ONE_MAX: usize = 6;

/// `finals`: every foe within `finalReach` that the caster holds a kind on is struck once for
/// `coefFinal`, that many at most, as a finisher: its kinds multiply the strike and are spent. With
/// `finalOne` all strikes fall on the foe with the most kinds: 3, and 1 more for each other, 6 at
/// most. `finalHeal` mends the caster that share of max life for each foe struck.
fn finals(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let a = ctx.owner as usize;
    let mv = w.avatars.mv[a];
    let reach = ctx.val(k.final_reach);
    let most = ctx.val(k.finals).round().max(0.0) as usize;
    let mut found = [(tally::Debtor::Avatar(0), 0_u8); tally::TALLY_SLOTS];
    let n = tally::marked(w, a, &mut found);
    let mut near_by = 0;
    for i in 0..n {
        let inside = tally::spot(w, found[i].0)
            .is_some_and(|(x, z)| len2(x - mv.x, z - mv.z) <= reach * reach);
        if inside {
            found[near_by] = found[i];
            near_by += 1;
        }
    }
    if near_by == 0 {
        return;
    }
    let mut blow = *ctx;
    blow.params.set(k.coef, ctx.val(k.coef_final));
    blow.params.set(k.kind_clear, 1.0);
    blow.params.set(k.tally_kind, 0.0);
    let struck = if ctx.val(k.final_one) > 0.0 {
        let mut best = 0;
        for i in 1..near_by {
            if found[i].1 > found[best].1 {
                best = i;
            }
        }
        let strikes = (FINAL_ONE + near_by - 1).min(FINAL_ONE_MAX);
        for _ in 0..strikes {
            final_strike(w, &blow, found[best].0);
        }
        1
    } else {
        let struck = near_by.min(most);
        for f in &found[..struck] {
            final_strike(w, &blow, f.0);
        }
        struck
    };
    tally::wipe(w, &blow);
    let heal = ctx.val(k.final_heal) * struck as f32;
    if heal > 0.0 && !w.avatars.life[a].dead {
        let max = w.avatars.life[a].max_hp;
        combat::heal_avatar(w, a, max * heal, true);
    }
}

fn final_strike(w: &mut ZoneWorld, ctx: &CastCtx, who: tally::Debtor) {
    let k = w.skills.keys;
    let a = ctx.owner as usize;
    let Some((x, z)) = tally::spot(w, who) else {
        return;
    };
    blast_event(w, ctx.owner, x, z, 0.8, ctx.element, 0);
    match who {
        tally::Debtor::Monster(m) => hit(w, ctx, usize::from(m.slot), k.coef, 1.0, None, false),
        tally::Debtor::Avatar(b) => {
            if pvp::can_damage(w, a, usize::from(b)) {
                hit_player(w, ctx, usize::from(b), k.coef, 1.0, false);
            }
        }
    }
}

/// A melee with `lineDur`: a point mark at the aim, no farther than its reach.
fn puddle(w: &mut ZoneWorld, ctx: &CastCtx) {
    let mv = w.avatars.mv[ctx.owner as usize];
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let aimed = ctx
        .aim
        .target
        .filter(|&t| monster_ref_live(w, t))
        .map(|t| w.monsters.pos[usize::from(t.slot)])
        .map_or((ctx.aim.x, ctx.aim.z), |p| (p.x, p.z));
    let (dx, dz) = (aimed.0 - mv.x, aimed.1 - mv.z);
    let d = sqrt(len2(dx, dz));
    let at = if d > reach {
        (mv.x + dx / d * reach, mv.z + dz / d * reach)
    } else {
        aimed
    };
    placed::lay(w, ctx, at, at);
}

/// A melee's `zoneDur`: its arc stays that long as ground that slows by `zoneSlow`, a circle as wide
/// as the swing reaches.
fn torn(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let duration = ctx.val(k.zone_dur);
    if duration <= 0.0 {
        return;
    }
    let mv = w.avatars.mv[ctx.owner as usize];
    let r = ctx.or(w.keys.p.reach, 1.9) * 0.5;
    add_area(
        w,
        Area {
            x: mv.x + ctx.aim.dir_x * r,
            z: mv.z + ctx.aim.dir_z * r,
            r,
            left: duration,
            element: Element::Physical,
            follow: false,
            tick: 0.4,
            next: 0.05,
            damage: false,
            slow: ctx.val(k.zone_slow),
            volley: false,
            fired: 0,
            trail: false,
            drained: 0.0,
            ctx: *ctx,
        },
    );
}

/// What a swing asks of the companions, aimed at the first foe it struck: `point` makes it
/// Pointed (Lash); `petStrike` has every companion in reach of a struck foe strike too, for
/// `genPerPet` resource each (Whipcrack).
fn pack_strike(w: &mut ZoneWorld, ctx: &CastCtx, struck: &MonsterSet, first: usize) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let point = ctx.val(k.point);
    if point > 0.0 {
        pets::point(w, a, first, point);
        if ctx.val(k.call_in) > 0.0 {
            pets::orders::call_in(w, a, ctx.val(k.call_in));
        }
    }
    let coef = ctx.val(k.pet_strike);
    if coef <= 0.0 {
        return;
    }
    let n = pets::pet_strike(w, a, struck, first, coef);
    let per = ctx.val(k.gen_per_pet);
    if per > 0.0 && n > 0 {
        combat::gain(w, a, per * n as f32, true);
    }
}

/// `genPerTaunted`: resource for each foe near that the caster holds Taunted, at most
/// [`TAUNT_BARRIER_FOES`] of them (Rebuke).
fn rebuke(w: &mut ZoneWorld, ctx: &CastCtx) {
    let per = ctx.val(w.skills.keys.gen_per_taunted);
    if per <= 0.0 {
        return;
    }
    let a = ctx.owner as usize;
    let mv = w.avatars.mv[a];
    let taunted = (0..w.monsters.used.len())
        .filter(|&m| near(w, ctx.owner, m, mv.x, mv.z, TAUNTED_SEEK) && taunted_by(w, m, ctx.owner))
        .count();
    if taunted > 0 {
        combat::gain(w, a, per * taunted.min(TAUNT_BARRIER_FOES) as f32, true);
    }
}

/// One swing: the aimed foe first, then the closest in the arc, up to `targets`. Returns the
/// monsters it struck and the first of them.
fn strike(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) -> (MonsterSet, Option<usize>) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    // `strikeLines`: it falls along the caster's lines, with one that near.
    if ctx.val(k.strike_lines) > 0.0
        && let Some(done) = placed::strike_lines(w, ctx, mult)
    {
        return done;
    }
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let arc = ctx.or(k.arc, 0.3);
    let targets = count_of(ctx, k.targets, 1.0);
    let mv = w.avatars.mv[a];
    // `onTether`: all round the held foe, as far as its `radius` or its reach.
    let centre = tether::centre(w, ctx);
    let (x, z) = centre.unwrap_or((mv.x, mv.z));
    let reach = centre.map_or(reach, |_| ctx.or(k.radius, reach));
    let aim = ctx.aim;
    let mut struck = MonsterSet::EMPTY;
    let mut spared = MonsterSet::EMPTY;
    let mut first = None;
    // A Scraper (or its foe) the cast is for comes before any monster.
    let rival = scrapers::aimed(w, a).filter(|&b| strike_rival(w, ctx, mult, b));
    let named = u32::from(rival.is_some());
    let mut n = named;
    for _ in named..targets {
        let mut best = openings::forks::cut(w, ctx, reach, arc);
        let mut best_d = if best.is_some() { f32::MIN } else { f32::MAX };
        for m in 0..w.monsters.used.len() {
            if !foe(w, ctx.owner, m) || struck.has(m) {
                continue;
            }
            let p = &w.monsters.pos[m];
            let (dx, dz) = (p.x - x, p.z - z);
            let d = sqrt(len2(dx, dz));
            if d > reach + w.monsters.info[m].radius
                || (centre.is_none() && d > 0.6 && (dx * aim.dir_x + dz * aim.dir_z) / d < arc)
            {
                continue;
            }
            let aimed = aim
                .target
                .is_some_and(|t| t.slot as usize == m && t.generation == w.monsters.generation[m]);
            let order = if aimed { -1.0 } else { d };
            if order < best_d {
                best = Some(m);
                best_d = order;
            }
        }
        let Some(m) = best else {
            // No monster left in the arc: the rest of the swing may find players (P27).
            strike_players(w, ctx, mult, targets - n, rival);
            break;
        };
        n += 1;
        struck.insert(m);
        // `tetherKeepTurn`: a foe the caster turned is not hurt, nor struck by the companions.
        if tether::spared(w, ctx, m) {
            spared.insert(m);
            continue;
        }
        first = first.or(Some(m));
        let burning = w.monsters.statuses[m].has(w.keys.s.burn);
        hit(w, ctx, m, k.coef, mult, None, false);
        let radius = ctx.val(k.explode);
        if burning && radius > 0.0 {
            burst(w, ctx, m, radius, mult);
        }
    }
    struck.remove_all(&spared);
    (struck, first)
}

/// A melee skill's `explode`: a Burning foe it strikes bursts on every foe within `radius`,
/// itself included, for `explodeCoef` (Flare).
fn burst(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, radius: f32, mult: f32) {
    let at = w.monsters.pos[m];
    blast_event(w, ctx.owner, at.x, at.z, radius, Element::Fire, 0);
    let coef = w.skills.keys.explode_coef;
    for o in 0..w.monsters.used.len() {
        if near(w, ctx.owner, o, at.x, at.z, radius) {
            hit(w, ctx, o, coef, mult, Some((at.x, at.z)), true);
        }
    }
}

/// A swing at avatar `b`, the one it is for. False when it does not reach.
fn strike_rival(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32, b: usize) -> bool {
    let k = w.skills.keys;
    let mv = w.avatars.mv[ctx.owner as usize];
    let p = w.avatars.mv[b];
    let reach = ctx.or(w.keys.p.reach, 1.9) + AVATAR_RADIUS;
    let (dx, dz) = (p.x - mv.x, p.z - mv.z);
    let d = sqrt(len2(dx, dz));
    let aside = (dx * ctx.aim.dir_x + dz * ctx.aim.dir_z) / d.max(0.01) < ctx.or(k.arc, 0.3);
    if d > reach || (d > 0.6 && aside) {
        return false;
    }
    hit_player(w, ctx, b, k.coef, mult, false);
    true
}

/// The players a swing reaches once its monsters ran out, closest first; not `done`.
fn strike_players(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32, targets: u32, done: Option<usize>) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let arc = ctx.or(k.arc, 0.3);
    let mv = w.avatars.mv[a];
    let centre = tether::centre(w, ctx);
    let (x, z) = centre.unwrap_or((mv.x, mv.z));
    let reach = centre.map_or(reach, |_| ctx.or(k.radius, reach));
    let aim = ctx.aim;
    let mut struck: u128 = done.map_or(0, |b| 1 << (b % 128));
    let focus = openings::focus_avatar(w, ctx, reach, arc).filter(|&b| done != Some(b));
    for _ in 0..targets {
        let mut best = focus.filter(|&b| !w.avatars.life[b].dead);
        let mut best_d = if best.is_some() { f32::MIN } else { f32::MAX };
        for b in 0..w.avatars.used.len().min(128) {
            if b == a || struck & (1 << b) != 0 || !w.avatars.used[b] || w.avatars.life[b].dead {
                continue;
            }
            let p = &w.avatars.mv[b];
            let (dx, dz) = (p.x - x, p.z - z);
            let d = sqrt(len2(dx, dz));
            if d > reach + AVATAR_RADIUS
                || (centre.is_none() && d > 0.6 && (dx * aim.dir_x + dz * aim.dir_z) / d < arc)
                || d >= best_d
                || !pvp::can_damage(w, a, b)
            {
                continue;
            }
            best = Some(b);
            best_d = d;
        }
        let Some(b) = best else {
            strike_pet(w, ctx, mult);
            return;
        };
        struck |= 1 << b;
        // The cuts a focused swing puts on one player are one blow under its cap.
        let cuts = if focus == Some(b) { targets } else { 1 };
        hit_player_part(w, ctx, b, k.coef, mult, false, cuts);
    }
}

/// The closest enemy companion in a swing's arc, once its monsters and players ran out.
fn strike_pet(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let reach = ctx.or(w.keys.p.reach, 1.9);
    let arc = ctx.or(k.arc, 0.3);
    let mv = w.avatars.mv[a];
    let aim = ctx.aim;
    let mut best = None;
    let mut best_d = f32::MAX;
    for p in 0..w.pets.companion_base() {
        let pet = &w.pets.list[p];
        if !pet.live() || pet.owner as usize == a {
            continue;
        }
        let (dx, dz) = (pet.x - mv.x, pet.z - mv.z);
        let d = sqrt(len2(dx, dz));
        if d > reach + pet.radius
            || (d > 0.6 && (dx * aim.dir_x + dz * aim.dir_z) / d < arc)
            || d >= best_d
            || !pvp::can_damage(w, a, pet.owner as usize)
        {
            continue;
        }
        best = Some(p);
        best_d = d;
    }
    if let Some(p) = best {
        hit_pet(w, ctx, p, k.coef, mult);
    }
}

fn projectile(w: &mut ZoneWorld, ctx: &CastCtx) {
    // `asBeam`: no missile, the skill is a beam.
    if ctx.val(w.skills.keys.as_beam) > 0.0 {
        beam(w, ctx);
        return;
    }
    // `rime`: no missile, a beam that vents over its ticks.
    if ctx.val(w.skills.keys.rime) > 0.0 {
        let a = ctx.owner as usize;
        w.avatars.mv[a].yaw = yaw_from_dir(ctx.aim.dir_x, ctx.aim.dir_z);
        rime(w, ctx, count_of(ctx, w.skills.keys.ticks, 1.0));
        return;
    }
    volley(w, ctx, 1.0);
    let echo = ctx.val(w.skills.keys.echo);
    if echo != 0.0 {
        later(w, 0.25, ctx, PendingKind::Volley { mult: echo });
    }
}

/// The point a laser or beam leaves from (`muzzleOf`): ahead of the chest, a little to the side.
fn muzzle(mv: &AvatarMove) -> (f32, f32) {
    let (s, c) = sin_cos(mv.yaw);
    (mv.x + (c * 0.15 - s * 0.6), mv.z + (s * 0.15 + c * 0.6))
}

/// Rotates the aim by `turn` radians.
fn turned(ctx: &CastCtx, turn: f32) -> (f32, f32) {
    let (s, c) = sin_cos(turn);
    (
        ctx.aim.dir_x * c - ctx.aim.dir_z * s,
        ctx.aim.dir_z * c + ctx.aim.dir_x * s,
    )
}

fn volley(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) {
    let a = ctx.owner as usize;
    let k = w.skills.keys;
    let count = count_of(ctx, k.count, 1.0);
    let spread = ctx.or(k.spread, 0.13);
    let mv = w.avatars.mv[a];
    let laser = ctx.val(k.laser) != 0.0;
    for i in 0..count {
        let turn = (i as f32 - (count - 1) as f32 / 2.0) * spread;
        let (dx, dz) = turned(ctx, turn);
        if laser {
            let (x, z) = muzzle(&mv);
            let y = w.terrain.surface_at(mv.x, mv.z) + 0.9;
            launch(w, ctx, (x, z), (dx, dz), mult, Some(y));
        } else {
            let from = (mv.x + dx * 0.6, mv.z + dz * 0.6);
            launch(w, ctx, from, (dx, dz), mult, None);
        }
    }
}

fn launch(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    from: (f32, f32),
    dir: (f32, f32),
    mult: f32,
    y: Option<f32>,
) {
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    let k = w.skills.keys;
    let arrow = def.tags.contains(&SkillTag::Physical) && def.tags.contains(&SkillTag::Ranged);
    // A missile that leaves just ahead of its owner (a laser, given its height, is a beam's).
    let mv = &w.avatars.mv[usize::from(ctx.owner)];
    let (ox, oz) = (from.0 - mv.x, from.1 - mv.z);
    let ahead = ox * dir.0 + oz * dir.1;
    let lead = if y.is_none() && ahead > 0.0 && len2(ox, oz) <= MUZZLE_REACH * MUZZLE_REACH {
        ahead
    } else {
        0.0
    };
    let y =
        y.unwrap_or_else(|| w.terrain.surface_at(from.0, from.1) + if arrow { 1.25 } else { 0.95 });
    let speed = ctx.or(k.speed, 18.0);
    let life = ctx.or(k.life, 0.8);
    let mut shot = Shot {
        x: from.0,
        y,
        z: from.1,
        vx: dir.0 * speed,
        vz: dir.1 * speed,
        left: life,
        radius: ctx.or(k.radius, SHOT_RADIUS),
        element: ctx.element,
        arrow,
        y0: y,
        life,
        lead,
        pierce: ctx.val(k.pierce).round() as i32 + i32::from(ctx.pierce),
        mult,
        plain: false,
        hit: MonsterSet::EMPTY,
        hit_av: 0,
        hit_pet: [0; PET_WORDS],
        ctx: *ctx,
        back: Back::default(),
    };
    returning::leaves(w, ctx, &mut shot);
    let s = &mut w.skills;
    push(&mut s.shots, MAX_SHOTS, &mut s.dropped, shot);
}

/// The two missiles of a `frozenSplit`, to the sides of the one that went on. They split no
/// more and pass the foe they came out of.
fn split_shot(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    at: (f32, f32),
    dir: (f32, f32),
    foe: u16,
    mult: f32,
) {
    let mut side = *ctx;
    side.params.set(w.skills.keys.frozen_split, 0.0);
    let len = sqrt(len2(dir.0, dir.1)).max(1.0e-3);
    let (x, z) = (dir.0 / len, dir.1 / len);
    for turn in [-SPLIT_TURN, SPLIT_TURN] {
        let (s, c) = sin_cos(turn);
        let had = w.skills.shots.len();
        launch(w, &side, at, (x * c - z * s, z * c + x * s), mult, None);
        if w.skills.shots.len() > had
            && let Some(shot) = w.skills.shots.last_mut()
        {
            shot.hit.insert(usize::from(foe));
        }
    }
}

fn nova(w: &mut ZoneWorld, ctx: &CastCtx) {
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
fn haste_self(w: &mut ZoneWorld, ctx: &CastCtx) {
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
fn refill(w: &mut ZoneWorld, ctx: &CastCtx) {
    let amount = ctx.val(w.skills.keys.refill);
    if amount > 0.0 {
        combat::gain(w, ctx.owner as usize, amount, false);
    }
}

fn pulse(w: &mut ZoneWorld, ctx: &CastCtx, mult: f32) {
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
fn column_strike(w: &mut ZoneWorld, ctx: &CastCtx, length: f32, mult: f32) {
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

fn blast(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let k = w.skills.keys;
    let mv = w.avatars.mv[ctx.owner as usize];
    let count = count_of(ctx, k.count, 1.0);
    let scatter = ctx.val(k.scatter);
    let r = ctx.or(k.radius, 3.0);
    let on_self = def.targeting == Targeting::Own;
    // `line`: the circles fall one `line` apart from the caster toward the aim.
    let line = ctx.val(k.line);
    // `onFoes`: the circles fall on the foes within `scatter`, in turn from the nearest. With
    // `onAim`, from the aim and not the caster.
    let seeks = ctx.val(k.on_foes) > 0.0;
    let on_aim = ctx.val(k.on_aim) > 0.0;
    let (foes, n) = if seeks {
        let (x, z) = if on_aim {
            (ctx.aim.x, ctx.aim.z)
        } else {
            (mv.x, mv.z)
        };
        nearest_foes(w, ctx.owner, x, z, scatter)
    } else {
        ([0; STRUCK_FOES], 0)
    };
    // `repeatMult`: a circle with no foe of its own, on one that has a circle, is this share.
    let repeat = ctx.val(k.repeat_mult);
    // `atFeet`: under the caster. `hotAround`: while Overheated, around the caster.
    let at_feet = ctx.val(k.at_feet) > 0.0;
    let around = ctx.val(k.hot_around);
    let around = if w.avatars.life[ctx.owner as usize].overflow > 0.0 && !on_aim {
        around
    } else {
        0.0
    };
    // `rodStrikes`: the first circles fall on the caster's rods.
    let (pins, pinned) = rods::strikes(w, ctx);
    for i in 0..count {
        let pin = (i < pinned).then(|| pins.as_slice()[i as usize % pins.as_slice().len()]);
        let prey = if n > 0 && pin.is_none() {
            w.monster_ref(foes[i as usize % n])
        } else {
            None
        };
        let (mut x, mut z) = if line > 0.0 {
            let d = line * (i + 1) as f32;
            (mv.x + ctx.aim.dir_x * d, mv.z + ctx.aim.dir_z * d)
        } else if around > 0.0 {
            let (s, c) = sin_cos(TAU * i as f32 / count as f32);
            let (dx, dz) = (ctx.aim.dir_x, ctx.aim.dir_z);
            (
                mv.x + (dx * c - dz * s) * around,
                mv.z + (dz * c + dx * s) * around,
            )
        } else if on_self || at_feet {
            (mv.x, mv.z)
        } else {
            (ctx.aim.x, ctx.aim.z)
        };
        // `onLines`: they fall along the marks the caster has down, if any.
        let marked = if ctx.val(k.on_lines) > 0.0 {
            let f = (i as f32 + 0.5) / count as f32;
            placed::along(w, usize::from(ctx.owner), f)
        } else {
            None
        };
        if let Some(at) = pin.or(marked) {
            (x, z) = at;
        } else if let Some(prey) = prey {
            let p = &w.monsters.pos[usize::from(prey.slot)];
            (x, z) = (p.x, p.z);
        } else if scatter != 0.0 && (i > 0 || on_self) {
            let angle = w.rng_combat.next_f32() * TAU;
            let d = scatter * (0.35 + 0.65 * w.rng_combat.next_f32());
            x += cos(angle) * d;
            z += sin(angle) * d;
        }
        add_blast(
            w,
            Blast {
                x,
                z,
                r,
                t: 0.0,
                delay: ctx.or(k.delay, 0.5) + ctx.val(k.stagger) * i as f32,
                mult: if repeat > 0.0 && n > 0 && i as usize >= n {
                    repeat
                } else {
                    1.0
                },
                echo: ctx.val(k.echo) != 0.0,
                seeks: seeks && pin.is_none(),
                prey,
                word: None,
                ctx: *ctx,
            },
        );
    }
}

/// Where an `onFoes` strike lands: on its prey, or when that fell on the foe nearest the
/// caster within `scatter`; with nobody left, where it was aimed.
fn retarget(w: &ZoneWorld, b: &mut Blast) {
    let a = b.ctx.owner;
    let prey = b
        .prey
        .filter(|&t| monster_ref_live(w, t) && foe(w, a, t.slot as usize))
        .map(|t| t.slot as usize)
        .or_else(|| {
            let mv = w.avatars.mv[usize::from(a)];
            let (x, z) = if b.ctx.val(w.skills.keys.on_aim) > 0.0 {
                (b.ctx.aim.x, b.ctx.aim.z)
            } else {
                (mv.x, mv.z)
            };
            let reach = b.ctx.val(w.skills.keys.scatter);
            closest(w, a, x, z, |w, m, _| near(w, a, m, x, z, reach))
        });
    if let Some(m) = prey {
        b.x = w.monsters.pos[m].x;
        b.z = w.monsters.pos[m].z;
    }
}

/// The foes of `a` within `reach` of `(x, z)`, nearest first, at most [`STRUCK_FOES`]: their
/// slots in the front of the list, and how many there are.
fn nearest_foes(w: &ZoneWorld, a: u16, x: f32, z: f32, reach: f32) -> ([u16; STRUCK_FOES], usize) {
    let mut found = [(0.0_f32, 0_u16); STRUCK_FOES];
    let mut n = 0;
    for m in 0..w.monsters.used.len() {
        if !near(w, a, m, x, z, reach) {
            continue;
        }
        let p = &w.monsters.pos[m];
        let d2 = len2(p.x - x, p.z - z);
        let mut i = n.min(STRUCK_FOES - 1);
        if n == STRUCK_FOES && found[i].0 <= d2 {
            continue;
        }
        while i > 0 && found[i - 1].0 > d2 {
            found[i] = found[i - 1];
            i -= 1;
        }
        found[i] = (d2, m as u16);
        n = (n + 1).min(STRUCK_FOES);
    }
    (found.map(|(_, m)| m), n)
}

fn land_blast(w: &mut ZoneWorld, b: &Blast) {
    if let Some(wording) = b.word {
        glyphs::land(w, b, wording);
        return;
    }
    let mut b = *b;
    if b.seeks {
        retarget(w, &mut b);
    }
    let ctx = b.ctx;
    let k = w.skills.keys;
    // `strikeVent`: each strike takes that much from the caster (Static Charge).
    let vent = ctx.val(k.strike_vent);
    if vent > 0.0 && !w.avatars.life[usize::from(ctx.owner)].dead {
        resource::vent(w, usize::from(ctx.owner), vent);
    }
    let lane = ctx.val(k.column);
    let haul = ctx.val(k.haul);
    if lane > 0.0 {
        // `column`: a crack from the caster toward the aim in place of the circle (Fault Line).
        column_strike(w, &ctx, lane, b.mult);
    } else {
        let mut caught = MonsterSet::EMPTY;
        if haul > 0.0 {
            for m in 0..w.monsters.used.len() {
                if near(w, ctx.owner, m, b.x, b.z, b.r) {
                    caught.insert(m);
                }
            }
        }
        if ctx.val(k.targets) > 0.0 {
            strike_one(w, &b);
        } else if ctx.val(k.self_ring) > 0.0 {
            two_rings(w, &b);
        } else {
            blast_event(w, ctx.owner, b.x, b.z, b.r, ctx.element, 0);
            hit_around(w, &ctx, b.x, b.z, b.r, k.coef, b.mult, Some((b.x, b.z)));
        }
        spring_all(w, &ctx, b.x, b.z, b.r);
        if haul > 0.0 {
            haul_in(w, ctx.owner, &caught, haul);
        }
    }
    let duration = ctx.val(k.zone_dur);
    if duration != 0.0 {
        let fire = ctx.val(k.zone_fire) != 0.0 || ctx.element == Element::Fire;
        add_area(
            w,
            Area {
                x: b.x,
                z: b.z,
                r: b.r,
                left: duration,
                element: if fire { Element::Fire } else { ctx.element },
                follow: false,
                tick: 0.5,
                next: 0.5,
                damage: ctx.val(k.zone_coef) != 0.0,
                slow: ctx.val(k.zone_slow),
                volley: false,
                fired: 0,
                trail: false,
                drained: 0.0,
                ctx,
            },
        );
    }
    if b.echo {
        add_blast(
            w,
            Blast {
                t: 0.0,
                delay: 0.6,
                mult: ctx.val(k.echo),
                echo: false,
                ..b
            },
        );
    }
}

/// A blast with `targets`: only the foe aimed at, or the one nearest the spot within its radius.
/// `tallyPull` draws kinds onto it first (`pullNone` more damage when there were none to draw),
/// `tallyCopy` copies what it holds as the blow lands, and `tallyShed` then takes its own.
fn strike_one(w: &mut ZoneWorld, b: &Blast) {
    let k = w.skills.keys;
    let mut ctx = b.ctx;
    let a = ctx.owner as usize;
    let aimed = ctx
        .aim
        .target
        .filter(|&t| monster_ref_live(w, t) && foe(w, ctx.owner, usize::from(t.slot)))
        .map(|t| usize::from(t.slot));
    // A Scraper (or its foe) the cast is for comes before any monster.
    let named = scrapers::aimed(w, a).filter(|&o| avatar_near(w, a, o, b.x, b.z, b.r));
    let m = aimed
        .or_else(|| {
            closest(w, ctx.owner, b.x, b.z, |w, m, _| {
                near(w, ctx.owner, m, b.x, b.z, b.r)
            })
        })
        .filter(|_| named.is_none());
    let rival = if named.is_some() {
        named
    } else if m.is_none() {
        (0..w.avatars.used.len()).find(|&o| avatar_near(w, a, o, b.x, b.z, b.r))
    } else {
        None
    };
    let (who, at) = match (m, rival) {
        (Some(m), _) => {
            let Some(who) = w.monster_ref(m as u16) else {
                return;
            };
            let p = w.monsters.pos[m];
            (tally::Debtor::Monster(who), (p.x, p.z))
        }
        (None, Some(o)) => {
            let p = w.avatars.mv[o];
            (tally::Debtor::Avatar(o as u16), (p.x, p.z))
        }
        (None, None) => return,
    };
    blast_event(w, ctx.owner, at.0, at.1, b.r, ctx.element, 0);
    if ctx.val(k.tally_pull) > 0.0 && !tally::pull(w, &ctx, who) {
        ctx.more += ctx.val(k.pull_none);
    }
    // Read before the blow: a death clears it.
    let held = tally::entry_on(w, a, who);
    match who {
        tally::Debtor::Monster(m) => {
            hit(
                w,
                &ctx,
                usize::from(m.slot),
                k.coef,
                b.mult,
                Some(at),
                false,
            );
        }
        tally::Debtor::Avatar(o) => hit_player(w, &ctx, usize::from(o), k.coef, b.mult, false),
    }
    if let Some(held) = held {
        tally::copy_from(w, &ctx, held);
        if ctx.val(k.tally_shed) > 0.0 {
            tally::shed(w, a, who);
        }
    }
}

/// `selfRing`: the blast falls at its spot and around the caster. A foe in both is struck once.
fn two_rings(w: &mut ZoneWorld, b: &Blast) {
    let k = w.skills.keys;
    let ctx = b.ctx;
    let a = ctx.owner as usize;
    let mv = w.avatars.mv[a];
    blast_event(w, ctx.owner, b.x, b.z, b.r, ctx.element, 0);
    blast_event(w, ctx.owner, mv.x, mv.z, b.r, ctx.element, 0);
    for m in 0..w.monsters.used.len() {
        if near(w, ctx.owner, m, b.x, b.z, b.r) || near(w, ctx.owner, m, mv.x, mv.z, b.r) {
            hit(w, &ctx, m, k.coef, b.mult, Some((b.x, b.z)), false);
        }
    }
    for o in 0..w.avatars.used.len() {
        if avatar_near(w, a, o, b.x, b.z, b.r) || avatar_near(w, a, o, mv.x, mv.z, b.r) {
            hit_player(w, &ctx, o, k.coef, b.mult, false);
        }
    }
    for p in 0..w.pets.list.len() {
        if pet_near(w, a, p, b.x, b.z, b.r) || pet_near(w, a, p, mv.x, mv.z, b.r) {
            hit_pet(w, &ctx, p, k.coef, b.mult);
        }
    }
}

/// `haul`: the monsters in `caught` are dragged that far toward avatar `a` at once, and stop short
/// of it. Every mark on their way counts. What cannot be knocked back stays, and players are never
/// moved.
fn haul_in(w: &mut ZoneWorld, a: u16, caught: &MonsterSet, haul: f32) {
    if w.avatars.life[usize::from(a)].dead {
        return;
    }
    let mv = w.avatars.mv[usize::from(a)];
    for m in 0..w.monsters.used.len() {
        if !caught.has(m) || !foe(w, a, m) || w.monsters.life[m].under || rooted(w, m) {
            continue;
        }
        let p = w.monsters.pos[m];
        let d = sqrt(len2(mv.x - p.x, mv.z - p.z));
        let go = haul.min(d - GATHER_GAP);
        if go <= 0.0 {
            continue;
        }
        let (dx, dz) = ((mv.x - p.x) / d * go, (mv.z - p.z) / d * go);
        let radius = w.monsters.info[m].radius;
        let to = w.terrain.move_circle(p.x, p.z, dx, dz, radius);
        (w.monsters.pos[m].x, w.monsters.pos[m].z) = to;
        let ai = &mut w.monsters.ai[m];
        ai.push_x = 0.0;
        ai.push_z = 0.0;
        placed::swept(w, m, (p.x, p.z), to);
    }
}

fn zone(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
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

fn dash(w: &mut ZoneWorld, ctx: &CastCtx) {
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

fn leap(w: &mut ZoneWorld, ctx: &CastCtx) {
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

fn land_leap(w: &mut ZoneWorld, ctx: &CastCtx) {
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
fn drag(w: &mut ZoneWorld, m: usize, x: f32, z: f32) {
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

/// `buff`: the skill's status for `duration`, on the caster and (`allies`) the party near.
/// `drum` gives War Drum's attack speed in its place, `allyHeal` also heals them that share of
/// their life, and `undying` keeps the caster standing for the duration.
fn buff(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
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

fn heal(w: &mut ZoneWorld, ctx: &CastCtx) {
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

fn barrier(w: &mut ZoneWorld, ctx: &CastCtx) {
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
fn set_reflect(w: &mut ZoneWorld, ctx: &CastCtx, duration: f32, cold: bool) {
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
fn taunted_by(w: &ZoneWorld, m: usize, a: u16) -> bool {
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

fn chain(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner;
    let k = w.skills.keys;
    let mv = w.avatars.mv[a as usize];
    let aim = ctx.aim;
    // At a Scraper (or its foe) it is one bolt: a chain jumps between monsters only.
    if let Some(b) = scrapers::aimed(w, a as usize) {
        let p = w.avatars.mv[b];
        chain_event(w, a, crate::zone::state::NONE, (mv.x, mv.z), (p.x, p.z));
        if len2(p.x - mv.x, p.z - mv.z) <= (def.range + 2.0) * (def.range + 2.0) {
            hit_player(w, ctx, b, k.coef, 1.0, false);
        }
        return;
    }
    let first = aim
        .target
        .filter(|&t| monster_ref_live(w, t))
        .map(|t| t.slot as usize)
        .or_else(|| {
            closest(w, a, aim.x, aim.z, |w, m, _| {
                near(w, a, m, aim.x, aim.z, CHAIN_SEEK)
            })
        })
        .filter(|&m| {
            let p = &w.monsters.pos[m];
            let reach = def.range + 2.0;
            len2(p.x - mv.x, p.z - mv.z) <= reach * reach
        });
    let Some(first) = first else {
        chain_event(w, a, crate::zone::state::NONE, (mv.x, mv.z), (aim.x, aim.z));
        return;
    };
    if ctx.val(k.rod_bounce) > 0.0 {
        bounce(w, ctx, first);
        return;
    }
    let jumps = ctx.or(k.jumps, 4.0).round().clamp(0.0, 64.0) as u32;
    // `bareJumps`: until it has gone through a rod it jumps only that often.
    let bare = ctx.val(k.bare_jumps).round().clamp(0.0, 64.0) as u32;
    let mut through = false;
    let range = ctx.or(k.jump_range, 6.0);
    let falloff = ctx.or(k.falloff, 0.9);
    let mut struck = MonsterSet::EMPTY;
    let mut twice = MonsterSet::EMPTY;
    let mut from = (mv.x, mv.z);
    let mut mult = 1.0;
    let mut current = Some(first);
    // `rodJump`: it may jump through each of the caster's rods once, which renews its falloff.
    let mut relay = rods::Relay::of(w, ctx);
    for j in 0..=jumps {
        let Some(m) = current else {
            break;
        };
        if struck.has(m) {
            twice.insert(m);
        }
        struck.insert(m);
        let target = MonsterRef {
            slot: m as u16,
            generation: w.monsters.generation[m],
        };
        let p = w.monsters.pos[m];
        let next = if j < jumps {
            let straight = bare == 0 || through || j < bare;
            relay.next(w, a, (p.x, p.z), range, &struck, &twice, straight)
        } else {
            None
        };
        // `lastStun`: the jump the chain ends on Stuns.
        let mut hop = *ctx;
        let stun = ctx.val(k.last_stun);
        if next.is_none() && stun > 0.0 {
            hop.params.set(w.keys.p.stun, stun);
        }
        later(
            w,
            0.05 * j as f32,
            &hop,
            PendingKind::Hop {
                target,
                mult,
                x: from.0,
                z: from.1,
                jumped: j > 0,
            },
        );
        from = (p.x, p.z);
        mult *= falloff;
        if let Some(jump) = next.filter(|n| n.rods > 0) {
            // The arcs to the rods are seen as the next foe is struck.
            for &rod in &jump.via[..usize::from(jump.rods)] {
                let arc = PendingKind::Arc { from, to: rod };
                later(w, 0.05 * (j + 1) as f32, ctx, arc);
                from = rod;
            }
            mult = 1.0;
            through = true;
        }
        current = next.map(|n| usize::from(n.foe));
    }
}

/// `rodBounce`: the bolt does not leap on: it goes back and forth between monster `m` and the
/// caster's rods within that range of it: 1 hit, and one more at `bounceMult` for each rod,
/// `bounceMax` in all.
fn bounce(w: &mut ZoneWorld, ctx: &CastCtx, m: usize) {
    let a = usize::from(ctx.owner);
    let k = w.skills.keys;
    let mv = w.avatars.mv[a];
    let p = w.monsters.pos[m];
    let target = MonsterRef {
        slot: m as u16,
        generation: w.monsters.generation[m],
    };
    let first = PendingKind::Hop {
        target,
        mult: 1.0,
        x: mv.x,
        z: mv.z,
        jumped: false,
    };
    later(w, 0.0, ctx, first);
    let reach = ctx.val(k.rod_bounce);
    let most = ctx.or(k.bounce_max, 3.0).round().clamp(1.0, 5.0) as u32;
    let mult = ctx.or(k.bounce_mult, 0.8);
    let mut n = 1;
    let rods = rods::of(w, a);
    for &(x, z) in rods.as_slice() {
        if n >= most || len2(x - p.x, z - p.z) > reach * reach {
            continue;
        }
        let at = 0.1 * n as f32;
        let out = PendingKind::Arc {
            from: (p.x, p.z),
            to: (x, z),
        };
        later(w, at - 0.05, ctx, out);
        let back = PendingKind::Hop {
            target,
            mult,
            x,
            z,
            jumped: true,
        };
        later(w, at, ctx, back);
        n += 1;
    }
}

fn trap(w: &mut ZoneWorld, ctx: &CastCtx) {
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
fn spring_all(w: &mut ZoneWorld, ctx: &CastCtx, x: f32, z: f32, r: f32) {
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

fn mark(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let a = ctx.owner;
    let k = w.skills.keys;
    let target = ctx.aim.target.filter(|&t| monster_ref_live(w, t));
    // With `players` and no monster aimed at: the player nearest the aim.
    let rival = if def.players && target.is_none() {
        riders::nearest(w, usize::from(a), ctx.aim.x, ctx.aim.z, CHAIN_SEEK)
    } else {
        None
    };
    let (x, z, edge) = match (target, rival) {
        (Some(t), _) => {
            let p = w.monsters.pos[t.slot as usize];
            (p.x, p.z, w.monsters.info[t.slot as usize].radius)
        }
        (None, Some((b, _))) => (w.avatars.mv[b].x, w.avatars.mv[b].z, AVATAR_RADIUS),
        (None, None) => return,
    };
    let mv = w.avatars.mv[a as usize];
    // The reference trusts its client's target; the server checks the range (§16.3).
    let reach = def.range + edge + 2.0;
    if len2(x - mv.x, z - mv.z) > reach * reach {
        return;
    }
    let radius = ctx.val(k.radius);
    let duration = ctx.or(k.duration, 8.0);
    let potency = ctx.or(k.potency, 0.3);
    let marked = w.skills.marked;
    let annotated = (ctx.val(k.annotate) > 0.0).then_some(w.skills.annotated);
    // A Mark that jumps is the one quarry: the new cast lifts the old.
    if ctx.val(k.mark_jump) > 0.0 {
        quarry::lift(w, a as usize);
        if def.players {
            riders::lift_marks(w, usize::from(a));
        }
    }
    for m in 0..w.monsters.used.len() {
        let chosen = if radius != 0.0 {
            near(w, a, m, x, z, radius)
        } else {
            target.is_some_and(|t| m == t.slot as usize)
        };
        if chosen {
            status::apply_monster(w, m, marked, duration, potency, 1, Some(a));
            if let Some(id) = annotated {
                status::apply_monster(w, m, id, duration, 0.0, 1, Some(a));
            }
        }
    }
    if def.players {
        for b in 0..w.avatars.used.len() {
            let chosen = if radius != 0.0 {
                avatar_near(w, usize::from(a), b, x, z, radius)
            } else {
                rival.is_some_and(|(r, _)| r == b)
            };
            if chosen {
                let a = usize::from(a);
                riders::afflict(w, a, b, marked, duration, potency, 1);
                if let Some(id) = annotated {
                    riders::afflict(w, a, b, id, duration, 0.0, 1);
                }
            }
        }
    }
    // The line to a player has no monster at its end.
    let end = target.map_or(crate::zone::state::NONE, |t| t.slot);
    chain_event(w, a, end, (mv.x, mv.z), (x, z));
}

fn beam(w: &mut ZoneWorld, ctx: &CastCtx) {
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
fn rime(w: &mut ZoneWorld, ctx: &CastCtx, left: u32) {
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
fn burn_beam(w: &mut ZoneWorld, ctx: &CastCtx) {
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

// ---------------------------------------------------------------------------------------------
// The tick

fn run_pending(w: &mut ZoneWorld) {
    // Take what is due out first: an action may queue more.
    let tick = w.tick;
    let s = &mut w.skills;
    s.due.clear();
    let mut keep = 0;
    for i in 0..s.pending.len() {
        let p = s.pending[i];
        if p.due <= tick {
            s.due.push(p);
        } else {
            s.pending[keep] = p;
            keep += 1;
        }
    }
    s.pending.truncate(keep);
    for i in 0..w.skills.due.len() {
        let p = w.skills.due[i];
        let a = p.ctx.owner as usize;
        let dead = w.avatars.life[a].dead;
        match p.kind {
            PendingKind::Hop {
                target,
                mult,
                x,
                z,
                jumped,
            } => {
                if monster_ref_live(w, target) {
                    let m = target.slot as usize;
                    let to = w.monsters.pos[m];
                    chain_event(w, p.ctx.owner, target.slot, (x, z), (to.x, to.z));
                    let coef = w.skills.keys.coef;
                    hit(w, &p.ctx, m, coef, mult, Some((x, z)), false);
                    // `jumpInk`: each jump writes ink (Margin Note).
                    let ink = p.ctx.val(w.skills.keys.jump_ink);
                    if jumped && ink > 0.0 && !dead {
                        combat::gain(w, a, ink, false);
                    }
                }
            }
            PendingKind::Arc { from, to } => {
                chain_event(w, p.ctx.owner, crate::zone::state::NONE, from, to);
            }
            // A fallen caster swings, shoots and burns no more.
            _ if dead => {}
            PendingKind::Swing { mult } => {
                strike(w, &p.ctx, mult);
            }
            PendingKind::Volley { mult } => volley(w, &p.ctx, mult),
            PendingKind::Pulse { mult } => pulse(w, &p.ctx, mult),
            PendingKind::Beam => burn_beam(w, &p.ctx),
            PendingKind::Flick { first } => flick(w, &p.ctx, first),
            PendingKind::Finals => finals(w, &p.ctx),
            PendingKind::Wipe => tally::wipe(w, &p.ctx),
            PendingKind::Rime { left } => rime(w, &p.ctx, left),
            PendingKind::Triangle => rods::triangle(w, &p.ctx),
            PendingKind::Burst => shell::burst(w, &p.ctx),
            PendingKind::Split { at, dir, foe, mult } => split_shot(w, &p.ctx, at, dir, foe, mult),
            PendingKind::Catch { mark, seq, foe } => placed::catch(w, mark, seq, foe),
        }
    }
    w.skills.due.clear();
}

/// Whether the `explode` of a missile bursts on monster `m`: with `explodeBurning` only on a
/// Burning foe (Kindle), with `explodeChilled` only on a Chilled or Frozen one (Shatter), with
/// `explodePoisoned` only on a Poisoned one (Burst Pod).
fn burst_armed(w: &ZoneWorld, ctx: &CastCtx, m: usize) -> bool {
    let k = w.skills.keys;
    let s = &w.monsters.statuses[m];
    let ids = w.keys.s;
    (ctx.val(k.explode_burning) <= 0.0 || s.has(ids.burn))
        && (ctx.val(k.explode_chilled) <= 0.0 || s.has(ids.chill) || s.has(ids.freeze))
        && (ctx.val(k.explode_poisoned) <= 0.0 || s.has(ids.poison))
}

/// What one missile does to the monster it meets (`onShotHit`).
fn shot_hit(w: &mut ZoneWorld, shot: &Shot, m: usize) {
    let ctx = shot.ctx;
    let a = ctx.owner;
    let k = w.skills.keys;
    let from = (shot.x - shot.vx * 0.05, shot.z - shot.vz * 0.05);
    // What the foe held before this blow decides a burst that has a condition.
    let armed = burst_armed(w, &ctx, m);
    let splits = !shot.plain && ember::splits(w, &ctx, m);
    hit(w, &ctx, m, k.coef, shot.mult, Some(from), shot.plain);
    if splits {
        let kind = PendingKind::Split {
            at: (shot.x, shot.z),
            dir: (shot.vx, shot.vz),
            foe: m as u16,
            mult: shot.mult,
        };
        later(w, 0.0, &ctx, kind);
    }
    if shot.plain {
        return;
    }
    let radius = ctx.val(k.explode);
    if radius != 0.0 && armed {
        blast_event(w, a, shot.x, shot.z, radius, shot.element, 0);
        for o in 0..w.monsters.used.len() {
            if o != m && near(w, a, o, shot.x, shot.z, radius) {
                hit(
                    w,
                    &ctx,
                    o,
                    k.explode_coef,
                    shot.mult,
                    Some((shot.x, shot.z)),
                    false,
                );
            }
        }
    }
    let jumps = ctx.val(k.chain).round().clamp(0.0, 64.0) as u32;
    let mut struck = MonsterSet::EMPTY;
    struck.insert(m);
    let mut last = m;
    for j in 0..jumps {
        let p = w.monsters.pos[last];
        let Some(next) = closest(w, a, p.x, p.z, |_, o, d2| {
            !struck.has(o) && d2 < SHOT_CHAIN_RANGE * SHOT_CHAIN_RANGE
        }) else {
            break;
        };
        struck.insert(next);
        let target = MonsterRef {
            slot: next as u16,
            generation: w.monsters.generation[next],
        };
        later(
            w,
            0.06 * (j + 1) as f32,
            &ctx,
            PendingKind::Hop {
                target,
                mult: shot.mult * 0.7,
                x: p.x,
                z: p.z,
                jumped: true,
            },
        );
        last = next;
    }
}

/// The ground (or, in a dungeon, a wall) stops a missile at height `y`.
fn blocked(w: &ZoneWorld, x: f32, z: f32, y: f32) -> bool {
    w.terrain.surface_at(x, z) > y - 0.1
        || (w.cfg.kind == ZoneKind::Dungeon && !w.terrain.is_walkable(x, z))
}

/// Where a missile's step looks for foes from: its start, and with `lead` also the way from the spot
/// of the archer it has just left.
#[derive(Clone, Copy)]
struct Sweep {
    start: (f32, f32),
    spot: (f32, f32),
    dir: (f32, f32),
}

impl Sweep {
    fn of(start: (f32, f32), (vx, vz): (f32, f32), lead: f32) -> Self {
        let speed = sqrt(len2(vx, vz)).max(1.0e-4);
        let dir = (vx / speed, vz / speed);
        Self {
            start,
            spot: (start.0 - dir.0 * lead, start.1 - dir.1 * lead),
            dir,
        }
    }

    /// Where along `start → to` the missile first comes within `reach` of `p`. A foe it would pass
    /// by only because it started ahead of its archer comes before its start: below 0. One behind
    /// the archer is not such a foe.
    fn entry(&self, to: (f32, f32), p: (f32, f32), reach: f32) -> Option<f32> {
        if let Some(t) = entry_time(self.start, to, p, reach) {
            return Some(t);
        }
        let behind = (p.0 - self.spot.0) * self.dir.0 + (p.1 - self.spot.1) * self.dir.1;
        if behind < -BEHIND_BOW {
            return None;
        }
        let u = entry_time(self.spot, self.start, p, reach)?;
        let lead = sqrt(len2(self.start.0 - self.spot.0, self.start.1 - self.spot.1));
        let way = sqrt(len2(to.0 - self.start.0, to.1 - self.start.1));
        Some((u - 1.0) * lead / way.max(1.0e-4))
    }

    /// [`Sweep::entry`] for a player, whom a missile also finds `wide` paces past its `reach`
    /// (`reach` of `pvp.json`). Such a near miss lands where the missile passes nearest (at its
    /// end, when `spent` before that), not where it comes within that width: it takes nothing from
    /// whatever stands before that.
    fn entry_player(
        &self,
        to: (f32, f32),
        p: (f32, f32),
        reach: f32,
        wide: f32,
        spent: bool,
    ) -> Option<f32> {
        if let Some(t) = self.entry(to, p, reach) {
            return Some(t);
        }
        // Abeam on this step's way, from the archer's spot on the first one, with a hair to spare
        // for the seam between two steps.
        let (wx, wz) = (to.0 - self.spot.0, to.1 - self.spot.1);
        let way = len2(wx, wz);
        if wide <= 0.0 || way <= 0.0 {
            return None;
        }
        let mut u = ((p.0 - self.spot.0) * wx + (p.1 - self.spot.1) * wz) / way;
        if spent {
            u = u.min(1.0);
        }
        if !(-0.001..=1.001).contains(&u) {
            return None;
        }
        let far = len2(self.spot.0 + wx * u - p.0, self.spot.1 + wz * u - p.1);
        // As `entry` counts: from this step's start, below 0 on the way before it.
        let lead = sqrt(len2(self.start.0 - self.spot.0, self.start.1 - self.spot.1));
        let step = sqrt(len2(to.0 - self.start.0, to.1 - self.start.1)).max(1.0e-4);
        (far <= (reach + wide) * (reach + wide)).then_some((u * sqrt(way) - lead) / step)
    }
}

/// Flies a missile for one tick, sweeping its path so a fast one cannot skip a monster. False
/// when it is spent.
fn step_shot(w: &mut ZoneWorld, shot: &mut Shot) -> bool {
    let dt = w.dt.min(shot.left.max(0.0));
    let from = (shot.x, shot.z);
    let mut to = (from.0 + shot.vx * dt, from.1 + shot.vz * dt);
    shot.left -= w.dt;
    if shot.arrow {
        let done = (1.0 - shot.left.max(0.0) / shot.life).min(1.0);
        shot.y = shot.y0 + 0.45 * sin(core::f32::consts::PI * done) - 0.25 * done;
    }
    let mut spent = shot.left <= EPSILON;
    let length = sqrt(len2(to.0 - from.0, to.1 - from.1));
    let samples = (length / SHOT_STEP).ceil().clamp(1.0, 16.0) as u32;
    for i in 1..=samples {
        let f = i as f32 / samples as f32;
        let (x, z) = (from.0 + (to.0 - from.0) * f, from.1 + (to.1 - from.1) * f);
        if blocked(w, x, z, shot.y) {
            to = (x, z);
            spent = true;
            break;
        }
    }

    let reach_from = Sweep::of(from, (shot.vx, shot.vz), core::mem::take(&mut shot.lead));
    // What the path reaches, in the order it gets there; those it reaches at once stay in slot
    // order, as the reference takes the monsters of one frame in list order.
    let mut contacts = [(0.0_f32, 0_u16); SHOT_CONTACTS];
    let mut n = 0;
    for m in 0..w.monsters.used.len() {
        if !foe(w, shot.ctx.owner, m) || shot.hit.has(m) {
            continue;
        }
        let p = w.monsters.pos[m];
        let reach = w.monsters.info[m].radius + shot.radius;
        let Some(t) = reach_from.entry(to, (p.x, p.z), reach) else {
            continue;
        };
        let mut i = n.min(SHOT_CONTACTS - 1);
        if n == SHOT_CONTACTS && contacts[i].0 <= t {
            continue;
        }
        while i > 0 && contacts[i - 1].0 > t {
            contacts[i] = contacts[i - 1];
            i -= 1;
        }
        contacts[i] = (t, m as u16);
        n = (n + 1).min(SHOT_CONTACTS);
    }
    // Players the owner may hurt (P27), as `AVATAR_CONTACT | slot`.
    let owner = shot.ctx.owner as usize;
    for b in 0..w.avatars.used.len().min(128) {
        if b == owner || shot.hit_av & (1 << b) != 0 || !w.avatars.used[b] || w.avatars.life[b].dead
        {
            continue;
        }
        let p = w.avatars.mv[b];
        // Wider against a player, who is aimed at where it stood.
        let reach = AVATAR_RADIUS + shot.radius;
        let Some(t) = reach_from.entry_player(to, (p.x, p.z), reach, w.db.pvp.reach, spent) else {
            continue;
        };
        if !pvp::can_damage(w, owner, b) {
            continue;
        }
        let mut i = n.min(SHOT_CONTACTS - 1);
        if n == SHOT_CONTACTS && contacts[i].0 <= t {
            continue;
        }
        while i > 0 && contacts[i - 1].0 > t {
            contacts[i] = contacts[i - 1];
            i -= 1;
        }
        contacts[i] = (t, AVATAR_CONTACT | b as u16);
        n = (n + 1).min(SHOT_CONTACTS);
    }
    // Enemy companions (PvP): only when the owner may hurt their owner.
    for q in 0..w.pets.companion_base().min(PET_WORDS * 64) {
        let pet = w.pets.list[q];
        if !pet.live()
            || usize::from(pet.owner) == owner
            || shot.hit_pet[q / 64] & (1 << (q % 64)) != 0
        {
            continue;
        }
        let Some(t) = reach_from.entry(to, (pet.x, pet.z), pet.radius + shot.radius) else {
            continue;
        };
        if !pvp::can_damage(w, owner, usize::from(pet.owner)) {
            continue;
        }
        let mut i = n.min(SHOT_CONTACTS - 1);
        if n == SHOT_CONTACTS && contacts[i].0 <= t {
            continue;
        }
        while i > 0 && contacts[i - 1].0 > t {
            contacts[i] = contacts[i - 1];
            i -= 1;
        }
        contacts[i] = (t, PET_CONTACT | q as u16);
        n = (n + 1).min(SHOT_CONTACTS);
    }
    for &(t, m) in &contacts[..n] {
        if m & PET_CONTACT != 0 {
            let q = usize::from(m & !PET_CONTACT);
            if !w.pets.list[q].live() {
                continue;
            }
            shot.hit_pet[q / 64] |= 1 << (q % 64);
            (shot.x, shot.z) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            hit_pet(w, &shot.ctx, q, w.skills.keys.coef, shot.mult);
            let through = shot.pierce > 0;
            shot.pierce -= 1;
            if !through {
                return false;
            }
            continue;
        }
        if m & AVATAR_CONTACT != 0 {
            let b = usize::from(m & !AVATAR_CONTACT);
            if w.avatars.life[b].dead {
                continue;
            }
            shot.hit_av |= 1 << b;
            (shot.x, shot.z) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            hit_player(w, &shot.ctx, b, w.skills.keys.coef, shot.mult, shot.plain);
            let through = shot.pierce > 0;
            shot.pierce -= 1;
            if !through {
                return false;
            }
            continue;
        }
        let m = m as usize;
        if w.monsters.life[m].dead {
            continue;
        }
        shot.hit.insert(m);
        (shot.x, shot.z) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
        shot_hit(w, shot, m);
        let through = shot.pierce > 0;
        shot.pierce -= 1;
        if !through {
            return false;
        }
    }
    (shot.x, shot.z) = to;
    !spent
}

fn run_shots(w: &mut ZoneWorld) {
    let mut keep = 0;
    for i in 0..w.skills.shots.len() {
        let mut shot = w.skills.shots[i];
        let stays = returning::before(w, &mut shot)
            .unwrap_or_else(|| step_shot(w, &mut shot) || returning::waits(w, &mut shot));
        if stays {
            w.skills.shots[keep] = shot;
            keep += 1;
        }
    }
    w.skills.shots.truncate(keep);
}

fn run_blasts(w: &mut ZoneWorld) {
    let dt = w.dt;
    let s = &mut w.skills;
    s.landing.clear();
    let mut keep = 0;
    for i in 0..s.blasts.len() {
        let mut b = s.blasts[i];
        b.t += dt;
        if b.t < b.delay - EPSILON {
            s.blasts[keep] = b;
            keep += 1;
        } else {
            s.landing.push(b);
        }
    }
    s.blasts.truncate(keep);
    for i in 0..w.skills.landing.len() {
        let b = w.skills.landing[i];
        land_blast(w, &b);
    }
    w.skills.landing.clear();
}

fn run_areas(w: &mut ZoneWorld) {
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

fn run_traps(w: &mut ZoneWorld) {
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

/// Pending actions, missiles, blasts, areas and traps, in the reference's order.
pub(crate) fn run(w: &mut ZoneWorld) {
    run_pending(w);
    run_shots(w);
    run_blasts(w);
    run_areas(w);
    run_traps(w);
    glyphs::run(w);
    placed::run(w);
    tether::run(w);
    soak::run(w);
    laid::run(w);
    tally::run(w);
    switches::run(w);
    openings::run(w);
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
