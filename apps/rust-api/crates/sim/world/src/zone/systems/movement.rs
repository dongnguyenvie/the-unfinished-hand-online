// Ported from Brushwild (MIT) src/game/systems/player.ts — see THIRD_PARTY_NOTICES.md
//! Avatar movement (`docs/specs/mmo.md` §8.3 step 3, §9.3). [`step_avatar`] is the one function
//! the server and the client's own-avatar prediction both run.

use rb_sim_math::{angle_diff, atan2, exp, len2, sqrt};

use crate::zone::state::{AvatarAct, NONE};
use crate::zone::systems::{behaviors, combat, monster_ref_live, skills, status};
use crate::zone::terrain::{SEA_LEVEL, ZoneArea, ZoneAreaKind, ZoneTerrain};
use crate::zone::world::ZoneWorld;

/// `GAME.PLAYER_SPEED`.
pub const AVATAR_SPEED: f32 = 5.4;
/// The player's collision radius (`player.ts`).
pub const AVATAR_RADIUS: f32 = 0.36;
/// Water deeper than this slows walking (`wet` in `player.ts`).
pub const WET_DEPTH: f32 = 0.18;
/// Walking speed factor in water.
pub const WET_SLOW: f32 = 0.62;
/// Distance to a waystone that attunes it (`visitSites`).
pub const ATTUNE_RANGE: f32 = 3.2;

/// Input bits.
pub mod input_flags {
    /// Hold position: no walking, attacks still happen (`standStill`).
    pub const STAND: u8 = 1 << 0;
}

/// One tick of input: the stick (or click-to-move direction) on the ground plane.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct InputFrame {
    pub move_x: f32,
    pub move_z: f32,
    pub flags: u8,
}

impl InputFrame {
    #[inline]
    pub fn moving(&self) -> bool {
        (self.move_x != 0.0 || self.move_z != 0.0) && self.flags & input_flags::STAND == 0
    }
}

/// What [`step_avatar`] reads and writes.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct AvatarMove {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub radius: f32,
    /// `PLAYER_SPEED × derived.move_speed`.
    pub speed: f32,
    /// Extra factor (0.2 while a cast winds up).
    pub slow: f32,
    /// Stunned or frozen: no walking.
    pub held: bool,
    /// Do not turn toward the walk direction (casting).
    pub lock_yaw: bool,
}

impl Default for AvatarMove {
    fn default() -> Self {
        Self {
            x: 0.0,
            z: 0.0,
            yaw: 2.6,
            radius: AVATAR_RADIUS,
            speed: AVATAR_SPEED,
            slow: 1.0,
            held: false,
            lock_yaw: false,
        }
    }
}

/// `yawFromDir` of `entities.ts`.
#[inline]
pub fn yaw_from_dir(dx: f32, dz: f32) -> f32 {
    atan2(-dx, dz)
}

/// `dampAngle` of `core/math.js`.
#[inline]
pub fn damp_angle(a: f32, b: f32, rate: f32, dt: f32) -> f32 {
    a + angle_diff(a, b) * (1.0 - exp(-rate * dt))
}

/// Water depth at a point (`world.waterDepth`).
#[inline]
pub fn water_depth(terrain: &ZoneTerrain, x: f32, z: f32) -> f32 {
    (SEA_LEVEL - terrain.height_at(x, z)).max(0.0)
}

/// Moves `mv` one tick along `input` over the collision grid. Returns the distance moved.
pub fn step_avatar(terrain: &ZoneTerrain, mv: &mut AvatarMove, input: &InputFrame, dt: f32) -> f32 {
    if mv.held || dt <= 0.0 || !input.moving() {
        return 0.0;
    }
    let mut ix = input.move_x;
    let mut iz = input.move_z;
    let l2 = len2(ix, iz);
    if l2 > 1.0 {
        let l = sqrt(l2);
        ix /= l;
        iz /= l;
    }
    let wet = water_depth(terrain, mv.x, mv.z) > WET_DEPTH;
    let speed = mv.speed * if wet { WET_SLOW } else { 1.0 } * mv.slow;
    let (px, pz) = (mv.x, mv.z);
    let (nx, nz) = terrain.move_circle(mv.x, mv.z, ix * speed * dt, iz * speed * dt, mv.radius);
    mv.x = nx;
    mv.z = nz;
    let moved = sqrt(len2(nx - px, nz - pz));
    if moved > 1.0e-4 && !mv.lock_yaw {
        mv.yaw = damp_angle(mv.yaw, yaw_from_dir(nx - px, nz - pz), 16.0, dt);
    }
    moved
}

/// How close a click-to-move walk gets to its point before it stops.
const GOAL_REACH: f32 = 0.3;
/// Seconds of no headway after which a click-to-move walk gives up (a wall in the way).
const GOAL_STUCK_SECS: f32 = 0.6;

/// The input the server walks with: the latched stick, else a step toward the pursued target.
fn effective_input(p: &ZoneWorld, a: usize, act: &AvatarAct) -> InputFrame {
    if act.input.moving()
        || act.input.flags & crate::zone::systems::movement::input_flags::STAND != 0
    {
        return act.input;
    }
    if let Some((gx, gz)) = act.goal {
        let mv = &p.avatars.mv[a];
        let (dx, dz) = (gx - mv.x, gz - mv.z);
        let dist = sqrt(len2(dx, dz));
        if dist <= GOAL_REACH || dist < 1.0e-4 {
            return InputFrame::default();
        }
        return InputFrame {
            move_x: dx / dist,
            move_z: dz / dist,
            flags: 0,
        };
    }
    let Some(t) = act.target else {
        return InputFrame::default();
    };
    if !act.pursue || !monster_ref_live(p, t) {
        return InputFrame::default();
    }
    let m = t.slot as usize;
    let mv = &p.avatars.mv[a];
    let mp = &p.monsters.pos[m];
    let (dx, dz) = (mp.x - mv.x, mp.z - mv.z);
    let dist = sqrt(len2(dx, dz));
    let stop = skills::engage_range(p, a) + p.monsters.info[m].radius - 0.2;
    if dist <= stop || dist < 1.0e-4 {
        return InputFrame::default();
    }
    InputFrame {
        move_x: dx / dist,
        move_z: dz / dist,
        flags: 0,
    }
}

/// Less than a quarter of a free step counts as no headway.
fn mv_speed_floor(speed: f32, dt: f32) -> f32 {
    speed * dt * 0.25
}

/// Avatar walking, pursuit, safe areas and waystone attunement.
pub fn run(p: &mut ZoneWorld) {
    let dt = p.dt;
    for a in 0..p.avatars.used.len() {
        if !p.avatars.used[a] || p.avatars.life[a].dead {
            continue;
        }
        combat::recompile(p, a, false);
        if behaviors::run_dash(p, a) {
            let mv = p.avatars.mv[a];
            visit_sites(p, a, mv.x, mv.z);
            continue;
        }
        let act = p.avatars.act[a];
        let held = status::stopped(&p.avatars.statuses[a], &p.keys);
        let mut input = effective_input(p, a, &act);
        if act.input.moving() {
            // Walking cancels the pursuit (`p.pursue = false`).
            p.avatars.act[a].pursue = false;
        }
        if held {
            input = InputFrame::default();
        }
        let casting = act.cast.is_some_and(|c| c.t < c.hit_at + 0.08);
        let derived_speed = p.avatars.build[a].derived.move_speed;
        let mv = &mut p.avatars.mv[a];
        mv.speed = AVATAR_SPEED * derived_speed;
        mv.slow = if casting { 0.2 } else { 1.0 };
        mv.held = held;
        mv.lock_yaw = act.cast.is_some();
        let walked = step_avatar(&p.terrain, mv, &input, dt);
        let (x, z) = (mv.x, mv.z);
        if let Some((gx, gz)) = act.goal {
            let slot = &mut p.avatars.act[a];
            let arrived = len2(gx - x, gz - z) <= GOAL_REACH * GOAL_REACH;
            // Walking by hand takes the walk over; a wall ends it after a short while.
            if arrived || act.input.moving() {
                slot.goal = None;
                slot.goal_stuck = 0.0;
            } else if walked < mv_speed_floor(mv.speed, dt) {
                slot.goal_stuck += dt;
                if slot.goal_stuck > GOAL_STUCK_SECS {
                    slot.goal = None;
                    slot.goal_stuck = 0.0;
                }
            } else {
                slot.goal_stuck = 0.0;
            }
        }
        // Face the target while in reach (`dampAngle(.., 18, dt)`).
        if let Some(t) = act.target
            && act.cast.is_none()
            && !held
            && monster_ref_live(p, t)
        {
            let mp = p.monsters.pos[t.slot as usize];
            let reach = skills::engage_range(p, a) + p.monsters.info[t.slot as usize].radius + 0.15;
            if len2(mp.x - x, mp.z - z) <= reach * reach {
                let mv = &mut p.avatars.mv[a];
                mv.yaw = damp_angle(mv.yaw, yaw_from_dir(mp.x - x, mp.z - z), 18.0, dt);
            }
        }
        visit_sites(p, a, x, z);
    }
}

/// `visitSites`: the nearest site sets `safe` and attunes its waystone. In a dungeon the
/// terrain has no sites, and safe areas come from the area list.
fn visit_sites(p: &mut ZoneWorld, a: usize, x: f32, z: f32) {
    let mut best = NONE as usize;
    let mut best_d2 = f32::MAX;
    for (i, s) in p.terrain.sites().iter().enumerate() {
        let d2 = len2(s.x - x, s.z - z);
        if d2 < best_d2 {
            best_d2 = d2;
            best = i;
        }
    }
    let mut safe = false;
    if let Some(site) = p.terrain.sites().get(best) {
        let d = sqrt(best_d2);
        safe = site.safe > 0.0 && d < site.safe;
        if site.waystone && d < ATTUNE_RANGE {
            let home = &mut p.avatars.home[a];
            if home.0 != site.x || home.1 != site.z {
                *home = (site.x, site.z);
                let life = &mut p.avatars.life[a];
                life.hp = life.max_hp;
                skills::waystone_refill(p, a);
            } else if p.avatars.life[a].calm > 2.0 {
                skills::waystone_refill(p, a);
            }
        }
    }
    if !safe {
        safe = p.terrain.areas().iter().any(|ar: &ZoneArea| {
            matches!(ar.kind, ZoneAreaKind::SafeTown | ZoneAreaKind::SafeSite)
                && len2(ar.x - x, ar.z - z) < ar.radius * ar.radius
        });
    }
    p.avatars.life[a].safe = safe;
}
