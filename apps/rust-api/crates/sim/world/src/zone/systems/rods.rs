//! Rods (`docs/specs/mmo.md` §15.15, issue #403): a point mark with `rod` in the row of the `place`
//! that laid it, for the Storm-Nib. A chain jumps through them (`rodJump`), a dash flies to the
//! farther one and pulls it up (`toRod`), a zone cast beside one stays on it (`rodSnap`), a blast's
//! first circles fall on them (`rodStrikes`), and at full resource lightning runs along the triangle
//! of their owner and two of them (`coefTriangle`).
//!
//! Also the hook for a line its own caster dashes across (`ownCross`, [`own_crossed`]).
//!
//! No allocation: an owner has at most [`PLACED_SLOTS`] marks, so every list is on the stack.

use rb_sim_content::combat::SkillDef;
use rb_sim_content::common::Element;
use rb_sim_content::ids::SkillId;
use rb_sim_math::{len2, sqrt};

use crate::rpg::build::CompiledParams;
use crate::zone::systems::behaviors::{self, MonsterSet, PendingKind, segment_distance2};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::placed::{self, PLACED_SLOTS, Placed};
use crate::zone::systems::skills::{Aim, CastCtx, MAX_TARGET_RANGE, foe};
use crate::zone::world::{MAX_AVATARS, ZoneWorld};

/// Half the width of the triangle's sides when the rod's row names none.
const TRIANGLE_WIDTH: f32 = 0.8;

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
    len: usize,
}

impl Rods {
    pub(crate) fn as_slice(&self) -> &[(f32, f32)] {
        &self.at[..self.len]
    }
}

fn is_rod(w: &ZoneWorld, m: &Placed) -> bool {
    m.ctx.val(w.skills.keys.rod) > 0.0
}

pub(crate) fn of(w: &ZoneWorld, a: usize) -> Rods {
    let mut out = Rods::default();
    for m in w.skills.marks.of(a).into_iter().flatten() {
        if is_rod(w, m) {
            out.at[out.len] = m.from;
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

// ---------------------------------------------------------------------------------------------
// Chain

/// The next jump of a chain: its foe, and the rods it passes on the way (none, one or two).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Jump {
    pub foe: usize,
    pub via: [(f32, f32); 2],
    pub rods: usize,
}

/// The rods a chain may still jump through, each once a cast.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Relay {
    rods: Rods,
    used: u8,
}

impl Relay {
    /// None of them without `rodJump`.
    pub(crate) fn of(w: &ZoneWorld, ctx: &CastCtx) -> Self {
        let rods = if ctx.val(w.skills.keys.rod_jump) > 0.0 {
            of(w, usize::from(ctx.owner))
        } else {
            Rods::default()
        };
        Self { rods, used: 0 }
    }

    /// The unused rods within `range` of `p`, but not `but`.
    fn near(
        &self,
        p: (f32, f32),
        range: f32,
        but: usize,
    ) -> impl Iterator<Item = (usize, (f32, f32))> {
        let used = self.used;
        self.rods
            .as_slice()
            .iter()
            .copied()
            .enumerate()
            .filter(move |&(i, q)| {
                i != but && used & (1 << i) == 0 && distance2(p, q) < range * range
            })
    }

    /// Where a chain at `p` jumps next: through the nearest unused rod that leads on to a foe it has
    /// not struck (itself, or by one more rod), else straight to the nearest such foe.
    pub(crate) fn next(
        &mut self,
        w: &ZoneWorld,
        a: u16,
        p: (f32, f32),
        range: f32,
        struck: &MonsterSet,
    ) -> Option<Jump> {
        let from = |q: (f32, f32)| {
            behaviors::closest(w, a, q.0, q.1, |_, o, d2| {
                !struck.has(o) && d2 < range * range
            })
        };
        let mut best: Option<(usize, f32, Jump, u8)> = None;
        for (i, q) in self.near(p, range, usize::MAX) {
            let one = from(q).map(|m| {
                (
                    1,
                    Jump {
                        foe: m,
                        via: [q, q],
                        rods: 1,
                    },
                    1 << i,
                )
            });
            let found = one.or_else(|| {
                self.near(q, range, i).find_map(|(j, s)| {
                    from(s).map(|m| {
                        (
                            2,
                            Jump {
                                foe: m,
                                via: [q, s],
                                rods: 2,
                            },
                            1 << i | 1 << j,
                        )
                    })
                })
            });
            let Some((hops, jump, bits)) = found else {
                continue;
            };
            let d2 = distance2(p, q);
            if best.is_none_or(|(h, d, ..)| (hops, d2) < (h, d)) {
                best = Some((hops, d2, jump, bits));
            }
        }
        if let Some((.., jump, bits)) = best {
            self.used |= bits;
            return Some(jump);
        }
        from(p).map(|foe| Jump {
            foe,
            via: [p, p],
            rods: 0,
        })
    }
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

/// The dash of `ctx` is over: with `toRod` the rod it flew to is pulled up.
pub(crate) fn arrive(w: &mut ZoneWorld, ctx: &CastCtx) {
    if ctx.val(w.skills.keys.to_rod) <= 0.0 {
        return;
    }
    let a = usize::from(ctx.owner);
    let rod = w.skills.keys.rod;
    placed::take_where(w, a, |m| {
        m.ctx.val(rod) > 0.0 && m.from == (ctx.aim.x, ctx.aim.z)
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
fn pair(w: &ZoneWorld, a: usize) -> Option<((f32, f32), (f32, f32), CastCtx)> {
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
    Some((new.from, old.from, new.ctx))
}

/// Avatar `a`'s resource filled up: with two rods that carry `coefTriangle`, lightning runs along
/// the triangle, once, on the next look at what is pending.
pub(crate) fn full(w: &mut ZoneWorld, a: usize) {
    if let Some((.., ctx)) = pair(w, a) {
        behaviors::later(w, 0.0, &ctx, PendingKind::Triangle);
    }
}

/// Everything on the three sides between the caster and the two rods takes `coefTriangle`, once,
/// with the statuses of the rod's skill. A side is `triangleWidth` to each side.
pub(crate) fn triangle(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = usize::from(ctx.owner);
    let Some((p, q, _)) = pair(w, a) else {
        return;
    };
    let mv = w.avatars.mv[a];
    let me = (mv.x, mv.z);
    let sides = [(me, p), (p, q), (q, me)];
    for (from, to) in sides {
        behaviors::chain_event(w, ctx.owner, crate::zone::state::NONE, from, to);
    }
    let k = w.skills.keys;
    let width = ctx.or(k.triangle_width, TRIANGLE_WIDTH).max(0.1);
    let on = |at: (f32, f32), body: f32| {
        let r = width + body;
        sides
            .iter()
            .any(|&(from, to)| segment_distance2(from, to, at) < r * r)
    };
    for m in 0..w.monsters.used.len() {
        if !foe(w, ctx.owner, m) {
            continue;
        }
        let at = w.monsters.pos[m];
        if on((at.x, at.z), w.monsters.info[m].radius) {
            behaviors::hit(w, ctx, m, k.coef_triangle, 1.0, Some(me), false);
        }
    }
    for b in 0..w.avatars.used.len() {
        let at = w.avatars.mv[b];
        if on((at.x, at.z), AVATAR_RADIUS) && behaviors::avatar_near(w, a, b, at.x, at.z, 1.0) {
            behaviors::hit_player(w, ctx, b, k.coef_triangle, 1.0, false);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The caster's own lines

/// A dash of `ctx` took its caster `from → to`: the `ownCross` lines it stepped into or passed.
pub(crate) fn dashed(w: &mut ZoneWorld, ctx: &CastCtx, from: (f32, f32), to: (f32, f32)) {
    let a = usize::from(ctx.owner);
    let key = w.skills.keys.own_cross;
    let mut lines = [None; PLACED_SLOTS];
    for (out, m) in lines
        .iter_mut()
        .zip(w.skills.marks.of(a).into_iter().flatten())
    {
        if m.ctx.val(key) > 0.0 && placed::entered(m, from, to, AVATAR_RADIUS) {
            *out = Some(m.ctx.skill);
        }
    }
    for line in lines.into_iter().flatten() {
        own_crossed(w, a, line, ctx);
    }
}

/// The hook: avatar `a` dashed across its own line laid by `line`, with the dash `with`. A rule
/// that counts it (the Frost-Ink's beat) is called from here.
fn own_crossed(w: &mut ZoneWorld, a: usize, line: SkillId, with: &CastCtx) {
    let tick = w.tick;
    if let Some(last) = w.skills.crossings.last.get_mut(a) {
        *last = Some(OwnCross {
            tick,
            element: with.element,
            line,
        });
    }
}
