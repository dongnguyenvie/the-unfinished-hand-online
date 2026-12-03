// Ported from Brushwild (MIT) src/game/systems/specials.ts and hazards.ts — see THIRD_PARTY_NOTICES.md
//! Monster specials (`docs/specs/mmo.md` §8.3 step 4) and the hazards they leave (clouds, fire
//! patches, shots).

use rb_sim_content::common::Element;
use rb_sim_content::ids::ParamId;
use rb_sim_content::items::{SpecialDef, SpecialKind};
use rb_sim_math::{PI, TAU, cos, len2, sin, sqrt, tan};

use crate::zone::state::{Hazard, HazardKind, MonsterRef, NONE, SpecialState};
use crate::zone::systems::combat::{self, Striker};
use crate::zone::systems::movement::{AVATAR_RADIUS, yaw_from_dir};
use crate::zone::systems::{avatar_fair, monster_ref_live, pets, soak, spawner, status};
use crate::zone::world::{
    MAX_HAZARDS, ParamKeys, ZoneEvent, ZoneEventKind, ZoneWorld, miss, telegraph_shape,
};

#[inline]
fn param(sp: &SpecialDef, key: ParamId, or: f32) -> f32 {
    sp.params.get(key).unwrap_or(or)
}

#[inline]
fn kind_index(k: SpecialKind) -> u32 {
    k as u32
}

/// Reach factor of elites and bosses.
fn reach_mul(w: &ZoneWorld, m: usize) -> f32 {
    let info = &w.monsters.info[m];
    if info.boss() {
        1.4
    } else if info.elite() {
        1.25
    } else {
        1.0
    }
}

/// The part of a circle ahead of its middle: the way it faces (a unit vector) and the cosine of
/// the angle it opens to each side.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sector {
    x: f32,
    z: f32,
    cos: f32,
}

impl Sector {
    /// Whether the point `(dx, dz)` from the middle lies in the angle.
    #[inline]
    pub(crate) fn holds(self, dx: f32, dz: f32) -> bool {
        dx * self.x + dz * self.z >= self.cos * sqrt(len2(dx, dz))
    }
}

/// How far past its own and an avatar's radius a charge reaches (`update`): its lane is as wide.
const CHARGE_REACH: f32 = 0.3;
/// A shot's radius when its special names none (`shot`), and how long a shot's lane is drawn: it
/// marks the bearing, not the flight.
const SHOT_R: f32 = 0.4;
const SHOT_LEN: f32 = 0.9;
/// The radians between a boss's middle shot and its two side ones (`update`).
const BOSS_SHOT_SPREAD: f32 = 0.3;
/// How long a volley's lane runs.
const VOLLEY_LEN: f32 = 9.0;

/// A circle of radius `r` at `(x, z)` that lands `t` seconds from now.
fn telegraph(w: &mut ZoneWorld, m: usize, x: f32, z: f32, r: f32, t: f32) {
    wind_up(w, m, (x, z), r, t, telegraph_shape::CIRCLE, 0);
}

/// A lane `len` long from `(x, z)` that lands `t` seconds from now. `half` is how far it reaches
/// to each side of its centre line: the lane is drawn as wide as the hit. It rides in `flags`, in
/// decimetres rounded up, so the lane drawn is never narrower than the hit.
fn lane(w: &mut ZoneWorld, m: usize, x: f32, z: f32, len: f32, t: f32, half: f32) {
    let width = ((half * 10.0).ceil() as i32).clamp(1, 255) as u8;
    wind_up(w, m, (x, z), len, t, telegraph_shape::LANE, width);
}

/// The Telegraph event. `flags` is what the shape needs beside its size (`telegraph_shape`).
fn wind_up(w: &mut ZoneWorld, m: usize, at: (f32, f32), a: f32, t: f32, shape: u32, flags: u8) {
    let target = w.monsters.ai[m].target;
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Telegraph, m as u16, target)
            .at(at.0, at.1)
            .ab(a, t)
            .value(shape)
            .flags(flags),
    );
}

/// The whole degrees a slam reaches to each side of the way it faces: half its `arc`. `None`: it
/// hits all round. Whole, because that is how the mark is told: the sector hit is the one drawn.
fn slam_half(sp_def: &SpecialDef, k: ParamKeys) -> Option<u8> {
    let half = (param(sp_def, k.arc, 360.0) * 0.5).round();
    (half < 180.0).then(|| half.max(1.0) as u8)
}

/// How far a shot reaches to each side of its flight: its radius and an avatar's.
fn shot_reach(sp_def: &SpecialDef, k: ParamKeys) -> f32 {
    param(sp_def, k.r, SHOT_R) + AVATAR_RADIUS
}

/// A volley's shots, and the radians between neighbours.
fn volley_fan(sp_def: &SpecialDef, k: ParamKeys) -> (f32, f32) {
    (
        param(sp_def, k.count, 3.0).clamp(1.0, 9.0),
        param(sp_def, k.spread, 0.3),
    )
}

/// Starts the special of monster `m` at its target.
pub(crate) fn begin(w: &mut ZoneWorld, m: usize, sp_def: &SpecialDef) {
    let k = w.keys.p;
    let rm = reach_mul(w, m);
    let elite = w.monsters.info[m].elite();
    let wind = sp_def.windup * if elite { 0.85 } else { 1.0 } * w.scales.telegraph;
    let p = w.monsters.pos[m];
    let t = w.monsters.ai[m].target;
    let (tx, tz) = if t == NONE {
        (p.x, p.z)
    } else {
        let v = &w.avatars.mv[t as usize];
        (v.x, v.z)
    };
    let mut sp = SpecialState {
        wind,
        lx: tx,
        lz: tz,
        ..SpecialState::default()
    };
    let (dx, dz) = (tx - p.x, tz - p.z);
    let d = sqrt(len2(dx, dz));
    let (ux, uz) = if d > 1.0e-4 {
        (dx / d, dz / d)
    } else {
        (0.0, 1.0)
    };
    sp.vx = ux;
    sp.vz = uz;
    w.monsters.pos[m].yaw = yaw_from_dir(ux, uz);
    match sp_def.kind {
        SpecialKind::Leap => {
            sp.r = param(sp_def, k.r, 2.2) * rm;
            telegraph(w, m, tx, tz, sp.r, wind);
        }
        SpecialKind::Charge => {
            sp.left = param(sp_def, k.dist, 11.0) * rm;
            sp.r = w.monsters.info[m].radius;
            // Its body runs the lane: as far as its own radius, an avatar's and `CHARGE_REACH` to
            // each side, and past the end of the run. `update` hits in this rectangle alone.
            let reach = sp.r + AVATAR_RADIUS + CHARGE_REACH;
            lane(w, m, p.x, p.z, sp.left + reach, wind, reach);
        }
        SpecialKind::Cloud => {
            sp.r = param(sp_def, k.r, 3.0) * rm;
            telegraph(w, m, tx, tz, sp.r, wind);
        }
        SpecialKind::Shot => {
            // A boss's two side shots leave the middle one: the lane is as wide as they reach at its end.
            let fan = if w.monsters.info[m].boss() {
                tan(BOSS_SHOT_SPREAD) * SHOT_LEN
            } else {
                0.0
            };
            lane(w, m, p.x, p.z, SHOT_LEN, wind, shot_reach(sp_def, k) + fan);
        }
        SpecialKind::Slam => {
            sp.r = param(sp_def, k.r, 3.5) * rm;
            sp.lx = p.x;
            sp.lz = p.z;
            match slam_half(sp_def, k) {
                Some(half) => wind_up(w, m, (p.x, p.z), sp.r, wind, telegraph_shape::SECTOR, half),
                None => telegraph(w, m, p.x, p.z, sp.r, wind),
            }
        }
        SpecialKind::Guard => {
            sp.r = param(sp_def, k.r, 3.0) * rm;
            sp.left = param(sp_def, k.hold, 1.5);
            w.monsters.life[m].guard = true;
        }
        SpecialKind::Volley => {
            // As wide as the fan is at the far end of the lane, where it is widest.
            let (n, spread) = volley_fan(sp_def, k);
            let fan = tan((n - 1.0) * 0.5 * spread) * VOLLEY_LEN;
            lane(
                w,
                m,
                p.x,
                p.z,
                VOLLEY_LEN,
                wind,
                shot_reach(sp_def, k) + fan,
            );
        }
        SpecialKind::Summon => {
            sp.r = 2.4;
            telegraph(w, m, p.x, p.z, sp.r, wind);
        }
        SpecialKind::Burrow => {
            // It goes under at once and surfaces where the ring is.
            sp.r = param(sp_def, k.r, 2.6) * rm;
            sp.left = sqrt(len2(tx - p.x, tz - p.z)) / wind.max(0.05);
            let l = &mut w.monsters.life[m];
            l.under = true;
            w.monsters.pos[m].lift = -1.2;
            telegraph(w, m, tx, tz, sp.r, wind);
        }
        SpecialKind::Frenzy => {
            sp.r = param(sp_def, k.r, 6.0);
            telegraph(w, m, p.x, p.z, sp.r, wind);
        }
        SpecialKind::Bulwark => {
            sp.r = param(sp_def, k.r, 2.8) * rm;
            sp.left = param(sp_def, k.hold, 2.4);
            w.monsters.life[m].shield = true;
        }
        // A whole behaviour the AI runs (`ai::flee`), never begun as a move.
        SpecialKind::Flee => {
            sp.done = true;
        }
    }
    w.monsters.sp[m] = sp;
    w.events.push(
        ZoneEvent::new(ZoneEventKind::Special, m as u16, t)
            .at(p.x, p.z)
            .value(kind_index(sp_def.kind)),
    );
}

/// Hits every fair avatar within `r` of `(x, z)`; returns whether `target` was hit.
fn area_hit(w: &mut ZoneWorld, m: usize, x: f32, z: f32, r: f32, mult: f32, el: Element) -> bool {
    area_hit_in(w, m, x, z, r, mult, el, None, 0.0)
}

/// [`area_hit`] in a `sector` of the circle alone, when there is one. Each avatar hurt is stunned
/// for `stun` seconds (0: not at all).
#[allow(clippy::too_many_arguments)]
fn area_hit_in(
    w: &mut ZoneWorld,
    m: usize,
    x: f32,
    z: f32,
    r: f32,
    mult: f32,
    el: Element,
    sector: Option<Sector>,
    stun: f32,
) -> bool {
    let s = Striker {
        heavy: true,
        ..combat::striker(w, m)
    };
    let target = w.monsters.ai[m].target;
    let mut hit_target = false;
    for a in 0..w.avatars.used.len() {
        if !avatar_fair(w, a) {
            continue;
        }
        let v = &w.avatars.mv[a];
        let (dx, dz) = (v.x - x, v.z - z);
        if len2(dx, dz) < r * r && sector.is_none_or(|c| c.holds(dx, dz)) {
            let landed = combat::hurt_avatar(w, s, a, mult, false, el);
            hit_target |= a as u16 == target && landed;
            if landed && stun > 0.0 {
                let id = w.keys.s.stun;
                status::apply_avatar(w, a, id, stun, 0.0, 1);
            }
        }
    }
    // Tamer companions in the area are hit too.
    pets::area_hit(w, s, x, z, r, mult, false, el, sector);
    hit_target
}

fn miss_target(w: &mut ZoneWorld, m: usize, reason: u32) {
    let t = w.monsters.ai[m].target;
    if t != NONE && avatar_fair(w, t as usize) {
        combat::miss_avatar(w, t as usize, reason);
    }
}

/// One tick of the special. Returns the monster's displacement and whether it ended.
pub(crate) fn update(w: &mut ZoneWorld, m: usize, sp_def: &SpecialDef) -> (f32, f32, bool) {
    let dt = w.dt;
    let k = w.keys.p;
    let mult = sp_def.mult;
    let el = sp_def.element.unwrap_or(Element::Physical);
    let mut sp = w.monsters.sp[m];
    if sp.done {
        return (0.0, 0.0, true);
    }
    sp.t += dt;
    let p = w.monsters.pos[m];
    let mut out = (0.0, 0.0);
    // Phase 2 is the recovery after the effect, shared by every kind.
    if sp.phase == 2 {
        let recover = match sp_def.kind {
            SpecialKind::Leap => 0.35,
            SpecialKind::Charge | SpecialKind::Cloud => 0.4,
            SpecialKind::Shot => 0.3,
            SpecialKind::Slam => param(sp_def, k.recover, 1.0),
            SpecialKind::Guard => 0.45,
            SpecialKind::Volley | SpecialKind::Frenzy => 0.4,
            SpecialKind::Summon => 0.6,
            SpecialKind::Burrow | SpecialKind::Bulwark => 0.5,
            SpecialKind::Flee => 0.0,
        };
        sp.done = sp.t >= recover;
        w.monsters.sp[m] = sp;
        return (0.0, 0.0, sp.done);
    }
    match sp_def.kind {
        SpecialKind::Leap => {
            let air = param(sp_def, k.air, 0.42);
            if sp.phase == 0 {
                if sp.t >= sp.wind {
                    sp.phase = 1;
                    sp.t = 0.0;
                    sp.vx = (sp.lx - p.x) / air;
                    sp.vz = (sp.lz - p.z) / air;
                }
            } else {
                out = (sp.vx * dt, sp.vz * dt);
                let kf = (sp.t / air).min(1.0);
                w.monsters.pos[m].lift = sin(kf * PI) * 1.5;
                if sp.t >= air {
                    w.monsters.pos[m].lift = 0.0;
                    if !area_hit(w, m, sp.lx, sp.lz, sp.r + 0.2, mult, el) {
                        miss_target(w, m, miss::DODGED);
                    }
                    sp.phase = 2;
                    sp.t = 0.0;
                }
            }
        }
        SpecialKind::Charge => {
            let speed = param(sp_def, k.speed, 13.0);
            if sp.phase == 0 {
                if sp.t >= sp.wind {
                    sp.phase = 1;
                    sp.t = 0.0;
                    sp.lx = p.x;
                    sp.lz = p.z;
                }
            } else {
                let went = sqrt(len2(p.x - sp.lx, p.z - sp.lz));
                if sp.t > 1.5 * dt && went < speed * dt * 0.35 {
                    sp.stuck += dt;
                }
                sp.lx = p.x;
                sp.lz = p.z;
                let s = Striker {
                    heavy: true,
                    ..combat::striker(w, m)
                };
                let mut hit = false;
                for a in 0..w.avatars.used.len() {
                    if !avatar_fair(w, a) {
                        continue;
                    }
                    let v = &w.avatars.mv[a];
                    // In front of it and in its lane: never behind, and never past the lane's end.
                    let reach = sp.r + AVATAR_RADIUS + CHARGE_REACH;
                    let (dx, dz) = (v.x - p.x, v.z - p.z);
                    let ahead = dx * sp.vx + dz * sp.vz;
                    let aside = (dx * sp.vz - dz * sp.vx).abs();
                    if ahead >= 0.0 && ahead <= reach && aside <= reach {
                        combat::hurt_avatar(w, s, a, mult, false, el);
                        hit = true;
                        break;
                    }
                }
                // A companion in the way stops the charge as well.
                if !hit
                    && let Some(q) = pets::first_within(w, p.x, p.z, sp.r + CHARGE_REACH, m as u16)
                {
                    hit = pets::hurt_by_monster(w, s, q, mult, false, el);
                }
                if hit {
                    sp.phase = 2;
                    sp.t = 0.0;
                } else if sp.left <= 0.0 || sp.stuck > 0.08 {
                    // Winded: the charge missed and the monster is open.
                    w.monsters.ai[m].stun = param(sp_def, k.winded, 1.4);
                    w.events.push(
                        ZoneEvent::new(ZoneEventKind::Miss, NONE, m as u16)
                            .at(p.x, p.z)
                            .value(miss::WINDED)
                            .flags(crate::zone::world::event_flags::TO_MONSTER),
                    );
                    sp.done = true;
                } else {
                    let step = (speed * dt).min(sp.left);
                    sp.left -= step;
                    out = (sp.vx * step, sp.vz * step);
                    w.monsters.pos[m].yaw = yaw_from_dir(sp.vx, sp.vz);
                }
            }
        }
        SpecialKind::Cloud => {
            if sp.t >= sp.wind {
                let el = sp_def.element.unwrap_or(Element::Poison);
                let tick = param(sp_def, k.tick, 0.55);
                let life = param(sp_def, k.life, 4.0);
                // It lands with a blow of its own, where it was drawn, and leaves the cloud.
                let burst = param(sp_def, k.burst, 0.0);
                if burst > 0.0 && !area_hit(w, m, sp.lx, sp.lz, sp.r, burst, el) {
                    miss_target(w, m, miss::DODGED);
                }
                cloud(w, m, sp.lx, sp.lz, sp.r, life, tick, mult, el);
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Shot => {
            if sp.t >= sp.wind {
                // Aim at where the target is now.
                let t = w.monsters.ai[m].target;
                let (mut ux, mut uz) = (sp.vx, sp.vz);
                if t != NONE {
                    let v = w.avatars.mv[t as usize];
                    let (dx, dz) = (v.x - p.x, v.z - p.z);
                    let d = sqrt(len2(dx, dz));
                    if d > 1.0e-4 {
                        ux = dx / d;
                        uz = dz / d;
                    }
                }
                shot(w, m, sp_def, ux, uz, mult, el);
                if w.monsters.info[m].boss() {
                    for side in [-BOSS_SHOT_SPREAD, BOSS_SHOT_SPREAD] {
                        let (s, c) = (sin(side), cos(side));
                        shot(w, m, sp_def, ux * c - uz * s, ux * s + uz * c, mult, el);
                    }
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Slam => {
            if sp.t >= sp.wind {
                // Where it was drawn, wherever a blow has pushed the body since.
                let sector = slam_half(sp_def, k).map(|half| Sector {
                    x: sp.vx,
                    z: sp.vz,
                    cos: cos(f32::from(half) / 360.0 * TAU),
                });
                let stun = param(sp_def, k.stun, 0.0);
                if !area_hit_in(w, m, sp.lx, sp.lz, sp.r, mult, el, sector, stun) {
                    let t = w.monsters.ai[m].target;
                    if t != NONE {
                        let v = &w.avatars.mv[t as usize];
                        let near = sp.r + 3.0;
                        if len2(v.x - p.x, v.z - p.z) < near * near {
                            miss_target(w, m, miss::DODGED);
                        }
                    }
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Guard => {
            let hold = sp.left;
            if !sp.warned && sp.t >= hold - sp.wind {
                sp.warned = true;
                telegraph(w, m, p.x, p.z, sp.r, sp.wind);
            }
            if sp.t >= hold {
                w.monsters.life[m].guard = false;
                if !area_hit(w, m, p.x, p.z, sp.r, mult, el) {
                    miss_target(w, m, miss::SNAPPED);
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Volley => {
            if sp.t >= sp.wind {
                let t = w.monsters.ai[m].target;
                let (mut ux, mut uz) = (sp.vx, sp.vz);
                if t != NONE {
                    let v = w.avatars.mv[t as usize];
                    let (dx, dz) = (v.x - p.x, v.z - p.z);
                    let d = sqrt(len2(dx, dz));
                    if d > 1.0e-4 {
                        ux = dx / d;
                        uz = dz / d;
                    }
                }
                let (count, spread) = volley_fan(sp_def, k);
                let n = count as u32;
                let mid = (n - 1) as f32 * 0.5;
                for i in 0..n {
                    let a = (i as f32 - mid) * spread;
                    let (s, c) = (sin(a), cos(a));
                    shot(w, m, sp_def, ux * c - uz * s, ux * s + uz * c, mult, el);
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Summon => {
            if sp.t >= sp.wind {
                if let Some(group) = sp_def.group {
                    let cap = param(sp_def, k.cap, 4.0) as u32;
                    spawner::spawn_adds(w, m, group, cap);
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Burrow => {
            if sp.t < sp.wind {
                let (dx, dz) = (sp.lx - p.x, sp.lz - p.z);
                let d = sqrt(len2(dx, dz));
                let step = (sp.left * dt).min(d);
                if d > 1.0e-4 {
                    out = (dx / d * step, dz / d * step);
                }
            } else {
                // Up through the ring: the surfacing hurts whoever stands in it.
                let pos = &mut w.monsters.pos[m];
                pos.x = sp.lx;
                pos.z = sp.lz;
                pos.lift = 0.0;
                w.monsters.life[m].under = false;
                let hit = area_hit(w, m, sp.lx, sp.lz, sp.r, mult, el);
                if !hit {
                    miss_target(w, m, miss::DODGED);
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Frenzy => {
            if sp.t >= sp.wind {
                let hold = param(sp_def, k.hold, 5.0);
                w.monsters.life[m].frenzy = hold;
                let info = w.monsters.info[m];
                for o in 0..w.monsters.used.len() {
                    if o == m || !w.monsters.used[o] || w.monsters.life[o].dead {
                        continue;
                    }
                    let q = w.monsters.pos[o];
                    if w.monsters.info[o].def == info.def
                        && w.monsters.info[o].personal_to == info.personal_to
                        && len2(q.x - p.x, q.z - p.z) < sp.r * sp.r
                    {
                        w.monsters.life[o].frenzy = hold;
                    }
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Bulwark => {
            let hold = sp.left;
            if !sp.warned && sp.t >= hold - sp.wind {
                sp.warned = true;
                telegraph(w, m, p.x, p.z, sp.r, sp.wind);
            }
            if sp.t >= hold {
                w.monsters.life[m].shield = false;
                if !area_hit(w, m, p.x, p.z, sp.r, mult, el) {
                    miss_target(w, m, miss::SNAPPED);
                }
                sp.phase = 2;
                sp.t = 0.0;
            }
        }
        SpecialKind::Flee => sp.done = true,
    }
    w.monsters.sp[m] = sp;
    (out.0, out.1, sp.done)
}

// ---------------------------------------------------------------------------------------------
// Hazards

fn push_hazard(w: &mut ZoneWorld, h: Hazard) {
    if w.hazards.list.len() < MAX_HAZARDS {
        w.hazards.push(h);
    } else {
        w.hazards.dropped = w.hazards.dropped.saturating_add(1);
        w.events
            .push(ZoneEvent::new(ZoneEventKind::HazardDropped, h.src.slot, NONE).at(h.x, h.z));
    }
}

fn hazard_from(w: &ZoneWorld, m: usize, kind: HazardKind, el: Element) -> Hazard {
    let info = &w.monsters.info[m];
    let p = &w.monsters.pos[m];
    let atk = combat::striker(w, m).atk;
    Hazard {
        id: 0,
        kind,
        src: MonsterRef {
            slot: m as u16,
            generation: w.monsters.generation[m],
        },
        atk,
        level: info.level,
        affix_mask: info.affix_mask,
        x: p.x,
        y: 0.0,
        z: p.z,
        vx: 0.0,
        vz: 0.0,
        r: 0.0,
        left: 0.0,
        mult: 0.0,
        tick: 0.5,
        next: 0.25,
        element: el,
    }
}

/// The tick of a cloud that hits only once ([`floor_burst`]).
const ONCE_TICK: f32 = 3600.0;

/// A lingering cloud at `(x, z)` that hurts every `tick` seconds.
#[allow(clippy::too_many_arguments)]
pub(crate) fn cloud(
    w: &mut ZoneWorld,
    m: usize,
    x: f32,
    z: f32,
    r: f32,
    life: f32,
    tick: f32,
    mult: f32,
    el: Element,
) {
    let mut h = hazard_from(w, m, HazardKind::Cloud, el);
    h.x = x;
    h.z = z;
    h.r = r;
    h.left = life;
    h.tick = tick.max(0.05);
    h.next = h.tick * 0.5;
    h.mult = mult;
    push_hazard(w, h);
}

/// A patch under the monster (blazing affix): a cloud with a 0.5 s tick.
pub(crate) fn patch(w: &mut ZoneWorld, m: usize, r: f32, life: f32, mult: f32, el: Element) {
    let p = w.monsters.pos[m];
    cloud(w, m, p.x, p.z, r, life, 0.5, mult, el);
}

/// A floor burst at `(x, z)` with no monster behind it: it hits once, `warn` seconds from now,
/// and its ring shows until then (a key affix, §14.2).
#[allow(clippy::too_many_arguments)]
pub(crate) fn floor_burst(
    w: &mut ZoneWorld,
    x: f32,
    z: f32,
    r: f32,
    warn: f32,
    mult: f32,
    el: Element,
    atk: f32,
    level: u8,
) {
    let h = Hazard {
        id: 0,
        kind: HazardKind::Cloud,
        src: MonsterRef {
            slot: NONE,
            generation: 0,
        },
        atk,
        level,
        affix_mask: 0,
        x,
        y: 0.0,
        z,
        vx: 0.0,
        vz: 0.0,
        r,
        // Gone right after the one hit: the next tick would be far past its life.
        left: warn + w.dt * 1.5,
        mult,
        tick: ONCE_TICK,
        next: warn,
        element: el,
    };
    push_hazard(w, h);
}

/// A shot along `(ux, uz)`.
fn shot(
    w: &mut ZoneWorld,
    m: usize,
    sp_def: &SpecialDef,
    ux: f32,
    uz: f32,
    mult: f32,
    el: Element,
) {
    let k = w.keys.p;
    let speed = param(sp_def, k.speed, 8.5);
    let mut h = hazard_from(w, m, HazardKind::Shot, el);
    h.x += ux * 0.5;
    h.z += uz * 0.5;
    h.y = w.terrain.surface_at(h.x, h.z) + 0.9;
    h.vx = ux * speed;
    h.vz = uz * speed;
    h.r = param(sp_def, k.r, SHOT_R);
    h.left = param(sp_def, k.life, 1.7);
    h.mult = mult;
    push_hazard(w, h);
}

fn hazard_striker(w: &ZoneWorld, h: &Hazard) -> Striker {
    let live = monster_ref_live(w, h.src);
    Striker {
        slot: if live { h.src.slot } else { NONE },
        atk: h.atk,
        level: h.level,
        affix_mask: h.affix_mask,
        hp_frac: 1.0,
        x: h.x,
        z: h.z,
        heavy: false,
    }
}

/// Moves and resolves hazards; finished ones are compacted out in place.
pub fn run_hazards(w: &mut ZoneWorld) {
    let dt = w.dt;
    let mut write = 0;
    let mut i = 0;
    while i < w.hazards.list.len() {
        let mut h = w.hazards.list[i];
        i += 1;
        let alive = match h.kind {
            HazardKind::Cloud => {
                h.left -= dt;
                h.next -= dt;
                if h.next <= 0.0 {
                    h.next += h.tick;
                    let s = hazard_striker(w, &h);
                    for a in 0..w.avatars.used.len() {
                        if !avatar_fair(w, a) {
                            continue;
                        }
                        let v = &w.avatars.mv[a];
                        if len2(v.x - h.x, v.z - h.z) < h.r * h.r {
                            // A burst that hits once is a direct hit, not damage over time.
                            if h.tick >= ONCE_TICK {
                                let s = Striker { heavy: true, ..s };
                                combat::hurt_avatar(w, s, a, h.mult, true, h.element);
                            } else {
                                combat::tick_avatar(w, s, a, h.mult, h.element);
                            }
                        }
                    }
                    pets::area_hit(w, s, h.x, h.z, h.r, h.mult, true, h.element, None);
                }
                h.left > 0.0
            }
            HazardKind::Shot => {
                h.x += h.vx * dt;
                h.z += h.vz * dt;
                h.left -= dt;
                let ground = w.terrain.surface_at(h.x, h.z);
                let mut alive =
                    h.left > 0.0 && ground <= h.y - 0.1 && w.terrain.is_walkable(h.x, h.z);
                if alive {
                    for a in 0..w.avatars.used.len() {
                        if !avatar_fair(w, a) {
                            continue;
                        }
                        let v = &w.avatars.mv[a];
                        let reach = h.r + AVATAR_RADIUS;
                        if len2(v.x - h.x, v.z - h.z) < reach * reach {
                            let s = hazard_striker(w, &h);
                            // A brace stops it dead (`soak`).
                            if soak::stops(w, a, h.vx, h.vz) {
                                combat::miss_avatar(w, a, miss::UNTOUCHED);
                            } else {
                                combat::hurt_avatar(w, s, a, h.mult, false, h.element);
                            }
                            alive = false;
                            break;
                        }
                    }
                }
                let s = hazard_striker(w, &h);
                if alive && let Some(q) = pets::first_within(w, h.x, h.z, h.r, s.slot) {
                    pets::hurt_by_monster(w, s, q, h.mult, false, h.element);
                    alive = false;
                }
                alive
            }
        };
        if alive {
            w.hazards.list[write] = h;
            write += 1;
        }
    }
    w.hazards.list.truncate(write);
}
