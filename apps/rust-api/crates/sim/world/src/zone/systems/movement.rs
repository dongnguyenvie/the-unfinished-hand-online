// Ported from Brushwild (MIT) src/game/systems/player.ts — see THIRD_PARTY_NOTICES.md
//! Avatar movement (`docs/specs/mmo.md` §8.3 step 3, §9.3). [`step_avatar`], [`pursuit_input`]
//! and [`step_pursuit`] are the functions the server and the client's own-avatar prediction both
//! run.

use rb_sim_math::{angle_diff, atan2, exp, len2, sqrt};

use crate::zone::state::{AvatarAct, NONE};
use crate::zone::systems::{
    behaviors, combat, footwork, monster_ref_live, mounts, run_cast, scrapers, skills, status,
    stride,
};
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
    /// Extra factor ([`CAST_SLOW`] or a running cast's share while a cast winds up).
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

/// The pursuit of avatar `a`: the slot of the live monster it walks to, and the distance its walk
/// stops at (`engage_range + radius - 0.2`). The client predicts the walk from this
/// (`OwnerState` `PURSUIT`, `docs/specs/mmo.md` §9.3).
pub fn pursuit(p: &ZoneWorld, a: usize) -> Option<(u16, f32)> {
    let act = &p.avatars.act[a];
    let t = act.target?;
    if !act.pursue || !monster_ref_live(p, t) {
        return None;
    }
    let stop = skills::engage_range(p, a) + p.monsters.info[t.slot as usize].radius - 0.2;
    Some((t.slot, stop))
}

/// [`pursuit`] of an avatar: a Scraper, or for a Scraper its foe (§11.9).
pub fn pursuit_avatar(p: &ZoneWorld, a: usize) -> Option<(u16, f32)> {
    scrapers::chased(p, a)
}

/// One tick of the pursuit walk from `(x, z)` toward a target at `(tx, tz)`: a unit step toward
/// it, nothing once within `stop`. The server and the client's prediction both run it.
#[inline]
pub fn pursuit_input(x: f32, z: f32, tx: f32, tz: f32, stop: f32) -> InputFrame {
    let (dx, dz) = (tx - x, tz - z);
    let dist = sqrt(len2(dx, dz));
    if dist <= stop || dist < 1.0e-4 {
        return InputFrame::default();
    }
    InputFrame {
        move_x: dx / dist,
        move_z: dz / dist,
        flags: 0,
    }
}

/// The stick walk's factor while a cast winds up, unless it is cast running ([`run_cast`]).
pub const CAST_SLOW: f32 = 0.2;

/// The pursuit walk ignores the cast slow (`docs/decisions.md`, pursuit prediction).
pub const PURSUIT_SLOW: f32 = 1.0;

/// Steps `mv` along the pursuit walk `input`: the cast slow does not apply (the client cannot
/// know on which tick the server's next swing starts), the rest of [`step_avatar`] does.
#[inline]
pub fn step_pursuit(
    terrain: &ZoneTerrain,
    mv: &mut AvatarMove,
    input: &InputFrame,
    dt: f32,
) -> f32 {
    let slow = mv.slow;
    mv.slow = PURSUIT_SLOW;
    let moved = step_avatar(terrain, mv, input, dt);
    mv.slow = slow;
    moved
}

/// The input the server walks with: the latched stick, else a step toward the pursued target.
/// True when it is the pursuit walk.
fn effective_input(p: &ZoneWorld, a: usize, act: &AvatarAct) -> (InputFrame, bool) {
    if act.input.moving()
        || act.input.flags & crate::zone::systems::movement::input_flags::STAND != 0
    {
        return (act.input, false);
    }
    let (x, z, stop) = if let Some((m, stop)) = pursuit(p, a) {
        let at = &p.monsters.pos[m as usize];
        (at.x, at.z, stop)
    } else if let Some((b, stop)) = pursuit_avatar(p, a) {
        let at = &p.avatars.mv[b as usize];
        (at.x, at.z, stop)
    } else {
        return (InputFrame::default(), false);
    };
    let mv = &p.avatars.mv[a];
    (pursuit_input(mv.x, mv.z, x, z, stop), true)
}

/// Avatar walking, pursuit, safe areas and waystone attunement.
pub fn run(p: &mut ZoneWorld) {
    let dt = p.dt;
    for a in 0..p.avatars.used.len() {
        if !p.avatars.used[a] {
            continue;
        }
        if p.avatars.life[a].dead {
            mounts::dismount(p, a);
            continue;
        }
        combat::recompile(p, a, false);
        // Where it stands this tick: what a Rollback (#265) runs back to.
        let at = p.avatars.mv[a];
        p.skills.paths[a].record(p.tick, at.x, at.z);
        // A mount out of combat (§13.3): `1 + bonus` on the derived move speed.
        let ride = 1.0 + mounts::update(p, a);
        let casting = p.avatars.act[a]
            .cast
            .is_some_and(|c| c.t < c.hit_at + run_cast::AFTER_HIT);
        let slow = run_cast::step(p, a, casting);
        if behaviors::run_dash(p, a) {
            footwork::moved(p, a, 0.0);
            let mv = p.avatars.mv[a];
            visit_sites(p, a, mv.x, mv.z);
            continue;
        }
        let act = p.avatars.act[a];
        let held = status::stopped(&p.avatars.statuses[a], &p.keys);
        let pinned = status::pinned(&p.avatars.statuses[a], &p.keys);
        let (mut input, pursuing) = effective_input(p, a, &act);
        if act.input.moving() {
            // Walking cancels the pursuit (`p.pursue = false`).
            p.avatars.act[a].pursue = false;
        }
        if pinned {
            input = InputFrame::default();
        }
        let derived_speed = p.avatars.build[a].derived.move_speed;
        let mv = &mut p.avatars.mv[a];
        mv.speed = AVATAR_SPEED * derived_speed * ride;
        mv.slow = slow;
        mv.held = pinned;
        mv.lock_yaw = act.cast.is_some();
        let moved = if pursuing {
            step_pursuit(&p.terrain, mv, &input, dt)
        } else {
            step_avatar(&p.terrain, mv, &input, dt)
        };
        let (x, z) = (mv.x, mv.z);
        let walked = if ride > 1.0 { 0.0 } else { moved };
        stride::run(p, a, walked);
        footwork::moved(p, a, walked);
        // Face the target while in reach (`dampAngle(.., 18, dt)`).
        if let Some(t) = act.target
            && act.cast.is_none()
            && !held
        {
            let foe = if monster_ref_live(p, t) {
                let mp = &p.monsters.pos[t.slot as usize];
                Some((mp.x, mp.z, p.monsters.info[t.slot as usize].radius))
            } else {
                scrapers::target(p, a).map(|b| {
                    let at = &p.avatars.mv[b];
                    (at.x, at.z, AVATAR_RADIUS)
                })
            };
            if let Some((fx, fz, radius)) = foe {
                let reach = skills::engage_range(p, a) + radius + 0.15;
                if len2(fx - x, fz - z) <= reach * reach {
                    let mv = &mut p.avatars.mv[a];
                    mv.yaw = damp_angle(mv.yaw, yaw_from_dir(fx - x, fz - z), 18.0, dt);
                }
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
