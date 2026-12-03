//! Rods (`docs/specs/mmo.md` §15.15, issue #403): a point mark with `rod` in the row of the `place`
//! that laid it, for the Storm-Nib. A chain jumps through them (`rodJump`), a dash flies to the
//! farther one and pulls it up (`toRod`), a zone cast beside one stays on it (`rodSnap`), a blast's
//! first circles fall on them (`rodStrikes`), and at full resource lightning runs along the triangle
//! of their owner and two of them (`coefTriangle`).
//!
//! The upgrade forks of these: a chain that goes through a rod twice (`rodUses`, `rodRestrike`,
//! `bareJumps`), a rod that sends lightning to the other when set (`rodLink`) or when a beam touches
//! it (`rodFork`), a dash that trades places with a rod (`rodSwap`) or goes away and brings one
//! along (`rodBring`), and zones that stand on rods or on what was laid (`eachRod`, `eachLaid`).
//!
//! Also the hook for a line its own caster dashes across (`ownCross`, [`own_crossed`]).
//!
//! No allocation: an owner has at most [`PLACED_SLOTS`] marks, so every list is on the stack.

use rb_sim_content::combat::SkillDef;
use rb_sim_content::common::Element;
use rb_sim_content::ids::{ParamId, SkillId};
use rb_sim_math::{len2, sqrt};

use crate::rpg::build::CompiledParams;
use crate::zone::systems::behaviors::{self, MonsterSet, PendingKind, Trap, segment_distance2};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::placed::{self, PLACED_SLOTS, Placed, Way};
use crate::zone::systems::skills::{Aim, CastCtx, MAX_TARGET_RANGE, foe};
use crate::zone::systems::switches;
use crate::zone::world::{MAX_AVATARS, ZoneWorld};

/// Half the width of the triangle's sides, and of a link or fork, when the row names none.
const TRIANGLE_WIDTH: f32 = 0.8;
/// A beam this much wider than itself touches a rod.
const TOUCH: f32 = 0.5;
/// The most places `eachRod` and `eachLaid` put a zone on.
pub(crate) const SPOTS: usize = 8;

/// A line its own caster dashed across.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct OwnCross {
    pub tick: u64,
    /// The element of the dash that went across.
    pub element: Element,
    /// The skill that laid the line.
    pub line: SkillId,
}

/// What rods and own lines keep per avatar.
#[derive(Clone, Debug)]
pub(crate) struct Crossings {
    /// The last line each avatar dashed across.
    pub last: Vec<Option<OwnCross>>,
}

impl Crossings {
    pub(crate) fn new(max_avatars: usize) -> Self {
        Self {
            last: vec![None; max_avatars.min(MAX_AVATARS)],
        }
    }
}

/// The rods of one avatar, oldest first.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Rods {
    at: [(f32, f32); PLACED_SLOTS],
    len: u8,
}

impl Rods {
    pub(crate) fn as_slice(&self) -> &[(f32, f32)] {
        &self.at[..usize::from(self.len)]
    }
}

fn is_rod(w: &ZoneWorld, m: &Placed) -> bool {
    m.ctx.val(w.skills.keys.rod) > 0.0
}

pub(crate) fn of(w: &ZoneWorld, a: usize) -> Rods {
    let mut out = Rods::default();
    for m in w.skills.marks.of(a).into_iter().flatten() {
        if is_rod(w, m) {
            out.at[usize::from(out.len)] = m.from;
            out.len += 1;
        }
    }
    out
}

fn distance2(a: (f32, f32), b: (f32, f32)) -> f32 {
    len2(a.0 - b.0, a.1 - b.1)
}

/// The rod nearest `p` within `r`.
fn nearest(rods: &Rods, p: (f32, f32), r: f32) -> Option<(f32, f32)> {
    rods.as_slice()
        .iter()
        .copied()
        .filter(|&q| distance2(p, q) <= r * r)
        .min_by(|x, y| distance2(p, *x).total_cmp(&distance2(p, *y)))
}

/// Whether the caster stands within `r` metres of one of its rods; never with `r` 0.
pub(crate) fn beside(w: &ZoneWorld, a: usize, r: f32) -> bool {
    let mv = w.avatars.mv[a];
    r > 0.0 && nearest(&of(w, a), (mv.x, mv.z), r).is_some()
}

/// `rodCrit`: the crit chance the caster has standing within `rodCritReach` of a rod whose row
/// gives it. The best of those rods counts, once.
pub(crate) fn crit(w: &ZoneWorld, a: usize) -> f32 {
    let k = w.skills.keys;
    let mv = w.avatars.mv[a];
    w.skills
        .marks
        .of(a)
        .into_iter()
        .flatten()
        .filter(|m| {
            let reach = m.ctx.val(k.rod_crit_reach);
            is_rod(w, m) && distance2((mv.x, mv.z), m.from) <= reach * reach
        })
        .fold(0.0, |best, m| best.max(m.ctx.val(k.rod_crit)))
}

// ---------------------------------------------------------------------------------------------
// Chain

/// The next jump of a chain: its foe, and the rods it passes on the way (none, one or two).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Jump {
    pub foe: u16,
    pub via: [(f32, f32); 2],
    pub rods: u8,
}

/// The rods a chain may still jump through, each once a cast (`rodUses` times).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Relay {
    rods: Rods,
    used: [u8; PLACED_SLOTS],
    uses: u8,
    /// Through a rod it may come back to a foe it struck once (`rodRestrike`).
    restrike: bool,
}

impl Relay {
    /// None of them without `rodJump`.
    pub(crate) fn of(w: &ZoneWorld, ctx: &CastCtx) -> Self {
        let rods = if ctx.val(w.skills.keys.rod_jump) > 0.0 {
            of(w, usize::from(ctx.owner))
        } else {
            Rods::default()
        };
        let k = w.skills.keys;
        Self {
            rods,
            used: [0; PLACED_SLOTS],
            uses: ctx.or(k.rod_uses, 1.0).round().clamp(1.0, 8.0) as u8,
            restrike: ctx.val(k.rod_restrike) > 0.0,
        }
    }

    /// The unused rods within `range` of `p`, but not `but`.
    fn near(
        &self,
        p: (f32, f32),
        range: f32,
        but: usize,
    ) -> impl Iterator<Item = (usize, (f32, f32))> {
        let (used, uses) = (self.used, self.uses);
        self.rods
            .as_slice()
            .iter()
            .copied()
            .enumerate()
            .filter(move |&(i, q)| i != but && used[i] < uses && distance2(p, q) < range * range)
    }

    /// Where a chain at `p` jumps next: through the nearest unused rod that leads on to a foe it has
    /// not struck (itself, or by one more rod), else straight to the nearest such foe when
    /// `straight` allows it, else with `rodRestrike` through a rod to one not in `twice`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn next(
        &mut self,
        w: &ZoneWorld,
        a: u16,
        p: (f32, f32),
        range: f32,
        struck: &MonsterSet,
        twice: &MonsterSet,
        straight: bool,
    ) -> Option<Jump> {
        if let Some(jump) = self.through(w, a, p, range, struck) {
            return Some(jump);
        }
        if straight && let Some(foe) = reached(w, a, p, range, struck) {
            return Some(Jump {
                foe: foe as u16,
                via: [p, p],
                rods: 0,
            });
        }
        if self.restrike {
            return self.through(w, a, p, range, twice);
        }
        None
    }

    /// The best way on through a rod, or two, to a foe not in `not`. Its rods count as used.
    fn through(
        &mut self,
        w: &ZoneWorld,
        a: u16,
        p: (f32, f32),
        range: f32,
        not: &MonsterSet,
    ) -> Option<Jump> {
        let from = |q: (f32, f32)| reached(w, a, q, range, not);
        let mut best: Option<(usize, f32, Jump, [usize; 2])> = None;
        for (i, q) in self.near(p, range, usize::MAX) {
            let one = from(q).map(|m| {
                (
                    1,
                    Jump {
                        foe: m as u16,
                        via: [q, q],
                        rods: 1,
                    },
                    [i, usize::MAX],
                )
            });
            let found = one.or_else(|| {
                self.near(q, range, i).find_map(|(j, s)| {
                    from(s).map(|m| {
                        (
                            2,
                            Jump {
                                foe: m as u16,
                                via: [q, s],
                                rods: 2,
                            },
                            [i, j],
                        )
                    })
                })
            });
            let Some((hops, jump, taken)) = found else {
                continue;
            };
            let d2 = distance2(p, q);
            if best.is_none_or(|(h, d, ..)| (hops, d2) < (h, d)) {
                best = Some((hops, d2, jump, taken));
            }
        }
        let (.., jump, taken) = best?;
        for i in taken.into_iter().filter(|&i| i < PLACED_SLOTS) {
            self.used[i] += 1;
        }
        Some(jump)
    }
}

/// The foe nearest `p` within `range` that is not in `not`.
fn reached(w: &ZoneWorld, a: u16, p: (f32, f32), range: f32, not: &MonsterSet) -> Option<usize> {
    behaviors::closest(w, a, p.0, p.1, |_, o, d2| !not.has(o) && d2 < range * range)
}

// ---------------------------------------------------------------------------------------------
// Place, dash, zone, blast

/// `atTarget`: where a mark of `ctx` goes down: at the foe it aimed at, if that is within the
/// skill's range, else at the caster's feet.
pub(crate) fn at_target(w: &ZoneWorld, ctx: &CastCtx, def: &SkillDef) -> (f32, f32) {
    let mv = w.avatars.mv[usize::from(ctx.owner)];
    ctx.aim
        .target
        .filter(|&t| crate::zone::systems::monster_ref_live(w, t))
        .map(|t| usize::from(t.slot))
        .filter(|&m| foe(w, ctx.owner, m))
        .and_then(|m| {
            let p = &w.monsters.pos[m];
            let reach = def.range + w.monsters.info[m].radius;
            (distance2((p.x, p.z), (mv.x, mv.z)) <= reach * reach).then_some((p.x, p.z))
        })
        .unwrap_or((mv.x, mv.z))
}

/// `toRod`: the aim of a dash to the farther of the caster's rods within `distance` (else the
/// skill's range). None without one: it is not cast.
pub(crate) fn dash_aim(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &CompiledParams,
    aim: Aim,
) -> Option<Aim> {
    let mv = w.avatars.mv[a];
    let at = (mv.x, mv.z);
    let reach = params.get(w.skills.keys.distance).unwrap_or(def.range);
    let reach = if reach > 0.0 { reach } else { MAX_TARGET_RANGE };
    let end = of(w, a)
        .as_slice()
        .iter()
        .copied()
        .filter(|&q| distance2(at, q) <= reach * reach)
        .max_by(|x, y| distance2(at, *x).total_cmp(&distance2(at, *y)))?;
    let (dx, dz) = (end.0 - mv.x, end.1 - mv.z);
    let d = sqrt(len2(dx, dz));
    let (dir_x, dir_z) = if d > 1.0e-3 {
        (dx / d, dz / d)
    } else {
        (aim.dir_x, aim.dir_z)
    };
    Some(Aim {
        x: end.0,
        z: end.1,
        dir_x,
        dir_z,
        target: aim.target,
    })
}

/// `rodBring`: the aim of a dash turned about, `distance` away from where it was aimed.
pub(crate) fn away(w: &ZoneWorld, a: usize, params: &CompiledParams, aim: Aim) -> Aim {
    let mv = w.avatars.mv[a];
    let d = params.get(w.skills.keys.distance).unwrap_or(6.0);
    let (dir_x, dir_z) = (-aim.dir_x, -aim.dir_z);
    Aim {
        x: mv.x + dir_x * d,
        z: mv.z + dir_z * d,
        dir_x,
        dir_z,
        target: aim.target,
    }
}

/// A dash of `ctx` starts: with `toRod` and `rodSwap` the rod it flies to is set again where the
/// caster stands, with the time it has left.
pub(crate) fn depart(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    if ctx.val(k.to_rod) <= 0.0 || ctx.val(k.rod_swap) <= 0.0 {
        return;
    }
    let a = usize::from(ctx.owner);
    let mv = w.avatars.mv[a];
    placed::move_where(
        w,
        a,
        |m| m.ctx.val(k.rod) > 0.0 && m.from == (ctx.aim.x, ctx.aim.z),
        (mv.x, mv.z),
    );
}

/// The dash of `ctx` is over: with `toRod` the rod it flew to is pulled up (not with `rodSwap`), and
/// with `rodBring` the caster's farther rod is moved to where it landed.
pub(crate) fn arrive(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    if ctx.val(k.rod_bring) > 0.0 {
        let mv = w.avatars.mv[a];
        let at = (mv.x, mv.z);
        let far = of(w, a)
            .as_slice()
            .iter()
            .copied()
            .max_by(|x, y| distance2(at, *x).total_cmp(&distance2(at, *y)));
        if let Some(far) = far {
            placed::move_where(w, a, |m| m.ctx.val(k.rod) > 0.0 && m.from == far, at);
        }
        return;
    }
    if ctx.val(k.to_rod) <= 0.0 || ctx.val(k.rod_swap) > 0.0 {
        return;
    }
    placed::take_where(w, a, |m| {
        m.ctx.val(k.rod) > 0.0 && m.from == (ctx.aim.x, ctx.aim.z)
    });
}

/// `rodSnap`: a zone of `ctx` that would go down at `p` goes down on the caster's rod nearest it
/// within that many metres, and stays there.
pub(crate) fn snap(w: &ZoneWorld, ctx: &CastCtx, p: (f32, f32)) -> Option<(f32, f32)> {
    let r = ctx.val(w.skills.keys.rod_snap);
    if r <= 0.0 {
        return None;
    }
    nearest(&of(w, usize::from(ctx.owner)), p, r)
}

/// `rodStrikes`: the rods the first circles of a blast fall on, and how many circles do.
pub(crate) fn strikes(w: &ZoneWorld, ctx: &CastCtx) -> (Rods, u32) {
    let n = ctx.val(w.skills.keys.rod_strikes).round().clamp(0.0, 64.0) as u32;
    if n == 0 {
        return (Rods::default(), 0);
    }
    let rods = of(w, usize::from(ctx.owner));
    let n = if rods.len > 0 { n } else { 0 };
    (rods, n)
}

// ---------------------------------------------------------------------------------------------
// The triangle

/// The two newest rods of avatar `a` that carry `coefTriangle`, and the cast of the newest.
fn pair(w: &ZoneWorld, a: usize) -> Option<(Way, CastCtx)> {
    let key = w.skills.keys.coef_triangle;
    let mut found = w
        .skills
        .marks
        .of(a)
        .into_iter()
        .rev()
        .flatten()
        .filter(|m| is_rod(w, m) && m.ctx.val(key) > 0.0);
    let new = found.next()?;
    let old = found.next()?;
    Some(((new.from, old.from), new.ctx))
}

/// Avatar `a`'s resource filled up: with two rods that carry `coefTriangle`, lightning runs along
/// the triangle, once, on the next look at what is pending.
pub(crate) fn full(w: &mut ZoneWorld, a: usize) {
    if let Some((_, ctx)) = pair(w, a) {
        behaviors::later(w, 0.0, &ctx, PendingKind::Triangle);
    }
}

/// Everything on the three sides between the caster and the two rods takes `coefTriangle`, once,
/// with the statuses of the rod's skill. A side is `triangleWidth` to each side.
pub(crate) fn triangle(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = usize::from(ctx.owner);
    let Some(((p, q), _)) = pair(w, a) else {
        return;
    };
    let mv = w.avatars.mv[a];
    let me = (mv.x, mv.z);
    let sides = [(me, p), (p, q), (q, me)];
    let coef = w.skills.keys.coef_triangle;
    lightning(w, ctx, &sides, coef, 1.0);
}

/// Lightning along `ways`, drawn as chain arcs: everything on any of them takes `coef` of `ctx` at
/// `mult`, once.
fn lightning(w: &mut ZoneWorld, ctx: &CastCtx, ways: &[Way], coef: ParamId, mult: f32) {
    let Some(&(origin, _)) = ways.first() else {
        return;
    };
    let a = usize::from(ctx.owner);
    for &(from, to) in ways {
        behaviors::chain_event(w, ctx.owner, crate::zone::state::NONE, from, to);
    }
    let width = ctx
        .or(w.skills.keys.triangle_width, TRIANGLE_WIDTH)
        .max(0.1);
    let on = |at: (f32, f32), body: f32| {
        let r = width + body;
        ways.iter()
            .any(|&(from, to)| segment_distance2(from, to, at) < r * r)
    };
    for m in 0..w.monsters.used.len() {
        if !foe(w, ctx.owner, m) {
            continue;
        }
        let at = w.monsters.pos[m];
        if on((at.x, at.z), w.monsters.info[m].radius) {
            behaviors::hit(w, ctx, m, coef, mult, Some(origin), false);
        }
    }
    for b in 0..w.avatars.used.len() {
        let at = w.avatars.mv[b];
        if on((at.x, at.z), AVATAR_RADIUS) && behaviors::avatar_near(w, a, b, at.x, at.z, 1.0) {
            behaviors::hit_player(w, ctx, b, coef, mult, false);
        }
    }
}

/// `rodLink`: a rod of `ctx` set at `at` sends lightning once along the line to the caster's other
/// rod, if that is within that many metres: `coefLink` to everything on it.
pub(crate) fn link(w: &mut ZoneWorld, ctx: &CastCtx, at: (f32, f32)) {
    let k = w.skills.keys;
    let reach = ctx.val(k.rod_link);
    if reach <= 0.0 {
        return;
    }
    let other = of(w, usize::from(ctx.owner))
        .as_slice()
        .iter()
        .copied()
        .find(|&q| q != at && distance2(at, q) <= reach * reach);
    if let Some(other) = other {
        lightning(w, ctx, &[(at, other)], k.coef_link, 1.0);
    }
}

/// `rodFork`: a beam of `ctx` from `from` that touches a rod forks from there to the caster's other
/// rod within that many metres, at `forkMult` of its damage. The fork is no beam: it forks no more.
pub(crate) fn fork(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    from: (f32, f32),
    dir: (f32, f32),
    length: f32,
    width: f32,
) {
    let k = w.skills.keys;
    let reach = ctx.val(k.rod_fork);
    if reach <= 0.0 {
        return;
    }
    let rods = of(w, usize::from(ctx.owner));
    let end = (from.0 + dir.0 * length, from.1 + dir.1 * length);
    let touched = rods
        .as_slice()
        .iter()
        .copied()
        .filter(|&q| segment_distance2(from, end, q) <= (width + TOUCH) * (width + TOUCH))
        .min_by(|x, y| distance2(from, *x).total_cmp(&distance2(from, *y)));
    let Some(touched) = touched else {
        return;
    };
    let other = rods
        .as_slice()
        .iter()
        .copied()
        .find(|&q| q != touched && distance2(touched, q) <= reach * reach);
    if let Some(other) = other {
        lightning(
            w,
            ctx,
            &[(touched, other)],
            k.coef,
            ctx.or(k.fork_mult, 0.8),
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Zones on rods and on what was laid

/// Where a zone with `eachRod` (on the caster's rods within that range) or `eachLaid` (on its traps
/// and cords within it) goes down instead: the nearest `eachMax` of them. None with neither, or
/// with nothing that near: it goes down as usual.
pub(crate) fn spots(w: &ZoneWorld, ctx: &CastCtx) -> Option<([(f32, f32); SPOTS], usize)> {
    let k = w.skills.keys;
    let (on_rods, on_laid) = (ctx.val(k.each_rod), ctx.val(k.each_laid));
    if on_rods <= 0.0 && on_laid <= 0.0 {
        return None;
    }
    let a = usize::from(ctx.owner);
    let most = ctx.or(k.each_max, 4.0).round().clamp(1.0, SPOTS as f32) as usize;
    let mv = w.avatars.mv[a];
    let me = (mv.x, mv.z);
    let mut found = [(f32::MAX, (0.0, 0.0)); SPOTS];
    let mut n = 0;
    // Keeps the `most` nearest, in order.
    let mut take = |p: (f32, f32), reach: f32| {
        let d2 = distance2(me, p);
        if d2 > reach * reach || (n == most && found[n - 1].0 <= d2) {
            return;
        }
        let mut i = n.min(most - 1);
        while i > 0 && found[i - 1].0 > d2 {
            found[i] = found[i - 1];
            i -= 1;
        }
        found[i] = (d2, p);
        n = (n + 1).min(most);
    };
    for &q in of(w, a).as_slice() {
        take(q, on_rods.max(0.0));
    }
    if on_laid > 0.0 {
        for t in w
            .skills
            .traps()
            .iter()
            .filter(|t: &&Trap| t.owner() == ctx.owner)
        {
            take((t.x, t.z), on_laid);
        }
        for m in w.skills.marks.of(a).into_iter().flatten() {
            if m.ctx.val(k.cord) > 0.0 {
                take(
                    ((m.from.0 + m.to.0) * 0.5, (m.from.1 + m.to.1) * 0.5),
                    on_laid,
                );
            }
        }
    }
    (n > 0).then(|| (found.map(|(_, p)| p), n))
}

// ---------------------------------------------------------------------------------------------
// The caster's own lines

/// A dash of `ctx` took its caster `from → to`: the `ownCross` lines it stepped into or passed, each
/// once however many ways it has (`crossbar`). One with `snapFreeze` goes off.
pub(crate) fn dashed(w: &mut ZoneWorld, ctx: &CastCtx, from: (f32, f32), to: (f32, f32)) {
    let a = usize::from(ctx.owner);
    let key = w.skills.keys.own_cross;
    let mut lines: [Option<(u32, SkillId)>; PLACED_SLOTS] = [None; PLACED_SLOTS];
    let mut n = 0;
    for m in w.skills.marks.of(a).into_iter().flatten() {
        if m.ctx.val(key) > 0.0
            && placed::entered(m, from, to, AVATAR_RADIUS)
            && !lines[..n]
                .iter()
                .flatten()
                .any(|&(rule, _)| rule == m.rule())
        {
            lines[n] = Some((m.rule(), m.ctx.skill));
            n += 1;
        }
    }
    for (rule, line) in lines.into_iter().flatten() {
        own_crossed(w, a, line, ctx);
        placed::snap(w, a, rule);
    }
}

/// The hook: avatar `a` dashed across its own line laid by `line`, with the dash `with`. A rule
/// that counts it (the Frost-Ink's beat) is called from here.
fn own_crossed(w: &mut ZoneWorld, a: usize, line: SkillId, with: &CastCtx) {
    if with.element == Element::Fire
        && w.db
            .skills
            .get(line.index())
            .is_some_and(|d| d.element == Element::Frost)
    {
        switches::crossing_beat(w, a, with.element);
    }
    let tick = w.tick;
    if let Some(last) = w.skills.crossings.last.get_mut(a) {
        *last = Some(OwnCross {
            tick,
            element: with.element,
            line,
        });
    }
}
