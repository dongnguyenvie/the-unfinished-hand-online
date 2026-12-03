//! Placed marks (`docs/specs/mmo.md` §15.14, issue #403): segments and points an avatar laid on the
//! ground. The Cinder Oath's fire lines are the first; the Frost Rule, the Trip Cord and the
//! Storm-Nib's rods come with their classes. A mark never blocks walking: a foe that steps into it or
//! is moved over it takes the burst of the cast that laid it (`coefCross`), once every `crossEvery`.
//!
//! Each avatar has [`PLACED_SLOTS`] marks of its own, so nobody's can fill another's. [`CHECKS`]
//! times a second the path of every foe that moved is tried against the marks near it (a share of
//! the foes each tick), found through a grid of cells that is built again when a mark comes or goes.
//!
//! A point is a segment of no length; with `rod` it is a rod ([`rods`]), through which a chain
//! jumps. A mark with `crossMax` is spent after that many foes, as a trap springs ([`laid`]). A
//! `crossbar` mark is two segments in two slots that count and go out as one rule.
//!
//! Upgrade forks: a line that goes off once and Freezes (`snapFreeze`), a cord that stays
//! (`crossStay`) or pulls what is near to its catch (`snagPull`), cords a blast springs
//! (`springs`) and a swing that falls along the lines (`strikeLines`).
//!
//! No allocation: every list is sized in `ZoneWorld::new`.

use rb_sim_content::combat::{SkillDef, Targeting};
use rb_sim_math::{len2, sqrt};

use crate::StateHasher;
use crate::zone::state::{MonsterPos, MonsterRef, NONE};
use crate::zone::systems::behaviors::{self, MonsterSet, PendingKind, segment_distance2};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::{CastCtx, Rewind, foe, ticks};
use crate::zone::systems::tally::Debtor;
use crate::zone::systems::{combat, laid, monster_ref_live, pvp, riders, rods, status, switches};
use crate::zone::world::{MAX_AVATARS, MAX_MONSTERS, ZoneEvent, ZoneEventKind, ZoneWorld};

/// Marks one avatar can have on the ground, whatever its `lineMax` says.
pub const PLACED_SLOTS: usize = 4;
/// Looks at the marks a second.
pub const CHECKS: f32 = 5.0;
/// A mark is told again this often, for who came near since and for a frame that was lost.
pub const RETELL_S: f32 = 2.0;
/// The longest segment; a longer one is cut.
pub const LENGTH_MAX: f32 = 16.0;
/// Half the width of a mark when the skill names none.
const WIDTH: f32 = 0.5;
const WIDTH_MAX: f32 = 4.0;
/// A foe that moved farther than this between two looks was put there: it crossed nothing.
const JUMP: f32 = 30.0;
/// Foes a mark remembers to have burst.
const SEEN: usize = 32;
/// Marks one step of a foe can set off at once.
const AT_ONCE: usize = 16;

/// The grid: cells of this many metres, [`SIDE`] a side.
const CELL: f32 = 8.0;
const SIDE: usize = 128;
/// Cells a mark can lie in: a segment of [`LENGTH_MAX`] with [`WIDTH_MAX`] around it, 4 a side.
const CELLS_EACH: usize = 16;
const NO_NODE: u16 = u16::MAX;
/// The metres of a `snapFreeze` line when the row names none, and of `strikeLines`.
const SNAP_REACH: f32 = 2.0;
const STRIKE_REACH: f32 = 1.5;

/// A segment on the ground.
pub(crate) type Way = ((f32, f32), (f32, f32));

/// A foe as a mark remembers it: a monster's slot, or [`AVATAR`] and an avatar's.
const AVATAR: u16 = 0x8000;

/// A mark on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// The ends; the same point twice for a point.
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// Half its width.
    pub r: f32,
    /// The tick it goes out on.
    pub until: u64,
    /// Marks are numbered as they are laid: the lowest of an owner is its oldest.
    seq: u32,
    /// The number of the first segment of its rule: its own, unless it is the second of a
    /// `crossbar`.
    rule: u32,
    told: u64,
    /// `(foe, the tick it may burst it again)`, the next to be overwritten at `seen_at`.
    seen: [(u16, u64); SEEN],
    seen_at: u8,
    /// The foes it burst, counted for `crossMax`.
    crossed: u8,
    /// A cord that stays and gave back what it held already (`crossBack`).
    paid: bool,
    pub(crate) ctx: CastCtx,
}

impl Placed {
    /// The rule it is part of: the segments of one count and go out together.
    pub(crate) fn rule(&self) -> u32 {
        self.rule
    }
}

/// A mark as the look tries it.
#[derive(Clone, Copy, Debug, Default)]
struct Shape {
    from: (f32, f32),
    to: (f32, f32),
    r: f32,
    seq: u32,
}

/// The marks of a zone.
#[derive(Clone, Debug)]
pub(crate) struct Marks {
    list: Vec<[Option<Placed>; PLACED_SLOTS]>,
    live: u32,
    seq: u32,
    /// Where each foe stood at the last look, a monster with its generation.
    monsters: Vec<(u16, f32, f32)>,
    avatars: Vec<(f32, f32)>,
    /// The first node of each cell, and the nodes `(mark, next)`.
    heads: Vec<u16>,
    nodes: Vec<(u16, u16)>,
    /// What the look reads of each mark, beside the grid.
    shapes: Vec<Shape>,
    stale: bool,
    /// A `snagPull` is running: what it drags sets no other off.
    snagging: bool,
    /// The resource each avatar's marks gave it of late (`crossGenMax`).
    gains: Vec<Rewind>,
}

impl Marks {
    pub(crate) fn new(max_avatars: usize) -> Self {
        Self {
            list: vec![[None; PLACED_SLOTS]; max_avatars],
            live: 0,
            seq: 0,
            monsters: vec![(0, 0.0, 0.0); MAX_MONSTERS],
            avatars: vec![(0.0, 0.0); MAX_AVATARS],
            heads: vec![NO_NODE; SIDE * SIDE],
            nodes: Vec::with_capacity(max_avatars * PLACED_SLOTS * CELLS_EACH),
            shapes: vec![Shape::default(); max_avatars * PLACED_SLOTS],
            stale: false,
            snagging: false,
            gains: vec![Rewind::EMPTY; max_avatars],
        }
    }

    /// The marks of avatar `a`, oldest first.
    pub(crate) fn of(&self, a: usize) -> [Option<&Placed>; PLACED_SLOTS] {
        let mut out = [None; PLACED_SLOTS];
        for (o, m) in out.iter_mut().zip(self.list.get(a).into_iter().flatten()) {
            *o = m.as_ref();
        }
        out.sort_unstable_by_key(|m| m.map_or(u32::MAX, |m: &Placed| m.seq));
        out
    }

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        for m in self.list.iter().flatten().flatten() {
            for v in [m.from.0, m.from.1, m.to.0, m.to.1, m.r] {
                h.f32(v);
            }
            h.u64(m.until);
            h.u32(m.seq);
            if m.crossed > 0 {
                h.u32(u32::from(m.crossed));
            }
            if m.rule != m.seq {
                h.u32(m.rule);
            }
            if m.paid {
                h.u32(u32::from(m.paid));
            }
        }
    }
}

impl ZoneWorld {
    /// The marks avatar `slot` has on the ground, oldest first.
    pub fn placed(&self, slot: u16) -> impl Iterator<Item = &Placed> {
        self.skills
            .marks
            .of(usize::from(slot))
            .into_iter()
            .flatten()
    }
}

// ---------------------------------------------------------------------------------------------
// Lay, pick up, go out

/// Lays the mark of `ctx` from `from` to `to`: `lineDur` seconds, `lineWidth` to each side. Past the
/// owner's `lineMax` their oldest is taken up for it.
pub(crate) fn lay(w: &mut ZoneWorld, ctx: &CastCtx, from: (f32, f32), to: (f32, f32)) {
    lay_rule(w, ctx, &[(from, to)]);
}

/// [`lay`] for a rule of one segment or two.
fn lay_rule(w: &mut ZoneWorld, ctx: &CastCtx, ways: &[Way]) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let life = ticks(w, ctx.val(k.line_dur));
    if life == 0 {
        return;
    }
    if w.skills.marks.live == 0 {
        prime(w);
    }
    let cap = (ctx.or(k.line_max, 1.0).round() as i32).clamp(1, PLACED_SLOTS as i32) as usize;
    let mut gone: [Option<Placed>; PLACED_SLOTS] = [None; PLACED_SLOTS];
    loop {
        let slots = &w.skills.marks.list[a];
        let rules = slots.iter().flatten().filter(|m| m.rule == m.seq).count();
        let free = slots.iter().filter(|m| m.is_none()).count();
        if rules < cap && free >= ways.len() {
            break;
        }
        let Some(rule) = oldest(slots).and_then(|i| slots[i].map(|m| m.rule)) else {
            break;
        };
        for (slot, out) in w.skills.marks.list[a].iter_mut().zip(&mut gone) {
            if slot.is_some_and(|m| m.rule == rule) {
                *out = slot.take();
                w.skills.marks.live -= 1;
                w.skills.marks.stale = true;
            }
        }
    }
    let rule = w.skills.marks.seq.wrapping_add(1);
    for &(from, to) in ways {
        let (dx, dz) = (to.0 - from.0, to.1 - from.1);
        let length = sqrt(len2(dx, dz));
        let keep = if length > LENGTH_MAX {
            LENGTH_MAX / length
        } else {
            1.0
        };
        let to = (from.0 + dx * keep, from.1 + dz * keep);
        // The slot of what was just taken up first: the clients see it replaced.
        let slots = &w.skills.marks.list[a];
        let Some(at) = (0..PLACED_SLOTS)
            .filter(|&i| slots[i].is_none() && gone[i].is_some())
            .max_by_key(|&i| gone[i].map(|m| m.seq))
            .or_else(|| slots.iter().position(Option::is_none))
        else {
            break;
        };
        gone[at] = None;
        let marks = &mut w.skills.marks;
        marks.seq = marks.seq.wrapping_add(1);
        marks.list[a][at] = Some(Placed {
            from,
            to,
            r: ctx.or(k.line_width, WIDTH).clamp(0.1, WIDTH_MAX),
            until: w.tick + life,
            seq: marks.seq,
            rule,
            told: w.tick,
            seen: [(NONE, 0); SEEN],
            seen_at: 0,
            crossed: 0,
            paid: false,
            ctx: *ctx,
        });
        marks.live += 1;
        marks.stale = true;
        tell(w, a, at);
    }
    // `lineStand`: who stands on it as it is laid crossed it too.
    if ctx.val(k.line_stand) > 0.0 {
        for i in 0..PLACED_SLOTS {
            if w.skills.marks.list[a][i].is_some_and(|m| m.rule == rule) {
                stood_on(w, a * PLACED_SLOTS + i);
            }
        }
    }
    for (i, m) in gone.iter().enumerate() {
        if let Some(m) = m {
            event(w, a, i, m, 0);
        }
    }
}

/// Mark `i` bursts every foe that stands on it now.
fn stood_on(w: &mut ZoneWorld, i: usize) {
    let Some(m) = w.skills.marks.list[i / PLACED_SLOTS][i % PLACED_SLOTS] else {
        return;
    };
    for o in 0..w.monsters.used.len() {
        if !w.monsters.used[o] || w.monsters.life[o].dead {
            continue;
        }
        let p = w.monsters.pos[o];
        let r = m.r + w.monsters.info[o].radius;
        if segment_distance2(m.from, m.to, (p.x, p.z)) <= r * r {
            burst(w, i, m.seq, o as u16);
        }
    }
    for b in 0..w.avatars.used.len() {
        if !w.avatars.used[b] || w.avatars.life[b].dead {
            continue;
        }
        let p = w.avatars.mv[b];
        let r = m.r + AVATAR_RADIUS;
        if segment_distance2(m.from, m.to, (p.x, p.z)) <= r * r {
            burst(w, i, m.seq, b as u16 | AVATAR);
        }
    }
}

fn oldest(slots: &[Option<Placed>; PLACED_SLOTS]) -> Option<usize> {
    (0..PLACED_SLOTS)
        .filter_map(|i| slots[i].as_ref().map(|m| (m.seq, i)))
        .min()
        .map(|(_, i)| i)
}

/// Every foe is where it stands now: nobody crossed a mark that was not there.
fn prime(w: &mut ZoneWorld) {
    let marks = &mut w.skills.marks;
    for (m, at) in marks
        .monsters
        .iter_mut()
        .enumerate()
        .take(w.monsters.used.len())
    {
        let p = &w.monsters.pos[m];
        *at = (w.monsters.generation[m], p.x, p.z);
    }
    for (at, mv) in marks.avatars.iter_mut().zip(&w.avatars.mv) {
        *at = (mv.x, mv.z);
    }
}

/// Mark `i` of avatar `a` goes out before its time, with the rest of its rule.
fn take(w: &mut ZoneWorld, a: usize, i: usize) -> Option<Placed> {
    let rule = w.skills.marks.list[a][i]?.rule;
    let mut taken = None;
    for j in 0..PLACED_SLOTS {
        let Some(gone) = w.skills.marks.list[a][j].filter(|m| m.rule == rule) else {
            continue;
        };
        w.skills.marks.list[a][j] = None;
        w.skills.marks.live -= 1;
        w.skills.marks.stale = true;
        event(w, a, j, &gone, 0);
        if i == j {
            taken = Some(gone);
        }
    }
    taken
}

/// The oldest mark of avatar `a` that `wanted` picks is moved to `to` (its first end), with the time
/// it has left.
pub(crate) fn move_where(
    w: &mut ZoneWorld,
    a: usize,
    wanted: impl Fn(&Placed) -> bool,
    to: (f32, f32),
) {
    let Some(i) = found(w, a, wanted) else {
        return;
    };
    if let Some(m) = &mut w.skills.marks.list[a][i] {
        let (dx, dz) = (to.0 - m.from.0, to.1 - m.from.1);
        m.from = to;
        m.to = (m.to.0 + dx, m.to.1 + dz);
        w.skills.marks.stale = true;
    }
    tell(w, a, i);
}

/// The slot of the oldest mark of avatar `a` that `wanted` picks.
fn found(w: &ZoneWorld, a: usize, wanted: impl Fn(&Placed) -> bool) -> Option<usize> {
    (0..PLACED_SLOTS)
        .filter_map(|i| {
            let m = w.skills.marks.list[a][i].as_ref()?;
            wanted(m).then_some((m.seq, i))
        })
        .min()
        .map(|(_, i)| i)
}

/// `pickUp`: the marks of avatar `a` within `reach` of its way `from → to` go out. Returns how many.
pub(crate) fn pick_up(
    w: &mut ZoneWorld,
    a: usize,
    from: (f32, f32),
    to: (f32, f32),
    reach: f32,
) -> u32 {
    let mut n = 0;
    for i in 0..PLACED_SLOTS {
        let touched = w.skills.marks.list[a][i].as_ref().is_some_and(|m| {
            let r = reach + m.r;
            ways_distance2(from, to, m.from, m.to) <= r * r
        });
        if touched && take(w, a, i).is_some() {
            n += 1;
        }
    }
    n
}

/// The oldest mark of avatar `a` that `wanted` picks goes out.
pub(crate) fn take_where(w: &mut ZoneWorld, a: usize, wanted: impl Fn(&Placed) -> bool) {
    if let Some(i) = found(w, a, wanted) {
        take(w, a, i);
    }
}

/// The point at the share `f` (0..=1) along all marks of avatar `a`, from the oldest on.
pub(crate) fn along(w: &ZoneWorld, a: usize, f: f32) -> Option<(f32, f32)> {
    let mine = w.skills.marks.of(a);
    let long = |m: &Placed| sqrt(len2(m.to.0 - m.from.0, m.to.1 - m.from.1));
    let total: f32 = mine.iter().flatten().map(|m| long(m)).sum();
    let mut rest = total * f;
    let mut last = None;
    for m in mine.into_iter().flatten() {
        let l = long(m);
        let t = if l > 0.0 { (rest / l).min(1.0) } else { 0.0 };
        last = Some((
            m.from.0 + (m.to.0 - m.from.0) * t,
            m.from.1 + (m.to.1 - m.from.1) * t,
        ));
        if rest <= l {
            break;
        }
        rest -= l;
    }
    last
}

/// `place`: a mark `length` long at the aim, across the way to it with `across` 1, else from the
/// caster toward it; without a `length` a point. With `crossbar` two of them, crossed in an X.
pub(crate) fn place(w: &mut ZoneWorld, ctx: &CastCtx, def: &SkillDef) {
    let k = w.skills.keys;
    let mv = w.avatars.mv[usize::from(ctx.owner)];
    let (dx, dz) = (ctx.aim.dir_x, ctx.aim.dir_z);
    let length = ctx.val(k.length).max(0.0);
    // `atFeet`: where the caster stands, whatever else says.
    let own = def.targeting == Targeting::Own || ctx.val(k.at_feet) > 0.0;
    let (x, z) = if ctx.val(k.at_target) > 0.0 && ctx.val(k.at_feet) <= 0.0 {
        rods::at_target(w, ctx, def)
    } else if own {
        (mv.x, mv.z)
    } else {
        (ctx.aim.x, ctx.aim.z)
    };
    if ctx.val(k.crossbar) > 0.0 && length > 0.0 {
        // The aim turned an eighth of a circle each way.
        let s = length * 0.5 * core::f32::consts::FRAC_1_SQRT_2;
        let (p, q) = (
            ((dx - dz) * s, (dz + dx) * s),
            ((dx + dz) * s, (dz - dx) * s),
        );
        let arm = |(dx, dz): (f32, f32)| ((x - dx, z - dz), (x + dx, z + dz));
        lay_rule(w, ctx, &[arm(p), arm(q)]);
        return;
    }
    // `cord`: from the foe aimed at, or the aim's point, to the caster's feet.
    let (from, to) = if ctx.val(k.cord) > 0.0 {
        ((ctx.aim.x, ctx.aim.z), (mv.x, mv.z))
    } else if length <= 0.0 {
        ((x, z), (x, z))
    } else if ctx.val(k.across) > 0.0 {
        let half = length * 0.5;
        (
            (x + dz * half, z - dx * half),
            (x - dz * half, z + dx * half),
        )
    } else {
        ((mv.x, mv.z), (mv.x + dx * length, mv.z + dz * length))
    };
    // A cord is a laid trap to the `reserve_trap` rule.
    let held = ctx.val(k.cord) > 0.0;
    if held {
        switches::before_lay_trap(w, usize::from(ctx.owner));
    }
    lay(w, ctx, from, to);
    if held {
        switches::clamp_resource(w, usize::from(ctx.owner));
    }
    if ctx.val(k.rod) > 0.0 {
        rods::link(w, ctx, from);
    }
}

/// Avatar `a` left the zone, with its marks.
pub(crate) fn leave(w: &mut ZoneWorld, a: usize) {
    for i in 0..PLACED_SLOTS {
        take(w, a, i);
    }
    w.skills.marks.gains[a] = Rewind::EMPTY;
}

// ---------------------------------------------------------------------------------------------
// Telling the clients

fn tell(w: &mut ZoneWorld, a: usize, i: usize) {
    let tick = w.tick;
    let Some(m) = w.skills.marks.list[a][i].as_mut() else {
        return;
    };
    m.told = tick;
    let m = *m;
    event(w, a, i, &m, m.until.saturating_sub(tick).max(1));
}

fn event(w: &mut ZoneWorld, a: usize, i: usize, m: &Placed, left: u64) {
    let left = left.min(u64::from(u16::MAX)) as u32;
    let width = (m.r * 10.0).round() as u32;
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Placed, a as u16, m.ctx.skill.0)
            .at(m.from.0, m.from.1)
            .ab(m.to.0, m.to.1)
            .value(left | (i as u32) << 16 | (m.ctx.element as u32) << 18 | width << 21),
    );
}

// ---------------------------------------------------------------------------------------------
// Crossing

/// The squared distance between the segments `a → b` and `c → d`.
pub(crate) fn ways_distance2(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> f32 {
    let side = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    if side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0 {
        return 0.0;
    }
    segment_distance2(a, b, c)
        .min(segment_distance2(a, b, d))
        .min(segment_distance2(c, d, a))
        .min(segment_distance2(c, d, b))
}

/// The cells from `lo` to `hi` (one axis), clamped to the grid.
fn cells(origin: i32, lo: f32, hi: f32) -> core::ops::RangeInclusive<usize> {
    let cell = |v: f32| (((v - origin as f32) / CELL) as i32).clamp(0, SIDE as i32 - 1) as usize;
    cell(lo)..=cell(hi)
}

fn rebuild(w: &mut ZoneWorld) {
    let (ox, oz) = w.terrain.collision().origin();
    let marks = &mut w.skills.marks;
    marks.stale = false;
    marks.heads.fill(NO_NODE);
    marks.nodes.clear();
    for (i, m) in marks.list.iter().flatten().enumerate() {
        let Some(m) = m else {
            continue;
        };
        marks.shapes[i] = Shape {
            from: m.from,
            to: m.to,
            r: m.r,
            seq: m.seq,
        };
        let xs = cells(ox, m.from.0.min(m.to.0) - m.r, m.from.0.max(m.to.0) + m.r);
        for z in cells(oz, m.from.1.min(m.to.1) - m.r, m.from.1.max(m.to.1) + m.r) {
            for x in xs.clone() {
                if marks.nodes.len() < marks.nodes.capacity() {
                    let head = &mut marks.heads[z * SIDE + x];
                    marks.nodes.push((i as u16, *head));
                    *head = marks.nodes.len() as u16 - 1;
                }
            }
        }
    }
}

/// A way `from → to` of length `went` steps into or passes the segment `mark` with a reach of `r`.
/// Who stood in it already does not.
#[inline]
fn steps_in(
    mark: ((f32, f32), (f32, f32)),
    r: f32,
    from: (f32, f32),
    to: (f32, f32),
    went: f32,
) -> bool {
    // One out of its reach needs no closer look.
    let d2 = segment_distance2(mark.0, mark.1, from);
    d2 > r * r && d2 <= (r + went) * (r + went) && ways_distance2(from, to, mark.0, mark.1) <= r * r
}

/// [`steps_in`] for mark `m` and a body of `body`.
pub(crate) fn entered(m: &Placed, from: (f32, f32), to: (f32, f32), body: f32) -> bool {
    let went = sqrt(len2(to.0 - from.0, to.1 - from.1)) + 1.0e-3;
    steps_in((m.from, m.to), m.r + body, from, to, went)
}

/// A foe with a body of `body` went `from → to`: the marks it stepped into or passed burst it. One
/// it stood in already does not, until it has left it.
fn passed(w: &mut ZoneWorld, who: u16, from: (f32, f32), to: (f32, f32), body: f32) {
    let (ox, oz) = w.terrain.collision().origin();
    let mut hits = [(0_u32, 0_u16); AT_ONCE];
    let mut n = 0;
    let went = sqrt(len2(to.0 - from.0, to.1 - from.1)) + 1.0e-3;
    let marks = &w.skills.marks;
    let xs = cells(ox, from.0.min(to.0) - body, from.0.max(to.0) + body);
    for z in cells(oz, from.1.min(to.1) - body, from.1.max(to.1) + body) {
        for x in xs.clone() {
            let mut at = marks.heads[z * SIDE + x];
            while at != NO_NODE {
                let (i, next) = marks.nodes[usize::from(at)];
                at = next;
                let m = &marks.shapes[usize::from(i)];
                let r = m.r + body;
                if steps_in((m.from, m.to), r, from, to, went)
                    && n < AT_ONCE
                    && !hits[..n].contains(&(m.seq, i))
                {
                    hits[n] = (m.seq, i);
                    n += 1;
                }
            }
        }
    }
    // In the order they were laid, whatever cells they lie in.
    hits[..n].sort_unstable();
    for &(seq, i) in &hits[..n] {
        burst(w, usize::from(i), seq, who);
    }
}

/// Mark `i` (the one numbered `seq`) bursts foe `who` unless it did within `crossEvery`, and its
/// owner gets `crossGen`, at most `crossGenMax` a second from all of its marks.
fn burst(w: &mut ZoneWorld, i: usize, seq: u32, who: u16) {
    let (a, slot) = (i / PLACED_SLOTS, i % PLACED_SLOTS);
    let tick = w.tick;
    let Some(m) = w.skills.marks.list[a][slot].filter(|m| m.seq == seq) else {
        return;
    };
    // The segments of a rule remember for each other.
    if w.skills.marks.list[a]
        .iter()
        .flatten()
        .filter(|o| o.rule == m.rule)
        .any(|o| o.seen.iter().any(|&(f, until)| f == who && tick < until))
    {
        return;
    }
    let ctx = m.ctx;
    let k = w.skills.keys;
    let rival = usize::from(who & !AVATAR);
    let fair = if who & AVATAR != 0 {
        rival != a && riders::on(w, &ctx) && pvp::can_damage(w, a, rival)
    } else {
        foe(w, ctx.owner, usize::from(who)) && !w.monsters.life[usize::from(who)].under
    };
    if !fair {
        return;
    }
    // `snapFreeze`: it does nothing but go off.
    if ctx.val(k.snap_freeze) > 0.0 {
        snap(w, a, m.rule);
        return;
    }
    // `crossMax`: it is spent after that many foes, each of which it bursts once. With `crossStay`
    // it stays, and bursts no more.
    let most = ctx.val(k.cross_max).round().clamp(0.0, SEEN as f32) as u8;
    let stays = ctx.val(k.cross_stay) > 0.0;
    if stays && most > 0 && m.crossed >= most {
        return;
    }
    let ready = if most > 0 {
        u64::MAX
    } else {
        tick + ticks(w, ctx.or(k.cross_every, 1.0))
    };
    let mut spent = false;
    let mut back = false;
    if let Some(m) = &mut w.skills.marks.list[a][slot] {
        m.seen[usize::from(m.seen_at)] = (who, ready);
        m.seen_at = (m.seen_at + 1) % SEEN as u8;
        if most > 0 {
            m.crossed = m.crossed.saturating_add(1);
            spent = m.crossed >= most && !stays;
        }
        // `crossBack`: a cord that stays gives back what it held at its first crossing, as one
        // that sprang.
        back = stays && !m.paid && ctx.val(k.cross_back) > 0.0;
        m.paid |= back;
    }
    if back {
        switches::on_trap_sprung(w, a);
    }
    // The doses waiting on the foe land before the mark's own blow, which may write more.
    if who & AVATAR != 0 {
        laid::step(w, a, Debtor::Avatar(rival as u16));
    } else {
        laid::step_monster(w, a, usize::from(who));
    }
    if who & AVATAR != 0 {
        behaviors::hit_player(w, &ctx, rival, k.coef_cross, 1.0, false);
    } else {
        behaviors::hit(w, &ctx, usize::from(who), k.coef_cross, 1.0, None, false);
    }
    let gives = ctx.val(k.cross_gen);
    if gives > 0.0 && !w.avatars.life[a].dead {
        let second = ticks(w, 1.0);
        let gains = &mut w.skills.marks.gains[a];
        let room = ctx.or(k.cross_gen_max, f32::MAX) - gains.sum(tick, second);
        let gives = gives.min(room).max(0.0);
        gains.record(tick, gives);
        combat::gain(w, a, gives, false);
    }
    if spent {
        sprung(w, a, slot, seq, false);
    }
    // `snagPull`: what is near is pulled to who it caught.
    if ctx.val(k.snag_pull) > 0.0 && !w.skills.marks.snagging {
        let at = if who & AVATAR != 0 {
            (w.avatars.mv[rival].x, w.avatars.mv[rival].z)
        } else {
            let p = &w.monsters.pos[usize::from(who)];
            (p.x, p.z)
        };
        w.skills.marks.snagging = true;
        behaviors::snag(w, &ctx, at);
        w.skills.marks.snagging = false;
    }
}

/// Mark `slot` of avatar `a` (the one numbered `seq`) spent its `crossMax`: it goes out, or with
/// `layAgain` is laid again where it was, with `layUnder` under a foe it did not catch. A cord that
/// held something back gives it back here: with `held` only that, else what a sprung trap gives.
fn sprung(w: &mut ZoneWorld, a: usize, slot: usize, seq: u32, held: bool) {
    let Some(m) = w.skills.marks.list[a][slot].filter(|m| m.seq == seq) else {
        return;
    };
    let middle = ((m.from.0 + m.to.0) * 0.5, (m.from.1 + m.to.1) * 0.5);
    let gives = m.ctx.val(w.skills.keys.cord) > 0.0 && !m.paid;
    laid::sprang(w, a, middle);
    if !laid::again(w, a) {
        take(w, a, slot);
        if gives {
            switches::on_sprung(w, a, held);
        }
        return;
    }
    let under = laid::under(w, a, middle, |o| m.seen.iter().any(|&(f, _)| f == o as u16));
    let until = w.tick + ticks(w, m.ctx.val(w.skills.keys.line_dur));
    let prey = under.and_then(|o| w.monster_ref(o as u16).map(|r| (r, w.monsters.pos[o])));
    if let Some(m) = &mut w.skills.marks.list[a][slot] {
        m.until = until;
        m.crossed = 0;
        m.paid = false;
        m.seen = [(NONE, 0); SEEN];
        m.seen_at = 0;
        if let Some((_, p)) = prey {
            let (dx, dz) = (p.x - middle.0, p.z - middle.1);
            m.from = (m.from.0 + dx, m.from.1 + dz);
            m.to = (m.to.0 + dx, m.to.1 + dz);
            w.skills.marks.stale = true;
        }
    }
    tell(w, a, slot);
    if gives {
        switches::on_sprung(w, a, held);
    }
    // It lies under the foe, which steps nowhere into it: it catches it once armed.
    if let Some((foe, _)) = prey {
        let mark = (a * PLACED_SLOTS + slot) as u16;
        let kind = PendingKind::Catch { mark, seq, foe };
        behaviors::later(w, laid::UNDER_ARM, &m.ctx, kind);
    }
}

/// A mark laid again under `foe` is armed: it bursts the foe if that is still on it.
pub(crate) fn catch(w: &mut ZoneWorld, mark: u16, seq: u32, foe: MonsterRef) {
    let i = usize::from(mark);
    let Some(m) = w.skills.marks.list[i / PLACED_SLOTS][i % PLACED_SLOTS].filter(|m| m.seq == seq)
    else {
        return;
    };
    if !monster_ref_live(w, foe) {
        return;
    }
    let o = usize::from(foe.slot);
    if on(
        (m.from, m.to),
        m.r + w.monsters.info[o].radius,
        w.monsters.pos[o],
    ) {
        burst(w, i, seq, foe.slot);
    }
}

/// Whether `p` is within `r` of the segment `way`.
fn on(way: Way, r: f32, p: MonsterPos) -> bool {
    segment_distance2(way.0, way.1, (p.x, p.z)) <= r * r
}

// ---------------------------------------------------------------------------------------------
// What the upgrade forks do with marks

/// `snapFreeze`: the rule `rule` of avatar `a` goes off, if it is such a one: every foe within
/// `snapRadius` of it is Frozen that long (a player Stunned, as far as the caps let), and it is gone.
pub(crate) fn snap(w: &mut ZoneWorld, a: usize, rule: u32) {
    let k = w.skills.keys;
    let Some(slot) = found(w, a, |m| m.rule == rule) else {
        return;
    };
    let Some(ctx) = w.skills.marks.list[a][slot].map(|m| m.ctx) else {
        return;
    };
    let seconds = ctx.val(k.snap_freeze);
    if seconds <= 0.0 {
        return;
    }
    let mut ways = [((0.0, 0.0), (0.0, 0.0)); PLACED_SLOTS];
    let mut n = 0;
    for m in w.skills.marks.list[a].iter().flatten() {
        if m.rule == rule {
            ways[n] = (m.from, m.to);
            n += 1;
        }
    }
    let ways = &ways[..n];
    take(w, a, slot);
    let reach = ctx.or(k.snap_radius, SNAP_REACH);
    let (from, to) = ways[0];
    let (x, z) = ((from.0 + to.0) * 0.5, (from.1 + to.1) * 0.5);
    behaviors::blast_event(w, ctx.owner, x, z, reach, ctx.element, 0);
    for o in 0..w.monsters.used.len() {
        let r = reach + w.monsters.info[o].radius;
        if foe(w, ctx.owner, o)
            && !w.monsters.life[o].under
            && ways.iter().any(|&way| on(way, r, w.monsters.pos[o]))
        {
            behaviors::provoke(w, ctx.owner, o);
            status::apply_monster(w, o, w.keys.s.freeze, seconds, 0.0, 1, Some(ctx.owner));
        }
    }
    if !riders::on(w, &ctx) {
        return;
    }
    for b in 0..w.avatars.used.len() {
        let mv = &w.avatars.mv[b];
        let at = (mv.x, mv.z);
        let r = reach + AVATAR_RADIUS;
        if b != a
            && w.avatars.used[b]
            && !w.avatars.life[b].dead
            && ways
                .iter()
                .any(|&(f, t)| segment_distance2(f, t, at) <= r * r)
        {
            let id = w.keys.s.stun;
            riders::afflict(w, a, b, id, seconds, 0.0, 1);
        }
    }
}

/// `strikeLines`: a swing of `ctx` falls along its caster's lines within that many metres, wherever
/// the caster stands: up to `targets` foes within `strikeReach` of one, nearest first, and each line
/// that struck goes out. None with no line that near: the swing falls as usual.
pub(crate) fn strike_lines(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    mult: f32,
) -> Option<(MonsterSet, Option<usize>)> {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let mv = w.avatars.mv[a];
    let reach = ctx.val(k.strike_lines);
    let mut lines: [Option<(Way, u32)>; PLACED_SLOTS] = [None; PLACED_SLOTS];
    for (out, m) in lines.iter_mut().zip(&w.skills.marks.list[a]) {
        *out = m
            .filter(|m| {
                m.from != m.to && segment_distance2(m.from, m.to, (mv.x, mv.z)) <= reach * reach
            })
            .map(|m| ((m.from, m.to), m.rule));
    }
    if lines.iter().all(Option::is_none) {
        return None;
    }
    let near = ctx.or(k.strike_reach, STRIKE_REACH);
    let beside = |at: (f32, f32), body: f32, ((f, t), _): (Way, u32)| {
        segment_distance2(f, t, at) <= (near + body) * (near + body)
    };
    let most = ctx.or(k.targets, 1.0).round().clamp(0.0, 64.0) as u32;
    let mut struck = MonsterSet::EMPTY;
    let mut spent = [false; PLACED_SLOTS];
    let mut first = None;
    let mut n = 0;
    while n < most {
        let next = behaviors::closest(w, ctx.owner, mv.x, mv.z, |w, o, _| {
            let p = &w.monsters.pos[o];
            !struck.has(o)
                && !w.monsters.life[o].under
                && lines
                    .iter()
                    .flatten()
                    .any(|&l| beside((p.x, p.z), w.monsters.info[o].radius, l))
        });
        let Some(o) = next else {
            break;
        };
        n += 1;
        struck.insert(o);
        first = first.or(Some(o));
        let p = w.monsters.pos[o];
        for (spent, l) in spent.iter_mut().zip(lines) {
            *spent |= l.is_some_and(|l| beside((p.x, p.z), w.monsters.info[o].radius, l));
        }
        behaviors::hit(w, ctx, o, k.coef, mult, None, false);
    }
    for b in 0..w.avatars.used.len() {
        if n >= most {
            break;
        }
        let p = w.avatars.mv[b];
        let touched =
            |l: Option<(Way, u32)>| l.is_some_and(|l| beside((p.x, p.z), AVATAR_RADIUS, l));
        if b != a
            && w.avatars.used[b]
            && !w.avatars.life[b].dead
            && lines.iter().any(|&l| touched(l))
            && pvp::can_damage(w, a, b)
        {
            n += 1;
            for (spent, l) in spent.iter_mut().zip(lines) {
                *spent |= touched(l);
            }
            behaviors::hit_player(w, ctx, b, k.coef, mult, false);
        }
    }
    for (spent, l) in spent.into_iter().zip(lines) {
        if let Some((_, rule)) = l.filter(|_| spent)
            && let Some(slot) = found(w, a, |m| m.rule == rule)
        {
            take(w, a, slot);
        }
    }
    Some((struck, first))
}

/// `springs`: up to `most` cords of avatar `a` that the circle `(x, z, r)` touches spring: every foe
/// on one takes its burst, and it is spent. Returns how many.
pub(crate) fn spring_cords(
    w: &mut ZoneWorld,
    a: usize,
    (x, z, r): (f32, f32, f32),
    most: u32,
    held: bool,
) -> u32 {
    let k = w.skills.keys;
    let mut n = 0;
    for slot in 0..PLACED_SLOTS {
        if n >= most {
            break;
        }
        let Some(m) = w.skills.marks.list[a][slot].filter(|m| {
            let reach = r + m.r;
            m.ctx.val(k.cord) > 0.0 && segment_distance2(m.from, m.to, (x, z)) <= reach * reach
        }) else {
            continue;
        };
        n += 1;
        let ctx = m.ctx;
        for o in 0..w.monsters.used.len() {
            if !foe(w, ctx.owner, o)
                || w.monsters.life[o].under
                || !on(
                    (m.from, m.to),
                    m.r + w.monsters.info[o].radius,
                    w.monsters.pos[o],
                )
            {
                continue;
            }
            // It caught the foe: with `layUnder` it is laid under another.
            if let Some(m) = &mut w.skills.marks.list[a][slot] {
                m.seen[usize::from(m.seen_at)] = (o as u16, u64::MAX);
                m.seen_at = (m.seen_at + 1) % SEEN as u8;
            }
            laid::step_monster(w, a, o);
            behaviors::hit(w, &ctx, o, k.coef_cross, 1.0, None, false);
        }
        for b in 0..w.avatars.used.len() {
            let mv = &w.avatars.mv[b];
            let reach = m.r + AVATAR_RADIUS;
            if riders::on(w, &ctx)
                && b != a
                && segment_distance2(m.from, m.to, (mv.x, mv.z)) <= reach * reach
                && behaviors::avatar_near(w, a, b, mv.x, mv.z, 1.0)
            {
                laid::step(w, a, Debtor::Avatar(b as u16));
                behaviors::hit_player(w, &ctx, b, k.coef_cross, 1.0, false);
            }
        }
        sprung(w, a, slot, m.seq, held);
    }
    n
}

/// The cords avatar `a` has down; with `holding` only those that still hold something back.
pub(crate) fn cords(w: &ZoneWorld, a: usize, holding: bool) -> usize {
    let cord = w.skills.keys.cord;
    w.skills.marks.list.get(a).map_or(0, |slots| {
        slots
            .iter()
            .flatten()
            .filter(|m| m.ctx.val(cord) > 0.0 && !(holding && m.paid))
            .count()
    })
}

/// Monster `m` was moved `from → to` at once (a drag): every mark on that way counts now.
pub(crate) fn swept(w: &mut ZoneWorld, m: usize, from: (f32, f32), to: (f32, f32)) {
    if w.skills.marks.live == 0 {
        return;
    }
    if w.skills.marks.stale {
        rebuild(w);
    }
    // What it walked since the last look comes first.
    let (generation, x, z) = w.skills.marks.monsters[m];
    let body = w.monsters.info[m].radius;
    if generation == w.monsters.generation[m] && len2(x - from.0, z - from.1) < JUMP * JUMP {
        passed(w, m as u16, (x, z), from, body);
    }
    w.skills.marks.monsters[m] = (w.monsters.generation[m], to.0, to.1);
    if !w.monsters.life[m].dead {
        passed(w, m as u16, from, to, body);
    }
}

/// Takes the marks whose time is up, tells the others again, and looks who crossed.
pub(crate) fn run(w: &mut ZoneWorld) {
    let every = ticks(w, 1.0 / CHECKS).max(1);
    if w.skills.marks.live == 0 {
        return;
    }
    if w.tick.is_multiple_of(every) {
        tend(w, every);
    }
    if w.skills.marks.stale {
        rebuild(w);
    }
    look(w, every);
}

/// Burns the marks down by `every` ticks and tells those again that are due.
fn tend(w: &mut ZoneWorld, every: u64) {
    let retell = ticks(w, RETELL_S);
    for a in 0..w.skills.marks.list.len() {
        for i in 0..PLACED_SLOTS {
            let Some(m) = w.skills.marks.list[a][i].as_mut() else {
                continue;
            };
            // `lineHold`: it does not burn down while its owner stands that near.
            let hold = m.ctx.val(w.skills.keys.line_hold);
            let mv = &w.avatars.mv[a];
            if hold > 0.0
                && !w.avatars.life[a].dead
                && segment_distance2(m.from, m.to, (mv.x, mv.z)) <= hold * hold
            {
                m.until += every;
            }
            if w.tick >= m.until {
                // The clients know when it ends.
                w.skills.marks.list[a][i] = None;
                w.skills.marks.live -= 1;
                w.skills.marks.stale = true;
            } else if w.tick >= m.told + retell {
                tell(w, a, i);
            }
        }
    }
}

/// Tries the way of each foe once in `every` ticks, an equal share of them each tick.
fn look(w: &mut ZoneWorld, every: u64) {
    let first = (w.tick % every) as usize;
    let step = every as usize;
    let moved = |from: (f32, f32), to: (f32, f32)| {
        let d2 = len2(to.0 - from.0, to.1 - from.1);
        d2 > 1.0e-6 && d2 < JUMP * JUMP
    };
    for m in (first..w.monsters.used.len()).step_by(step) {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        let p = w.monsters.pos[m];
        let generation = w.monsters.generation[m];
        let (was, x, z) = w.skills.marks.monsters[m];
        w.skills.marks.monsters[m] = (generation, p.x, p.z);
        if was == generation && moved((x, z), (p.x, p.z)) {
            let body = w.monsters.info[m].radius;
            passed(w, m as u16, (x, z), (p.x, p.z), body);
        }
    }
    for b in (first..w.avatars.used.len()).step_by(step) {
        if !w.avatars.used[b] || w.avatars.life[b].dead {
            continue;
        }
        let mv = w.avatars.mv[b];
        let from = w.skills.marks.avatars[b];
        w.skills.marks.avatars[b] = (mv.x, mv.z);
        if moved(from, (mv.x, mv.z)) {
            passed(w, AVATAR | b as u16, from, (mv.x, mv.z), AVATAR_RADIUS);
        }
    }
}

/// Avatar `b` was put somewhere (it joined, or got up again): it walked no way there.
pub(crate) fn put(w: &mut ZoneWorld, b: usize) {
    let mv = &w.avatars.mv[b];
    w.skills.marks.avatars[b] = (mv.x, mv.z);
}
