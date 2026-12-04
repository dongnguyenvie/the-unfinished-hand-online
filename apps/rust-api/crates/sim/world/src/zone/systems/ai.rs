// Ported from Brushwild (MIT) src/game/systems/ai.ts — see THIRD_PARTY_NOTICES.md
//! Monster AI (`docs/specs/mmo.md` §8.3 step 4, §8.4): idle wander, notice, chase with a threat
//! table and leash, the basic attack, specials, return home, push and separation.

use rb_sim_content::common::Element;
use rb_sim_content::items::{BossPhaseDef, MonsterDef, SpecialDef, SpecialKind};
use rb_sim_math::{TAU, cos, exp, len2, sin, sqrt};

use crate::rpg::rng_chance;
use crate::zone::state::{AiState, NONE, THREAT_SLOTS};
use crate::zone::systems::movement::{AVATAR_RADIUS, damp_angle, yaw_from_dir};
use crate::zone::systems::{
    avatar_fair, combat, openings, pets, spawner, specials, status, tether,
};
use crate::zone::world::{ZoneEvent, ZoneEventKind, ZoneWorld, telegraph_shape};

/// When the basic attack lands, as a fraction of its action (`HIT_AT`).
pub const HIT_AT: f32 = 0.5;
/// Notice range bonus at full night (`NIGHT_AGGRO`).
pub const NIGHT_AGGRO: f32 = 0.45;
/// Buckets of the separation hash; a power of two.
pub const CELL_BUCKETS: usize = 4096;
/// Side of a separation cell, in units.
const CELL: f32 = 4.0;

#[inline]
fn bucket(x: f32, z: f32) -> usize {
    let cx = (x / CELL).floor() as i32;
    let cz = (z / CELL).floor() as i32;
    (cx.wrapping_mul(73_856_093) ^ cz.wrapping_mul(19_349_663)) as u32 as usize & (CELL_BUCKETS - 1)
}

/// The AI system.
pub fn run(w: &mut ZoneWorld) {
    let dt = w.dt;
    rebuild_cells(w);
    for m in 0..w.monsters.used.len() {
        if !w.monsters.used[m] {
            continue;
        }
        if w.monsters.life[m].dead {
            w.monsters.life[m].death_t += dt;
            continue;
        }
        step(w, m);
    }
}

fn rebuild_cells(w: &mut ZoneWorld) {
    let ms = &mut w.monsters;
    ms.cell_head.fill(NONE);
    for m in 0..ms.used.len() {
        if !ms.used[m] || ms.life[m].dead {
            continue;
        }
        let b = bucket(ms.pos[m].x, ms.pos[m].z);
        ms.cell_of[m] = b as u32;
        ms.cell_next[m] = ms.cell_head[b];
        ms.cell_head[b] = m as u16;
    }
}

/// Distance from monster `m` to avatar `a`.
#[inline]
fn dist_to(w: &ZoneWorld, m: usize, a: usize) -> f32 {
    let p = &w.monsters.pos[m];
    let v = &w.avatars.mv[a];
    sqrt(len2(v.x - p.x, v.z - p.z))
}

/// May monster `m` fight avatar `a`?
#[inline]
fn can_fight(w: &ZoneWorld, m: usize, a: usize) -> bool {
    avatar_fair(w, a) && crate::zone::systems::may_engage(w, m, a)
}

/// The top threat among avatars inside the leash, ties broken by distance (§8.4).
fn pick_target(w: &ZoneWorld, m: usize) -> u16 {
    let ai = &w.monsters.ai[m];
    let leash = w.cfg.leash();
    let t = &w.monsters.threat[m];
    let mut best = NONE;
    let mut best_t = -1.0;
    let mut best_d = f32::MAX;
    for i in 0..THREAT_SLOTS {
        let (a, v) = t.entries[i];
        if a == NONE || !can_fight(w, m, a as usize) {
            continue;
        }
        let mv = &w.avatars.mv[a as usize];
        if len2(mv.x - ai.hx, mv.z - ai.hz) > leash * leash {
            continue;
        }
        let d = dist_to(w, m, a as usize);
        if v > best_t || (v == best_t && d < best_d) {
            best = a;
            best_t = v;
            best_d = d;
        }
    }
    best
}

/// The taunt on monster `m`: the avatar it must fight, and the companion of theirs that
/// taunted it, if one did. None once that avatar cannot be fought inside the leash.
fn taunter(w: &ZoneWorld, m: usize) -> Option<(u16, Option<usize>)> {
    let id = w.keys.s.taunted;
    let s = w.monsters.statuses[m]
        .as_slice()
        .iter()
        .find(|s| s.id == id)?;
    let a = s.src?;
    if !can_fight(w, m, usize::from(a)) {
        return None;
    }
    let ai = &w.monsters.ai[m];
    let leash = w.cfg.leash();
    let mv = &w.avatars.mv[usize::from(a)];
    if len2(mv.x - ai.hx, mv.z - ai.hz) > leash * leash {
        return None;
    }
    let pet = (s.potency as usize)
        .checked_sub(1)
        .filter(|&p| w.pets.get(p).is_some_and(|x| x.live() && x.owner == a));
    Some((a, pet))
}

/// Leaves the fight: threat and target dropped, back to the spawn point.
fn go_home(w: &mut ZoneWorld, m: usize) {
    w.monsters.threat[m].clear();
    let ai = &mut w.monsters.ai[m];
    ai.state = AiState::Home;
    ai.target = NONE;
    ai.pet = 0;
    ai.pet_threat = 0.0;
    ai.on_pet = false;
    ai.action = false;
    ai.provoked = false;
    w.monsters.life[m].drop_stances();
    w.monsters.pos[m].lift = 0.0;
}

/// Active data-driven boss phase (`phases[phase - 1]`), if any (§8.4, §14.4).
#[inline]
pub(crate) fn active_phase<'a>(
    w: &ZoneWorld,
    m: usize,
    def: &'a MonsterDef,
) -> Option<&'a BossPhaseDef> {
    let p = w.monsters.ai[m].phase;
    if p == 0 {
        None
    } else {
        def.phases.get(usize::from(p - 1))
    }
}

/// The extra boss phase of the instance's world tier, once monster `m` is in it.
pub(crate) fn tier_phase_def(w: &ZoneWorld, m: usize) -> Option<&'static BossPhaseDef> {
    if !w.monsters.ai[m].tier_phase {
        return None;
    }
    w.endgame.tier.and_then(|t| t.boss_phase.as_ref())
}

/// The extra phase a world tier gives every boss (§14.1: tier IV), besides the boss's own.
fn tier_phase(w: &mut ZoneWorld, m: usize, def: &MonsterDef) {
    if !w.monsters.info[m].boss() || w.monsters.ai[m].tier_phase {
        return;
    }
    let Some(ph) = w.endgame.tier.and_then(|t| t.boss_phase.as_ref()) else {
        return;
    };
    let l = w.monsters.life[m];
    if l.hp > l.max_hp * ph.hp_pct {
        return;
    }
    w.monsters.ai[m].tier_phase = true;
    let p = w.monsters.pos[m];
    w.events
        .push(ZoneEvent::new(ZoneEventKind::Enraged, m as u16, NONE).at(p.x, p.z));
    spawner::summon_around(w, m, u32::from(ph.summon_count));
    if ph.hazard_r > 0.0 && ph.hazard_s > 0.0 {
        let element = ph
            .hazard_element
            .or(def.special.element)
            .unwrap_or(Element::Poison);
        specials::cloud(w, m, p.x, p.z, ph.hazard_r, ph.hazard_s, 0.5, 0.45, element);
    }
}

/// The special of a monster's row, or of the boss phase it is in.
#[inline]
fn active_special<'a>(w: &ZoneWorld, m: usize, def: &'a MonsterDef) -> &'a SpecialDef {
    active_phase(w, m, def)
        .and_then(|p| p.special.as_ref())
        .unwrap_or(&def.special)
}

/// The special monster `m` can make at a target `dist` away, and whether it is its
/// `near_special`: its own first.
fn pick_special<'a>(
    w: &ZoneWorld,
    m: usize,
    def: &'a MonsterDef,
    dist: f32,
) -> Option<(&'a SpecialDef, bool)> {
    let l = w.monsters.life[m];
    let fits = |sp: &SpecialDef| {
        dist >= sp.min
            && dist <= sp.max
            && sp
                .params
                .get(w.keys.p.below)
                .is_none_or(|b| l.hp < l.max_hp * b)
    };
    let own = active_special(w, m, def);
    if fits(own) {
        return Some((own, false));
    }
    let near = def.near_special.as_ref()?;
    fits(near).then_some((near, true))
}

fn boss_phases(w: &mut ZoneWorld, m: usize, def: &MonsterDef) {
    let info = w.monsters.info[m];
    if !info.boss() {
        return;
    }
    if def.phases.is_empty() {
        if w.monsters.ai[m].phase == 0 {
            let l = w.monsters.life[m];
            if l.hp < l.max_hp * 0.5 {
                w.monsters.ai[m].phase = 1;
                let p = w.monsters.pos[m];
                w.events
                    .push(ZoneEvent::new(ZoneEventKind::Enraged, m as u16, NONE).at(p.x, p.z));
                spawner::summon_around(w, m, 3);
            }
        }
        return;
    }
    if w.monsters.ai[m].phase > 0
        && matches!(
            w.monsters.ai[m].state,
            AiState::Chase | AiState::Attack | AiState::Special
        )
    {
        w.monsters.ai[m].phase_t += w.dt;
    }
    while usize::from(w.monsters.ai[m].phase) < def.phases.len() {
        let idx = usize::from(w.monsters.ai[m].phase);
        let ph = &def.phases[idx];
        let l = w.monsters.life[m];
        if l.hp > l.max_hp * ph.hp_pct {
            break;
        }
        let next_phase = (idx + 1) as u8;
        {
            let ai = &mut w.monsters.ai[m];
            ai.phase = next_phase;
            ai.phase_t = 0.0;
            ai.scd = 0.0;
            // The new phase may bring another special: one under way is dropped, not
            // finished as the other kind.
            if ai.state == AiState::Special {
                ai.state = AiState::Chase;
            }
        }
        w.monsters.life[m].drop_stances();
        w.monsters.pos[m].lift = 0.0;
        let p = w.monsters.pos[m];
        w.events.push(
            ZoneEvent::new(ZoneEventKind::Enraged, m as u16, NONE)
                .at(p.x, p.z)
                .value(u32::from(next_phase)),
        );
        if let Some(group) = ph.summon {
            let target = w.monsters.ai[m].target;
            spawner::spawn_group_owned(
                w,
                group.index(),
                p.x,
                p.z,
                info.level,
                info.personal_to,
                info.party_to,
            );
            if target != NONE {
                for s in 0..w.monsters.used.len() {
                    if w.monsters.used[s]
                        && !w.monsters.life[s].dead
                        && w.monsters.info[s].group == group.0
                        && w.monsters.info[s].personal_to == info.personal_to
                        && w.monsters.ai[s].target == NONE
                    {
                        w.monsters.ai[s].provoked = true;
                        w.monsters.ai[s].state = AiState::Chase;
                        w.monsters.ai[s].target = target;
                        w.monsters.threat[s].add(target, 1.0);
                    }
                }
            }
        }
        if ph.summon_count > 0 {
            spawner::summon_around(w, m, u32::from(ph.summon_count));
        }
        if ph.barrier_pct > 0.0 {
            let l = &mut w.monsters.life[m];
            l.barrier = l.barrier.max(l.max_hp * ph.barrier_pct);
        }
        w.monsters.ai[m].burst_t = 0.4;
        if ph.hazard_r > 0.0 && ph.hazard_s > 0.0 {
            let el = ph
                .hazard_element
                .or_else(|| ph.special.as_ref().and_then(|s| s.element))
                .or(def.special.element)
                .unwrap_or(Element::Poison);
            specials::cloud(w, m, p.x, p.z, ph.hazard_r, ph.hazard_s, 0.5, 0.45, el);
        }
    }
}

/// The arena bursts of the active boss phase: `bursts` circles land around the boss, the first
/// under its target, each showing `burst_warn` seconds first (variety.md).
fn phase_bursts(w: &mut ZoneWorld, m: usize, def: &MonsterDef) {
    let Some(ph) = active_phase(w, m, def) else {
        return;
    };
    if ph.bursts == 0 || ph.burst_r <= 0.0 {
        return;
    }
    let ai = w.monsters.ai[m];
    if !matches!(
        ai.state,
        AiState::Chase | AiState::Attack | AiState::Special
    ) {
        return;
    }
    let t = ai.burst_t - w.dt;
    w.monsters.ai[m].burst_t = t;
    if t > 0.0 {
        return;
    }
    w.monsters.ai[m].burst_t = if ph.burst_every > 0.0 {
        ph.burst_every
    } else {
        f32::MAX
    };
    let el = ph
        .burst_element
        .or(def.special.element)
        .unwrap_or(Element::Physical);
    let s = combat::striker(w, m);
    let level = w.monsters.info[m].level;
    let p = w.monsters.pos[m];
    for i in 0..ph.bursts {
        let (x, z) = if i == 0 && ai.target != NONE {
            let v = &w.avatars.mv[ai.target as usize];
            (v.x, v.z)
        } else {
            let ang = w.rng_ai.next_f32() * TAU;
            let r = 2.0 + w.rng_ai.next_f32() * 7.0;
            (p.x + cos(ang) * r, p.z + sin(ang) * r)
        };
        specials::floor_burst(
            w,
            x,
            z,
            ph.burst_r,
            ph.burst_warn.max(0.4),
            ph.burst_mult,
            el,
            s.atk,
            level,
        );
        w.events.push(
            ZoneEvent::new(ZoneEventKind::Telegraph, m as u16, ai.target)
                .at(x, z)
                .ab(ph.burst_r, ph.burst_warn.max(0.4))
                .value(telegraph_shape::CIRCLE),
        );
    }
}

fn step(w: &mut ZoneWorld, m: usize) {
    let dt = w.dt;
    let Some(def) = w.db.monsters.get(w.monsters.info[m].def.index()) else {
        return;
    };
    let info = w.monsters.info[m];
    affixes(w, m);
    boss_phases(w, m, def);
    phase_bursts(w, m, def);
    tier_phase(w, m, def);

    let held = status::stopped(&w.monsters.statuses[m], &w.keys) || w.monsters.ai[m].stun > 0.0;
    {
        let ai = &mut w.monsters.ai[m];
        ai.stun = (ai.stun - dt).max(0.0);
        ai.cd -= dt;
        ai.scd -= dt;
    }
    let frenzy = {
        let l = &mut w.monsters.life[m];
        l.frenzy = (l.frenzy - dt).max(0.0);
        l.frenzy > 0.0
    };
    let phase2 = if def.phases.is_empty() {
        if w.monsters.ai[m].phase > 0 {
            1.25
        } else {
            1.0
        }
    } else {
        active_phase(w, m, def).map_or(1.0, |p| {
            p.speed_mul
                * if p.enrage_s > 0.0 && w.monsters.ai[m].phase_t >= p.enrage_s {
                    1.5
                } else {
                    1.0
                }
        })
    };
    let tier_speed = tier_phase_def(w, m).map_or(1.0, |p| p.speed_mul);
    let speed = def.speed
        * info.speed_mul
        * status::speed_mul(&w.monsters.statuses[m], &w.keys)
        * phase2
        * tier_speed
        * if frenzy {
            def.special.params.get(w.keys.p.haste).unwrap_or(1.6)
        } else {
            1.0
        };
    let leash = w.cfg.leash();
    if def.special.kind == SpecialKind::Flee {
        flee(w, m, def, speed, held);
        return;
    }

    let mut dx = 0.0;
    let mut dz = 0.0;
    let mut face: Option<(f32, f32, f32)> = None;
    if held {
        let ai = &mut w.monsters.ai[m];
        if matches!(ai.state, AiState::Attack | AiState::Special) {
            ai.state = AiState::Chase;
            ai.action = false;
            w.monsters.life[m].drop_stances();
            w.monsters.pos[m].lift = 0.0;
            w.monsters.sp[m].done = true;
        }
    } else {
        match w.monsters.ai[m].state {
            AiState::Idle => {
                // One that keeps still is at its own spot already: walking home ends there.
                let speed = if def.still { 0.0 } else { speed };
                idle(w, m, def.aggro, speed, &mut dx, &mut dz)
            }
            AiState::Chase => {
                let taunt = taunter(w, m);
                let target = taunt.map_or_else(|| pick_target(w, m), |(a, _)| a);
                w.monsters.ai[m].target = target;
                // A tamer companion that drew more threat than the avatar is fought instead;
                // a taunt leaves no such choice.
                let pet = match taunt {
                    Some((_, Some(p))) => pets::taunted_to(w, m, p),
                    Some((_, None)) => None,
                    None => pets::monster_pet(w, m, target),
                };
                // One a tether set on its neighbour goes there, past who it fought.
                let pet = tether::goal(w, m).or(pet);
                let p = w.monsters.pos[m];
                let ai = w.monsters.ai[m];
                let from_home = sqrt(len2(p.x - ai.hx, p.z - ai.hz));
                if (target == NONE && pet.is_none()) || from_home > leash {
                    go_home(w, m);
                } else {
                    let (gx, gz, gr) = match pet {
                        Some(at) => at,
                        None => {
                            let mv = w.avatars.mv[target as usize];
                            (mv.x, mv.z, AVATAR_RADIUS)
                        }
                    };
                    let (tx, tz) = (gx - p.x, gz - p.z);
                    let to_p = sqrt(len2(tx, tz));
                    let reach = def.range + info.radius * 0.5 + gr;
                    let (ux, uz) = if to_p > 1.0e-4 {
                        (tx / to_p, tz / to_p)
                    } else {
                        (0.0, 0.0)
                    };
                    if let Some([near, _]) = def.keep {
                        let away = if to_p < near { -0.75 } else { 0.0 };
                        let side = if m % 2 == 1 { 0.35 } else { -0.35 };
                        let mx = ux * away - uz * side;
                        let mz = uz * away + ux * side;
                        dx = mx * speed * dt;
                        dz = mz * speed * dt;
                    } else if to_p > reach * 0.9 {
                        dx = ux * speed * dt;
                        dz = uz * speed * dt;
                    }
                    face = Some((tx, tz, 9.0));
                    let special = if pet.is_none() && ai.scd <= 0.0 {
                        pick_special(w, m, def, to_p)
                    } else {
                        None
                    };
                    if let Some((sp, near)) = special {
                        let ai = &mut w.monsters.ai[m];
                        ai.state = AiState::Special;
                        ai.near = near;
                        specials::begin(w, m, sp);
                        dx = 0.0;
                        dz = 0.0;
                    } else if to_p <= reach && ai.cd <= 0.0 {
                        let tele = w.scales.telegraph;
                        let ai = &mut w.monsters.ai[m];
                        ai.state = AiState::Attack;
                        ai.action = true;
                        ai.action_t = 0.0;
                        ai.action_dur = (def.attack_time * tele).max(0.05);
                        ai.struck = false;
                        ai.on_pet = pet.is_some();
                        w.events.push(
                            ZoneEvent::new(ZoneEventKind::Telegraph, m as u16, target)
                                .at(p.x, p.z)
                                .ab(def.range + info.radius + 0.4, def.attack_time * tele * 0.5)
                                .value(telegraph_shape::CIRCLE),
                        );
                    }
                }
            }
            AiState::Attack => {
                let target = w.monsters.ai[m].target;
                let p = w.monsters.pos[m];
                let ai = w.monsters.ai[m];
                if let Some((x, z, _)) = tether::goal(w, m) {
                    face = Some((x - p.x, z - p.z, 9.0));
                } else if ai.on_pet && ai.pet != 0 {
                    if let Some(x) = w.pets.get(usize::from(ai.pet - 1)) {
                        face = Some((x.x - p.x, x.z - p.z, 9.0));
                    }
                } else if target != NONE {
                    let mv = w.avatars.mv[target as usize];
                    face = Some((mv.x - p.x, mv.z - p.z, 9.0));
                }
                let ai = &mut w.monsters.ai[m];
                ai.action_t += dt / ai.action_dur;
                let strike = !ai.struck && ai.action_t >= HIT_AT;
                if strike {
                    ai.struck = true;
                }
                let end = ai.action_t >= 1.0;
                if strike {
                    combat::maul(w, m);
                }
                if end {
                    openings::blow_over(w, m);
                    let roll = 0.8 + w.rng_ai.next_f32() * 0.4;
                    let ai = &mut w.monsters.ai[m];
                    ai.action = false;
                    ai.action_t = 0.0;
                    ai.cd = def.cooldown * info.cd_mul * roll * if frenzy { 0.5 } else { 1.0 };
                    if ai.state == AiState::Attack {
                        ai.state = AiState::Chase;
                    }
                }
            }
            AiState::Special => {
                let sp = match &def.near_special {
                    Some(near) if w.monsters.ai[m].near => near,
                    _ => active_special(w, m, def),
                };
                let (sx, sz, done) = specials::update(w, m, sp);
                dx = sx;
                dz = sz;
                if done {
                    openings::blow_over(w, m);
                    let mul = if info.boss() {
                        0.45
                    } else if info.elite() {
                        0.6
                    } else {
                        1.0
                    } * if w.monsters.ai[m].phase > 0 { 0.7 } else { 1.0 };
                    let roll = 0.85 + w.rng_ai.next_f32() * 0.3;
                    let ai = &mut w.monsters.ai[m];
                    if ai.state == AiState::Special {
                        ai.state = AiState::Chase;
                    }
                    ai.scd = sp.every * mul * roll;
                    ai.cd = ai.cd.max(0.6);
                    w.monsters.life[m].drop_stances();
                    w.monsters.pos[m].lift = 0.0;
                }
            }
            AiState::Home => {
                let p = w.monsters.pos[m];
                let ai = w.monsters.ai[m];
                let (hx, hz) = (ai.hx - p.x, ai.hz - p.z);
                let d = sqrt(len2(hx, hz));
                let l = &mut w.monsters.life[m];
                l.hp = l.max_hp.min(l.hp + l.max_hp * 0.25 * dt);
                if d < 1.2 {
                    // A reset heals to full (§8.4).
                    l.hp = l.max_hp;
                    w.monsters.statuses[m].clear();
                    let ai = &mut w.monsters.ai[m];
                    ai.state = AiState::Idle;
                    ai.timer = 1.0;
                    ai.going = false;
                    if !def.phases.is_empty() {
                        ai.phase = 0;
                        ai.phase_t = 0.0;
                    }
                    ai.tier_phase = false;
                } else {
                    dx = hx / d * speed * dt;
                    dz = hz / d * speed * dt;
                }
            }
        }
    }
    finish_move(w, m, dx, dz, face, held);
}

/// The nearest avatar monster `m` may fight within `range`, or [`NONE`].
fn nearest_avatar(w: &ZoneWorld, m: usize, range: f32) -> u16 {
    let mut best = NONE;
    let mut best_d = range;
    for a in 0..w.avatars.used.len() {
        if !can_fight(w, m, a) {
            continue;
        }
        let d = dist_to(w, m, a);
        if d < best_d {
            best_d = d;
            best = a as u16;
        }
    }
    best
}

/// A treasure creature (`SpecialKind::Flee`, `docs/specs/mmo.md` §8.4): it never attacks. It
/// wanders until an avatar comes within its notice range or hits it, then runs from the nearest
/// avatar within `r` at `speed` × its speed, and vanishes `life` seconds after it took fright.
/// It stays in `Chase` while it runs, so its pack and the ambient despawn see it as engaged.
fn flee(w: &mut ZoneWorld, m: usize, def: &MonsterDef, speed: f32, held: bool) {
    let dt = w.dt;
    let k = w.keys.p;
    let life = def.special.params.get(k.life).unwrap_or(12.0);
    let r = def.special.params.get(k.r).unwrap_or(14.0);
    let run = speed * def.special.params.get(k.speed).unwrap_or(1.0);
    let mut dx = 0.0;
    let mut dz = 0.0;
    if w.monsters.ai[m].state == AiState::Idle {
        let near = nearest_avatar(w, m, def.aggro * (1.0 + NIGHT_AGGRO * w.night));
        let ai = &mut w.monsters.ai[m];
        if near == NONE && !ai.provoked {
            if !held {
                idle(w, m, 0.0, speed, &mut dx, &mut dz);
            }
            finish_move(w, m, dx, dz, None, held);
            return;
        }
        ai.state = AiState::Chase;
        ai.going = false;
        let p = w.monsters.pos[m];
        let by = if near == NONE { ai.target } else { near };
        w.events
            .push(ZoneEvent::new(ZoneEventKind::Alert, m as u16, by).at(p.x, p.z));
    }
    let (t, hx, hz) = {
        let ai = &mut w.monsters.ai[m];
        ai.target = NONE;
        ai.flee_t += dt;
        (ai.flee_t, ai.hx, ai.hz)
    };
    if t >= life {
        spawner::free_monster(w, m);
        return;
    }
    if !held {
        let p = w.monsters.pos[m];
        let from = nearest_avatar(w, m, r);
        let (mut ux, mut uz) = (0.0, 0.0);
        if from != NONE {
            let v = &w.avatars.mv[from as usize];
            let (ax, az) = (p.x - v.x, p.z - v.z);
            let d = sqrt(len2(ax, az)).max(1.0e-4);
            // Away from the avatar, weaving side to side so a wall does not pin it.
            let weave = sin(t * 2.3) * 0.45;
            ux = ax / d - az / d * weave;
            uz = az / d + ax / d * weave;
        }
        // Past the leash it bends back toward home, so it never runs out of its spot.
        let (hx, hz) = (hx - p.x, hz - p.z);
        let home = sqrt(len2(hx, hz));
        let leash = w.cfg.leash();
        if home > leash * 0.6 {
            let pull = ((home - leash * 0.6) / (leash * 0.4)).min(1.5);
            ux += hx / home * pull;
            uz += hz / home * pull;
        }
        let n = sqrt(len2(ux, uz));
        if n > 1.0e-4 {
            dx = ux / n * run * dt;
            dz = uz / n * run * dt;
        }
    }
    finish_move(w, m, dx, dz, None, held);
}

/// Idle: wander near home; notice the nearest avatar in range.
fn idle(w: &mut ZoneWorld, m: usize, aggro: f32, speed: f32, dx: &mut f32, dz: &mut f32) {
    let dt = w.dt;
    let info = w.monsters.info[m];
    // Provoked from range: chase whoever hit it.
    let ai = w.monsters.ai[m];
    if ai.provoked && ((ai.target != NONE && can_fight(w, m, ai.target as usize)) || ai.pet != 0) {
        w.monsters.ai[m].state = AiState::Chase;
        return;
    }
    let range = aggro
        * if info.elite() { 1.3 } else { 1.0 }
        * (1.0 + NIGHT_AGGRO * w.night)
        * if info.resident { 1.6 } else { 1.0 };
    let mut best = NONE;
    let mut best_d = range;
    for a in 0..w.avatars.used.len() {
        if !can_fight(w, m, a) {
            continue;
        }
        let d = dist_to(w, m, a);
        if d < best_d {
            best_d = d;
            best = a as u16;
        }
    }
    if best != NONE {
        w.monsters.threat[m].add(best, 1.0);
        let ai = &mut w.monsters.ai[m];
        ai.target = best;
        ai.state = AiState::Chase;
        ai.going = false;
        let p = w.monsters.pos[m];
        w.events
            .push(ZoneEvent::new(ZoneEventKind::Alert, m as u16, best).at(p.x, p.z));
        return;
    }
    let ai = &mut w.monsters.ai[m];
    ai.timer -= dt;
    if ai.timer <= 0.0 {
        let rng = &mut w.rng_ai;
        ai.timer = 2.0 + rng.next_f32() * 5.0;
        if rng_chance(rng, 0.7) {
            let ang = rng.next_f32() * TAU;
            let r = 1.5 + rng.next_f32() * 5.0;
            ai.gx = ai.hx + cos(ang) * r;
            ai.gz = ai.hz + sin(ang) * r;
            ai.going = true;
        } else {
            ai.going = false;
        }
    }
    if ai.going {
        let p = w.monsters.pos[m];
        let (gx, gz) = (ai.gx - p.x, ai.gz - p.z);
        let d = sqrt(len2(gx, gz));
        if d < 0.3 {
            ai.going = false;
        } else {
            *dx = gx / d * speed * 0.4 * dt;
            *dz = gz / d * speed * 0.4 * dt;
        }
    }
}

/// Push, separation, collision and facing.
fn finish_move(
    w: &mut ZoneWorld,
    m: usize,
    mut dx: f32,
    mut dz: f32,
    face: Option<(f32, f32, f32)>,
    held: bool,
) {
    let dt = w.dt;
    let p = w.monsters.pos[m];
    let r = w.monsters.info[m].radius;
    let pushed = {
        let ai = &mut w.monsters.ai[m];
        let pushed = ai.push_x != 0.0 || ai.push_z != 0.0;
        dx += ai.push_x * dt;
        dz += ai.push_z * dt;
        let k = exp(-9.0 * dt);
        ai.push_x *= k;
        ai.push_z *= k;
        if ai.push_x.abs() + ai.push_z.abs() < 0.05 {
            ai.push_x = 0.0;
            ai.push_z = 0.0;
        }
        pushed
    };
    let walking = dx != 0.0 || dz != 0.0;

    // Monster separation over the 3×3 cells around it.
    let mut seen = [usize::MAX; 9];
    let mut n_seen = 0;
    for oz in -1..=1 {
        for ox in -1..=1 {
            let b = bucket(p.x + ox as f32 * CELL, p.z + oz as f32 * CELL);
            if seen[..n_seen].contains(&b) {
                continue;
            }
            seen[n_seen] = b;
            n_seen += 1;
            let mut j = w.monsters.cell_head[b];
            while j != NONE {
                let o = j as usize;
                j = w.monsters.cell_next[o];
                if o == m || w.monsters.life[o].dead {
                    continue;
                }
                let q = &w.monsters.pos[o];
                let (sx, sz) = (p.x - q.x, p.z - q.z);
                let min = r + w.monsters.info[o].radius;
                let d2 = len2(sx, sz);
                if d2 < min * min && d2 > 1.0e-8 {
                    let d = sqrt(d2);
                    let f = (min - d) * 4.0 * dt / d;
                    dx += sx * f;
                    dz += sz * f;
                }
            }
        }
    }
    // Keep off the target avatar's body.
    let t = w.monsters.ai[m].target;
    if t != NONE && w.avatars.used[t as usize] {
        let v = &w.avatars.mv[t as usize];
        let (sx, sz) = (p.x - v.x, p.z - v.z);
        let pd = r + v.radius;
        let d2 = len2(sx, sz);
        if d2 < pd * pd && d2 > 1.0e-8 {
            let d = sqrt(d2);
            let f = (pd - d) * 6.0 * dt / d;
            dx += sx * f;
            dz += sz * f;
        }
    }
    if dx != 0.0 || dz != 0.0 {
        let (nx, nz) = w.terrain.move_circle(p.x, p.z, dx, dz, r);
        let pos = &mut w.monsters.pos[m];
        pos.x = nx;
        pos.z = nz;
    }
    let pos = &mut w.monsters.pos[m];
    if let Some((fx, fz, rate)) = face {
        if !held && (fx != 0.0 || fz != 0.0) {
            pos.yaw = damp_angle(pos.yaw, yaw_from_dir(fx, fz), rate, dt);
        }
    } else if walking && !pushed && !held {
        pos.yaw = damp_angle(pos.yaw, yaw_from_dir(dx, dz), 8.0, dt);
    }
}

/// Elite affix effects (`affixes()`): blazing patches, warded barriers.
fn affixes(w: &mut ZoneWorld, m: usize) {
    let dt = w.dt;
    let k = w.keys.a;
    let info = w.monsters.info[m];
    w.monsters.life[m].calm_t += dt;
    if info.affix_mask == 0 {
        return;
    }
    let ai = &mut w.monsters.ai[m];
    ai.affix_t -= dt;
    if ai.affix_t > 0.0 {
        return;
    }
    ai.affix_t = 3.5;
    let fighting = matches!(
        ai.state,
        AiState::Chase | AiState::Attack | AiState::Special
    );
    let target = ai.target;
    if info.affix_mask & k.blazing != 0
        && fighting
        && target != NONE
        && dist_to(w, m, target as usize) < 14.0
    {
        specials::patch(w, m, 1.6, 4.0, 0.3, Element::Fire);
    }
    let l = &mut w.monsters.life[m];
    if info.affix_mask & k.warded != 0 && l.barrier <= 0.0 && l.calm_t > 6.0 {
        l.barrier = l.max_hp * spawner::ward_share(info.boss());
    }
}
