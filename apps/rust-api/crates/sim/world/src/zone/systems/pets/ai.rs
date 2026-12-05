use rb_sim_content::combat::{PetAttack, PetDef, PetPerk};
use rb_sim_content::common::Element;
use rb_sim_math::{len2, sin_cos, sqrt};

use crate::rpg::damage::{AttackerView, DefenderView, HitSpec, resolve_hit};
use crate::rpg::stats::{ElementResists, StatId};
use crate::zone::state::{AiState, MonsterRef, NONE};
use crate::zone::systems::movement::{AVATAR_RADIUS, damp_angle, yaw_from_dir};
use crate::zone::systems::specials::Sector;
use crate::zone::systems::{
    behaviors, combat, formations, minions, monster_ref_live, pvp, resource, riders, scrapers,
    skills, status, tether, vendors, zones,
};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld, event_flags, miss};

use super::*;

// ---------------------------------------------------------------------------------------------
// Damage

/// `PetHurt` from a monster (`src` its slot) or an avatar (`FROM_AVATAR`).
pub(in crate::zone::systems) fn hurt(
    w: &mut ZoneWorld,
    p: usize,
    amount: u32,
    src: u16,
    flags: u8,
    el: Element,
) {
    let pet = w.pets.list[p];
    if !pet.live() {
        return;
    }
    let mut amount = amount as f32;
    let x = &mut w.pets.list[p];
    let mut soak = 0.0;
    if x.barrier > 0.0 {
        soak = x.barrier.min(amount);
        x.barrier -= soak;
        amount -= soak;
    }
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetHurt, src, p as u16)
            .at(pet.x, pet.z)
            .value(amount as u32)
            .ab(combat::element_index(el), soak)
            .flags(flags),
    );
    if orders::shared_hurt(w, p, amount) {
        return;
    }
    let x = &mut w.pets.list[p];
    x.hp = (x.hp - amount).max(0.0);
    if x.hp <= 0.0 {
        fall(w, p, true);
    }
}

fn defender(w: &ZoneWorld, p: usize, distance: f32) -> DefenderView<'static> {
    let x = &w.pets.list[p];
    let level = w.avatars.sheet.get(x.owner as usize).map_or(1, |s| s.level);
    let armor = numbers(w, x.owner as usize, p, x.kind).map_or(0.0, |n| n.armor);
    let mut resist = ElementResists::default();
    if let Some(b) = w.avatars.build.get(x.owner as usize) {
        for &e in Element::ALL {
            resist.set(e, b.derived.resist.get(e) * RESIST_SHARE);
        }
    }
    DefenderView {
        level,
        armor,
        resist,
        taken: 1.0,
        dodge: 0.0,
        block: 0.0,
        statuses: &[],
        hp_frac: x.hp / x.max_hp.max(1.0),
        elite: false,
        is_player: false,
        distance,
    }
}

/// The monster basic attack on pet `p` (`maul` when its target is a companion).
pub(crate) fn maul(w: &mut ZoneWorld, m: usize, p: usize) {
    if p >= w.pets.list.len() || !w.pets.list[p].live() {
        return;
    }
    let s = combat::striker(w, m);
    let pet = w.pets.list[p];
    let range =
        w.db.monsters
            .get(w.monsters.info[m].def.index())
            .map_or(1.0, |d| d.range);
    let reach = range + w.monsters.info[m].radius + pet.radius + 0.4;
    let distance = sqrt(len2(pet.x - s.x, pet.z - s.z));
    if distance > reach || combat::blinded(w, m) {
        return;
    }
    let night = 1.0 + 0.2 * w.night;
    let roll = 0.85 + w.rng_combat.next_f32() * 0.3;
    let res = {
        let att = AttackerView {
            level: s.level,
            totals: None,
            main_mult: 1.0,
            crit_chance: 0.0,
            crit_mult: 1.0,
            hp_frac: s.hp_frac,
            is_player: false,
        };
        let dv = defender(w, p, distance);
        let spec = HitSpec::new(s.atk * night * roll, Element::Physical, &[], false);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    let (el, flags) = (Element::Physical, event_flags::FROM_MONSTER);
    let amount = tether::share_pet(w, p, res.amount, m as u16, el, flags);
    hurt(w, p, amount, m as u16, flags, el);
}

/// A companion monsters may hit: alive, its owner outside a safe area, and the monster (when it
/// is still alive) not another avatar's quest spawn.
pub(crate) fn fair(w: &ZoneWorld, p: usize, m: u16) -> bool {
    let Some(x) = w.pets.list.get(p).filter(|x| x.live()) else {
        return false;
    };
    let o = x.owner as usize;
    o < w.avatars.used.len()
        && !w.avatars.life[o].safe
        && (m == NONE
            || (usize::from(m) < w.monsters.used.len()
                && w.monsters.used[usize::from(m)]
                && crate::zone::systems::may_engage(w, usize::from(m), o)))
}

/// A monster hit on pet `p` from striker `s` (a special's area or charge, a cloud tick, a shot):
/// resolved against the companion's armor. True when it landed.
pub(crate) fn hurt_by_monster(
    w: &mut ZoneWorld,
    s: combat::Striker,
    p: usize,
    mult: f32,
    quiet: bool,
    el: Element,
) -> bool {
    if !fair(w, p, s.slot) {
        return false;
    }
    let pet = w.pets.list[p];
    let distance = sqrt(len2(pet.x - s.x, pet.z - s.z));
    let night = 1.0 + 0.2 * w.night;
    let roll = 0.85 + w.rng_combat.next_f32() * 0.3;
    let res = {
        let att = AttackerView {
            level: s.level,
            totals: None,
            main_mult: 1.0,
            crit_chance: 0.0,
            crit_mult: 1.0,
            hp_frac: s.hp_frac,
            is_player: false,
        };
        let dv = defender(w, p, distance);
        let spec = HitSpec::new(s.atk * mult * night * roll, el, &[], false);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    let mut flags = event_flags::FROM_MONSTER;
    if quiet {
        flags |= event_flags::QUIET;
    }
    // A cloud tick (`quiet`) is no blow to share.
    let amount = if quiet {
        res.amount
    } else {
        tether::share_pet(w, p, res.amount, s.slot, el, flags)
    };
    hurt(w, p, amount, s.slot, flags, el);
    true
}

/// Every companion monsters may hit within `r` of `(x, z)` (a special's area, a cloud tick).
#[allow(clippy::too_many_arguments)]
pub(crate) fn area_hit(
    w: &mut ZoneWorld,
    s: combat::Striker,
    x: f32,
    z: f32,
    r: f32,
    mult: f32,
    quiet: bool,
    el: Element,
    sector: Option<Sector>,
) {
    for p in 0..w.pets.list.len() {
        let pet = &w.pets.list[p];
        if !pet.live() {
            continue;
        }
        let reach = r + pet.radius;
        let (dx, dz) = (pet.x - x, pet.z - z);
        if len2(dx, dz) < reach * reach && sector.is_none_or(|c| c.holds(dx, dz)) {
            hurt_by_monster(w, s, p, mult, quiet, el);
        }
    }
}

/// The first companion monsters may hit within `r` of `(x, z)` (a charge, a shot), or `None`.
pub(crate) fn first_within(w: &ZoneWorld, x: f32, z: f32, r: f32, m: u16) -> Option<usize> {
    (0..w.pets.list.len()).find(|&p| {
        let pet = &w.pets.list[p];
        let reach = r + pet.radius;
        pet.live() && len2(pet.x - x, pet.z - z) < reach * reach && fair(w, p, m)
    })
}

/// One hit of avatar `a`'s skill on enemy companion `p` (PvP): damage only.
pub(crate) fn hit_by_avatar(w: &mut ZoneWorld, a: usize, p: usize, base: f32, el: Element) {
    let pet = w.pets.list[p];
    // A story companion takes no part in player fights, either way.
    if base <= 0.0
        || !pet.live()
        || w.pets.is_companion(p)
        || !pvp::can_damage(w, a, pet.owner as usize)
    {
        return;
    }
    let mv = w.avatars.mv[a];
    let distance = sqrt(len2(pet.x - mv.x, pet.z - mv.z));
    let res = {
        let b = &w.avatars.build[a];
        let att = AttackerView {
            level: w.avatars.sheet[a].level,
            totals: Some(&b.totals),
            main_mult: b.derived.main_mult,
            crit_chance: b.derived.crit_chance,
            crit_mult: b.derived.crit_mult,
            hp_frac: 1.0,
            is_player: true,
        };
        let dv = defender(w, p, distance);
        let base = base * scrapers::share(w, a, pet.owner as usize);
        let spec = HitSpec::new(base, el, &[], true);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    note_foe(w, pet.owner as usize, a as u16);
    let flags = event_flags::FROM_AVATAR;
    let amount = tether::share_pet(w, p, res.amount, a as u16, el, flags);
    hurt(w, p, amount, a as u16, flags, el);
}

/// Avatars `a` and `b` traded blows: each one's companions may answer the other.
pub(crate) fn note_foe(w: &mut ZoneWorld, a: usize, b: u16) {
    if let Some(o) = w.pets.owners.get_mut(a) {
        o.foe = b;
        o.foe_t = FOE_MEMORY;
    }
}

/// Pet `p` of owner `a` hits monster `m`: the shared minion hit ([`minions`]), with the owner's
/// totals, crit, Marked and a share of its weapon.
/// Returns the hit's base, for the cleave and the pierce.
pub(in crate::zone::systems) fn strike_monster(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    n: &PetNumbers,
    el: Element,
    mult: f32,
) -> f32 {
    let roll = 0.9 + w.rng_combat.next_f32() * 0.2;
    let base = minions::base(w, a, n.damage * roll, n.weapon) * mult;
    hit_monster(w, p, a, m, base, el, n.damage * 0.1, true);
    base
}

/// One minion hit of pet `p` of owner `a` on monster `m` with base `base`; a poison hit leaves
/// `poison` a second. With `threat`, the companion draws the monster's threat onto itself.
#[allow(clippy::too_many_arguments)]
pub(in crate::zone::systems) fn hit_monster(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    base: f32,
    el: Element,
    poison: f32,
    threat: bool,
) {
    let pet = w.pets.list[p];
    let mp = w.monsters.pos[m];
    let distance = sqrt(len2(mp.x - pet.x, mp.z - pet.z));
    let hp_frac = pet.hp / pet.max_hp.max(1.0);
    let keeper = !w.pets.is_companion(p);
    let on_point = keeper && pointed(w, a, m);
    let base = if on_point {
        base * (1.0 + POINTED_MORE)
    } else {
        base
    };
    let base = if keeper {
        base * orders::hit_mul(w, a)
    } else {
        base
    };
    let res = minions::hit_monster(w, a, m, base, el, hp_frac, distance);
    if threat {
        let taunt =
            def(w, pet.kind).map_or(1.0, |d| d.taunt) * pet.soldier.map_or(1.0, |s| s.threat);
        // The companion draws threat onto itself; the owner gets the credit (xp, loot, quests).
        let ai = &mut w.monsters.ai[m];
        let tag = p as u16 + 1;
        if ai.pet == tag {
            ai.pet_threat += res.amount as f32 * taunt;
        } else if res.amount as f32 * taunt >= ai.pet_threat {
            ai.pet = tag;
            ai.pet_gen = pet.generation;
            ai.pet_threat = res.amount as f32 * taunt;
        }
    }
    let mut flags = if res.crit { event_flags::CRIT } else { 0 };
    if !keeper {
        flags |= event_flags::BY_COMPANION;
    }
    combat::damage_monster(w, m, res.amount, Some(a as u16), el, flags);
    // `on_pet_hit` is for the companions a class keeps, not for the story companion.
    if res.amount > 0 && keeper {
        resource::pet_hit(w, a, if on_point { POINTED_RAPPORT } else { 0.0 });
    }
    if el == Element::Poison && !w.monsters.life[m].dead {
        let k = w.keys.s.poison;
        status::apply_monster(w, m, k, 3.0, poison, 1, Some(a as u16));
    }
    if let Some(s) = pet.soldier
        && s.slow > 0.0
        && !w.monsters.life[m].dead
    {
        let k = w.keys.s.slow;
        status::apply_monster(w, m, k, s.slow_dur, s.slow, 1, Some(a as u16));
    }
    if !keeper {
        return;
    }
    // Heavy Ink: its bite holds the foe on it.
    if pet.soldier.is_none_or(|s| s.source == DraftSource::Guest) && !w.monsters.life[m].dead {
        let t = kind_param(w, a, pet.kind, w.keys.p.taunt);
        if t > 0.0 {
            status::taunt(w, m, a as u16, Some(p), t);
        }
    }
    // Hamstring: while Sic's rush lasts, their hits slow.
    let r = w.pets.owners[a].rush;
    if r.slow > 0.0 && !w.monsters.life[m].dead {
        let k = w.keys.s.slow;
        status::apply_monster(w, m, k, r.slow_dur, r.slow, 1, Some(a as u16));
    }
    // Great Beast: a lone companion's hits Point too.
    if pet.soldier.is_none()
        && !w.monsters.life[m].dead
        && owner_stat(w, a, StatId::SoloPoint) > 0.0
        && live_count(w, a) <= 1
    {
        point(w, a, m, POINT_SECONDS);
    }
    // Bonded Hand: the owner and a companion on one foe at once.
    if res.amount > 0 && !w.monsters.life[m].dead {
        let share = orders::tandem(w, a, m, true);
        if share > 0.0 {
            combat::tandem_strike(w, a, m, share);
        }
    }
}

/// A cleaving bite (#203): up to [`CLEAVE_MAX`] other foes within [`CLEAVE_RADIUS`] of the
/// target at `(x, z)` take `share` of the bite's base.
#[allow(clippy::too_many_arguments)]
fn cleave(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    (x, z): (f32, f32),
    base: f32,
    share: f32,
    n: &PetNumbers,
    el: Element,
) {
    let mut left = CLEAVE_MAX;
    for o in 0..w.monsters.used.len() {
        if left == 0 {
            break;
        }
        if o != m && behaviors::near(w, a as u16, o, x, z, CLEAVE_RADIUS) {
            hit_monster(w, p, a, o, base * share, el, n.damage * 0.1 * share, true);
            left -= 1;
        }
    }
}

/// A piercing shot (#203): it flies on from the target at `(x, z)`, away from the companion,
/// for [`PIERCE_LENGTH`]; the nearest [`PIERCE_MAX`] other foes in its lane take `share` of
/// its base.
#[allow(clippy::too_many_arguments)]
fn pierce(
    w: &mut ZoneWorld,
    p: usize,
    a: usize,
    m: usize,
    (x, z): (f32, f32),
    base: f32,
    share: f32,
    n: &PetNumbers,
    el: Element,
) {
    let pet = w.pets.list[p];
    let (dx, dz) = (x - pet.x, z - pet.z);
    let len = sqrt(len2(dx, dz));
    if len <= 1e-4 {
        return;
    }
    let (ux, uz) = (dx / len, dz / len);
    // The nearest foes along the lane, by distance past the target.
    let mut lane = [(NONE as usize, f32::MAX); PIERCE_MAX];
    for o in 0..w.monsters.used.len() {
        if o == m || !skills::foe(w, a as u16, o) {
            continue;
        }
        let q = &w.monsters.pos[o];
        let (ox, oz) = (q.x - x, q.z - z);
        let along = ox * ux + oz * uz;
        let side = (ox * uz - oz * ux).abs();
        let r = w.monsters.info[o].radius;
        if along <= 0.0 || along > PIERCE_LENGTH + r || side > PIERCE_WIDTH + r {
            continue;
        }
        if let Some(i) = (0..PIERCE_MAX).find(|&i| along < lane[i].1) {
            for j in (i + 1..PIERCE_MAX).rev() {
                lane[j] = lane[j - 1];
            }
            lane[i] = (o, along);
        }
    }
    for (o, along) in lane {
        if along < f32::MAX && skills::foe(w, a as u16, o) {
            hit_monster(w, p, a, o, base * share, el, n.damage * 0.1 * share, true);
        }
    }
}

/// Pet `p` of owner `a` hits avatar `b` (PvP, only while `a` may hurt `b`).
fn strike_avatar(w: &mut ZoneWorld, p: usize, a: usize, b: usize, n: &PetNumbers, el: Element) {
    let pet = w.pets.list[p];
    if !pvp::can_damage(w, a, b) {
        return;
    }
    let base = minions::base(w, a, n.damage, n.weapon) * w.db.pvp.pet * orders::hit_mul(w, a);
    let hp_frac = pet.hp / pet.max_hp.max(1.0);
    // A roster companion of a class with branches; the story companion hits as ever.
    let cap = if w.pets.is_companion(p) {
        u32::MAX
    } else {
        riders::companion_max(w, a, b)
    };
    pvp::pet_hit_avatar(w, a, b, base, el, pet.x, pet.z, hp_frac, cap);
}

/// A `mend` companion heals the most hurt of its owner and its kin in reach, if any is hurt.
fn mend(w: &mut ZoneWorld, p: usize, a: usize, n: &PetNumbers, reach: f32) -> bool {
    let pet = w.pets.list[p];
    let heal = n.damage * MEND_MUL * w.avatars.build[a].derived.healing;
    let mut best: Option<(bool, usize, f32)> = None;
    let l = &w.avatars.life[a];
    let mv = &w.avatars.mv[a];
    if !l.dead && l.max_hp > 0.0 && len2(mv.x - pet.x, mv.z - pet.z) <= reach * reach {
        let f = l.hp / l.max_hp;
        if f < 0.9 {
            best = Some((true, a, f));
        }
    }
    let kin = (0..PET_SLOTS)
        .map(|i| Pets::slot_of(a, i))
        .chain([w.pets.companion_slot(a)]);
    for q in kin {
        let x = &w.pets.list[q];
        if !x.live() || len2(x.x - pet.x, x.z - pet.z) > reach * reach {
            continue;
        }
        let f = x.hp / x.max_hp.max(1.0);
        if f < 0.9 && best.is_none_or(|b| f < b.2) {
            best = Some((false, q, f));
        }
    }
    let Some((avatar, who, _)) = best else {
        return false;
    };
    // A shielding mend (#203): a barrier of `shield` times the heal as well.
    let shield = heal * perk(w, a, pet.kind, PetPerk::Shield);
    let (tx, tz) = if avatar {
        combat::heal_avatar(w, who, heal, true);
        let max_hp = w.avatars.life[who].max_hp;
        if shield > 0.0 && max_hp > 0.0 {
            combat::barrier_avatar(w, who, shield / max_hp, SHIELD_SECONDS);
        }
        (w.avatars.mv[who].x, w.avatars.mv[who].z)
    } else {
        let x = &mut w.pets.list[who];
        x.hp = (x.hp + heal).min(x.max_hp);
        if shield > 0.0 {
            x.barrier = x.barrier.max(shield);
            x.barrier_t = x.barrier_t.max(SHIELD_SECONDS);
        }
        (x.x, x.z)
    };
    w.events.push(
        ZoneEvent::new(ZoneEventKind::PetMend, p as u16, NONE)
            .at(tx, tz)
            .value(heal.round() as u32),
    );
    true
}

// ---------------------------------------------------------------------------------------------
// Targets

/// A monster pet `p` of owner `a` may fight: a live foe of the owner.
#[inline]
pub(in crate::zone::systems) fn monster_ok(w: &ZoneWorld, a: usize, t: MonsterRef) -> bool {
    monster_ref_live(w, t) && skills::foe(w, a as u16, t.slot as usize)
}

pub(in crate::zone::systems) fn near_owner(
    w: &ZoneWorld,
    a: usize,
    x: f32,
    z: f32,
    r: f32,
) -> bool {
    let mv = &w.avatars.mv[a];
    len2(mv.x - x, mv.z - z) <= r * r
}

/// Where target `t` stands and how wide it is, while it is still a valid target.
pub(in crate::zone::systems) fn target_pos(
    w: &ZoneWorld,
    a: usize,
    t: PetTarget,
) -> Option<(f32, f32, f32)> {
    match t {
        PetTarget::None => None,
        PetTarget::Monster(r) => monster_ok(w, a, r).then(|| {
            let p = &w.monsters.pos[r.slot as usize];
            (p.x, p.z, w.monsters.info[r.slot as usize].radius)
        }),
        PetTarget::Avatar(b) => {
            let o = &w.pets.owners[a];
            (o.foe == b && o.foe_t > 0.0 && pvp::can_damage(w, a, b as usize)).then(|| {
                let v = &w.avatars.mv[b as usize];
                (v.x, v.z, v.radius)
            })
        }
    }
}

/// A new target for pet `p` of owner `a`, by the order: the focus, the owner's target, the
/// owner's attacker, the pet's attacker, a PvP foe, then (attack order) a foe near the pet.
pub(in crate::zone::systems) fn pick(w: &ZoneWorld, a: usize, p: usize) -> PetTarget {
    let o = &w.pets.owners[a];
    let range = if o.order == PetOrder::Guard {
        GUARD
    } else {
        ASSIST
    };
    let ok = |t: MonsterRef| {
        monster_ok(w, a, t) && {
            let mp = &w.monsters.pos[t.slot as usize];
            near_owner(w, a, mp.x, mp.z, range)
        }
    };
    if let Some(t) = pointed_target(w, a, p) {
        return PetTarget::Monster(t);
    }
    if o.order == PetOrder::Attack {
        if let Some(t) = o.focus.filter(|&t| ok(t)) {
            return PetTarget::Monster(t);
        }
        if let Some(t) = w.avatars.act[a].target.filter(|&t| ok(t)) {
            return PetTarget::Monster(t);
        }
    }
    let att = w.pets.attacker[a];
    if att != NONE
        && let Some(t) = w.monster_ref(att).filter(|&t| ok(t))
    {
        return PetTarget::Monster(t);
    }
    // A monster already fighting this companion.
    let tag = p as u16 + 1;
    let pet = &w.pets.list[p];
    let mut best = None;
    let mut best_d = f32::MAX;
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        let mine = w.monsters.ai[m].pet == tag;
        let mp = &w.monsters.pos[m];
        let d = len2(mp.x - pet.x, mp.z - pet.z);
        let notice = o.order == PetOrder::Attack
            && d < NOTICE * NOTICE
            && w.monsters.ai[m].state != AiState::Idle;
        if (mine || notice)
            && d < best_d
            && let Some(t) = w.monster_ref(m as u16).filter(|&t| ok(t))
        {
            best = Some(t);
            best_d = d;
        }
    }
    if let Some(t) = best {
        return PetTarget::Monster(t);
    }
    if !w.pets.is_companion(p)
        && o.foe != NONE
        && o.foe_t > 0.0
        && pvp::can_damage(w, a, o.foe as usize)
    {
        let v = &w.avatars.mv[o.foe as usize];
        if near_owner(w, a, v.x, v.z, range) {
            return PetTarget::Avatar(o.foe);
        }
    }
    PetTarget::None
}

// ---------------------------------------------------------------------------------------------
// The tick

/// The nearest monster fighting each avatar (one pass over the monsters).
fn find_attackers(w: &mut ZoneWorld) {
    w.pets.attacker.fill(NONE);
    let n = w.pets.attacker.len();
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] || w.monsters.life[m].dead {
            continue;
        }
        let ai = &w.monsters.ai[m];
        let t = ai.target as usize;
        if ai.target == NONE
            || t >= n
            || !matches!(
                ai.state,
                AiState::Chase | AiState::Attack | AiState::Special
            )
        {
            continue;
        }
        let mp = &w.monsters.pos[m];
        let v = &w.avatars.mv[t];
        let d = len2(mp.x - v.x, mp.z - v.z);
        let cur = w.pets.attacker[t];
        let closer = cur == NONE || {
            let c = &w.monsters.pos[cur as usize];
            d < len2(c.x - v.x, c.z - v.z)
        };
        if closer {
            w.pets.attacker[t] = m as u16;
        }
    }
}

/// The companion system: orders, timers, roster upkeep, then every companion's AI.
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    find_attackers(w);
    for a in 0..w.pets.owners.len() {
        if !w.avatars.used[a] {
            continue;
        }
        if let Some(o) = w.pets.owners[a].wanted.take()
            && !w.avatars.life[a].dead
        {
            order(w, a, o, None);
        }
        let o = &mut w.pets.owners[a];
        for b in [&mut o.boost, &mut o.solo] {
            b.left -= dt;
            if b.left <= 0.0 {
                *b = PetBoost::default();
            }
        }
        o.rush.left -= dt;
        if o.rush.left <= 0.0 {
            o.rush = PetRush::default();
        }
        o.point_t = (o.point_t - dt).max(0.0);
        for x in o.own_marks.iter_mut().chain(&mut o.pet_marks) {
            x.left -= dt;
            if x.left <= 0.0 {
                *x = TandemMark::default();
            }
        }
        o.foe_t = (o.foe_t - dt).max(0.0);
        if o.foe_t <= 0.0 {
            o.foe = NONE;
        }
        if o.focus.is_some_and(|t| !monster_ref_live(w, t)) {
            w.pets.owners[a].focus = None;
        }
        let o = &w.pets.owners[a];
        if o.point
            .is_some_and(|t| o.point_t <= 0.0 || !monster_ref_live(w, t))
        {
            let o = &mut w.pets.owners[a];
            o.point = None;
            o.point_t = 0.0;
        }
        orders::run(w, a);
        upkeep(w, a);
        formations::tick_volley(w, a);
        for i in 0..POOL_PER_AVATAR {
            let p = w.pets.owned_slot(a, i);
            if !w.pets.list[p].used {
                continue;
            }
            if w.pets.list[p].dead {
                w.pets.list[p].death_t += dt;
                if w.pets.list[p].death_t > CORPSE_TIME {
                    despawn(w, p);
                }
                continue;
            }
            if w.pets.list[p].soldier.is_some() {
                match formations::check_soldier_fade(w, a, p) {
                    formations::FadeOutcome::Keep => {}
                    formations::FadeOutcome::NormalFade => {
                        // Its time is up: it smudges away.
                        fall(w, p, true);
                        continue;
                    }
                    formations::FadeOutcome::RuleLost => {
                        despawn(w, p);
                        continue;
                    }
                }
            }
            step(w, a, i, p);
        }
    }
}

/// Entries past the build's slots wait on the bench; fallen companions count down and come back.
fn upkeep(w: &mut ZoneWorld, a: usize) {
    let open = slots(w, a);
    let owner_ok = !w.avatars.life[a].dead && !zones::leaving(w, a);
    for i in 0..PET_SLOTS {
        let p = Pets::slot_of(a, i);
        if i >= open {
            if w.pets.list[p].used {
                bench(w, a, i);
            }
            continue;
        }
        let e = w.pets.owners[a].roster[i];
        let Some(kind) = e.kind else {
            continue;
        };
        if w.pets.list[p].used {
            continue;
        }
        // Back from the bench: its kind may have been drawn into a lower entry meanwhile.
        let kin = w.pets.owners[a].roster[..i]
            .iter()
            .filter(|x| x.kind == Some(kind))
            .count();
        if def(w, kind).is_some_and(|d| kin >= usize::from(d.cap)) {
            w.pets.owners[a].roster[i] = RosterEntry::EMPTY;
            continue;
        }
        if e.town > 0 {
            if e.town > 1 {
                w.pets.owners[a].roster[i].town -= 1;
            } else if owner_ok {
                w.pets.owners[a].roster[i].town = 0;
                let (res, gold) = vendors::pet_sell_junk(w, a);
                if gold > 0 {
                    w.events.push(
                        ZoneEvent::new(ZoneEventKind::OpResult, a as u16, NONE)
                            .value(u32::from(vendors::VendorOp::SellJunk.code()))
                            .ab(gold as f32, 0.0)
                            .flags(res as u8),
                    );
                }
                sketch(w, a, i);
            }
            continue;
        }
        if e.respawn > 1 {
            w.pets.owners[a].roster[i].respawn -= 1;
        } else if owner_ok {
            sketch(w, a, i);
        }
    }
}

/// Takes the companion of entry `i` off the field without losing it: the build has no place for it
/// now (the points came back, or its branch keeps fewer). It comes back with the place.
pub(in crate::zone::systems) fn bench(w: &mut ZoneWorld, a: usize, i: usize) {
    let p = Pets::slot_of(a, i);
    let x = w.pets.list[p];
    if x.live() {
        let e = &mut w.pets.owners[a].roster[i];
        e.respawn = 0;
        e.restore_hp = (x.hp / x.max_hp.max(1.0)).clamp(0.01, 1.0);
    }
    despawn(w, p);
}

/// A live sketch soldier of avatar `a` stands within `r` of `(x, z)`.
pub(crate) fn soldier_near(w: &ZoneWorld, a: usize, x: f32, z: f32, r: f32) -> bool {
    (0..SKETCH_SLOTS).any(|j| {
        let pet = &w.pets.list[w.pets.sketch_slot(a, j)];
        pet.live() && pet.soldier.is_some() && len2(pet.x - x, pet.z - z) <= r * r
    })
}

/// A companion's attack reach from its body's edge (Long Bow stretches a soldier's).
pub(in crate::zone::systems) fn range_of(d: &PetDef, pet: &Pet) -> f32 {
    d.range * pet.soldier.map_or(1.0, |s| s.reach)
}

/// One companion's tick.
pub(in crate::zone::systems) fn step(w: &mut ZoneWorld, a: usize, i: usize, p: usize) {
    let dt = w.dt;
    let kind = w.pets.list[p].kind;
    let (Some(d), Some(n)) = (def(w, kind), numbers(w, a, p, kind)) else {
        despawn(w, p);
        return;
    };
    // Life follows the owner's build; the fraction is kept. So does a great beast's size.
    {
        let radius = d.radius * d.scale.max(0.5) * orders::bulk(w, a, kind);
        let x = &mut w.pets.list[p];
        x.radius = radius;
        if (x.max_hp - n.max_hp).abs() > 0.01 {
            let f = x.hp / x.max_hp.max(1.0);
            x.max_hp = n.max_hp;
            x.hp = (n.max_hp * f).clamp(1.0, n.max_hp);
        }
        x.barrier_t -= dt;
        if x.barrier_t <= 0.0 {
            x.barrier = 0.0;
        }
        x.cd -= dt * n.haste;
    }
    if orders::charge(w, a, p) {
        return;
    }
    let mv = w.avatars.mv[a];
    let pet = w.pets.list[p];
    let to_owner = sqrt(len2(mv.x - pet.x, mv.z - pet.z));
    if to_owner > LEASH {
        // The leash: drawn again at the owner's side.
        redraw_at_side(w, a, i, p);
        return;
    }
    if pet.state != PetState::Return && to_owner > RETURN {
        let q = &mut w.pets.list[p];
        q.state = PetState::Return;
        q.target = PetTarget::None;
        q.action = false;
    }

    // The attack in progress.
    if pet.action {
        let t = target_pos(w, a, pet.target);
        let q = &mut w.pets.list[p];
        q.action_t += dt / q.action_dur.max(0.05);
        if let Some((tx, tz, _)) = t {
            q.yaw = damp_angle(q.yaw, yaw_from_dir(tx - q.x, tz - q.z), 12.0, dt);
        }
        let land = !q.struck && q.action_t >= 0.5;
        if land {
            q.struck = true;
        }
        let end = q.action_t >= 1.0;
        if end {
            q.action = false;
            q.action_t = 0.0;
            q.cd = d.cooldown;
            q.state = PetState::Chase;
        }
        if land {
            land_attack(w, a, p, d, &n);
        }
        return;
    }

    let mut goal: Option<(f32, f32, f32)> = None;
    match w.pets.list[p].state {
        PetState::Return => {
            if to_owner < 2.5 {
                let q = &mut w.pets.list[p];
                q.state = PetState::Follow;
                if w.pets.owners[a].order == PetOrder::Heel {
                    w.pets.owners[a].order = PetOrder::Guard;
                }
            } else {
                goal = Some((mv.x, mv.z, 2.0));
            }
        }
        _ => {
            let mut t = w.pets.list[p].target;
            if target_pos(w, a, t).is_none() {
                t = PetTarget::None;
            }
            // Fanned out it takes its own foe; else, Call and Answer, the Pointed foe comes
            // before the one it fights.
            if let Some(r) = orders::fan_target(w, a, p).or_else(|| pointed_target(w, a, p)) {
                t = PetTarget::Monster(r);
            }
            if t == PetTarget::None && w.pets.owners[a].order != PetOrder::Heel {
                t = pick(w, a, p);
            }
            w.pets.list[p].target = t;
            let wall = formations::wall_goal(w, a, p);
            if let Some((tx, tz, tr)) = target_pos(w, a, t) {
                let reach = range_of(d, &w.pets.list[p]) + tr + w.pets.list[p].radius;
                let q = w.pets.list[p];
                let dist = sqrt(len2(tx - q.x, tz - q.z));
                if dist <= reach {
                    let volley = formations::is_volley_controlled(w, a, d, &q);
                    let q = &mut w.pets.list[p];
                    q.state = PetState::Attack;
                    q.yaw = damp_angle(q.yaw, yaw_from_dir(tx - q.x, tz - q.z), 12.0, dt);
                    if q.cd <= 0.0 && !volley {
                        q.action = true;
                        q.action_t = 0.0;
                        q.action_dur = (d.attack_time / n.haste).max(0.15);
                        q.struck = false;
                    }
                } else {
                    w.pets.list[p].state = PetState::Chase;
                    goal = wall.or(Some((tx, tz, reach * 0.85)));
                }
            } else if let Some(wg) = wall {
                w.pets.list[p].state = PetState::Follow;
                if len2(wg.0 - pet.x, wg.1 - pet.z) > 0.25 * 0.25 {
                    goal = Some(wg);
                }
            } else {
                // Follow: a spot behind the owner, fanned out by entry.
                w.pets.list[p].state = PetState::Follow;
                let (off, r) = spot(i);
                let (s, c) = sin_cos(mv.yaw + core::f32::consts::PI + off);
                let (fx, fz) = (mv.x - s * r, mv.z + c * r);
                if len2(fx - pet.x, fz - pet.z) > 1.0 {
                    goal = Some((fx, fz, 0.3));
                }
            }
        }
    }
    // `formationHaste`: a soldier on its way to its place in the Wall is that much faster.
    let to_wall = goal.is_some() && goal == formations::wall_goal(w, a, p);
    let haste = if to_wall {
        w.pets.owners[a].formation_haste
    } else {
        0.0
    };
    walk(w, a, p, d.speed * (1.0 + haste), goal);
}

/// Moves pet `p` toward `goal` (`(x, z, stop distance)`), apart from its kin.
fn walk(w: &mut ZoneWorld, a: usize, p: usize, speed: f32, goal: Option<(f32, f32, f32)>) {
    let dt = w.dt;
    let pet = w.pets.list[p];
    let (mut dx, mut dz) = (0.0, 0.0);
    let mut moving = false;
    if let Some((gx, gz, stop)) = goal {
        let (vx, vz) = (gx - pet.x, gz - pet.z);
        let d = sqrt(len2(vx, vz));
        if d > stop && d > 1.0e-4 {
            // Faster when far behind, so it keeps up with a running owner.
            let run = if d > 6.0 { 1.35 } else { 1.0 };
            let step = (speed * run * dt).min(d - stop);
            dx = vx / d * step;
            dz = vz / d * step;
            moving = true;
        }
    }
    // Apart from the owner's other companions and off the owner's body.
    let kin = (0..POOL_PER_AVATAR)
        .map(|j| w.pets.owned_slot(a, j))
        .chain([w.pets.companion_slot(a)]);
    for q in kin {
        if q == p || !w.pets.list[q].live() {
            continue;
        }
        let o = &w.pets.list[q];
        let (sx, sz) = (pet.x - o.x, pet.z - o.z);
        let min = pet.radius + o.radius;
        let d2 = len2(sx, sz);
        if d2 < min * min && d2 > 1.0e-8 {
            let d = sqrt(d2);
            let f = (min - d) * 4.0 * dt / d;
            dx += sx * f;
            dz += sz * f;
        }
    }
    let v = w.avatars.mv[a];
    let (sx, sz) = (pet.x - v.x, pet.z - v.z);
    let min = pet.radius + v.radius;
    let d2 = len2(sx, sz);
    if d2 < min * min && d2 > 1.0e-8 {
        let d = sqrt(d2);
        let f = (min - d) * 4.0 * dt / d;
        dx += sx * f;
        dz += sz * f;
    }
    if dx == 0.0 && dz == 0.0 {
        w.pets.list[p].idle += dt;
        return;
    }
    // Terrain collision at the avatar's size: a companion goes where its owner went.
    let (nx, nz) = w
        .terrain
        .move_circle(pet.x, pet.z, dx, dz, pet.radius.min(AVATAR_RADIUS));
    let q = &mut w.pets.list[p];
    q.x = nx;
    q.z = nz;
    if moving {
        q.yaw = damp_angle(q.yaw, yaw_from_dir(dx, dz), 10.0, dt);
        q.idle = 0.0;
    }
}

/// The attack of pet `p` lands (halfway through its action).
pub(in crate::zone::systems) fn land_attack(
    w: &mut ZoneWorld,
    a: usize,
    p: usize,
    d: &PetDef,
    n: &PetNumbers,
) {
    let pet = w.pets.list[p];
    blind_around(w, p, a);
    if d.attack == PetAttack::Mend && mend(w, p, a, n, d.range + 4.0) {
        return;
    }
    let Some((tx, tz, tr)) = target_pos(w, a, pet.target) else {
        return;
    };
    // A melee bite misses a foe that stepped out of reach; a shot does not.
    let reach = range_of(d, &pet) + tr + pet.radius + 0.5;
    if d.attack == PetAttack::Melee && len2(tx - pet.x, tz - pet.z) > reach * reach {
        if let PetTarget::Avatar(b) = pet.target {
            combat::miss_avatar(w, b as usize, miss::DODGED);
        }
        return;
    }
    match pet.target {
        PetTarget::Monster(t) => {
            let m = t.slot as usize;
            let at = (w.monsters.pos[m].x, w.monsters.pos[m].z);
            let base = strike_monster(w, p, a, m, n, d.element, 1.0);
            let share = perk(w, a, pet.kind, PetPerk::Cleave);
            if share > 0.0 && d.attack == PetAttack::Melee {
                cleave(w, p, a, m, at, base, share, n, d.element);
            }
            let share = perk(w, a, pet.kind, PetPerk::Pierce);
            if share > 0.0 && d.attack == PetAttack::Ranged {
                pierce(w, p, a, m, at, base, share, n, d.element);
            }
        }
        PetTarget::Avatar(b) => strike_avatar(w, p, a, b as usize, n, d.element),
        PetTarget::None => {}
    }
}

/// Night Moth (`blind` on its skill): each time pet `p` acts, the foes close to it are Blinded.
fn blind_around(w: &mut ZoneWorld, p: usize, a: usize) {
    let pet = w.pets.list[p];
    if w.pets.is_companion(p) || pet.soldier.is_some() {
        return;
    }
    let chance = kind_param(w, a, pet.kind, w.skills.keys.blind);
    if chance <= 0.0 {
        return;
    }
    let id = w.keys.s.blinded;
    for m in 0..w.monsters.used.len() {
        if behaviors::near(w, a as u16, m, pet.x, pet.z, BLIND_RADIUS) {
            status::apply_monster(w, m, id, BLIND_SECONDS, chance, 1, Some(a as u16));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Monster side

/// The companion monster `m` fights instead of its avatar `target`: its pet threat beats the
/// avatar's threat (or there is no avatar). `(x, z, radius, slot)`.
pub(crate) fn monster_pet(w: &mut ZoneWorld, m: usize, target: u16) -> Option<(f32, f32, f32)> {
    let ai = w.monsters.ai[m];
    if ai.pet == 0 {
        return None;
    }
    let p = usize::from(ai.pet - 1);
    let live = w
        .pets
        .list
        .get(p)
        .is_some_and(|x| x.live() && x.generation == ai.pet_gen);
    let leash = w.cfg.leash();
    let pet = w.pets.list.get(p).copied().unwrap_or(Pet::EMPTY);
    let near_home = len2(pet.x - ai.hx, pet.z - ai.hz) <= leash * leash;
    if !live || !near_home || !crate::zone::systems::may_engage(w, m, pet.owner as usize) {
        let x = &mut w.monsters.ai[m];
        x.pet = 0;
        x.pet_threat = 0.0;
        x.on_pet = false;
        return None;
    }
    let avatar_threat = if target == NONE {
        -1.0
    } else {
        w.monsters.threat[m].get(target)
    };
    (ai.pet_threat > avatar_threat).then_some((pet.x, pet.z, pet.radius))
}
