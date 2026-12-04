//! Companion orders (`docs/specs/mmo.md` §15.17, issue #403, P8): the pack fanned out or closed
//! in (a `command` of `order` 4), the roster that shares one life bar (`sharedLife`), the great
//! beast (`greatBeast`), its ram (`order` 3) and the blow it takes in its owner's place
//! (`beastInstead`), the Tandem resource (`on_tandem`) and the roster the Sketch button draws
//! (`sketchButton`). A player is hurt as companions hurt players (`pet` in `pvp.json`); the ram's
//! knock-down goes through [`riders`], and nobody but the caster is ever moved.
//!
//! No allocation: one [`Squad`] and at most one ram an avatar, in arrays made with the pool.

use rb_sim_content::combat::{Behavior, PetPool, ResourceRule, SkillDef, Targeting};
use rb_sim_content::ids::{ParamId, PetId, SkillId};
use rb_sim_math::{len2, sqrt};

use super::{
    ASSIST, CORPSE_TIME, GUARD, PET_SLOTS, POINT_SECONDS, POOL_PER_AVATAR, PetOrder, PetSave,
    PetState, PetTarget, Pets, RosterEntry,
};
use crate::StateHasher;
use crate::rpg::build::CompiledParams;
use crate::rpg::stats::StatId;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::behaviors::{self, MonsterSet};
use crate::zone::systems::movement::{AVATAR_RADIUS, yaw_from_dir};
use crate::zone::systems::skills::{self, Aim, CastCtx};
use crate::zone::systems::vendors::OpResult;
use crate::zone::systems::{combat, minions, monster_ref_live, pvp, riders, status};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld, pack_sign};

/// A `command` of this `order` sends the first companion down a lane.
const RAM_ORDER: f32 = 3.0;
/// A `command` of this `order` fans the pack out, or closes it in again.
const FAN_ORDER: f32 = 4.0;
/// A ram's lane, half width and speed, without `length`, `width` or `speed`.
const RAM_LENGTH: f32 = 10.0;
const RAM_WIDTH: f32 = 1.0;
const RAM_SPEED: f32 = 20.0;
/// A ram that gets less than this share of its step on ran into a wall.
const BLOCKED: f32 = 0.25;
/// This near its great beast, an avatar is beside it (`When::BesideBeast`).
const BESIDE: f32 = 4.0;

/// How the pack stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Stance {
    /// No order given: the companions fight as they always did.
    #[default]
    Free = 0,
    /// Each takes a different foe near the owner and taunts it.
    Fan = 1,
    /// All on the Pointed foe: harder hits, nothing generated, and the resource drains.
    Close = 2,
}

/// One owner's companion orders.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Squad {
    pub stance: Stance,
    /// The companions the Sketch button draws; all empty: the kind of the skill cast.
    pub roster: [Option<PetId>; PET_SLOTS],
    /// Ticks until a companion may be drawn again: the pack is down, or the beast fell in its
    /// owner's place.
    pub gone: u32,
    /// The skill that gave the stance, which ends when it leaves the bar, and its parameters.
    skill: SkillId,
    params: CompiledParams,
    /// The fraction of the shared life bar.
    life: f32,
    /// Closed in: the foe they went for, and whether `chaseRadius` chose it.
    quarry: Option<MonsterRef>,
    chased: bool,
    /// Closed in, nothing drains before this tick (`chaseFree`).
    free_until: u64,
}

impl Squad {
    pub const NEW: Squad = Squad {
        stance: Stance::Free,
        roster: [None; PET_SLOTS],
        gone: 0,
        skill: SkillId(0),
        params: CompiledParams::new(),
        life: 1.0,
        quarry: None,
        chased: false,
        free_until: 0,
    };
}

/// A companion charging down its lane.
#[derive(Clone, Copy, Debug)]
struct Ram {
    /// Its pool slot and generation.
    pet: u16,
    generation: u16,
    dir: (f32, f32),
    /// Metres still to run.
    left: f32,
    hit: MonsterSet,
    /// Players already hit, by slot bit.
    hit_av: u128,
    /// `readySwap` has fired.
    readied: bool,
    ctx: CastCtx,
}

/// The orders of every avatar of a zone.
#[derive(Clone, Debug)]
pub(super) struct Orders {
    squads: Vec<Squad>,
    rams: Vec<Option<Ram>>,
}

impl Orders {
    pub(super) fn new(avatars: usize) -> Self {
        Self {
            squads: vec![Squad::NEW; avatars],
            rams: vec![None; avatars],
        }
    }
}

#[inline]
fn squad(w: &ZoneWorld, a: usize) -> &Squad {
    &w.pets.orders.squads[a]
}

#[inline]
fn squad_mut(w: &mut ZoneWorld, a: usize) -> &mut Squad {
    &mut w.pets.orders.squads[a]
}

/// Parameter `key` of the skill that gave avatar `a`'s stance.
#[inline]
fn stance_param(w: &ZoneWorld, a: usize, key: ParamId) -> f32 {
    squad(w, a).params.get(key).unwrap_or(0.0)
}

#[inline]
fn live_entry(w: &ZoneWorld, a: usize, i: usize) -> bool {
    w.pets.list[Pets::slot_of(a, i)].live()
}

/// The first live companion of the roster.
fn leader(w: &ZoneWorld, a: usize) -> Option<usize> {
    (0..PET_SLOTS)
        .map(|i| Pets::slot_of(a, i))
        .find(|&p| w.pets.list[p].live())
}

// ---------------------------------------------------------------------------------------------
// Lifecycle

/// A fresh avatar in slot `a`, or one that left.
pub(super) fn reset(w: &mut ZoneWorld, a: usize) {
    w.pets.orders.squads[a] = Squad::NEW;
    w.pets.orders.rams[a] = None;
}

/// Avatar `a` fell: the order is over, and the pack comes back whole.
pub(super) fn owner_fell(w: &mut ZoneWorld, a: usize) {
    tell_stance(w, a, Stance::Free);
    let s = squad_mut(w, a);
    s.stance = Stance::Free;
    s.life = 1.0;
    w.pets.orders.rams[a] = None;
}

/// What a save keeps: the roster of the button and the time nothing may be drawn.
pub(super) fn restore(w: &mut ZoneWorld, a: usize, save: &PetSave) {
    reset(w, a);
    let gone = skills::ticks(w, save.gone_s.max(0.0)) as u32;
    let life = save
        .roster
        .iter()
        .flatten()
        .find(|e| e.1 > 0.0)
        .map_or(1.0, |e| e.1.min(1.0));
    let s = squad_mut(w, a);
    s.roster = save.picks;
    s.gone = gone;
    s.life = life;
    w.avatars.dirty[a] = true;
}

pub(super) fn save(w: &ZoneWorld, a: usize, out: &mut PetSave) {
    let s = squad(w, a);
    out.picks = s.roster;
    out.gone_s = s.gone as f32 * w.dt;
}

/// One tick of avatar `a`'s orders, before the companions act.
pub(super) fn run(w: &mut ZoneWorld, a: usize) {
    let s = squad_mut(w, a);
    s.gone = s.gone.saturating_sub(1);
    let (stance, skill) = (s.stance, s.skill);
    if stance != Stance::Free && !w.avatars.sheet[a].bar.contains(&Some(skill)) {
        go(w, a, Stance::Free);
    } else if stance == Stance::Close {
        chase(w, a);
        drain(w, a);
    }
    if shared(w, a).is_some() {
        let (hp, max) = pool(w, a, None);
        if max > 0.0 {
            spread(w, a, hp / max);
        }
    }
    if great(w, a) {
        keep_one(w, a);
    }
}

/// Entry `i` of avatar `a` may not be drawn yet: it waits with the rest.
pub(super) fn held(w: &mut ZoneWorld, a: usize, i: usize) -> bool {
    let gone = squad(w, a).gone;
    if gone == 0 {
        return false;
    }
    let e = &mut w.pets.owners[a].roster[i];
    e.respawn = gone;
    e.restore_hp = 1.0;
    true
}

/// Whether avatar `a`'s companions may not be drawn now (`When::PetsGone`).
#[inline]
pub(crate) fn gone(w: &ZoneWorld, a: usize) -> bool {
    squad(w, a).gone > 0
}

pub(super) fn hash(h: &mut StateHasher, w: &ZoneWorld, a: usize) {
    let s = squad(w, a);
    if *s != Squad::NEW {
        h.u32(s.stance as u32);
        for k in s.roster {
            h.u32(k.map_or(u32::MAX, |k| u32::from(k.0)));
        }
        h.u32(s.gone);
        h.f32(s.life);
        h.u32(s.quarry.map_or(u32::MAX, |r| {
            u32::from(r.slot) | u32::from(r.generation) << 16
        }));
        h.u32(u32::from(s.chased));
        h.u64(s.free_until);
    }
    if let Some(r) = &w.pets.orders.rams[a] {
        h.u32(u32::from(r.pet));
        h.f32(r.left);
    }
}

// ---------------------------------------------------------------------------------------------
// The pack fanned out and closed in

/// Tells of avatar `a`'s pack taking `stance`, if that is a change.
fn tell_stance(w: &mut ZoneWorld, a: usize, stance: Stance) {
    if squad(w, a).stance == stance {
        return;
    }
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PackSign, a as u16, NONE)
            .at(mv.x, mv.z)
            .value(pack_sign::STANCE | (stance as u32) << 8),
    );
}

/// Gives avatar `a`'s pack `stance`: every companion looks for its foe again.
fn go(w: &mut ZoneWorld, a: usize, stance: Stance) {
    tell_stance(w, a, stance);
    let s = squad_mut(w, a);
    s.stance = stance;
    s.quarry = None;
    s.chased = false;
    s.free_until = 0;
    for i in 0..POOL_PER_AVATAR {
        let p = w.pets.owned_slot(a, i);
        let x = &mut w.pets.list[p];
        if x.live() && x.state != PetState::Charge {
            x.target = PetTarget::None;
            x.action = false;
        }
    }
}

/// What one tick closed in takes.
fn cost(w: &ZoneWorld, params: &CompiledParams) -> f32 {
    params.get(w.skills.keys.drain).unwrap_or(0.0).max(0.0) * w.dt
}

/// The toggle: out, or from out back in.
fn toggle(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = usize::from(ctx.owner);
    let to = if squad(w, a).stance == Stance::Fan {
        Stance::Close
    } else {
        Stance::Fan
    };
    let s = squad_mut(w, a);
    s.skill = ctx.skill;
    s.params = ctx.params;
    let o = &mut w.pets.owners[a];
    o.order = PetOrder::Attack;
    o.focus = None;
    go(w, a, to);
}

/// The caster Pointed a foe with a skill that calls the pack in (`callIn`): a fanned-out pack
/// closes once at least `least` is held, so that it has time out to build it.
pub(crate) fn call_in(w: &mut ZoneWorld, a: usize, least: f32) {
    let s = squad(w, a);
    match s.stance {
        Stance::Fan if w.avatars.life[a].resource >= cost(w, &s.params).max(least) => {
            go(w, a, Stance::Close);
        }
        // The foe is the caster's own choice again.
        Stance::Close => squad_mut(w, a).chased = false,
        _ => {}
    }
}

/// Closed in, the resource drains; without it the pack goes out again.
fn drain(w: &mut ZoneWorld, a: usize) {
    let s = squad(w, a);
    if w.tick < s.free_until {
        return;
    }
    let take = cost(w, &s.params);
    let have = w.avatars.life[a].resource;
    if have < take {
        go(w, a, Stance::Fan);
    } else {
        w.avatars.life[a].resource = have - take;
    }
}

/// `chaseRadius`: when the foe they closed in on dies, the nearest other one is Pointed and for
/// `chaseFree` nothing drains. The death of a foe chosen this way sets nothing off.
fn chase(w: &mut ZoneWorld, a: usize) {
    let s = squad(w, a);
    let (quarry, chased) = (s.quarry, s.chased);
    if let Some(q) = quarry.filter(|&q| fallen(w, q)) {
        let s = squad_mut(w, a);
        s.quarry = None;
        let radius = stance_param(w, a, w.skills.keys.chase_radius);
        if chased || radius <= 0.0 {
            return;
        }
        let free = stance_param(w, a, w.skills.keys.chase_free);
        let until = w.tick + skills::ticks(w, free);
        squad_mut(w, a).free_until = until;
        let at = w.monsters.pos[usize::from(q.slot)];
        let next = nearest_foe(w, a, (at.x, at.z), radius, &MonsterSet::EMPTY);
        if let Some(m) = next {
            super::point(w, a, m, free.max(POINT_SECONDS));
            let r = w.monster_ref(m as u16);
            let s = squad_mut(w, a);
            s.quarry = r;
            s.chased = true;
        }
        return;
    }
    let o = &w.pets.owners[a];
    let pointed = o
        .point
        .filter(|&r| o.point_t > 0.0 && monster_ref_live(w, r));
    if pointed.is_some() && pointed != quarry {
        let s = squad_mut(w, a);
        s.quarry = pointed;
        s.chased = false;
    }
}

/// The monster of `r` died and still lies there.
fn fallen(w: &ZoneWorld, r: MonsterRef) -> bool {
    let m = usize::from(r.slot);
    w.monsters.used[m] && w.monsters.generation[m] == r.generation && w.monsters.life[m].dead
}

/// The foe of avatar `a` nearest `(x, z)` within `r`, outside `skip`.
fn nearest_foe(
    w: &ZoneWorld,
    a: usize,
    (x, z): (f32, f32),
    r: f32,
    skip: &MonsterSet,
) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for m in 0..w.monsters.used.len() {
        let p = &w.monsters.pos[m];
        let d = len2(p.x - x, p.z - z);
        if d <= r * r
            && best.is_none_or(|(_, b)| d < b)
            && !skip.has(m)
            && skills::foe(w, a as u16, m)
        {
            best = Some((m, d));
        }
    }
    best.map(|(m, _)| m)
}

/// How many other companions of avatar `a` than `p` (with `before`, only those ahead of it in
/// the pool) fight monster `r`.
fn holders(w: &ZoneWorld, a: usize, p: usize, r: MonsterRef, before: bool) -> u32 {
    let mut n = 0;
    for i in 0..POOL_PER_AVATAR {
        let q = w.pets.owned_slot(a, i);
        if q == p {
            if before {
                break;
            }
            continue;
        }
        let x = &w.pets.list[q];
        n += u32::from(x.live() && x.target == PetTarget::Monster(r));
    }
    n
}

/// Monster `m` is Taunted by another companion of avatar `a` than `p`.
fn netted(w: &ZoneWorld, a: usize, p: usize, m: usize) -> bool {
    w.monsters.statuses[m]
        .get(w.keys.s.taunted)
        .is_some_and(|s| s.src == Some(a as u16) && s.potency >= 1.0 && s.potency as usize != p + 1)
}

/// Fanned out: the foe of companion `p` of avatar `a`. It keeps its own while no companion ahead
/// of it holds it, else takes the one nearest the owner that nobody holds and Taunts it. With
/// fewer foes than companions they double up.
pub(super) fn fan_target(w: &mut ZoneWorld, a: usize, p: usize) -> Option<MonsterRef> {
    if squad(w, a).stance != Stance::Fan || w.pets.is_companion(p) {
        return None;
    }
    let mut reach = squad(w, a)
        .params
        .get(w.skills.keys.radius)
        .unwrap_or(ASSIST);
    if w.pets.owners[a].order == PetOrder::Guard {
        reach = reach.min(GUARD);
    }
    let mv = w.avatars.mv[a];
    let within = |w: &ZoneWorld, m: usize| {
        let q = &w.monsters.pos[m];
        len2(q.x - mv.x, q.z - mv.z) <= reach * reach
    };
    let own = match w.pets.list[p].target {
        PetTarget::Monster(r) if super::monster_ok(w, a, r) && within(w, usize::from(r.slot)) => {
            Some(r)
        }
        _ => None,
    };
    if let Some(r) = own
        && holders(w, a, p, r, true) == 0
    {
        return Some(r);
    }
    // `(who holds it, how far from the owner)`, the least first.
    let mut best: Option<(u32, f32, MonsterRef)> = None;
    for m in 0..w.monsters.used.len() {
        let q = &w.monsters.pos[m];
        let d = len2(q.x - mv.x, q.z - mv.z);
        if d > reach * reach {
            continue;
        }
        let Some(r) = w
            .monster_ref(m as u16)
            .filter(|&r| super::monster_ok(w, a, r))
        else {
            continue;
        };
        let n = holders(w, a, p, r, false) + u32::from(netted(w, a, p, m));
        if best.is_none_or(|(bn, bd, _)| (n, d) < (bn, bd)) {
            best = Some((n, d, r));
        }
    }
    match best {
        Some((0, _, r)) => {
            take(w, a, p, usize::from(r.slot));
            Some(r)
        }
        Some((_, _, r)) => own.or(Some(r)),
        None => own,
    }
}

/// Companion `p` takes monster `m`: it Taunts it, and with `fanFoes` more of those within
/// `fanRadius` of it, the nearest first.
fn take(w: &mut ZoneWorld, a: usize, p: usize, m: usize) {
    let seconds = stance_param(w, a, w.keys.p.taunt);
    if seconds <= 0.0 {
        return;
    }
    status::taunt(w, m, a as u16, Some(p), seconds);
    let foes = stance_param(w, a, w.skills.keys.fan_foes).round() as u32;
    let radius = stance_param(w, a, w.skills.keys.fan_radius);
    let at = w.monsters.pos[m];
    let mut done = MonsterSet::EMPTY;
    done.insert(m);
    for _ in 1..foes {
        let Some(n) = nearest_foe(w, a, (at.x, at.z), radius, &done) else {
            break;
        };
        done.insert(n);
        status::taunt(w, n, a as u16, Some(p), seconds);
    }
}

/// What avatar `a`'s stance multiplies a companion's hit by.
pub(super) fn hit_mul(w: &ZoneWorld, a: usize) -> f32 {
    match squad(w, a).stance {
        Stance::Free => 1.0,
        Stance::Fan => (1.0 - stance_param(w, a, w.skills.keys.fan_less)).max(0.0),
        Stance::Close => 1.0 + stance_param(w, a, w.skills.keys.close_more),
    }
}

// ---------------------------------------------------------------------------------------------
// Tandem and what generates

/// The `on_tandem` rule of avatar `a`.
fn tandem_rule(w: &ZoneWorld, a: usize) -> Option<f32> {
    let sheet = &w.avatars.sheet[a];
    w.db.resource_rules(sheet.class_id, sheet.branches.main)
        .iter()
        .find_map(|r| match *r {
            ResourceRule::OnTandem { amount } => Some(amount),
            _ => None,
        })
}

/// Whether casts, hits and companions generate resource for avatar `a`: not with the pack closed
/// in, and not under `on_tandem`.
pub(crate) fn generates(w: &ZoneWorld, a: usize) -> bool {
    squad(w, a).stance != Stance::Close && tandem_rule(w, a).is_none()
}

/// A hit on monster `m` by avatar `a`, or with `by_pet` by a companion. Where the other side hit
/// it just before, that is a Tandem blow: it pays `on_tandem`. Returns the weapon share of the
/// extra strike to land (`tandem`), 0 for none.
pub(crate) fn tandem(w: &mut ZoneWorld, a: usize, m: usize, by_pet: bool) -> f32 {
    let share = super::owner_stat(w, a, StatId::Tandem);
    if (share <= 0.0 && tandem_rule(w, a).is_none()) || !super::tandem_mark(w, a, m, by_pet) {
        return 0.0;
    }
    tell_tandem(w, a, m);
    pay_tandem(w, a)
}

/// A Tandem blow of avatar `a` and a companion lands on monster `m`: told before its damage.
pub(crate) fn tell_tandem(w: &mut ZoneWorld, a: usize, m: usize) {
    sign(w, a, m as u16, m, pack_sign::TANDEM, 0.0);
}

/// A `PackSign` of avatar `a` at monster `m`.
fn sign(w: &mut ZoneWorld, a: usize, other: u16, m: usize, value: u32, seconds: f32) {
    let p = w.monsters.pos[m];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PackSign, a as u16, other)
            .at(p.x, p.z)
            .ab(seconds, 0.0)
            .value(value),
    );
}

fn pay_tandem(w: &mut ZoneWorld, a: usize) -> f32 {
    if let Some(amount) = tandem_rule(w, a) {
        // What `generates` shuts is every other gain, so this one is not asked.
        let gain = amount * w.avatars.build[a].derived.gen_mul;
        combat::gain(w, a, gain, false);
    }
    super::owner_stat(w, a, StatId::Tandem)
}

/// Forgets the hits on monster `m` that wait for the other side.
fn forget_marks(w: &mut ZoneWorld, a: usize, m: usize) {
    let Some(r) = w.monster_ref(m as u16) else {
        return;
    };
    let o = &mut w.pets.owners[a];
    for x in o.own_marks.iter_mut().chain(&mut o.pet_marks) {
        if x.foe == Some(r) {
            *x = Default::default();
        }
    }
}

// ---------------------------------------------------------------------------------------------
// One life bar

/// The seconds a pack of one life bar stays down, if avatar `a`'s is one.
fn shared(w: &ZoneWorld, a: usize) -> Option<f32> {
    let v = super::owner_stat(w, a, StatId::SharedLife);
    (v > 0.0).then_some(v)
}

/// Life and its maximum over the live companions of the roster, without `skip`.
fn pool(w: &ZoneWorld, a: usize, skip: Option<usize>) -> (f32, f32) {
    let mut sum = (0.0, 0.0);
    for i in 0..PET_SLOTS {
        let p = Pets::slot_of(a, i);
        let x = &w.pets.list[p];
        if x.live() && Some(p) != skip {
            sum = (sum.0 + x.hp, sum.1 + x.max_hp);
        }
    }
    sum
}

/// Every live companion of the roster stands at `fraction` of the one bar.
fn spread(w: &mut ZoneWorld, a: usize, fraction: f32) {
    let f = fraction.clamp(0.0, 1.0);
    squad_mut(w, a).life = f;
    for i in 0..PET_SLOTS {
        let x = &mut w.pets.list[Pets::slot_of(a, i)];
        if x.live() {
            x.hp = x.max_hp * f;
        }
    }
}

/// Pool slot `p` holds a companion of a roster (not a soldier, not the story companion).
#[inline]
fn of_roster(w: &ZoneWorld, p: usize) -> bool {
    p < w.pets.owners.len() * PET_SLOTS
}

/// `amount` of a blow on companion `p` whose roster shares one life bar: it comes off the bar,
/// once for each companion the blow reached, and at zero all of them fall together. False when
/// `p` shares no bar.
pub(super) fn shared_hurt(w: &mut ZoneWorld, p: usize, amount: f32) -> bool {
    if !of_roster(w, p) {
        return false;
    }
    let a = usize::from(w.pets.list[p].owner);
    let Some(seconds) = shared(w, a) else {
        return false;
    };
    let (hp, max) = pool(w, a, None);
    let left = hp - amount;
    if left > 1.0e-3 {
        spread(w, a, left / max);
    } else {
        pool_falls(w, a, seconds);
    }
    true
}

/// The bar is empty: every companion of the roster falls, and none comes back for `seconds`.
fn pool_falls(w: &mut ZoneWorld, a: usize, seconds: f32) {
    away(w, a, seconds);
    for i in 0..PET_SLOTS {
        super::fall(w, Pets::slot_of(a, i), true);
    }
    let ticks = (skills::ticks(w, seconds) as u32).max(1);
    for e in &mut w.pets.owners[a].roster {
        if e.kind.is_some() && e.town == 0 {
            e.respawn = ticks;
            e.restore_hp = 1.0;
        }
    }
}

/// Nothing is drawn for `seconds` past the corpse, and what is drawn then is whole.
fn away(w: &mut ZoneWorld, a: usize, seconds: f32) {
    let ticks = (skills::ticks(w, seconds + CORPSE_TIME) as u32).max(1);
    tell_stance(w, a, Stance::Free);
    let s = squad_mut(w, a);
    s.gone = ticks;
    s.life = 1.0;
    s.stance = Stance::Free;
    // `When::PetsGone` is read at the next compile.
    w.avatars.dirty[a] = true;
}

/// A companion was just drawn into `p`: one of a shared bar joins at the bar's fraction, so a
/// sketch never fills it.
pub(super) fn joined(w: &mut ZoneWorld, p: usize) {
    if !of_roster(w, p) {
        return;
    }
    let a = usize::from(w.pets.list[p].owner);
    if shared(w, a).is_none() {
        return;
    }
    let (hp, max) = pool(w, a, Some(p));
    let f = if max > 0.0 {
        hp / max
    } else {
        squad(w, a).life
    };
    let x = &mut w.pets.list[p];
    x.hp = (x.max_hp * f).max(1.0);
}

// ---------------------------------------------------------------------------------------------
// The great beast

/// Avatar `a`'s roster is one great beast.
#[inline]
pub(super) fn great(w: &ZoneWorld, a: usize) -> bool {
    super::owner_stat(w, a, StatId::GreatBeast) > 0.0
}

/// Whether avatar `a` stands within [`BESIDE`] of its great beast (`When::BesideBeast`).
pub(crate) fn beside_beast(w: &ZoneWorld, a: usize) -> bool {
    great(w, a)
        && leader(w, a).is_some_and(|p| {
            let (x, mv) = (&w.pets.list[p], &w.avatars.mv[a]);
            len2(x.x - mv.x, x.z - mv.z) <= BESIDE * BESIDE
        })
}

/// Avatar `a` may have a companion of `kind`: any, or with a great beast one whose summon skill
/// has `greatSize`.
fn fits(w: &ZoneWorld, a: usize, kind: PetId) -> bool {
    !great(w, a) || super::kind_param(w, a, kind, w.skills.keys.great_size) > 0.0
}

/// What multiplies the body of a companion of `kind`: a great beast is `greatSize` wider.
pub(super) fn bulk(w: &ZoneWorld, a: usize, kind: PetId) -> f32 {
    if great(w, a) {
        1.0 + super::kind_param(w, a, kind, w.skills.keys.great_size).max(0.0)
    } else {
        1.0
    }
}

/// A great beast fills the roster: one entry stays, of a kind that may be it.
fn keep_one(w: &mut ZoneWorld, a: usize) {
    let may = |w: &ZoneWorld, i: usize| {
        w.pets.owners[a].roster[i]
            .kind
            .is_some_and(|k| fits(w, a, k))
    };
    let keep = (0..PET_SLOTS)
        .find(|&i| may(w, i) && live_entry(w, a, i))
        .or_else(|| (0..PET_SLOTS).find(|&i| may(w, i)));
    for i in 0..PET_SLOTS {
        if Some(i) != keep && w.pets.owners[a].roster[i].kind.is_some() {
            let_go(w, a, i);
        }
    }
}

fn let_go(w: &mut ZoneWorld, a: usize, i: usize) {
    super::despawn(w, Pets::slot_of(a, i));
    w.pets.owners[a].roster[i] = RosterEntry::EMPTY;
}

/// How many of `count` companions of `kind` avatar `a` may summon: a great beast is one, and
/// takes the place of all others.
pub(super) fn make_room(w: &mut ZoneWorld, a: usize, kind: PetId, count: u32) -> u32 {
    if !great(w, a) {
        return count;
    }
    if !fits(w, a, kind) {
        return 0;
    }
    for i in 0..PET_SLOTS {
        if w.pets.owners[a].roster[i].kind.is_some_and(|k| k != kind) {
            let_go(w, a, i);
        }
    }
    count.min(1)
}

/// `beastInstead`: a blow would kill avatar `a`. Its first companion falls in its place and none
/// is drawn for that long. False when there is none to take it.
pub(crate) fn takes_blow(w: &mut ZoneWorld, a: usize) -> bool {
    let seconds = super::owner_stat(w, a, StatId::BeastInstead);
    if seconds <= 0.0 {
        return false;
    }
    let Some(p) = leader(w, a) else {
        return false;
    };
    away(w, a, seconds);
    let pet = w.pets.list[p];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PackSign, a as u16, p as u16)
            .at(pet.x, pet.z)
            .value(pack_sign::INSTEAD),
    );
    super::fall(w, p, true);
    let ticks = (skills::ticks(w, seconds) as u32).max(1);
    if let Some(e) = w.pets.owners[a].roster.get_mut(p - Pets::slot_of(a, 0)) {
        e.respawn = ticks;
        e.restore_hp = 1.0;
    }
    true
}

// ---------------------------------------------------------------------------------------------
// The commands and the ram

/// A `command` of an order of this module. False for the others.
pub(crate) fn command(w: &mut ZoneWorld, ctx: &CastCtx) -> bool {
    let order = ctx.val(w.skills.keys.order);
    if order == FAN_ORDER {
        toggle(w, ctx);
    } else if order == RAM_ORDER {
        ram(w, ctx);
    } else {
        return false;
    }
    true
}

/// A cast that would do nothing, and so is not cast: a summon while nothing may be drawn or of no
/// kind a great beast can be, a ram without a companion or (on a skill that targets a foe) one in
/// range, closing in with nothing to drain.
pub(crate) fn refused(
    w: &ZoneWorld,
    a: usize,
    def: &SkillDef,
    params: &CompiledParams,
    aim: &Aim,
) -> bool {
    match def.behavior {
        Behavior::Summon => {
            let Some(kind) = def.pet.filter(|k| {
                w.db.pets
                    .get(k.index())
                    .is_some_and(|d| d.pool == PetPool::Pet)
            }) else {
                return false;
            };
            let button = params.get(w.skills.keys.sketch_button).unwrap_or(0.0) > 0.0;
            gone(w, a) || (!fits(w, a, kind) && !(button && drawable(w, a).1 > 0))
        }
        Behavior::Command => {
            let order = params.get(w.skills.keys.order).unwrap_or(0.0);
            if order == FAN_ORDER {
                let s = squad(w, a);
                s.stance == Stance::Fan && w.avatars.life[a].resource < cost(w, params)
            } else if order == RAM_ORDER {
                let reached = aim.target.is_some_and(|t| {
                    let m = usize::from(t.slot);
                    super::monster_ok(w, a, t) && {
                        let q = &w.monsters.pos[m];
                        let reach = def.range + w.monsters.info[m].radius + 1.0;
                        super::near_owner(w, a, q.x, q.z, reach)
                    }
                });
                leader(w, a).is_none() || (def.targeting == Targeting::Enemy && !reached)
            } else {
                false
            }
        }
        _ => false,
    }
}

/// The first companion charges a lane of `length` from where it stands, at the target or else
/// along the aim.
fn ram(w: &mut ZoneWorld, ctx: &CastCtx) {
    let a = usize::from(ctx.owner);
    let Some(p) = leader(w, a) else {
        return;
    };
    let pet = w.pets.list[p];
    let target = ctx.aim.target.filter(|&t| super::monster_ok(w, a, t));
    let (x, z) = target.map_or((ctx.aim.x, ctx.aim.z), |t| {
        let q = &w.monsters.pos[usize::from(t.slot)];
        (q.x, q.z)
    });
    let (dx, dz) = (x - pet.x, z - pet.z);
    let d = sqrt(len2(dx, dz));
    let dir = if d > 1.0e-3 {
        (dx / d, dz / d)
    } else {
        (ctx.aim.dir_x, ctx.aim.dir_z)
    };
    w.pets.orders.rams[a] = Some(Ram {
        pet: p as u16,
        generation: pet.generation,
        dir,
        left: ctx.or(w.skills.keys.length, RAM_LENGTH),
        hit: MonsterSet::EMPTY,
        hit_av: 0,
        readied: false,
        ctx: *ctx,
    });
    let q = &mut w.pets.list[p];
    q.state = PetState::Charge;
    q.target = target.map_or(PetTarget::None, PetTarget::Monster);
    q.action = false;
    q.yaw = yaw_from_dir(dir.0, dir.1);
}

/// One tick of companion `p`'s ram: it runs, hits each foe in its lane once with `petStrike` of
/// its hit, and knocks down (`stun`) what can be knocked back. With `stopFirst` it stops at the
/// first, the caster leaps to its side and a monster takes a Tandem blow. False when `p` charges
/// nowhere.
pub(super) fn charge(w: &mut ZoneWorld, a: usize, p: usize) -> bool {
    let pet = w.pets.list[p];
    // Looked at by reference: only the charging companion copies the ram out.
    let own = w.pets.orders.rams[a]
        .as_ref()
        .filter(|r| usize::from(r.pet) == p && r.generation == pet.generation);
    let Some(mut r) = own.copied() else {
        if pet.state == PetState::Charge {
            w.pets.list[p].state = PetState::Follow;
        }
        return false;
    };
    let k = w.skills.keys;
    let ctx = r.ctx;
    let step = (ctx.or(k.speed, RAM_SPEED) * w.dt).min(r.left).max(0.0);
    let from = (pet.x, pet.z);
    let to = w.terrain.move_circle(
        pet.x,
        pet.z,
        r.dir.0 * step,
        r.dir.1 * step,
        pet.radius.min(AVATAR_RADIUS),
    );
    let width = ctx.or(k.width, RAM_WIDTH);
    let first = ctx.val(k.stop_first) > 0.0;
    let q = &mut w.pets.list[p];
    (q.x, q.z) = to;
    q.idle = 0.0;
    let along = |x: f32, z: f32| (x - from.0) * r.dir.0 + (z - from.1) * r.dir.1;
    let in_lane = |x: f32, z: f32, radius: f32| {
        let reach = width + radius;
        behaviors::segment_distance2(from, to, (x, z)) < reach * reach
    };
    // With `stopFirst`, the one nearest the start: a monster's slot, or a player's past them.
    let monsters = w.monsters.used.len();
    let mut stop: Option<(f32, usize)> = None;
    let mut struck = false;
    for m in 0..monsters {
        let q = w.monsters.pos[m];
        if r.hit.has(m) || !in_lane(q.x, q.z, w.monsters.info[m].radius) {
            continue;
        }
        if !skills::foe(w, a as u16, m) {
            continue;
        }
        if first {
            let at = along(q.x, q.z);
            if stop.is_none_or(|(b, _)| at < b) {
                stop = Some((at, m));
            }
        } else {
            r.hit.insert(m);
            struck = true;
            gore(w, a, p, m, &ctx);
        }
    }
    for b in 0..w.avatars.used.len().min(128) {
        let q = w.avatars.mv[b];
        if r.hit_av & (1 << b) != 0
            || b == a
            || !w.avatars.used[b]
            || w.avatars.life[b].dead
            || !in_lane(q.x, q.z, q.radius)
            || !pvp::can_damage(w, a, b)
        {
            continue;
        }
        if first {
            let at = along(q.x, q.z);
            if stop.is_none_or(|(d, _)| at < d) {
                stop = Some((at, monsters + b));
            }
        } else {
            r.hit_av |= 1 << b;
            struck = true;
            trample(w, a, p, b, &ctx);
        }
    }
    if let Some((_, who)) = stop {
        stop_at(w, a, p, who, from, r.dir, &ctx);
        struck = true;
    }
    if struck && !r.readied && ctx.val(k.ready_swap) > 0.0 {
        r.readied = true;
        ready_swaps(w, a);
    }
    r.left -= step;
    let moved = sqrt(len2(to.0 - from.0, to.1 - from.1));
    if stop.is_some() || r.left <= 1.0e-3 || moved < step * BLOCKED {
        w.pets.orders.rams[a] = None;
        w.pets.list[p].state = PetState::Chase;
    } else {
        w.pets.orders.rams[a] = Some(r);
    }
    true
}

/// The ram's blow on monster `m`, and the knock-down.
fn gore(w: &mut ZoneWorld, a: usize, p: usize, m: usize, ctx: &CastCtx) {
    let kind = w.pets.list[p].kind;
    let (Some(d), Some(n)) = (super::def(w, kind), super::numbers(w, a, p, kind)) else {
        return;
    };
    let coef = ctx.or(w.skills.keys.pet_strike, 1.0);
    super::strike_monster(w, p, a, m, &n, d.element, coef);
    let down = ctx.val(w.keys.p.stun);
    if down > 0.0 && !w.monsters.life[m].dead && !behaviors::rooted(w, m) {
        let id = w.keys.s.stun;
        status::apply_monster(w, m, id, down, 0.0, 1, Some(a as u16));
    }
}

/// The ram's blow on player `b`: a companion's hit, and for a skill with `players` the
/// knock-down under the caps.
fn trample(w: &mut ZoneWorld, a: usize, p: usize, b: usize, ctx: &CastCtx) {
    let pet = w.pets.list[p];
    let (Some(d), Some(n)) = (super::def(w, pet.kind), super::numbers(w, a, p, pet.kind)) else {
        return;
    };
    let Some(skill) = w.db.skills.get(ctx.skill.index()) else {
        return;
    };
    let coef = ctx.or(w.skills.keys.pet_strike, 1.0);
    let base = minions::base(w, a, n.damage * coef, n.weapon) * w.db.pvp.pet * hit_mul(w, a);
    let cap = riders::blow_max(w, b, skill);
    let hp_frac = pet.hp / pet.max_hp.max(1.0);
    let landed = pvp::pet_hit_avatar(w, a, b, base, d.element, pet.x, pet.z, hp_frac, cap);
    if landed && riders::on(w, ctx) {
        let (id, down) = (w.keys.s.stun, ctx.val(w.keys.p.stun));
        riders::afflict(w, a, b, id, down, 0.0, 1);
    }
}

/// `stopFirst`: the ram ends at `who` (a monster's slot, or a player's past them).
fn stop_at(
    w: &mut ZoneWorld,
    a: usize,
    p: usize,
    who: usize,
    from: (f32, f32),
    dir: (f32, f32),
    ctx: &CastCtx,
) {
    let monsters = w.monsters.used.len();
    let (x, z, radius) = if who < monsters {
        let q = &w.monsters.pos[who];
        (q.x, q.z, w.monsters.info[who].radius)
    } else {
        let q = &w.avatars.mv[who - monsters];
        (q.x, q.z, q.radius)
    };
    let pet = w.pets.list[p];
    let along = ((x - from.0) * dir.0 + (z - from.1) * dir.1 - radius - pet.radius).max(0.0);
    let at = w.terrain.move_circle(
        from.0,
        from.1,
        dir.0 * along,
        dir.1 * along,
        pet.radius.min(AVATAR_RADIUS),
    );
    let q = &mut w.pets.list[p];
    (q.x, q.z) = at;
    if who < monsters {
        // The blow is one Tandem blow by itself, whatever was hit just before.
        forget_marks(w, a, who);
        gore(w, a, p, who, ctx);
        forget_marks(w, a, who);
        tell_tandem(w, a, who);
        let share = pay_tandem(w, a);
        if share > 0.0 {
            combat::tandem_strike(w, a, who, share);
        }
    } else {
        trample(w, a, p, who - monsters, ctx);
    }
    // The caster goes along of its own cast, unless it cannot walk.
    if !w.avatars.life[a].dead && !status::pinned(&w.avatars.statuses[a], &w.keys) {
        behaviors::leap_beside(w, a, x, z, radius + behaviors::POUNCE_GAP);
    }
}

/// `readySwap`: the caster's `swap` skills are ready.
fn ready_swaps(w: &mut ZoneWorld, a: usize) {
    for i in 0..w.avatars.build[a].skills().len() {
        let s = w.avatars.build[a].skills()[i];
        if w.db
            .skills
            .get(s.skill.index())
            .is_some_and(|d| d.behavior == Behavior::Swap)
        {
            skills::ready(w, a, s.skill, &s.params);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The Sketch button

/// The companions the button draws for avatar `a`, in order, and how many: of the roster those
/// whose summon skill is learned, that the kind's cap, the great beast and the second branch's
/// slots let through, as many as there are entries.
fn drawable(w: &ZoneWorld, a: usize) -> ([PetId; PET_SLOTS], usize) {
    let mut out = [PetId(0); PET_SLOTS];
    let mut n = 0;
    let open = if great(w, a) { 1 } else { super::slots(w, a) };
    let sheet = &w.avatars.sheet[a];
    let mut lent = sheet
        .bar
        .iter()
        .flatten()
        .filter(|&&s| sheet.branches.lends(w.db, s))
        .count();
    let mut counted = [None; PET_SLOTS];
    for kind in squad(w, a).roster.into_iter().flatten() {
        if n >= open {
            break;
        }
        let Some(skill) = w.pets.summon_of.get(kind.index()).copied().flatten() else {
            continue;
        };
        let cap = super::def(w, kind).map_or(0, |d| usize::from(d.cap));
        if w.avatars.build[a].skill(skill).is_none()
            || !fits(w, a, kind)
            || out[..n].iter().filter(|&&k| k == kind).count() >= cap
        {
            continue;
        }
        if sheet.branches.lends(w.db, skill)
            && !sheet.bar.contains(&Some(skill))
            && !counted.contains(&Some(skill))
        {
            if lent >= usize::from(w.db.progression.branches.second_slots) {
                continue;
            }
            lent += 1;
            counted[n] = Some(skill);
        }
        out[n] = kind;
        n += 1;
    }
    (out, n)
}

/// A cast of a `summon` with `sketchButton`: the roster is drawn. Companions of its kinds stay
/// where they are and the rest are let go; those that are down or missing are sketched, and with
/// none to sketch the weakest is sketched again. False when the roster draws nothing, so the
/// skill summons its own kind.
pub(crate) fn sketch_roster(w: &mut ZoneWorld, ctx: &CastCtx) -> bool {
    if ctx.val(w.skills.keys.sketch_button) <= 0.0 {
        return false;
    }
    let a = usize::from(ctx.owner);
    let (want, n) = drawable(w, a);
    if n == 0 {
        return false;
    }
    let open = super::slots(w, a);
    let mut used = [false; PET_SLOTS];
    let mut placed = [false; PET_SLOTS];
    // A standing companion before a fallen one.
    for standing in [true, false] {
        for (i, &kind) in want[..n].iter().enumerate() {
            if placed[i] {
                continue;
            }
            let found = (0..open).find(|&j| {
                !used[j]
                    && w.pets.owners[a].roster[j].kind == Some(kind)
                    && live_entry(w, a, j) == standing
            });
            if let Some(j) = found {
                used[j] = true;
                placed[i] = true;
            }
        }
    }
    // An entry past the places waits on the bench: the button does not reach it.
    for (j, &used) in used.iter().enumerate().take(open) {
        if !used && w.pets.owners[a].roster[j].kind.is_some() {
            let_go(w, a, j);
        }
    }
    for (i, &kind) in want[..n].iter().enumerate() {
        if placed[i] {
            continue;
        }
        if let Some(j) = (0..open).find(|&j| !used[j]) {
            used[j] = true;
            w.pets.owners[a].roster[j].kind = Some(kind);
        }
    }
    let mut drawn = false;
    for (j, &used) in used.iter().enumerate() {
        if used && !live_entry(w, a, j) && w.pets.owners[a].roster[j].town == 0 {
            redraw(w, a, j);
            drawn = true;
        }
    }
    if !drawn {
        let weakest = (0..PET_SLOTS)
            .filter(|&j| used[j] && live_entry(w, a, j))
            .min_by(|&x, &y| {
                super::frac_of(w, Pets::slot_of(a, x))
                    .total_cmp(&super::frac_of(w, Pets::slot_of(a, y)))
            });
        if let Some(j) = weakest {
            redraw(w, a, j);
        }
    }
    true
}

/// Sketches entry `j` of avatar `a` anew.
fn redraw(w: &mut ZoneWorld, a: usize, j: usize) {
    super::despawn(w, Pets::slot_of(a, j));
    let kind = w.pets.owners[a].roster[j].kind;
    w.pets.owners[a].roster[j] = RosterEntry {
        kind,
        born: w.tick,
        ..RosterEntry::EMPTY
    };
    super::sketch(w, a, j);
}

/// Avatar `a` chooses the roster of its Sketch button (the skill panel).
pub(crate) fn set_roster(
    w: &mut ZoneWorld,
    a: usize,
    roster: [Option<PetId>; PET_SLOTS],
) -> OpResult {
    if super::slots(w, a) == 0 {
        return OpResult::Locked;
    }
    let sheet = &w.avatars.sheet[a];
    let mut lent = sheet
        .bar
        .iter()
        .flatten()
        .filter(|&&s| sheet.branches.lends(w.db, s))
        .count();
    for (i, kind) in roster.iter().enumerate() {
        let Some(kind) = *kind else {
            continue;
        };
        let (Some(d), Some(skill)) = (
            w.db.pets.get(kind.index()),
            w.pets.summon_of.get(kind.index()).copied().flatten(),
        ) else {
            return OpResult::NothingThere;
        };
        let same = roster.iter().filter(|&&k| k == Some(kind)).count();
        if w.avatars.build[a].skill(skill).is_none() || same > usize::from(d.cap) {
            return OpResult::Locked;
        }
        if sheet.branches.lends(w.db, skill)
            && !sheet.bar.contains(&Some(skill))
            && !roster[..i].contains(&Some(kind))
        {
            lent += 1;
            if lent > usize::from(w.db.progression.branches.second_slots) {
                return OpResult::SecondFull;
            }
        }
    }
    squad_mut(w, a).roster = roster;
    OpResult::Ok
}

#[cfg(test)]
impl Pets {
    /// A test changes avatar `a`'s orders in place.
    pub(crate) fn squad_for_test(&mut self, a: usize) -> &mut Squad {
        &mut self.orders.squads[a]
    }
}

impl ZoneWorld {
    /// Avatar `slot`'s companion orders.
    pub fn pet_squad(&self, slot: u16) -> Option<&Squad> {
        let a = usize::from(slot);
        (*self.avatars.used.get(a)?).then(|| &self.pets.orders.squads[a])
    }

    /// Avatar `slot`'s roster shares one life bar.
    pub fn pet_shares_life(&self, slot: u16) -> bool {
        let a = usize::from(slot);
        a < self.pets.owners.len() && shared(self, a).is_some()
    }

    /// Avatar `slot`'s roster is one great beast.
    pub fn pet_keeps_beast(&self, slot: u16) -> bool {
        let a = usize::from(slot);
        a < self.pets.owners.len() && great(self, a)
    }

    /// Companion pool slot `p` holds a great beast.
    pub fn pet_is_great(&self, p: usize) -> bool {
        of_roster(self, p)
            && self
                .pets
                .list
                .get(p)
                .is_some_and(|x| x.used && great(self, usize::from(x.owner)))
    }
}
