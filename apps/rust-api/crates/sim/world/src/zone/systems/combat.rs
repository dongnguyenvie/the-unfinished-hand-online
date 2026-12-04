// Ported from Brushwild (MIT) src/game/systems/combat.ts — see THIRD_PARTY_NOTICES.md
//! Combat (`docs/specs/mmo.md` §8.3 step 5, §8.4): regeneration, hits both ways through
//! [`resolve_hit`], on-hit rules and triggers, barriers, threat, kill credit, party xp,
//! level-ups and deaths. Casting is [`skills`](crate::zone::systems::skills).

use rb_sim_content::combat::{SkillDef, TriggerOn};
use rb_sim_content::common::{Element, SkillTag};
use rb_sim_content::ids::SkillId;
use rb_sim_math::{cos, len2, sin, sqrt};

use crate::rpg::build::{
    BuildInput, CompiledParams, WhenState, compile_build_with_tree, conds_changed,
};
use crate::rpg::damage::{AttackerView, DefenderView, HitResult, HitSpec, resolve_hit};
use crate::rpg::rng_chance;
use crate::rpg::stats::{
    ElementResists, HitCircumstance, StatId, damage_buckets, damage_stats, xp_factor,
};
use crate::zone::state::{AiState, MonsterRef, NONE, Statuses, Threat};
use crate::zone::systems::skills::Reflect;
use crate::zone::systems::{
    ai, avatar_fair, behaviors, book, endgame, flood, footwork, glyphs, loot, nemesis, news,
    openings, pets, progression, pvp, quarry, quests, resource, rift, scrapers, shell, skills,
    soak, specials, stakes, status, switches, tally, tether, vendors,
};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneKind, ZoneWorld, event_flags, miss};
use rb_sim_content::combat::When;

/// Respawn delay (`fall`).
pub const RESPAWN_DELAY: f32 = 3.2;
/// Party members this close to a kill share its xp (§8.4).
pub const PARTY_RANGE: f32 = 50.0;
/// `NIGHT_BONUS.xp` of `rules/loot.ts`.
pub const NIGHT_XP: f32 = 0.3;

#[inline]
pub(crate) fn element_index(el: Element) -> f32 {
    el as u32 as f32
}

// ---------------------------------------------------------------------------------------------
// Builds

/// The avatar's basic skill: bar slot 0, else its main branch's basic, else the class's first
/// starting skill.
pub(crate) fn basic_skill(w: &ZoneWorld, a: usize) -> Option<(SkillId, &'static SkillDef)> {
    let db = w.db;
    let sheet = &w.avatars.sheet[a];
    let id = sheet.bar[0]
        .or_else(|| sheet.branches.basic(db))
        .or_else(|| {
            db.classes
                .get(sheet.class_id.index())
                .and_then(|c| c.start.first().copied())
        })?;
    db.skills.get(id.index()).map(|d| (id, d))
}

/// Compiles the build again when it is dirty or a `when` condition flipped (`recompile`).
pub(crate) fn recompile(w: &mut ZoneWorld, a: usize, force: bool) {
    let life = w.avatars.life[a];
    let max_res = w.avatars.build[a].derived.max_resource as f32;
    let mut when = WhenState::default();
    when.set(When::ResourceHigh, life.resource >= max_res * 0.5);
    when.set(When::ResourceLow, life.resource < max_res * 0.25);
    when.set(When::Healthy, life.hp > life.max_hp * 0.8);
    when.set(When::Injured, life.hp < life.max_hp * 0.35);
    when.set(When::Barrier, life.barrier > 0.0);
    // The first compile has no max yet: nothing is full then.
    let full = max_res > 0.0 && life.resource >= max_res - 1.0e-3;
    when.set(When::ResourceFull, full);
    when.set(When::PetsGone, pets::orders::gone(w, a));
    when.set(When::BesideBeast, pets::orders::beside_beast(w, a));
    if !force && !w.avatars.dirty[a] && !conds_changed(&w.avatars.build[a], when) {
        return;
    }
    let sheet = &w.avatars.sheet[a];
    let tree = &w.trees[sheet.class_id.index().min(w.trees.len() - 1)];
    let gear = vendors::effective_gear(w, a);
    let input = BuildInput {
        statuses: w.avatars.statuses[a].as_slice(),
        when,
        // A broken item (0 durability, §13.5) gives no stats until repaired.
        equipment: &gear,
        ..sheet.build_input()
    };
    let build = compile_build_with_tree(w.db, tree, &input);
    w.avatars.build[a] = build;
    w.avatars.dirty[a] = false;
    // P7 (§15.6): in a fight with players a gear swap gives no free life.
    let engaged = pvp::engaged(w, a);
    let max_res = resource::max_resource(w, a);
    let l = &mut w.avatars.life[a];
    let before = l.max_hp;
    l.max_hp = build.derived.max_life as f32;
    // First compile: full. A higher max adds the difference (not while engaged in PvP); a lower
    // one clamps.
    l.hp = if before <= 1.0 {
        l.max_hp
    } else if l.max_hp > before && !engaged {
        l.max_hp.min(l.hp + (l.max_hp - before))
    } else {
        l.max_hp.min(l.hp)
    };
    l.resource = l.resource.min(max_res);
}

// ---------------------------------------------------------------------------------------------
// The avatar step: invulnerability and regen

/// Invulnerability timers and regeneration (`player.update`).
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] || w.avatars.life[a].dead {
            continue;
        }
        let l = &mut w.avatars.life[a];
        l.invuln = (l.invuln - dt).max(0.0);
        regen(w, a);
        end_undying(w, a);
    }
}

/// When `undying` runs out, a share of what it held back is healed.
fn end_undying(w: &mut ZoneWorld, a: usize) {
    let u = w.skills.avatars[a].undying;
    if u.until != 0 && w.tick >= u.until {
        w.skills.avatars[a].undying = Default::default();
        heal_avatar(w, a, u.held * u.heal, true);
    }
}

/// What `base` weapon damage of a payout of `ctx` is worth before the target's defences: the main
/// attribute, the cast's bonuses and the damage stats that always hold, as a blow of the skill has
/// them.
pub(crate) fn scaled(w: &ZoneWorld, ctx: &skills::CastCtx, base: f32) -> f32 {
    let Some(def) = w.db.skills.get(ctx.skill.index()) else {
        return 0.0;
    };
    let build = &w.avatars.build[usize::from(ctx.owner)];
    let mut tags = [SkillTag::Basic; behaviors::MAX_CAST_TAGS];
    let tags = behaviors::cast_tags(def, ctx.element, &mut tags);
    let stats = damage_stats(ctx.element, tags, &HitCircumstance::default());
    let buckets = damage_buckets(&build.totals, &stats);
    let more = ctx.more + ctx.val(w.keys.p.more);
    base * build.derived.main_mult * (1.0 + more) * (1.0 + buckets.inc) * buckets.more
}

/// `weaponRoll`.
pub(crate) fn weapon_roll(w: &mut ZoneWorld, a: usize) -> f32 {
    let wp = w.avatars.build[a].derived.weapon;
    w.rng_combat.range_f32(wp.min, wp.max + 1.0)
}

fn regen(w: &mut ZoneWorld, a: usize) {
    let dt = w.dt;
    let d = w.avatars.build[a].derived;
    let heal_mul = w.endgame.heal_mul * soak::heal_left(w, a) * switches::heal_mul(w, a);
    let l = &mut w.avatars.life[a];
    l.calm += dt;
    let calm = l.calm > 5.0;
    l.hp = l
        .max_hp
        .min(l.hp + d.life_regen * if calm { 4.0 } else { 1.0 } * heal_mul * dt);
    resource::tick(w, a, if calm { 1.6 } else { 1.0 });
}

// ---------------------------------------------------------------------------------------------
// Avatar → monster

/// One hit by an avatar (`HeroHit`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct HeroHit<'a> {
    /// `None` for a hit no skill caused (the `explode` trigger action).
    pub skill: Option<SkillId>,
    pub element: Element,
    pub tags: &'a [SkillTag],
    pub base: f32,
    pub more: f32,
    pub crit_bonus: f32,
    /// How much harder its crit hits.
    pub crit_more: f32,
    pub from_x: f32,
    pub from_z: f32,
    /// The skill's parameters; `None` leaves out its statuses, bonuses and knock.
    pub params: Option<&'a CompiledParams>,
    /// Fire the build's hit, crit and kill triggers.
    pub triggers: bool,
}

/// `heroHit`: one hit of avatar `a` on monster `m`, with its statuses, on-hit rules, knock and
/// triggers. With the `tandem` stat it may answer a companion's hit with a Tandem strike.
pub(crate) fn hero_hit(w: &mut ZoneWorld, a: usize, m: usize, h: &HeroHit<'_>) {
    if w.monsters.life[m].dead {
        return;
    }
    let amount = land_hit(w, a, m, h);
    if amount > 0 && !w.monsters.life[m].dead {
        let share = pets::orders::tandem(w, a, m, false);
        if share > 0.0 {
            tandem_strike(w, a, m, share);
        }
    }
}

/// Tandem — Hợp Kích (Bonded Hand): one more blow for `share` of the weapon. It marks nothing
/// and fires no trigger.
pub(crate) fn tandem_strike(w: &mut ZoneWorld, a: usize, m: usize, share: f32) {
    if w.monsters.life[m].dead {
        return;
    }
    let base = weapon_roll(w, a) * share;
    let mv = w.avatars.mv[a];
    let hit = HeroHit {
        skill: None,
        element: Element::Physical,
        tags: &[],
        base,
        more: 0.0,
        crit_bonus: 0.0,
        crit_more: 0.0,
        from_x: mv.x,
        from_z: mv.z,
        params: None,
        triggers: false,
    };
    land_hit(w, a, m, &hit);
}

/// A Blinded monster `m` (Night Moth) misses a blow this often.
pub(crate) fn blinded(w: &mut ZoneWorld, m: usize) -> bool {
    let Some(chance) = w.monsters.statuses[m]
        .get(w.keys.s.blinded)
        .map(|s| s.potency)
    else {
        return false;
    };
    w.rng_combat.next_f32() < chance
}

/// The blow of [`hero_hit`] on a live monster. Returns the damage dealt.
fn land_hit(w: &mut ZoneWorld, a: usize, m: usize, h: &HeroHit<'_>) -> u32 {
    let k = w.keys;
    let p = |key| h.params.and_then(|p| p.get(key)).unwrap_or(0.0);
    let (knock, pull, gph) = (p(k.p.knock), p(k.p.pull), p(k.p.gen_per_hit));
    let st = &w.monsters.statuses[m];
    let mut more = h.more;
    if st.has(k.s.stun) || st.has(k.s.freeze) {
        more += p(k.p.more_vs_cc);
    }
    if st.has(k.s.chill) || st.has(k.s.freeze) {
        more += p(k.p.more_vs_chilled);
    }
    if st.has(k.s.vulnerable) {
        more += p(k.p.more_vs_vulnerable);
    }
    more += p(k.p.more);
    // `heldMore`: harder on a foe the avatar holds with a tether (Long Lash).
    if p(k.p.held_more) > 0.0 && tether::holds(w, a, m) {
        more += p(k.p.held_more);
    }
    let st = &w.monsters.statuses[m];
    let crit_bonus = h.crit_bonus + p(k.p.crit);
    let was_chilled = st.has(k.s.chill);
    let target = MonsterRef {
        slot: m as u16,
        generation: w.monsters.generation[m],
    };

    let mv = w.avatars.mv[a];
    let mp = w.monsters.pos[m];
    let distance = sqrt(len2(mp.x - mv.x, mp.z - mv.z));
    let res = {
        let b = &w.avatars.build[a];
        let l = &w.avatars.life[a];
        let att = AttackerView {
            level: w.avatars.sheet[a].level,
            totals: Some(&b.totals),
            main_mult: b.derived.main_mult,
            crit_chance: b.derived.crit_chance,
            crit_mult: b.derived.crit_mult * (1.0 + h.crit_more),
            hp_frac: hp_frac(l.hp, l.max_hp),
            is_player: true,
        };
        let info = &w.monsters.info[m];
        let ml = &w.monsters.life[m];
        let dv = DefenderView {
            level: info.level,
            armor: info.armor,
            resist: monster_resists(w, m),
            taken: 1.0 - info.dr,
            dodge: 0.0,
            block: 0.0,
            statuses: w.monsters.statuses[m].as_slice(),
            hp_frac: hp_frac(ml.hp, ml.max_hp),
            elite: info.elite(),
            is_player: false,
            distance,
        };
        let spec = HitSpec {
            crit_bonus,
            more,
            ..HitSpec::new(h.base, h.element, h.tags, true)
        };
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    let mut flags = 0;
    if res.crit {
        flags |= event_flags::CRIT;
    }
    if res.blocked {
        flags |= event_flags::BLOCKED;
    }
    // Read before the blow: a death clears what the foe held.
    let was_mine = res.crit && quarry::marked_by(w, m, a);
    damage_monster(w, m, res.amount, Some(a as u16), h.element, flags);
    tally::touch_monster(w, a, m);
    tether::struck(w, a, m, h.skill, res.amount, h.element);
    let amount = res.amount as f32;
    if let Some(params) = h.params {
        leave_statuses(w, a, m, params, amount, was_chilled);
    }
    on_hit_rules(w, a, m, h.skill, h.tags, amount);

    let info = w.monsters.info[m];
    let ai = w.monsters.ai[m];
    if (knock != 0.0 || pull != 0.0)
        && !w.monsters.life[m].dead
        && ai.state != AiState::Special
        && !w.monsters.life[m].guard
        && info.affix_mask & k.a.stonehide == 0
        && !info.boss()
    {
        let (dx, dz) = (mp.x - h.from_x, mp.z - h.from_z);
        let d = sqrt(len2(dx, dz));
        let d = if d > 0.0 { d } else { 1.0 };
        let f = if pull != 0.0 {
            -(d * 3.0).min(6.0)
        } else {
            knock * if res.crit { 1.6 } else { 1.0 }
        };
        let ai = &mut w.monsters.ai[m];
        ai.push_x = dx / d * f;
        ai.push_z = dz / d * f;
    }
    let loh = w.avatars.build[a].derived.life_on_hit;
    if loh > 0.0 {
        heal_avatar(w, a, loh * soak::heal_left(w, a), true);
    }
    if gph != 0.0 {
        gain(w, a, gph, true);
    }
    if was_mine {
        quarry::on_marked_crit(w, a);
    }
    if h.triggers {
        let at = Some(target);
        skills::fire_triggers(w, a, TriggerOn::Hit, h.skill, h.tags, at);
        if res.crit {
            skills::fire_triggers(w, a, TriggerOn::Crit, h.skill, h.tags, at);
        }
        if w.monsters.life[m].dead {
            skills::fire_triggers(w, a, TriggerOn::Kill, h.skill, h.tags, at);
        }
    }
    res.amount
}

#[inline]
fn hp_frac(hp: f32, max: f32) -> f32 {
    if max > 0.0 { hp / max } else { 0.0 }
}

pub(crate) fn monster_resists(w: &ZoneWorld, m: usize) -> ElementResists {
    let mut r = ElementResists::default();
    if let Some(d) = w.db.monsters.get(w.monsters.info[m].def.index()) {
        for &(el, v) in &d.resist {
            r.set(el, v);
        }
    }
    r
}

/// `leaveStatuses`.
pub(crate) fn leave_statuses(
    w: &mut ZoneWorld,
    a: usize,
    m: usize,
    params: &CompiledParams,
    amount: f32,
    was_chilled: bool,
) {
    if w.monsters.life[m].dead {
        return;
    }
    let k = w.keys;
    let src = Some(a as u16);
    let d = w.avatars.build[a].derived.status_duration;
    let p = |key| params.get(key);
    if let Some(v) = p(k.p.stun).filter(|v| *v != 0.0) {
        let chance = p(k.p.stun_chance).unwrap_or(1.0);
        if rng_chance(&mut w.rng_combat, chance) {
            status::apply_monster(w, m, k.s.stun, v * d, 0.0, 1, src);
        }
    }
    if let Some(v) = p(k.p.freeze).filter(|v| *v != 0.0) {
        status::apply_monster(w, m, k.s.freeze, v * d, 0.0, 1, src);
    }
    if let Some(v) = p(k.p.freeze_chilled).filter(|v| *v != 0.0)
        && was_chilled
    {
        status::apply_monster(w, m, k.s.freeze, v * d, 0.0, 1, src);
    }
    if let Some(v) = p(k.p.vuln).filter(|v| *v != 0.0) {
        status::apply_monster(w, m, k.s.vulnerable, v * d, 0.0, 1, src);
    }
    for (frac_key, dur_key, id, dur0) in [
        (k.p.burn, k.p.burn_dur, k.s.burn, 3.0),
        (k.p.bleed, k.p.bleed_dur, k.s.bleed, 4.0),
        (k.p.poison, k.p.poison_dur, k.s.poison, 4.0),
    ] {
        if let Some(f) = p(frac_key).filter(|v| *v != 0.0) {
            let dur = p(dur_key).unwrap_or(dur0) * d;
            status::apply_dot_monster(w, m, a, id, amount, f, dur);
        }
    }
    if let Some(v) = p(k.p.chill).filter(|v| *v != 0.0) {
        status::apply_monster(w, m, k.s.chill, 3.0 * d, v, 1, src);
    }
    if let Some(v) = p(k.p.slow).filter(|v| *v != 0.0) {
        let dur = p(k.p.slow_dur).unwrap_or(2.0) * d;
        status::apply_monster(w, m, k.s.slow, dur, v, 1, src);
    }
    if let Some(v) = p(k.p.root).filter(|v| *v != 0.0) {
        status::apply_monster(w, m, k.s.rooted, v * d, 0.0, 1, src);
    }
    if let Some(v) = p(k.p.taunt).filter(|v| *v != 0.0) {
        status::taunt(w, m, a as u16, None, v * d);
    }
    if let Some(v) = p(k.p.mirage).filter(|v| *v != 0.0) {
        status::apply_monster(w, m, k.s.miraged, v * d, 0.0, 1, src);
    }
}

/// `applyOnHitRules`.
fn on_hit_rules(
    w: &mut ZoneWorld,
    a: usize,
    m: usize,
    skill: Option<SkillId>,
    tags: &[SkillTag],
    amount: f32,
) {
    let k = w.keys;
    let d = w.avatars.build[a].derived.status_duration;
    let n = w.avatars.build[a].on_hit().len();
    for i in 0..n {
        if w.monsters.life[m].dead {
            return;
        }
        let r = w.avatars.build[a].on_hit()[i];
        if r.skill.is_some_and(|s| Some(s) != skill) {
            continue;
        }
        if r.tag.is_some_and(|t| !tags.contains(&t)) {
            continue;
        }
        if !rng_chance(&mut w.rng_combat, r.chance) {
            continue;
        }
        if r.status == k.s.burn || r.status == k.s.bleed || r.status == k.s.poison {
            status::apply_dot_monster(w, m, a, r.status, amount, r.potency, r.duration * d);
        } else {
            status::apply_monster(
                w,
                m,
                r.status,
                r.duration * d,
                r.potency,
                r.stacks,
                Some(a as u16),
            );
        }
    }
    if tags.contains(&SkillTag::Melee) && w.avatars.statuses[a].has(k.s.brand) {
        status::apply_dot_monster(w, m, a, k.s.burn, amount, 0.5, 3.0 * d);
    }
}

/// Does the shield of monster `m` face the avatar `src` that struck it? The block covers the
/// half plane in front of the shield; a blow from behind or the side goes through (variety.md).
fn shield_blocks(w: &ZoneWorld, m: usize, src: Option<u16>) -> bool {
    let Some(a) = src else {
        return false;
    };
    let (Some(v), p) = (w.avatars.mv.get(usize::from(a)), &w.monsters.pos[m]) else {
        return false;
    };
    let (fx, fz) = (-sin(p.yaw), cos(p.yaw));
    (v.x - p.x) * fx + (v.z - p.z) * fz > 0.0
}

/// `damage` on a monster. `src` is the avatar that dealt it (threat and kill credit).
pub(crate) fn damage_monster(
    w: &mut ZoneWorld,
    m: usize,
    amount: u32,
    src: Option<u16>,
    el: Element,
    flags: u8,
) {
    if w.monsters.life[m].dead {
        return;
    }
    let k = w.keys;
    if w.monsters.life[m].under {
        return;
    }
    let mut amount = amount as f32;
    if w.monsters.life[m].shield && shield_blocks(w, m, src) {
        let block =
            w.db.monsters
                .get(w.monsters.info[m].def.index())
                .and_then(|d| d.special.params.get(k.p.block))
                .unwrap_or(0.85);
        amount = (amount * (1.0 - block)).round().max(1.0);
    }
    let l = &mut w.monsters.life[m];
    if l.guard {
        amount = (amount * 0.2).round().max(1.0);
    }
    let mut barrier_gone = false;
    let mut soak = 0.0;
    if l.barrier > 0.0 {
        soak = l.barrier.min(amount);
        l.barrier -= soak;
        amount -= soak;
        barrier_gone = l.barrier <= 0.0;
    }
    let before = l.hp;
    l.hp = (l.hp - amount).max(0.0);
    l.calm_t = 0.0;
    let fell = l.hp <= 0.0;
    let removed = before - l.hp;
    if let Some(s) = src {
        endgame::bosses::on_damage(w, m, s, removed);
    }
    if let Some(s) = src {
        progression::mark_combat(w, usize::from(s));
    }
    if barrier_gone {
        w.monsters.statuses[m].remove(k.s.warded);
    }
    let p = w.monsters.pos[m];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Damage, src.unwrap_or(NONE), m as u16)
            .at(p.x, p.z)
            .value(amount as u32)
            .ab(element_index(el), soak)
            .flags(flags | event_flags::TO_MONSTER),
    );
    let ai = &mut w.monsters.ai[m];
    ai.provoked = true;
    if let Some(s) = src {
        let t = &mut w.monsters.threat[m];
        t.add(s, amount.max(1.0));
        t.credit(s);
        if ai.target == NONE {
            ai.target = s;
        }
    }
    if fell {
        slay(w, m, src);
    } else if let Some(s) = src {
        loot::spill_drip(w, m, s);
    }
}

// ---------------------------------------------------------------------------------------------
// Monster → avatar

/// What a monster hit needs from its source, which may be gone (a cloud outlives it).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Striker {
    /// The live monster slot, or [`NONE`].
    pub slot: u16,
    pub atk: f32,
    pub level: u8,
    pub affix_mask: u8,
    pub hp_frac: f32,
    pub x: f32,
    pub z: f32,
    /// A telegraphed blow, not a basic attack or a missile: what a brace waits for ([`soak`]).
    pub heavy: bool,
}

pub(crate) fn striker(w: &ZoneWorld, m: usize) -> Striker {
    let info = &w.monsters.info[m];
    let l = &w.monsters.life[m];
    let p = &w.monsters.pos[m];
    let phase_atk =
        w.db.monsters
            .get(info.def.index())
            .and_then(|d| ai::active_phase(w, m, d))
            .map_or(1.0, |ph| {
                ph.atk_mul
                    * if ph.enrage_s > 0.0 && w.monsters.ai[m].phase_t >= ph.enrage_s {
                        2.0
                    } else {
                        1.0
                    }
            });
    let tier_atk = ai::tier_phase_def(w, m).map_or(1.0, |ph| ph.atk_mul);
    Striker {
        slot: m as u16,
        atk: info.atk * phase_atk * tier_atk,
        level: info.level,
        affix_mask: info.affix_mask,
        hp_frac: hp_frac(l.hp, l.max_hp),
        x: p.x,
        z: p.z,
        heavy: false,
    }
}

/// `maul`: the basic monster attack on its target.
pub(crate) fn maul(w: &mut ZoneWorld, m: usize) {
    // A foe a tether set on its neighbours strikes one of them, whoever it was after.
    if tether::turned(w, m) && mirage(w, m, maul_reach(w, m)) {
        return;
    }
    let ai = w.monsters.ai[m];
    if ai.on_pet && ai.pet != 0 {
        pets::maul(w, m, usize::from(ai.pet - 1));
        return;
    }
    let a = ai.target as usize;
    if !avatar_fair(w, a) {
        return;
    }
    if w.avatars.life[a].invuln > 0.0 {
        openings::missed_by_monster(w, a, m);
        return;
    }
    let mp = w.monsters.pos[m];
    let mv = w.avatars.mv[a];
    let reach = maul_reach(w, m);
    if len2(mv.x - mp.x, mv.z - mp.z) > reach * reach {
        miss_avatar(w, a, miss::DODGED);
        return;
    }
    if blinded(w, m) {
        miss_avatar(w, a, miss::DODGED);
        return;
    }
    // A Miraged monster strikes the nearest other monster in its reach instead (Mirage).
    if mirage(w, m, reach) {
        return;
    }
    hurt_avatar(w, striker(w, m), a, 1.0, false, Element::Physical);
}

/// How far the basic attack of monster `m` reaches, from its middle.
pub(crate) fn maul_reach(w: &ZoneWorld, m: usize) -> f32 {
    let range =
        w.db.monsters
            .get(w.monsters.info[m].def.index())
            .map_or(1.0, |d| d.range);
    range + w.monsters.info[m].radius + 0.55
}

/// The other monster nearest `m` within `reach` of it.
pub(crate) fn neighbour(w: &ZoneWorld, m: usize, reach: f32) -> Option<usize> {
    let p = w.monsters.pos[m];
    let mut best = None;
    let mut best_d = 0.0;
    for o in 0..w.monsters.used.len() {
        if o == m || !w.monsters.used[o] || w.monsters.life[o].dead || w.monsters.life[o].under {
            continue;
        }
        let q = w.monsters.pos[o];
        let to = reach + w.monsters.info[o].radius;
        let d2 = len2(q.x - p.x, q.z - p.z);
        if d2 < to * to && (best.is_none() || d2 < best_d) {
            best = Some(o);
            best_d = d2;
        }
    }
    best
}

/// Mirage: monster `m`, Miraged by an avatar, strikes the nearest other monster within `reach`
/// for its basic attack instead of its target; with none in reach it strikes nothing. True when
/// it was Miraged. The blow is credited to the avatar that Miraged it.
fn mirage(w: &mut ZoneWorld, m: usize, reach: f32) -> bool {
    let Some(by) = w.monsters.statuses[m]
        .get(w.keys.s.miraged)
        .and_then(|s| s.src)
    else {
        return false;
    };
    // One a tether set on somebody goes for that one.
    if let Some(best) = tether::victim(w, m, reach).unwrap_or_else(|| neighbour(w, m, reach)) {
        let roll = 0.85 + w.rng_combat.next_f32() * 0.3;
        let amount = (striker(w, m).atk * roll).round().max(1.0) as u32;
        damage_monster(w, best, amount, Some(by), Element::Physical, 0);
        tether::ally_struck(w, usize::from(by), m, best);
    }
    true
}

pub(crate) fn miss_avatar(w: &mut ZoneWorld, a: usize, reason: u32) {
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Miss, NONE, a as u16)
            .at(mv.x, mv.z)
            .value(reason),
    );
}

/// Unbroken: what a Taunted monster `m` deals to avatar `a` is cut by its `tauntedLess`.
fn taunted_less(w: &ZoneWorld, a: usize, m: usize, amount: u32) -> u32 {
    let less = w.avatars.build[a].totals.add_of(StatId::TauntedLess);
    let taunted = w.monsters.used.get(m).copied().unwrap_or(false)
        && w.monsters.statuses[m].has(w.keys.s.taunted);
    if less <= 0.0 || !taunted {
        return amount;
    }
    (amount as f32 * (1.0 - less.min(0.9))).round() as u32
}

/// `hurtHero`. Returns true when the hit landed.
pub(crate) fn hurt_avatar(
    w: &mut ZoneWorld,
    s: Striker,
    a: usize,
    mult: f32,
    quiet: bool,
    el: Element,
) -> bool {
    strike_avatar(w, s, a, mult, quiet, el, false)
}

/// One tick of a monster's ground cloud on avatar `a`: a quiet [`hurt_avatar`] that the resource
/// rules read as damage over time.
pub(crate) fn tick_avatar(w: &mut ZoneWorld, s: Striker, a: usize, mult: f32, el: Element) -> bool {
    strike_avatar(w, s, a, mult, true, el, true)
}

fn strike_avatar(
    w: &mut ZoneWorld,
    s: Striker,
    a: usize,
    mult: f32,
    quiet: bool,
    el: Element,
    over_time: bool,
) -> bool {
    if !w.avatars.used[a] || w.avatars.life[a].dead {
        return false;
    }
    if w.avatars.life[a].invuln > 0.0 {
        if !quiet {
            miss_avatar(w, a, miss::UNTOUCHED);
        }
        if !over_time {
            openings::missed_by_monster(w, a, usize::from(s.slot));
        }
        return false;
    }
    let night = 1.0 + 0.2 * w.night;
    let roll = 0.85 + w.rng_combat.next_f32() * 0.3;
    let mv = w.avatars.mv[a];
    let distance = sqrt(len2(mv.x - s.x, mv.z - s.z));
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
        let d = &w.avatars.build[a].derived;
        let l = &w.avatars.life[a];
        let dv = DefenderView {
            level: w.avatars.sheet[a].level,
            armor: d.armor,
            resist: d.resist,
            taken: d.taken,
            dodge: d.dodge,
            block: d.block,
            statuses: w.avatars.statuses[a].as_slice(),
            hp_frac: hp_frac(l.hp, l.max_hp),
            elite: false,
            is_player: true,
            distance,
        };
        let spec = HitSpec::new(s.atk * mult * night * roll, el, &[], false);
        resolve_hit(w.db, &att, &dv, &spec, &mut w.rng_combat)
    };
    if res.dodged {
        if !quiet {
            miss_avatar(w, a, miss::DODGED);
        }
        return false;
    }
    let mut amount = taunted_less(w, a, usize::from(s.slot), res.amount);
    amount = tether::eased(w, a, s.slot, amount);
    if !over_time {
        amount = soak::guard(w, a, (s.x, s.z), amount, s.heavy);
        let from = event_flags::FROM_MONSTER;
        amount = tether::share_avatar(w, a, amount, s.slot, el, from);
    }
    let res = HitResult { amount, ..res };
    let mut flags = if res.blocked { event_flags::BLOCKED } else { 0 };
    if quiet {
        flags |= event_flags::QUIET;
    }
    land_damage(w, a, res.amount, s.slot, el, flags, over_time);
    let k = w.keys;
    if s.affix_mask & k.a.frostbound != 0 {
        status::apply_avatar(w, a, k.s.chill, 2.0, 0.3, 1);
    }
    let live = (s.slot as usize) < w.monsters.used.len()
        && w.monsters.used[s.slot as usize]
        && !w.monsters.life[s.slot as usize].dead;
    if live && s.affix_mask & k.a.vampiric != 0 {
        let l = &mut w.monsters.life[s.slot as usize];
        l.hp = l.max_hp.min(l.hp + res.amount as f32 * 1.5);
    }
    let barbs = w.avatars.statuses[a]
        .get(k.s.thorns)
        .map_or(0.0, |st| res.amount as f32 * st.potency);
    let thorns = w.avatars.build[a].derived.thorns + barbs;
    if live && thorns > 0.0 {
        let mp = w.monsters.pos[s.slot as usize];
        if len2(mv.x - mp.x, mv.z - mp.z) < 16.0 {
            damage_monster(
                w,
                s.slot as usize,
                thorns.round() as u32,
                Some(a as u16),
                Element::Physical,
                0,
            );
        }
    }
    let attacker = live.then(|| MonsterRef {
        slot: s.slot,
        generation: w.monsters.generation[s.slot as usize],
    });
    skills::fire_triggers(w, a, TriggerOn::Hurt, None, &[], attacker);
    true
}

/// `damage` on an avatar. `src` is the monster slot, or [`NONE`] for a DoT.
pub(crate) fn damage_avatar(
    w: &mut ZoneWorld,
    a: usize,
    amount: u32,
    src: u16,
    el: Element,
    flags: u8,
) {
    let over_time = flags & event_flags::DOT != 0;
    land_damage(w, a, amount, src, el, flags, over_time);
}

/// [`damage_avatar`], where `over_time` is what the resource rules read (`hurt_loss`, `on_hurt`
/// skip damage over time).
fn land_damage(
    w: &mut ZoneWorld,
    a: usize,
    amount: u32,
    src: u16,
    el: Element,
    flags: u8,
    over_time: bool,
) {
    if w.avatars.life[a].dead {
        return;
    }
    let k = w.keys;
    soak::before_player_blow(w, a, flags);
    if !over_time {
        footwork::struck(w, a);
    }
    let l = &mut w.avatars.life[a];
    let mut amount = amount as f32;
    let mut barrier_gone = false;
    let mut soak = 0.0;
    if l.barrier > 0.0 {
        soak = l.barrier.min(amount);
        l.barrier -= soak;
        amount -= soak;
        barrier_gone = l.barrier <= 0.0;
    }
    let undying = &mut w.skills.avatars[a].undying;
    if w.tick < undying.until {
        // Cannot fall: life stops at 1 and the rest is held.
        let room = (l.hp - 1.0).max(0.0);
        if amount > room {
            undying.held += amount - room;
            amount = room;
        }
    }
    // `beastInstead`: a blow that would kill fells the first companion instead.
    if !over_time && amount >= w.avatars.life[a].hp && pets::orders::takes_blow(w, a) {
        amount = 0.0;
    }
    let l = &mut w.avatars.life[a];
    let lost = amount.min(l.hp);
    l.hp = (l.hp - amount).max(0.0);
    l.calm = 0.0;
    let fell = l.hp <= 0.0;
    let max_hp = l.max_hp;
    if barrier_gone {
        w.avatars.statuses[a].remove(k.s.warded);
        shell::broken(w, a);
    }
    w.skills.rewind[a].record(w.tick, lost);
    soak::soaked(w, a, soak, over_time);
    progression::mark_combat(w, a);
    let mv = w.avatars.mv[a];
    let from = if src == NONE || flags & event_flags::FROM_AVATAR != 0 {
        0
    } else {
        event_flags::FROM_MONSTER
    };
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Damage, src, a as u16)
            .at(mv.x, mv.z)
            .value(amount as u32)
            .ab(element_index(el), soak)
            .flags(flags | from),
    );
    resource::hurt(w, a, amount, max_hp, over_time);
    if flags & (event_flags::FROM_AVATAR | event_flags::FROM_GUARD | event_flags::DOT) == 0 {
        reflect(w, a, src, soak);
    }
    pvp::hurt(w, a);
    switches::check_overheat_hp(w, a);
    // Any hit breaks a war capture (§15.7).
    crate::zone::systems::quests::war_damaged(w, a);
    if fell {
        let who = flags & (event_flags::FROM_AVATAR | event_flags::FROM_GUARD);
        if who & event_flags::FROM_AVATAR != 0 {
            pvp::on_kill(w, usize::from(src), a);
        } else if who & event_flags::FROM_GUARD != 0 {
            pvp::on_guard_kill(w, a);
        }
        fall(w, a, src, who);
    }
}

/// Sends a share of the `soaked` damage back at monster `src` while a reflecting barrier holds.
/// Monsters only: a player's hit never comes back.
fn reflect(w: &mut ZoneWorld, a: usize, src: u16, soaked: f32) {
    let r = w.skills.avatars[a].reflect;
    let source = usize::from(src);
    let back = (soaked * r.share).round();
    if back >= 1.0 && w.tick < r.until {
        if w.monsters.used.get(source).copied().unwrap_or(false) {
            reflect_at(w, a, source, back, r);
        }
        if r.radius > 0.0 {
            let at = w.avatars.mv[a];
            for m in 0..w.monsters.used.len() {
                if m != source && behaviors::near(w, a as u16, m, at.x, at.z, r.radius) {
                    reflect_at(w, a, m, back, r);
                }
            }
        }
    }
    // The barrier broke: what is raised next does not reflect.
    if w.avatars.life[a].barrier <= 0.0 {
        w.skills.avatars[a].reflect.share = 0.0;
    }
}

fn reflect_at(w: &mut ZoneWorld, a: usize, m: usize, back: f32, r: Reflect) {
    if !w.monsters.life[m].dead {
        status::taunt(w, m, a as u16, None, r.taunt);
        if r.chill > 0.0 {
            let id = w.keys.s.chill;
            let dur = behaviors::REFLECT_CHILL_S * w.avatars.build[a].derived.status_duration;
            status::apply_monster(w, m, id, dur, r.chill, 1, Some(a as u16));
        }
        let element = r.element.unwrap_or(Element::Physical);
        damage_monster(w, m, back as u32, Some(a as u16), element, 0);
    }
}

/// `healHero`; healing draws half its amount as threat on monsters fighting the avatar (§8.4).
pub(crate) fn heal_avatar(w: &mut ZoneWorld, a: usize, amount: f32, threat: bool) {
    if w.avatars.life[a].dead || amount <= 0.0 {
        return;
    }
    let healing = w.avatars.build[a].derived.healing
        * w.endgame.heal_mul
        * pvp::heal_share(w, a)
        * switches::heal_mul(w, a);
    let l = &mut w.avatars.life[a];
    let before = l.hp;
    l.hp = l.max_hp.min(l.hp + amount * healing);
    let healed = l.hp - before;
    if threat && healed > 0.0 {
        let s = a as u16;
        for m in 0..w.monsters.used.len() {
            if w.monsters.used[m] && w.monsters.ai[m].target == s {
                w.monsters.threat[m].add(s, healed * 0.5);
            }
        }
    }
}

/// `barrierHero`: a barrier of `pct` of maximum life that lasts `duration` seconds. The stronger of
/// two holds, unless they add up ([`soak::barrier_cap`]).
pub(crate) fn barrier_avatar(w: &mut ZoneWorld, a: usize, pct: f32, duration: f32) {
    if w.avatars.life[a].dead {
        return;
    }
    let gen_mul = w.avatars.build[a].derived.barrier_gen;
    let cap = soak::barrier_cap(w, a);
    let l = &mut w.avatars.life[a];
    // A Barrier raised from nothing does not burst as the last one would have (`shell`).
    if l.barrier <= 0.0 {
        w.skills.shells.disarm(a);
    }
    let mut raised = l.max_hp * pct * gen_mul;
    // `barrierAdds`: it goes on top of the one that holds, up to the cap.
    if cap > 0.0 {
        raised = (l.barrier + raised).min(cap);
    }
    l.barrier = l.barrier.max(raised);
    let barrier = l.barrier;
    let warded = w.keys.s.warded;
    status::apply_avatar(w, a, warded, duration, barrier, 1);
}

/// The Barrier is gone at once, with what it reflected (`spendBarrier`).
pub(crate) fn break_barrier(w: &mut ZoneWorld, a: usize) {
    w.avatars.life[a].barrier = 0.0;
    w.skills.avatars[a].reflect.share = 0.0;
    let warded = w.keys.s.warded;
    w.avatars.statuses[a].remove(warded);
}

/// `gain`: resource, scaled by `gen_mul` unless `scaled` is false.
/// Nothing is gained while the resource overflows; reaching the max may start an overflow.
pub(crate) fn gain(w: &mut ZoneWorld, a: usize, amount: f32, scaled: bool) {
    // What casts, hits and companions generate (`scaled`) is shut for some (`pets::orders`).
    if amount > 0.0 && (resource::sealed(w, a) || (scaled && !pets::orders::generates(w, a))) {
        return;
    }
    let d = &w.avatars.build[a].derived;
    let mul = if scaled { d.gen_mul } else { 1.0 };
    let max = resource::max_resource(w, a);
    let l = &mut w.avatars.life[a];
    l.resource = max.min(l.resource + amount * mul).max(0.0);
    if amount > 0.0 {
        resource::after_gain(w, a);
    }
}

// ---------------------------------------------------------------------------------------------
// Deaths and xp

/// `slay`: monster `m` died; `killer` landed the blow.
pub(crate) fn slay(w: &mut ZoneWorld, m: usize, killer: Option<u16>) {
    let k = w.keys;
    {
        let l = &mut w.monsters.life[m];
        l.dead = true;
        l.death_t = 0.0;
        l.drop_stances();
        l.frenzy = 0.0;
    }
    let had = w.monsters.statuses[m];
    w.monsters.statuses[m].clear();
    let info = w.monsters.info[m];
    let pos = w.monsters.pos[m];
    let generation = w.monsters.generation[m];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::MonsterDied, m as u16, killer.unwrap_or(NONE))
            .at(pos.x, pos.z)
            .value(u32::from(info.def.0)),
    );
    for a in 0..w.avatars.used.len() {
        if w.avatars.used[a]
            && w.avatars.act[a]
                .target
                .is_some_and(|t| t.slot == m as u16 && t.generation == generation)
        {
            let act = &mut w.avatars.act[a];
            act.target = None;
            act.pursue = false;
        }
    }
    grant_kill(w, m);
    news::boss_died(w, m);
    loot::drop_from(w, m);
    if let Some(s) = killer {
        let a = s as usize;
        let d = w.avatars.build[a].derived;
        if d.life_on_kill > 0.0 {
            heal_avatar(w, a, d.life_on_kill, false);
        }
        if d.resource_on_kill != 0.0 {
            gain(w, a, d.resource_on_kill, false);
        }
        skills::spread_on_death(w, a, m, &had);
        hearth_ward(w, a, &had);
        glyphs::on_kill(w, a, pos.x, pos.z);
    }
    quarry::jump(w, m, &had);
    tally::on_slay(w, m);
    if info.affix_mask & k.a.blazing != 0 {
        specials::patch(w, m, 2.2, 3.0, 0.35, Element::Fire);
    }
    endgame::keys::on_slay(w, m);
    rift::on_slay(w, m);
    nemesis::on_slay(w, m);
}

/// Hearth Ward: while the brand burns, a kill of a Burning foe raises a Barrier of the brand
/// skill's `ward` (the share of max life) for `barrierDur`.
fn hearth_ward(w: &mut ZoneWorld, a: usize, had: &Statuses) {
    let k = w.keys;
    if !had.has(k.s.burn) || !w.avatars.statuses[a].has(k.s.brand) {
        return;
    }
    let sk = w.skills.keys;
    let ward = w.avatars.build[a].skills().iter().find_map(|s| {
        let pct = s.params.get(sk.ward).filter(|v| *v > 0.0)?;
        Some((pct, s.params.get(sk.barrier_dur).unwrap_or(4.0)))
    });
    if let Some((pct, duration)) = ward {
        barrier_avatar(w, a, pct, duration);
    }
}

/// Whether avatar `b` shares the kill of a monster with threat table `threat` at `pos`: alive,
/// and credited or within [`PARTY_RANGE`] in the party of a credited avatar. Xp and loot (M9)
/// both follow it.
pub(crate) fn earns_kill(w: &ZoneWorld, threat: &Threat, pos: (f32, f32), b: usize) -> bool {
    if !w.avatars.used[b] || w.avatars.life[b].dead {
        return false;
    }
    if threat.has_credit(b as u16) {
        return true;
    }
    let party = w.avatars.party[b];
    if party == 0 {
        return false;
    }
    let mv = &w.avatars.mv[b];
    if len2(mv.x - pos.0, mv.z - pos.1) > PARTY_RANGE * PARTY_RANGE {
        return false;
    }
    (0..w.avatars.used.len())
        .any(|c| w.avatars.used[c] && w.avatars.party[c] == party && threat.has_credit(c as u16))
}

/// Kill credit and party xp (§8.4): every avatar that damaged the monster gets the kill; party
/// members within [`PARTY_RANGE`] of the kill share its xp as `xp·(1 + 0.1·min(4, n − 1))/n`.
fn grant_kill(w: &mut ZoneWorld, m: usize) {
    let threat = w.monsters.threat[m];
    let info = w.monsters.info[m];
    let pos = w.monsters.pos[m];
    let n = w.avatars.used.len();
    let eligible = |w: &ZoneWorld, b: usize| earns_kill(w, &threat, (pos.x, pos.z), b);
    // The boss of a dungeon clears it: `ClearDungeon` objectives read the tier and the key.
    // A rift's guardian is a rift clear instead.
    let clears = info.boss()
        && w.cfg.kind == ZoneKind::Dungeon
        && w.cfg.rift.is_none()
        && !quests::in_event_instance(w);
    let boss_kill = endgame::bosses::is_world_boss(w, m) || endgame::bosses::is_lair_boss(w, m);
    for b in 0..n {
        if !eligible(w, b) {
            continue;
        }
        book::on_kill(w, b, info.def, boss_kill);
        let party = w.avatars.party[b];
        let share = if party == 0 {
            1.0
        } else {
            let members = (0..n)
                .filter(|&c| w.avatars.party[c] == party && eligible(w, c))
                .count() as f32;
            (1.0 + 0.1 * (members - 1.0).min(4.0)) / members
        };
        let level = w.avatars.sheet[b].level;
        let xp_mul = w.avatars.build[b].derived.xp_mul;
        let raw = info.xp as f32
            * xp_factor(level, info.level)
            * (1.0 + NIGHT_XP * w.night)
            * xp_mul
            * share;
        let gained = raw.round().max(1.0) as u32;
        let s = b as u16;
        if threat.has_credit(s) {
            w.avatars.progress[b].kills += 1;
        }
        w.events.push(
            ZoneEvent::new(ZoneEventKind::Kill, s, m as u16)
                .at(pos.x, pos.z)
                .value(u32::from(info.def.0)),
        );
        progression::grant_kill_xp(w, b, gained);
        flood::on_kill(w, b, &info);
        pets::on_kill(w, b, info.level);
        if clears {
            let mut e = quests::QuestEvent::new(quests::Ev::DungeonCleared, s, NONE);
            e.b = u16::from(w.cfg.world_tier);
            e.c = w.cfg.key_affixes.count_ones() as u16;
            e.x = pos.x;
            e.z = pos.z;
            quests::push(w, e);
            loot::torn_page(w, b, loot::PageSource::Chest, m as u32);
        }
    }
}

/// `fall`: avatar `a` died; monsters drop it from their threat tables.
pub(crate) fn fall(w: &mut ZoneWorld, a: usize, src: u16, flags: u8) {
    if w.avatars.life[a].dead {
        return;
    }
    {
        let l = &mut w.avatars.life[a];
        l.dead = true;
        l.respawn = RESPAWN_DELAY;
        l.hp = 0.0;
    }
    let act = &mut w.avatars.act[a];
    act.target = None;
    act.pursue = false;
    act.cast = None;
    act.input = Default::default();
    skills::interrupt(w, a);
    w.avatars.progress[a].deaths += 1;
    let mv = w.avatars.mv[a];
    w.events.push(
        ZoneEvent::new(ZoneEventKind::AvatarDied, a as u16, src)
            .at(mv.x, mv.z)
            .flags(flags),
    );
    vendors::wear_death(w, a);
    stakes::fall(w, a);
    pets::owner_fell(w, a);
    nemesis::on_fall(w, a, src, flags);
    scrapers::fell(w, a, src, flags);
    forget_avatar(w, a as u16);
}

/// Drops avatar `s` from every threat table and target.
pub(crate) fn forget_avatar(w: &mut ZoneWorld, s: u16) {
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] {
            continue;
        }
        w.monsters.threat[m].forget(s);
        if w.monsters.ai[m].target == s {
            w.monsters.ai[m].target = NONE;
        }
    }
}
