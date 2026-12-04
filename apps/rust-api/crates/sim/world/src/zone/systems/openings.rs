//! Openings (`docs/specs/mmo.md` §15.16, issue #403): the moments a foe's guard is down, and who
//! can make use of them.
//!
//! A monster is **open** for [`OPEN_S`] after its blow ends, while it is stunned, frozen or
//! winded, and to an attacker who stands behind it. A player is open for [`OPEN_S`] after an
//! evade. A foe whose blow misses an avatar that slipped (`slip`) is open too.
//!
//! Only a cast that reads openings uses one: a skill, passive or key with `openGen`, `openFocus`
//! or `openOnly`, or a resource with the `on_opening` rule. Its first blow on an open foe takes the
//! opening; the later blows of that cast on that foe share it, and the attacker's next one on that
//! foe is [`AGAIN_S`] away. Players have openings only for a skill with `players` in its row, so
//! the caps of [`riders`] hold what it deals.
//!
//! `through` and `slip` are the way in: a dash that ends past its target, and a moment in which
//! blows miss.
//!
//! No allocation: one record per monster slot and one per avatar, all fixed arrays.

use rb_sim_content::combat::{Behavior, SkillDef};
use rb_sim_content::ids::ParamId;
use rb_sim_math::{len2, sqrt};

use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::{MonsterSet, closest, segment_distance2};
use crate::zone::systems::movement::AVATAR_RADIUS;
use crate::zone::systems::skills::{Aim, CastCtx, EVADE_INVULN, foe, ticks};
use crate::zone::systems::tally::Debtor;
use crate::zone::systems::{combat, may_engage, monster_ref_live, pvp, resource, riders, status};
use crate::zone::world::{MAX_MONSTERS, ZoneWorld, miss};

pub(crate) mod forks;

/// Seconds a foe is open after what opened it.
pub const OPEN_S: f32 = 1.3;
/// Seconds between two openings one attacker uses on one foe.
pub const AGAIN_S: f32 = 1.5;
/// The cosine of the half angle at a monster's back in which an attacker is behind it.
pub const BEHIND_COS: f32 = 0.5;
/// Foes one attacker holds used openings on at once; with all taken it gets no further one.
pub const USES: usize = 16;
/// Open foes an attacker is shown, the nearest within [`SEEN_M`].
pub const SEEN: usize = 8;
pub const SEEN_M: f32 = 24.0;
/// A crit chance bonus past which a blow always, or never, crits.
const SURE: f32 = 100.0;

/// An opening an attacker used.
#[derive(Clone, Copy, Debug)]
struct Use {
    who: Debtor,
    /// The tick the attacker may use one on this foe again.
    ready: u64,
    /// The cast that took it ([`CastCtx::serial`]).
    cast: u32,
}

/// One avatar: as a foe that may be open, and as an attacker.
#[derive(Clone, Copy, Debug)]
struct Own {
    /// It is open from `from` until `until`.
    from: u64,
    until: u64,
    /// Before this tick a blow that misses it opens the striker.
    slip: u64,
    /// The number of its last cast.
    casts: u32,
    used: [Option<Use>; USES],
    forks: forks::Forks,
}

impl Own {
    const EMPTY: Self = Self {
        from: 0,
        until: 0,
        slip: 0,
        casts: 0,
        used: [None; USES],
        forks: forks::Forks::EMPTY,
    };
}

/// The openings of a zone.
#[derive(Clone, Debug)]
pub(crate) struct Openings {
    /// Per monster slot: the generation that is open, and until which tick.
    monsters: Vec<(u16, u64)>,
    avatars: Vec<Own>,
}

impl Openings {
    pub(crate) fn new(max_avatars: usize) -> Self {
        Self {
            monsters: vec![(0, 0); MAX_MONSTERS],
            avatars: vec![Own::EMPTY; max_avatars],
        }
    }

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        for &(generation, until) in &self.monsters {
            if until > 0 {
                h.u32(u32::from(generation));
                h.u64(until);
            }
        }
        for o in &self.avatars {
            h.u64(o.until);
            h.u64(o.slip);
            h.u32(o.casts);
            for u in o.used.iter().flatten() {
                h.u64(u.ready);
                h.u32(u.cast);
            }
            o.forks.hash(h);
        }
    }
}

/// Avatar slot `a` changes hands: nothing of the last one stays, here or with who attacked it.
pub(crate) fn clear(w: &mut ZoneWorld, a: usize) {
    let all = &mut w.skills.openings.avatars;
    all[a] = Own::EMPTY;
    let who = Debtor::Avatar(a as u16);
    for o in all {
        for u in &mut o.used {
            if u.is_some_and(|u| u.who == who) {
                *u = None;
            }
        }
    }
}

/// Avatar `a` fell: it is open and slips no more.
pub(crate) fn fell(w: &mut ZoneWorld, a: usize) {
    let o = &mut w.skills.openings.avatars[a];
    (o.from, o.until, o.slip) = (0, 0, 0);
    o.forks = forks::Forks::EMPTY;
}

/// The number of avatar `a`'s next cast; never 0, which is a cast without one.
pub(crate) fn next_cast(w: &mut ZoneWorld, a: usize) -> u32 {
    let o = &mut w.skills.openings.avatars[a];
    o.casts = o.casts.checked_add(1).unwrap_or(1);
    o.casts
}

// ---------------------------------------------------------------------------------------------
// What opens a foe

/// Foe `who` is open to everyone from `after` seconds on, for [`OPEN_S`].
fn open(w: &mut ZoneWorld, who: Debtor, after: f32) {
    let from = w.tick + ticks(w, after);
    let until = from + ticks(w, OPEN_S);
    hold(w, who, from, until);
}

/// Foe `who` is open to everyone from tick `from` until tick `until`, or longer if it already is.
fn hold(w: &mut ZoneWorld, who: Debtor, from: u64, until: u64) {
    match who {
        Debtor::Monster(m) => {
            let o = &mut w.skills.openings.monsters[usize::from(m.slot)];
            let held = if o.0 == m.generation { o.1 } else { 0 };
            *o = (m.generation, held.max(until));
        }
        Debtor::Avatar(b) => {
            let tick = w.tick;
            let o = &mut w.skills.openings.avatars[usize::from(b)];
            if o.until <= tick {
                o.from = from;
            } else {
                o.from = o.from.min(from);
            }
            o.until = o.until.max(until);
        }
    }
}

fn monster(w: &ZoneWorld, m: usize) -> Debtor {
    Debtor::Monster(MonsterRef {
        slot: m as u16,
        generation: w.monsters.generation[m],
    })
}

/// A blow of monster `m`, an attack or a special, is over.
pub(crate) fn blow_over(w: &mut ZoneWorld, m: usize) {
    if !w.monsters.life[m].dead {
        let who = monster(w, m);
        open(w, who, 0.0);
    }
}

/// Avatar `a` started an evade: it is open once the untouchable part of it is over.
pub(crate) fn evaded(w: &mut ZoneWorld, a: usize) {
    open(w, Debtor::Avatar(a as u16), EVADE_INVULN);
}

/// A blow of monster `m` found avatar `a` untouchable.
pub(crate) fn missed_by_monster(w: &mut ZoneWorld, a: usize, m: usize) {
    if w.tick < w.skills.openings.avatars[a].slip && m < w.monsters.used.len() && w.monsters.used[m]
    {
        slipped(w, a, monster(w, m));
    }
}

/// A blow of avatar `by` found avatar `a` untouchable.
pub(crate) fn missed_by_avatar(w: &mut ZoneWorld, a: usize, by: usize) {
    if w.tick < w.skills.openings.avatars[a].slip {
        slipped(w, a, Debtor::Avatar(by as u16));
    }
}

/// The blow of foe `who` missed avatar `a`, which slipped: the foe is open.
fn slipped(w: &mut ZoneWorld, a: usize, who: Debtor) {
    if matches!(who, Debtor::Monster(m) if !monster_ref_live(w, m)) {
        return;
    }
    let lasts = forks::missed(w, a, who).unwrap_or(OPEN_S);
    let until = w.tick + ticks(w, lasts);
    hold(w, who, w.tick, until);
}

/// Monster `m` shows its back to avatar `a`.
fn behind(w: &ZoneWorld, a: usize, m: usize) -> bool {
    let (mv, p) = (w.avatars.mv[a], w.monsters.pos[m]);
    let (dx, dz) = (mv.x - p.x, mv.z - p.z);
    let d = sqrt(len2(dx, dz));
    let (fx, fz) = crate::zone::systems::skills::dir_from_yaw(p.yaw);
    d > 0.05 && dx * fx + dz * fz <= -BEHIND_COS * d
}

/// `who` can be struck at all.
fn alive(w: &ZoneWorld, who: Debtor) -> bool {
    match who {
        Debtor::Monster(r) => monster_ref_live(w, r) && !w.monsters.life[usize::from(r.slot)].under,
        Debtor::Avatar(b) => !w.avatars.life[usize::from(b)].dead,
    }
}

/// The ticks the openings of time stay on for avatar `a` (`openLonger`).
fn longer(w: &ZoneWorld, a: usize) -> u64 {
    let seconds = w.avatars.build[a].totals.add_of(StatId::OpenLonger);
    if seconds > 0.0 { ticks(w, seconds) } else { 0 }
}

/// `who` is open to avatar `a`, whatever `a` has used.
fn is_open(w: &ZoneWorld, a: usize, who: Debtor) -> bool {
    let longer = longer(w, a);
    let on = |until: u64| until > 0 && w.tick < until + longer;
    match who {
        Debtor::Monster(r) => {
            let m = usize::from(r.slot);
            if !monster_ref_live(w, r) || w.monsters.life[m].under {
                return false;
            }
            let (generation, until) = w.skills.openings.monsters[m];
            (generation == r.generation && on(until))
                || w.monsters.ai[m].stun > 0.0
                || status::stopped(&w.monsters.statuses[m], &w.keys)
                || behind(w, a, m)
        }
        Debtor::Avatar(b) => {
            let o = &w.skills.openings.avatars[usize::from(b)];
            o.from <= w.tick && on(o.until)
        }
    }
}

// ---------------------------------------------------------------------------------------------
// What a cast reads

/// What an opening is worth to a cast.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Chance {
    /// Not taken yet.
    New,
    /// This cast took it.
    Mine,
}

/// The opening of avatar `a` on `who` for the cast numbered `cast` (0: none).
fn chance(w: &ZoneWorld, a: usize, who: Debtor, cast: u32) -> Option<Chance> {
    let used = &w.skills.openings.avatars[a].used;
    let live = |u: &&Use| u.ready > w.tick;
    if let Some(u) = used.iter().flatten().filter(live).find(|u| u.who == who) {
        return (cast != 0 && u.cast == cast).then_some(Chance::Mine);
    }
    let room = used.iter().any(|u| u.is_none_or(|u| u.ready <= w.tick));
    (room && (forks::forced(w, a) && alive(w, who) || is_open(w, a, who))).then_some(Chance::New)
}

/// `params` ask for openings.
fn asks(w: &ZoneWorld, params: &CompiledParams) -> bool {
    let k = w.skills.keys;
    [
        k.open_gen,
        k.open_focus,
        k.open_only,
        k.coef_open,
        k.open_more,
    ]
    .iter()
    .any(|&key| params.get(key).is_some_and(|v| v > 0.0))
}

/// A cast with `params` by avatar `a` reads openings.
fn reads(w: &ZoneWorld, a: usize, params: &CompiledParams) -> bool {
    asks(w, params) || resource::opening_rule(w, a) > 0.0
}

/// The opening a blow of `ctx` on `who` is struck in, if any.
fn of_cast(w: &ZoneWorld, ctx: &CastCtx, who: Debtor) -> Option<Chance> {
    let a = usize::from(ctx.owner);
    // `openLeave`: a cast that only makes openings leaves them to the next one.
    if ctx.val(w.skills.keys.open_leave) > 0.0
        || !reads(w, a, &ctx.params)
        || matches!(who, Debtor::Avatar(_)) && !riders::on(w, ctx)
    {
        return None;
    }
    chance(w, a, who, ctx.serial)
}

/// A blow of a cast on a foe, as its openings have it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blow {
    pub who: Debtor,
    /// It is struck in an opening.
    pub open: bool,
    /// The crit chance bonus and the crit damage multiplier it is struck with.
    pub crit: f32,
    pub crit_more: f32,
}

/// What the blow of `ctx` on `who` is struck with. `openOnly`: it crits in an opening and never
/// outside one, and then `openCritDamage` turns that share of the crit chance it would have had
/// into crit damage.
pub(crate) fn blow(w: &ZoneWorld, ctx: &CastCtx, who: Debtor) -> Blow {
    let k = w.skills.keys;
    let open = of_cast(w, ctx, who).is_some();
    let mut b = Blow {
        who,
        open,
        crit: ctx.crit,
        crit_more: 0.0,
    };
    b.crit_more = ctx.crit_more;
    if ctx.val(k.open_only) <= 0.0 {
        return b;
    }
    if !open {
        b.crit = -SURE;
        return b;
    }
    b.crit = SURE;
    let share = ctx.val(k.open_crit_damage);
    let d = &w.avatars.build[usize::from(ctx.owner)].derived;
    if share > 0.0 && d.crit_mult > 0.0 {
        // A sure crit (`steadyCrit`) is no chance of the avatar's.
        let sure = if ctx.val(k.steady_crit) > 0.0 && ctx.crit >= 1.0 {
            1.0
        } else {
            0.0
        };
        let had = (d.crit_chance + ctx.crit - sure + ctx.val(w.keys.p.crit)).clamp(0.0, 1.0);
        b.crit_more = (1.0 + ctx.crit_more) * (1.0 + share * had / d.crit_mult) - 1.0;
    }
    b
}

/// The coefficient a blow of `ctx` that is `b` uses in `coef`'s place: `coefOpen` in an opening.
pub(crate) fn coef(w: &ZoneWorld, ctx: &CastCtx, b: &Blow, coef: ParamId) -> ParamId {
    let k = w.skills.keys;
    if b.open && coef == k.coef && ctx.val(k.coef_open) > 0.0 {
        k.coef_open
    } else {
        coef
    }
}

/// `openMore`: what the blow `b` of `ctx` is multiplied with, more in an opening.
pub(crate) fn more(w: &ZoneWorld, ctx: &CastCtx, b: &Blow) -> f32 {
    if b.open {
        1.0 + ctx.val(w.skills.keys.open_more).max(0.0)
    } else {
        1.0
    }
}

/// The blow `b` of `ctx` lands: a new opening is used, and gives its resource (`openGen`, the
/// `on_opening` rule).
pub(crate) fn take(w: &mut ZoneWorld, ctx: &CastCtx, b: &Blow) {
    if !b.open {
        return;
    }
    let a = usize::from(ctx.owner);
    let tick = w.tick;
    // Not by what the foe is now: the blow may already have felled it.
    let had = w.skills.openings.avatars[a]
        .used
        .iter()
        .flatten()
        .any(|u| u.who == b.who && u.ready > tick);
    if had {
        return;
    }
    let ready = tick + ticks(w, AGAIN_S);
    let slot = w.skills.openings.avatars[a]
        .used
        .iter_mut()
        .find(|u| u.is_none_or(|u| u.ready <= tick));
    if let Some(slot) = slot {
        *slot = Some(Use {
            who: b.who,
            ready,
            cast: ctx.serial,
        });
    }
    let gain = ctx.val(w.skills.keys.open_gen).max(0.0) + resource::opening_rule(w, a);
    if gain > 0.0 {
        combat::gain(w, a, gain, false);
    }
    forks::took(w, a, b.who);
}

/// `openFocus`: the foe in a swing's arc that is open for the cast, the aimed one first, else the
/// nearest. All cuts of the swing go to it.
pub(crate) fn focus_monster(w: &ZoneWorld, ctx: &CastCtx, reach: f32, arc: f32) -> Option<usize> {
    if ctx.val(w.skills.keys.open_focus) <= 0.0 {
        return None;
    }
    let mut best = None;
    let mut best_d = f32::MAX;
    for m in 0..w.monsters.used.len() {
        if !foe(w, ctx.owner, m) {
            continue;
        }
        let p = &w.monsters.pos[m];
        let aimed = ctx
            .aim
            .target
            .is_some_and(|t| t.slot as usize == m && t.generation == w.monsters.generation[m]);
        let Some(d) = in_arc(w, ctx, (p.x, p.z), reach + w.monsters.info[m].radius, arc) else {
            continue;
        };
        let order = if aimed { -1.0 } else { d };
        if order < best_d && of_cast(w, ctx, monster(w, m)).is_some() {
            best = Some(m);
            best_d = order;
        }
    }
    best
}

/// [`focus_monster`] among the players the swing may hurt.
pub(crate) fn focus_avatar(w: &ZoneWorld, ctx: &CastCtx, reach: f32, arc: f32) -> Option<usize> {
    if ctx.val(w.skills.keys.open_focus) <= 0.0 {
        return None;
    }
    let a = usize::from(ctx.owner);
    let mut best = None;
    let mut best_d = f32::MAX;
    for b in 0..w.avatars.used.len().min(128) {
        if b == a || !w.avatars.used[b] || w.avatars.life[b].dead {
            continue;
        }
        let p = &w.avatars.mv[b];
        if let Some(d) = in_arc(w, ctx, (p.x, p.z), reach + AVATAR_RADIUS, arc)
            && d < best_d
            && pvp::can_damage(w, a, b)
            && of_cast(w, ctx, Debtor::Avatar(b as u16)).is_some()
        {
            best = Some(b);
            best_d = d;
        }
    }
    best
}

/// How far `(x, z)` is when a swing of `ctx` reaches it.
fn in_arc(w: &ZoneWorld, ctx: &CastCtx, (x, z): (f32, f32), reach: f32, arc: f32) -> Option<f32> {
    let mv = &w.avatars.mv[usize::from(ctx.owner)];
    let (dx, dz) = (x - mv.x, z - mv.z);
    let d = sqrt(len2(dx, dz));
    let outside = d > reach || (d > 0.6 && (dx * ctx.aim.dir_x + dz * ctx.aim.dir_z) / d < arc);
    (!outside).then_some(d)
}

// ---------------------------------------------------------------------------------------------
// The way in

/// `through`: a `dash` or `leap` at a monster in range ends this many metres past its far edge.
pub(crate) fn through(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &mut CompiledParams,
    aim: &mut Aim,
) {
    let k = w.skills.keys;
    let past = params.get(k.through).unwrap_or(0.0);
    if past <= 0.0 || !matches!(def.behavior, Behavior::Dash | Behavior::Leap) {
        return;
    }
    let Some(t) = aim.target.filter(|&t| monster_ref_live(w, t)) else {
        return;
    };
    let m = usize::from(t.slot);
    let (mv, p) = (w.avatars.mv[a], w.monsters.pos[m]);
    let (dx, dz) = (p.x - mv.x, p.z - mv.z);
    let d = sqrt(len2(dx, dz));
    let radius = w.monsters.info[m].radius;
    if d > def.range + radius + 0.3 {
        return;
    }
    if d > 0.05 {
        (aim.dir_x, aim.dir_z) = (dx / d, dz / d);
    }
    let end = d + radius + AVATAR_RADIUS + past;
    (aim.x, aim.z) = (mv.x + aim.dir_x * end, mv.z + aim.dir_z * end);
    params.set(k.distance, end);
}

/// `slip`: for that many seconds the caster is untouchable, and a foe whose blow misses it then is
/// open. The swing its target has on the way at it misses at once; with `slipFoes`, that of up to
/// so many foes on the way to the aim.
pub(crate) fn slip(w: &mut ZoneWorld, ctx: &CastCtx) {
    let seconds = ctx.val(w.skills.keys.slip);
    if seconds <= 0.0 {
        return;
    }
    let a = usize::from(ctx.owner);
    let until = w.tick + ticks(w, seconds);
    let o = &mut w.skills.openings.avatars[a];
    o.slip = o.slip.max(until);
    let l = &mut w.avatars.life[a];
    l.invuln = l.invuln.max(seconds);
    forks::slipping(w, ctx, seconds);
    let target = ctx.aim.target.filter(|&t| monster_ref_live(w, t));
    if let Some(t) = target {
        miss_the_swing(w, a, usize::from(t.slot));
    }
    let foes = ctx.val(w.skills.keys.slip_foes).round() as usize;
    if foes <= 1 {
        return;
    }
    let mv = w.avatars.mv[a];
    let to = (ctx.aim.x, ctx.aim.z);
    let width = ctx.or(w.skills.keys.width, 1.2);
    let mut done = MonsterSet::EMPTY;
    if let Some(t) = target {
        done.insert(usize::from(t.slot));
    }
    for _ in usize::from(target.is_some())..foes.min(MAX_MONSTERS) {
        let next = closest(w, ctx.owner, mv.x, mv.z, |w, m, _| {
            let p = &w.monsters.pos[m];
            let reach = width + w.monsters.info[m].radius;
            !done.has(m) && segment_distance2((mv.x, mv.z), to, (p.x, p.z)) < reach * reach
        });
        let Some(m) = next else {
            break;
        };
        done.insert(m);
        miss_the_swing(w, a, m);
    }
}

/// The basic attack monster `m` has on the way at avatar `a` misses, and opens it.
fn miss_the_swing(w: &mut ZoneWorld, a: usize, m: usize) {
    let ai = &mut w.monsters.ai[m];
    if ai.action && !ai.struck && !ai.on_pet && usize::from(ai.target) == a {
        ai.struck = true;
        combat::miss_avatar(w, a, miss::UNTOUCHED);
        slipped(w, a, monster(w, m));
    }
}

/// The tick of what openings hold over time.
pub(crate) fn run(w: &mut ZoneWorld) {
    forks::run(w);
}

// ---------------------------------------------------------------------------------------------
// What the attacker sees

/// The foes open to one attacker.
#[derive(Clone, Copy, Debug)]
pub struct OpenFoes {
    foes: [Debtor; SEEN],
    len: u8,
}

impl OpenFoes {
    #[inline]
    pub fn as_slice(&self) -> &[Debtor] {
        &self.foes[..usize::from(self.len)]
    }
}

impl ZoneWorld {
    /// The foes whose opening avatar `slot` could take now, the nearest [`SEEN`] within
    /// [`SEEN_M`]: monsters in slot order, then players. None for an avatar that reads none.
    pub fn openings_of(&self, slot: u16) -> OpenFoes {
        let mut out = OpenFoes {
            foes: [Debtor::Avatar(0); SEEN],
            len: 0,
        };
        let a = usize::from(slot);
        if !self.avatars.used.get(a).copied().unwrap_or(false) || self.avatars.life[a].dead {
            return out;
        }
        let skills = self.avatars.build[a].skills();
        let ruled = resource::opening_rule(self, a) > 0.0;
        if !ruled && !skills.iter().any(|s| asks(self, &s.params)) {
            return out;
        }
        // Players have openings only for a skill that opted in.
        let players = skills.iter().any(|s| {
            (ruled || asks(self, &s.params))
                && self
                    .db
                    .skills
                    .get(s.skill.index())
                    .is_some_and(|d| d.players)
        });
        let mv = self.avatars.mv[a];
        let mut near = [(f32::MAX, Debtor::Avatar(0)); SEEN];
        let mut n = 0;
        let mut offer = |d2: f32, who: Debtor| {
            if d2 > SEEN_M * SEEN_M || n == SEEN && near[SEEN - 1].0 <= d2 {
                return;
            }
            if chance(self, a, who, 0).is_none() {
                return;
            }
            let mut i = n.min(SEEN - 1);
            while i > 0 && near[i - 1].0 > d2 {
                near[i] = near[i - 1];
                i -= 1;
            }
            near[i] = (d2, who);
            n = (n + 1).min(SEEN);
        };
        for m in 0..self.monsters.used.len() {
            if self.monsters.used[m] && may_engage(self, m, a) {
                let p = &self.monsters.pos[m];
                offer(len2(p.x - mv.x, p.z - mv.z), monster(self, m));
            }
        }
        for b in 0..self.avatars.used.len() {
            if players && pvp::can_damage(self, a, b) {
                let p = &self.avatars.mv[b];
                offer(len2(p.x - mv.x, p.z - mv.z), Debtor::Avatar(b as u16));
            }
        }
        for (o, &(_, who)) in out.foes.iter_mut().zip(&near[..n]) {
            *o = who;
        }
        out.len = n as u8;
        // A stable order: the list changes only when its foes do.
        out.foes[..n].sort_unstable_by_key(|who| match who {
            Debtor::Monster(m) => (0, m.slot),
            Debtor::Avatar(b) => (1, *b),
        });
        out
    }
}
