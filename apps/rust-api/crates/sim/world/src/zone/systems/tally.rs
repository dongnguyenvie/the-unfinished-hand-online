//! The owned tally (`docs/specs/mmo.md` §15.14, issue #403): what an avatar wrote down on the foes
//! it fights, for the Debt Ledger's Debt and, later, the Red-Pen's corrections and the Bramble's
//! doses. It belongs to the writer, so two writers on one foe do not mix, and it is no status: it
//! takes no status slot and changes no number of the foe.
//!
//! An avatar writes on at most [`TALLY_SLOTS`] foes, monsters or players. An entry is a count, 3
//! kind bits and the tick it lapses on; its cap and times come from the cast that wrote it. The
//! blows of a cast run the rest, all from its parameters: [`struck`] keeps and writes, [`collect`]
//! cashes. A payout to a player goes through [`riders::payout`], and a skill writes on players only
//! with `players` in its row.
//!
//! No allocation: the entries are fixed arrays, one per avatar.

use rb_sim_content::ids::ParamId;
use rb_sim_math::len2;

use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::{MonsterSet, avatar_near, closest, near};
use crate::zone::systems::skills::{self, CastCtx, foe, ticks};
use crate::zone::systems::{combat, laid, monster_ref_live, pvp, riders, status};
use crate::zone::world::ZoneWorld;

/// Foes one avatar writes on at once.
pub const TALLY_SLOTS: usize = 6;
/// The most an entry counts to, whatever its `tallyMax` says (the wire has 7 bits).
pub const TALLY_MAX: u8 = 127;
/// The kinds an entry can hold, a bit each (`tallyKind` 1 to 3).
pub const TALLY_KINDS: u8 = 0b111;
/// An entry with less time left than this shows as fading.
pub const FADING_S: f32 = 2.0;
/// Ticks between two looks whether the writer may still hurt a player it wrote on.
const GATE_TICKS: u64 = 10;

/// Whom an entry is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Debtor {
    Monster(MonsterRef),
    Avatar(u16),
}

/// What one avatar wrote on one foe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub who: Debtor,
    pub count: u8,
    /// [`TALLY_KINDS`] bits.
    pub kinds: u8,
    /// The tick it lapses on.
    pub until: u64,
    /// The tick of the writer's last blow on the foe.
    hit: u64,
    /// The tick it next grows by one, if that blow is recent (`tallyGrow`).
    grow_at: u64,
    /// The first tick collecting it may bring a cooldown back again (`cashBackEvery`). The entry
    /// stays until then, empty.
    back_at: u64,
    max: u8,
    life: u16,
    /// Ticks between two growths; 0: it does not grow.
    grow: u16,
}

impl Entry {
    /// Something is written.
    #[inline]
    pub fn written(&self) -> bool {
        self.count > 0 || self.kinds != 0
    }
}

/// The entries of one avatar.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tally {
    entries: [Option<Entry>; TALLY_SLOTS],
    /// Until `mul_until` what is written counts this many times (`writeMul`).
    mul: f32,
    mul_until: u64,
}

impl Tally {
    pub(crate) const EMPTY: Self = Self {
        entries: [None; TALLY_SLOTS],
        mul: 1.0,
        mul_until: 0,
    };

    #[inline]
    fn idle(&self) -> bool {
        self.entries.iter().all(Option::is_none)
    }

    fn find(&mut self, who: Debtor) -> Option<&mut Entry> {
        self.entries.iter_mut().flatten().find(|e| e.who == who)
    }

    pub(crate) fn hash(&self, h: &mut StateHasher) {
        for e in self.entries.iter().flatten() {
            h.u32(match e.who {
                Debtor::Monster(m) => u32::from(m.slot),
                Debtor::Avatar(b) => 0x8000_0000 | u32::from(b),
            });
            h.u32(u32::from(e.count) | u32::from(e.kinds) << 8);
            h.u64(e.until);
            h.u64(e.grow_at);
        }
    }
}

impl ZoneWorld {
    /// What avatar `slot` wrote on its foes.
    pub fn tally(&self, slot: u16) -> impl Iterator<Item = &Entry> {
        self.skills
            .tallies
            .get(usize::from(slot))
            .into_iter()
            .flat_map(|t| t.entries.iter().flatten())
            .filter(|e| e.written())
    }

    /// What other avatars wrote on avatar `slot`: `(writer, entry)`.
    pub fn tally_on(&self, slot: u16) -> impl Iterator<Item = (u16, &Entry)> {
        // Nearly always nobody: the mask keeps a client's look at 128 writers for who needs it.
        let owes = slot < 128 && self.skills.owing & (1 << slot) != 0;
        let writers = if owes { self.skills.tallies.len() } else { 0 };
        self.skills.tallies[..writers]
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.idle())
            .flat_map(move |(a, t)| {
                t.entries
                    .iter()
                    .flatten()
                    .filter(move |e| e.who == Debtor::Avatar(slot) && e.written())
                    .map(move |e| (a as u16, e))
            })
    }
}

/// A live monster as a debtor.
fn monster(w: &ZoneWorld, m: usize) -> Debtor {
    Debtor::Monster(MonsterRef {
        slot: m as u16,
        generation: w.monsters.generation[m],
    })
}

/// How much avatar `a` wrote on monster `m`.
#[cfg(test)]
pub(crate) fn on_monster(w: &ZoneWorld, a: usize, m: usize) -> u8 {
    let who = monster(w, m);
    w.tally(a as u16)
        .find(|e| e.who == who)
        .map_or(0, |e| e.count)
}

// ---------------------------------------------------------------------------------------------
// Keep and write

/// Avatar `a` landed a blow on `who`: what it wrote there is kept. Nothing happens to a foe it
/// wrote nothing on.
#[inline]
pub(crate) fn touch(w: &mut ZoneWorld, a: usize, who: Debtor) {
    let tick = w.tick;
    let t = &mut w.skills.tallies[a];
    if t.idle() {
        return;
    }
    if let Some(e) = t.find(who) {
        e.hit = tick;
        e.until = e.until.max(tick + u64::from(e.life));
    }
}

#[inline]
pub(crate) fn touch_monster(w: &mut ZoneWorld, a: usize, m: usize) {
    let who = monster(w, m);
    touch(w, a, who);
}

/// Writes `add` points and the kind bits `kinds` on `who`, up to the cast's `tallyMax`, for its
/// `tallyLife`. With all entries taken nothing is written on one more foe.
fn write(w: &mut ZoneWorld, a: usize, params: &CompiledParams, who: Debtor, add: f32, kinds: u8) {
    let k = w.skills.keys;
    let p = |key: ParamId| params.get(key).unwrap_or(0.0);
    let max = p(k.tally_max).round().clamp(0.0, f32::from(TALLY_MAX)) as u8;
    let life = ticks(w, p(k.tally_life)).min(u64::from(u16::MAX)) as u16;
    let grow = ticks(w, p(k.tally_grow)).min(u64::from(u16::MAX)) as u16;
    let tick = w.tick;
    let t = &mut w.skills.tallies[a];
    let mul = if tick < t.mul_until { t.mul } else { 1.0 };
    let add = (add * mul).round().clamp(0.0, f32::from(TALLY_MAX)) as u8;
    if (add == 0 && kinds == 0) || life == 0 {
        return;
    }
    let until = tick + u64::from(life);
    let fresh = Entry {
        who,
        count: 0,
        kinds: 0,
        until,
        hit: tick,
        grow_at: tick + u64::from(grow),
        back_at: 0,
        max,
        life,
        grow,
    };
    let at = t
        .entries
        .iter()
        .position(|e| e.is_some_and(|e| e.who == who))
        .or_else(|| t.entries.iter().position(Option::is_none))
        .or_else(|| {
            t.entries
                .iter()
                .position(|e| e.is_some_and(|e| !e.written()))
        });
    let Some(at) = at else {
        return;
    };
    let mut e = t.entries[at].filter(|e| e.who == who).unwrap_or(fresh);
    if !e.written() {
        e.grow_at = fresh.grow_at;
    }
    e.count = e.count.max(e.count.saturating_add(add).min(max));
    e.kinds |= kinds;
    e.hit = tick;
    e.until = e.until.max(until);
    (e.max, e.life, e.grow) = (e.max.max(max), life, grow);
    t.entries[at] = Some(e);
}

/// The kind bit of `tallyKind` (1 to 3).
fn kind_bit(v: f32) -> u8 {
    match v.round() as i32 {
        n @ 1..=3 => 1 << (n - 1),
        _ => 0,
    }
}

/// What a blow of `ctx` that landed on monster `m` writes: `tally` points and the `tallyKind`,
/// `tallyNew` on a foe that had nothing (`had`), `tallyBack` on one it just collected from, and
/// with `tallySpill` the same `tally` on the nearest other foe within it.
pub(crate) fn struck(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, had: bool, cashed: f32) {
    let k = w.skills.keys;
    laid::wrote(w, ctx);
    // `tallyHeld`: it writes only where its caster has written before.
    if !had && ctx.val(k.tally_held) > 0.0 {
        return;
    }
    let a = usize::from(ctx.owner);
    let (mut add, kinds) = (ctx.val(k.tally), kind_bit(ctx.val(k.tally_kind)));
    let spill = ctx.val(k.tally_spill);
    if spill > 0.0 && add > 0.0 {
        let p = w.monsters.pos[m];
        let next = closest(w, ctx.owner, p.x, p.z, |w, o, _| {
            o != m && near(w, ctx.owner, o, p.x, p.z, spill)
        });
        if let Some(o) = next {
            let who = monster(w, o);
            write(w, a, &ctx.params, who, add, kinds);
        }
    }
    // `tallySplit`: it goes to the nearest other foes instead, and to this one only with none.
    if add > 0.0 && split(w, ctx, m, add, kinds) {
        return;
    }
    add += later(ctx, &k, had, cashed);
    if !w.monsters.life[m].dead {
        let who = monster(w, m);
        write(w, a, &ctx.params, who, add, kinds);
    }
}

/// Foes of the caster of `ctx` within `reach` of monster `m` but outside what `not` picks, nearest
/// first: each of at most `most` of them is written `add` points. Returns how many were.
#[allow(clippy::too_many_arguments)]
fn write_round(
    w: &mut ZoneWorld,
    ctx: &CastCtx,
    m: usize,
    reach: f32,
    most: u32,
    add: f32,
    kinds: u8,
    not: impl Fn(&ZoneWorld, usize) -> bool,
) -> u32 {
    let p = w.monsters.pos[m];
    let mut taken = MonsterSet::EMPTY;
    taken.insert(m);
    for n in 0..most {
        let next = closest(w, ctx.owner, p.x, p.z, |w, o, _| {
            !taken.has(o) && near(w, ctx.owner, o, p.x, p.z, reach) && !not(w, o)
        });
        let Some(o) = next else {
            return n;
        };
        taken.insert(o);
        let who = monster(w, o);
        write(w, usize::from(ctx.owner), &ctx.params, who, add, kinds);
    }
    most
}

/// `tallySplit`: the points of a blow on monster `m` go to the foes nearest it within that range,
/// `tallySplitMax` of them, `add` each. False with nobody near, or without it.
fn split(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, add: f32, kinds: u8) -> bool {
    let k = w.skills.keys;
    let reach = ctx.val(k.tally_split);
    if reach <= 0.0 {
        return false;
    }
    let most = ctx.or(k.tally_split_max, 2.0).round().clamp(0.0, 8.0) as u32;
    write_round(w, ctx, m, reach, most, add, kinds, |_, _| false) > 0
}

/// `splash`: a blast that collected `splashAt` points or more from monster `m` passes that many on
/// to `splashTo` foes within `splashRange` of it that the blast's circle does not reach,
/// `splashMax` foes a cast.
pub(crate) fn splash(w: &mut ZoneWorld, ctx: &CastCtx, m: usize, points: f32) {
    let k = w.skills.keys;
    let add = ctx.val(k.splash);
    if add <= 0.0 || points < ctx.or(k.splash_at, 3.0) {
        return;
    }
    let a = usize::from(ctx.owner);
    let most = ctx.or(k.splash_max, 6.0).round().clamp(0.0, 64.0) as u32;
    let to = ctx.or(k.splash_to, 2.0).round().clamp(0.0, 8.0) as u32;
    let to = to.min(most.saturating_sub(laid::splashed(w, a)));
    let (x, z, r, owner) = (ctx.aim.x, ctx.aim.z, ctx.or(k.radius, 3.0), ctx.owner);
    let reach = ctx.or(k.splash_range, 4.0);
    let kinds = kind_bit(ctx.val(k.tally_kind));
    let n = write_round(w, ctx, m, reach, to, add, kinds, |w, o| {
        near(w, owner, o, x, z, r)
    });
    laid::splash(w, a, n);
}

/// `layDoses`: `add` points are written on every foe within `reach` of `(x, z)`, players too with
/// `players`, as `ctx` writes (`tallyMax`, `tallyLife`).
pub(crate) fn sow(w: &mut ZoneWorld, ctx: &CastCtx, (x, z): (f32, f32), reach: f32, add: f32) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let kinds = kind_bit(ctx.val(k.tally_kind));
    laid::wrote(w, ctx);
    for m in 0..w.monsters.used.len() {
        if near(w, ctx.owner, m, x, z, reach) {
            let who = monster(w, m);
            write(w, a, &ctx.params, who, add, kinds);
        }
    }
    if !riders::on(w, ctx) {
        return;
    }
    for b in 0..w.avatars.used.len() {
        if avatar_near(w, a, b, x, z, reach) {
            write(w, a, &ctx.params, Debtor::Avatar(b as u16), add, kinds);
        }
    }
}

/// `tallyNew` and `tallyBack`.
fn later(ctx: &CastCtx, k: &skills::SkillKeys, had: bool, cashed: f32) -> f32 {
    let new = if had { 0.0 } else { ctx.val(k.tally_new) };
    let back = if cashed > 0.0 {
        ctx.val(k.tally_back)
    } else {
        0.0
    };
    new + back
}

/// [`collect`] and [`struck`] for a blow on avatar `b` of a skill with `players`, after it landed.
pub(crate) fn struck_player(w: &mut ZoneWorld, ctx: &CastCtx, b: usize) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let who = Debtor::Avatar(b as u16);
    laid::wrote(w, ctx);
    let had = wrote_on(w, a, who);
    let (points, raw) = collect(w, ctx, who);
    if points > 0.0 {
        riders::payout(w, a, b, raw, ctx.element);
    }
    if !had && ctx.val(k.tally_held) > 0.0 {
        return;
    }
    let add = ctx.val(k.tally) + later(ctx, &k, had, points);
    let kinds = kind_bit(ctx.val(k.tally_kind));
    if (add > 0.0 || kinds != 0) && pvp::can_damage(w, a, b) {
        write(w, a, &ctx.params, who, add, kinds);
    }
}

fn wrote_on(w: &ZoneWorld, a: usize, who: Debtor) -> bool {
    w.tally(a as u16).any(|e| e.who == who)
}

#[inline]
pub(crate) fn wrote_on_monster(w: &ZoneWorld, a: usize, m: usize) -> bool {
    wrote_on(w, a, monster(w, m))
}

/// The foes avatar `a` has points on, by entry.
pub(crate) fn held(w: &ZoneWorld, a: usize) -> [Option<Debtor>; TALLY_SLOTS] {
    w.skills.tallies.get(a).map_or([None; TALLY_SLOTS], |t| {
        t.entries.map(|e| e.filter(|e| e.count > 0).map(|e| e.who))
    })
}

/// All the points avatar `a` has on `who`, which are then gone with its kinds.
pub(crate) fn take(w: &mut ZoneWorld, a: usize, who: Debtor) -> u8 {
    let Some(e) = w.skills.tallies[a].find(who).filter(|e| e.count > 0) else {
        return 0;
    };
    e.kinds = 0;
    core::mem::take(&mut e.count)
}

/// `writeMul`: for `writeDur` seconds what avatar `a` writes counts that many times.
pub(crate) fn double(w: &mut ZoneWorld, ctx: &CastCtx) {
    let k = w.skills.keys;
    let mul = ctx.val(k.write_mul);
    if mul > 0.0 {
        let until = w.tick + ticks(w, ctx.val(k.write_dur));
        let t = &mut w.skills.tallies[usize::from(ctx.owner)];
        (t.mul, t.mul_until) = (mul, until);
    }
}

/// `tallyCopy`: what the caster wrote on monster `m` is copied to that many foes nearest it within
/// `tallyRange`. A copy, never a sum: the higher count and every kind.
pub(crate) fn copy(w: &mut ZoneWorld, ctx: &CastCtx, m: usize) {
    let k = w.skills.keys;
    let n = ctx.val(k.tally_copy).round().clamp(0.0, 8.0) as usize;
    if n == 0 {
        return;
    }
    let a = usize::from(ctx.owner);
    let from = monster(w, m);
    let Some(entry) = w.tally(ctx.owner).find(|e| e.who == from).copied() else {
        return;
    };
    let p = w.monsters.pos[m];
    let reach = ctx.val(k.tally_range);
    let mut taken = MonsterSet::EMPTY;
    taken.insert(m);
    for _ in 0..n {
        let next = closest(w, ctx.owner, p.x, p.z, |w, o, _| {
            !taken.has(o) && near(w, ctx.owner, o, p.x, p.z, reach)
        });
        let Some(o) = next else {
            return;
        };
        taken.insert(o);
        let who = monster(w, o);
        put(w, a, Entry { who, ..entry }, false);
    }
}

/// Gives avatar `a` the entry `e`, joined with what it already wrote on that foe: `sum` adds the
/// counts, else the higher one holds. Lost when all entries are taken.
fn put(w: &mut ZoneWorld, a: usize, e: Entry, sum: bool) {
    let t = &mut w.skills.tallies[a];
    if let Some(held) = t.find(e.who) {
        held.max = held.max.max(e.max);
        held.count = if sum {
            held.count.saturating_add(e.count).min(held.max)
        } else {
            held.count.max(e.count)
        };
        held.kinds |= e.kinds;
        held.until = held.until.max(e.until);
    } else if let Some(free) = t.entries.iter_mut().find(|x| x.is_none()) {
        *free = Some(Entry { back_at: 0, ..e });
    }
}

// ---------------------------------------------------------------------------------------------
// Cash

/// Takes the `cash` share of what the caster wrote on `who`, rounded up, and gives what collecting
/// gives: `cashGen` resource a point (`cashGenMax` a cast at most), `cashHaste`, and the skill's
/// cooldown back. Returns the points and the payout, which the caller lands: `coefCash` weapon
/// damage a point, `cashMul` times, as the blow of the skill scales, before the target's defences.
pub(crate) fn collect(w: &mut ZoneWorld, ctx: &CastCtx, who: Debtor) -> (f32, f32) {
    let k = w.skills.keys;
    let a = usize::from(ctx.owner);
    let share = ctx.val(k.cash).clamp(0.0, 1.0);
    if share <= 0.0 {
        return (0.0, 0.0);
    }
    let tick = w.tick;
    let back = ctx.val(k.cash_back);
    let every = ticks(w, ctx.val(k.cash_back_every));
    let Some(e) = w.skills.tallies[a].find(who) else {
        return (0.0, 0.0);
    };
    let points = (f32::from(e.count) * share).ceil();
    if points <= 0.0 {
        return (0.0, 0.0);
    }
    e.count -= points as u8;
    let returns = back > 0.0 && points >= back && tick >= e.back_at;
    if returns {
        e.back_at = tick + every;
    }
    if returns {
        skills::give_back(w, ctx, ctx.or(k.cash_back_share, 1.0));
    }
    let gen_max = ctx.or(k.cash_gen_max, f32::MAX);
    let given = w.skills.avatars[a].cashed;
    let gives = (ctx.val(k.cash_gen) * points).min(gen_max - given).max(0.0);
    if gives > 0.0 && !w.avatars.life[a].dead {
        w.skills.avatars[a].cashed = given + gives;
        combat::gain(w, a, gives, false);
    }
    let haste = ctx.val(k.cash_haste);
    if haste > 0.0 {
        let id = w.skills.haste;
        status::apply_avatar(w, a, id, ctx.or(k.cash_haste_dur, 3.0), haste, 1);
    }
    let base = combat::weapon_roll(w, a) * ctx.val(k.coef_cash) * points * ctx.or(k.cash_mul, 1.0);
    (points, combat::scaled(w, ctx, base))
}

// ---------------------------------------------------------------------------------------------
// The tick and what ends an entry

/// Monster `m` died: with the `tallyMove` stat what an avatar wrote on it moves to the foe nearest
/// it within that range; without it, it is gone.
pub(crate) fn on_slay(w: &mut ZoneWorld, m: usize) {
    let who = monster(w, m);
    let p = w.monsters.pos[m];
    for a in 0..w.skills.tallies.len() {
        if !w.skills.tallies[a].idle() {
            pass_on(w, a, who, (p.x, p.z));
        }
    }
}

/// Avatar `b` fell: what it wrote is gone, and what others wrote on it moves on as from a monster.
pub(crate) fn on_fall(w: &mut ZoneWorld, b: usize) {
    w.skills.tallies[b] = Tally::EMPTY;
    let p = w.avatars.mv[b];
    for a in 0..w.skills.tallies.len() {
        if !w.skills.tallies[a].idle() {
            pass_on(w, a, Debtor::Avatar(b as u16), (p.x, p.z));
        }
    }
}

fn pass_on(w: &mut ZoneWorld, a: usize, who: Debtor, (x, z): (f32, f32)) {
    let t = &mut w.skills.tallies[a];
    let Some(slot) = t
        .entries
        .iter_mut()
        .find(|e| e.is_some_and(|e| e.who == who))
    else {
        return;
    };
    let Some(e) = slot.take().filter(Entry::written) else {
        return;
    };
    let reach = w.avatars.build[a].totals.add_of(StatId::TallyMove);
    if reach <= 0.0 || w.avatars.life[a].dead {
        return;
    }
    let next = closest(w, a as u16, x, z, |w, o, _| {
        near(w, a as u16, o, x, z, reach)
    })
    .map(|m| (monster(w, m), w.monsters.pos[m].x, w.monsters.pos[m].z));
    // From a player it may move to another player, whom the writer may hurt.
    let rival = match who {
        Debtor::Avatar(_) => riders::nearest(w, a, x, z, reach),
        Debtor::Monster(_) => None,
    };
    let to = match (next, rival) {
        (Some((_, nx, nz)), Some((b, d2))) if d2 < len2(nx - x, nz - z) => {
            Some(Debtor::Avatar(b as u16))
        }
        (Some((m, ..)), _) => Some(m),
        (None, Some((b, _))) => Some(Debtor::Avatar(b as u16)),
        (None, None) => None,
    };
    if let Some(who) = to {
        put(w, a, Entry { who, ..e }, true);
    }
}

/// Avatar `a` left the zone: what it wrote and what was written on it are gone.
pub(crate) fn leave(w: &mut ZoneWorld, a: u16) {
    w.skills.tallies[usize::from(a)] = Tally::EMPTY;
    for t in &mut w.skills.tallies {
        for e in &mut t.entries {
            if e.is_some_and(|e| e.who == Debtor::Avatar(a)) {
                *e = None;
            }
        }
    }
}

/// Grows, holds and ends the entries.
pub(crate) fn run(w: &mut ZoneWorld) {
    let mut owing = 0;
    for a in 0..w.skills.tallies.len() {
        if w.skills.tallies[a].idle() {
            continue;
        }
        let hold = w.avatars.build[a].totals.add_of(StatId::TallyHold);
        for i in 0..TALLY_SLOTS {
            if let Some(e) = w.skills.tallies[a].entries[i] {
                let e = step(w, a, e, hold);
                if let Some(Debtor::Avatar(b)) = e.map(|e| e.who) {
                    owing |= 1_u128 << b;
                }
                w.skills.tallies[a].entries[i] = e;
            }
        }
    }
    w.skills.owing = owing;
}

fn step(w: &ZoneWorld, a: usize, mut e: Entry, hold: f32) -> Option<Entry> {
    let (x, z) = match e.who {
        Debtor::Monster(m) => {
            if !monster_ref_live(w, m) || !foe(w, a as u16, usize::from(m.slot)) {
                return None;
            }
            let p = w.monsters.pos[usize::from(m.slot)];
            (p.x, p.z)
        }
        Debtor::Avatar(b) => {
            let b = usize::from(b);
            let due = (w.tick + a as u64).is_multiple_of(GATE_TICKS);
            if w.avatars.life[b].dead || (due && !pvp::can_damage(w, a, b)) {
                return None;
            }
            (w.avatars.mv[b].x, w.avatars.mv[b].z)
        }
    };
    // Near enough, its time stands still.
    let mv = w.avatars.mv[a];
    if hold > 0.0 && len2(x - mv.x, z - mv.z) <= hold * hold {
        e.until += 1;
    }
    if w.tick >= e.until {
        (e.count, e.kinds) = (0, 0);
    }
    if e.count > 0 && e.grow > 0 && w.tick >= e.grow_at {
        e.grow_at = w.tick + u64::from(e.grow);
        // A blow since it last grew, or was first written.
        if e.hit + u64::from(e.grow) > w.tick {
            e.count = e.count.max(e.count.saturating_add(1).min(e.max));
        }
    }
    (e.written() || w.tick < e.back_at).then_some(e)
}
