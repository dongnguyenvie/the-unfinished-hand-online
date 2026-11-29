//! Own-avatar prediction (`docs/specs/mmo.md` §9.3): the client steps only its own avatar with
//! the server's `step_avatar` and `step_dash`, keeps a ring of its inputs, and on each
//! `ZoneDelta` replays the inputs after the delta's tick onto the server's own record. Small
//! corrections fold into a visual offset that decays, so the avatar never jumps.
//!
//! The pursuit walk (move to attack) is predicted too: `OwnerState` `PURSUIT` names the target
//! and the stop distance, and an idle stick walks toward the target's replicated position (moved
//! on by its velocity for the ticks the client is ahead) with the server's `pursuit_input` and
//! `step_pursuit`. A moving stick ends it, as on the server.
//!
//! Not predicted: damage, loot, casts (the animation plays at once, hits wait for events), the
//! start of a pursuit (it starts when the server applies the action, which the client learns a
//! round trip later), and knockback.

use rb_sim_world::zone::systems::behaviors::{DashMove, step_dash};
use rb_sim_world::zone::systems::movement::{
    AvatarMove, InputFrame as ZInput, input_flags, pursuit_input, step_avatar, step_pursuit,
    yaw_from_dir,
};
use rb_sim_world::zone::systems::skills::{EVADE_DISTANCE, EVADE_SPEED};
use rb_sim_world::zone::terrain::ZoneTerrain;

use crate::input::InputFrame;
use crate::zone::entity::{ZEntity, ZKind, ZoneQuant, zflags};
use crate::zone::replica::ZReplica;

/// Inputs kept for replay (1.6 s at 20 Hz).
pub const PREDICT_RING: usize = 32;
/// Corrections below this (world units) are not shown at all.
const SNAP_EPSILON: f32 = 0.05;
/// Corrections above this snap at once (a teleport, a respawn).
const SNAP_FAR: f32 = 4.0;
/// Visual offset decay rate (1/s).
const SMOOTH_RATE: f32 = 12.0;
const STICK: f32 = 32767.0;

/// The zone sim's input from a wire input: the stick, and `FIRE` held = stand still.
#[inline]
pub fn zone_input(f: &InputFrame) -> ZInput {
    ZInput {
        move_x: f32::from(f.move_x) / STICK,
        move_z: f32::from(f.move_y) / STICK,
        flags: if f.buttons & 1 != 0 {
            input_flags::STAND
        } else {
            0
        },
    }
}

/// The walk toward a target: its wire id and the distance the walk stops at.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Chase {
    target: u16,
    stop: f32,
}

/// Where a pursued target is: its replicated position after tick `tick`, and its velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PursuitTrack {
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub tick: u32,
}

/// A track moves the target on by its velocity for at most this many ticks (further, a guess
/// is worse than the last position).
const TRACK_AHEAD: u32 = 8;

impl PursuitTrack {
    /// The live monster `id` in the newest frame of `replica`.
    pub fn of(replica: &ZReplica, id: u16) -> Option<Self> {
        let e = replica.get(id)?;
        if e.kind != ZKind::Monster as u8 || e.flags & zflags::DEAD != 0 {
            return None;
        }
        let q = replica.quant();
        Some(Self {
            x: q.world(e.x, 0),
            z: q.world(e.y, 1),
            vx: q.world_vel(e.vx),
            vz: q.world_vel(e.vy),
            tick: replica.newest_tick()?,
        })
    }

    /// The target position the server's walk of tick `t` reads (the one after tick `t - 1`).
    #[inline]
    pub fn at(&self, t: u32, dt: f32) -> (f32, f32) {
        let k = t.wrapping_sub(1).wrapping_sub(self.tick);
        if k == 0 || k > TRACK_AHEAD {
            return (self.x, self.z);
        }
        let s = k as f32 * dt;
        (self.x + self.vx * s, self.z + self.vz * s)
    }
}

#[derive(Clone, Copy, Default)]
struct Step {
    tick: u32,
    input: ZInput,
    /// An evade started this tick (the direction).
    evade: Option<(f32, f32)>,
}

pub struct OwnPredictor {
    mv: AvatarMove,
    dash: Option<DashMove>,
    ring: [Step; PREDICT_RING],
    /// The newest predicted tick (`ring[newest % RING]`).
    newest: u32,
    started: bool,
    /// Visual offset (drawn = predicted + offset), decays to zero.
    off: [f32; 2],
    dt: f32,
    corrections: u32,
    /// The server's pursuit (the newest `OwnerState`): the replay starts from it.
    pursuit: Option<Chase>,
    /// The pursuit the local steps walk (the server's, until a moving stick ends it).
    chase: Option<Chase>,
}

impl OwnPredictor {
    pub fn new(dt: f32) -> Self {
        Self {
            mv: AvatarMove::default(),
            dash: None,
            ring: [Step::default(); PREDICT_RING],
            newest: 0,
            started: false,
            off: [0.0; 2],
            dt,
            corrections: 0,
            pursuit: None,
            chase: None,
        }
    }

    /// Starts from the server's own record at `tick` (welcome, respawn, resync).
    pub fn reset(&mut self, q: &ZoneQuant, own: &ZEntity, tick: u32, speed: f32, radius: f32) {
        self.mv = AvatarMove {
            x: q.world(own.x, 0),
            z: q.world(own.y, 1),
            yaw: q.world_yaw(own.yaw),
            radius,
            speed,
            slow: 1.0,
            held: false,
            lock_yaw: false,
        };
        self.dash = None;
        self.newest = tick;
        self.started = true;
        self.off = [0.0; 2];
        self.ring = [Step::default(); PREDICT_RING];
        self.chase = self.pursuit;
    }

    pub fn started(&self) -> bool {
        self.started
    }

    /// Walk speed and radius from `OwnerState`.
    pub fn set_body(&mut self, speed: f32, radius: f32) {
        self.mv.speed = speed;
        self.mv.radius = radius;
    }

    /// The server's pursuit from `OwnerState` (`(target wire id, stop distance)`). The local
    /// steps take it at the next reconcile, which replays it from the delta's tick.
    pub fn set_pursuit(&mut self, pursuit: Option<(u16, f32)>) {
        self.pursuit = pursuit.map(|(target, stop)| Chase { target, stop });
    }

    /// The local steps take the server's pursuit now, not at the next reconcile: for a caller
    /// that knows the tick the server started it on (the parity runs).
    pub fn follow_pursuit(&mut self) {
        self.chase = self.pursuit;
    }

    /// The wire id of the target the local steps walk to ([`Self::step`]'s track).
    pub fn chasing(&self) -> Option<u16> {
        self.chase.map(|c| c.target)
    }

    /// The wire id of the server's pursuit target ([`Self::reconcile`]'s track).
    pub fn pursuing(&self) -> Option<u16> {
        self.pursuit.map(|c| c.target)
    }

    /// Steps tick `tick` (the next one) with `input`, starting an evade along `evade` if given.
    /// `track` places the target of [`Self::chasing`].
    pub fn step(
        &mut self,
        terrain: &ZoneTerrain,
        tick: u32,
        input: &InputFrame,
        evade: Option<(f32, f32)>,
        track: Option<&PursuitTrack>,
    ) {
        if !self.started || tick <= self.newest {
            return;
        }
        let s = Step {
            tick,
            input: zone_input(input),
            evade,
        };
        self.ring[tick as usize % PREDICT_RING] = s;
        self.newest = tick;
        Self::advance(
            terrain,
            &mut self.mv,
            &mut self.dash,
            &mut self.chase,
            track,
            &s,
            self.dt,
        );
        // The offset decays with time.
        let k = 1.0 - rb_sim_math::exp(-SMOOTH_RATE * self.dt);
        self.off[0] -= self.off[0] * k;
        self.off[1] -= self.off[1] * k;
    }

    /// One tick as the server's `movement::run` steps it: a dash, else the stick, else the
    /// pursuit walk (a moving stick ends the pursuit).
    fn advance(
        terrain: &ZoneTerrain,
        mv: &mut AvatarMove,
        dash: &mut Option<DashMove>,
        chase: &mut Option<Chase>,
        track: Option<&PursuitTrack>,
        s: &Step,
        dt: f32,
    ) {
        if let Some((mut dx, mut dz)) = s.evade
            && dash.is_none()
        {
            // As the server's `evade`: no direction dashes along the facing.
            if dx == 0.0 && dz == 0.0 {
                let (sn, cs) = rb_sim_math::sin_cos(mv.yaw);
                (dx, dz) = (-sn, cs);
            }
            let l = rb_sim_math::sqrt(dx * dx + dz * dz);
            if l > 0.0 && l.is_finite() {
                *dash = Some(DashMove {
                    dir_x: dx / l,
                    dir_z: dz / l,
                    speed: EVADE_SPEED,
                    left: EVADE_DISTANCE / EVADE_SPEED,
                });
                mv.yaw = yaw_from_dir(dx, dz);
            }
        }
        if let Some(d) = dash {
            if step_dash(terrain, mv, d, dt) {
                *dash = None;
            }
            return;
        }
        if s.input.moving() {
            *chase = None;
        } else if s.input.flags & input_flags::STAND == 0
            && let (Some(c), Some(t)) = (*chase, track)
        {
            let (tx, tz) = t.at(s.tick, dt);
            let walk = pursuit_input(mv.x, mv.z, tx, tz, c.stop);
            step_pursuit(terrain, mv, &walk, dt);
            return;
        }
        step_avatar(terrain, mv, &s.input, dt);
    }

    /// Reconciles with the server's own record at `tick` (a `ZoneDelta` header tick): replays the
    /// inputs after it, with the server's pursuit of that tick ([`Self::set_pursuit`]) and
    /// `track` for the target of [`Self::pursuing`]. Returns the correction distance.
    pub fn reconcile(
        &mut self,
        terrain: &ZoneTerrain,
        q: &ZoneQuant,
        own: &ZEntity,
        tick: u32,
        track: Option<&PursuitTrack>,
    ) -> f32 {
        if !self.started {
            return 0.0;
        }
        let mut mv = self.mv;
        mv.x = q.world(own.x, 0);
        mv.z = q.world(own.y, 1);
        mv.yaw = q.world_yaw(own.yaw);
        mv.held = own.flags & zflags::HELD != 0;
        mv.slow = if own.flags & zflags::SLOWED != 0 {
            0.2
        } else {
            1.0
        };
        mv.lock_yaw = own.flags & zflags::LOCK_YAW != 0;
        // The server's dash: re-anchored on the evade the ring started, if the server shows it.
        let mut dash = None;
        if own.flags & zflags::DASHING != 0 {
            for k in 0..PREDICT_RING as u32 {
                let t = tick.wrapping_sub(k);
                let s = &self.ring[t as usize % PREDICT_RING];
                if s.tick != t || t == 0 {
                    break;
                }
                if let Some((dx, dz)) = s.evade {
                    let l = rb_sim_math::sqrt(dx * dx + dz * dz);
                    let elapsed = (tick - t + 1) as f32 * self.dt;
                    let left = EVADE_DISTANCE / EVADE_SPEED - elapsed;
                    if l > 0.0 && left > 0.0 {
                        dash = Some(DashMove {
                            dir_x: dx / l,
                            dir_z: dz / l,
                            speed: EVADE_SPEED,
                            left,
                        });
                    }
                    break;
                }
            }
        }
        let mut chase = self.pursuit;
        if self.newest < tick || self.newest - tick >= PREDICT_RING as u32 {
            // Behind the server or too far ahead to replay: take the server state.
            self.newest = self.newest.max(tick);
            self.apply(mv, dash, true);
            self.chase = chase;
            return 0.0;
        }
        let track = track.filter(|_| chase.is_some());
        for t in tick + 1..=self.newest {
            let s = self.ring[t as usize % PREDICT_RING];
            if s.tick != t {
                continue;
            }
            Self::advance(terrain, &mut mv, &mut dash, &mut chase, track, &s, self.dt);
        }
        self.chase = chase;
        let ex = self.mv.x - mv.x;
        let ez = self.mv.z - mv.z;
        let err = rb_sim_math::sqrt(ex * ex + ez * ez);
        if err > SNAP_EPSILON {
            self.corrections += 1;
            self.apply(mv, dash, err > SNAP_FAR);
            if err <= SNAP_FAR {
                self.off[0] += ex;
                self.off[1] += ez;
            }
        } else {
            // Keep the walk state the server set (held, slowed), not the position.
            self.mv.held = mv.held;
            self.mv.slow = mv.slow;
            self.mv.lock_yaw = mv.lock_yaw;
        }
        err
    }

    fn apply(&mut self, mv: AvatarMove, dash: Option<DashMove>, snap: bool) {
        let (speed, radius) = (self.mv.speed, self.mv.radius);
        self.mv = AvatarMove {
            speed,
            radius,
            ..mv
        };
        self.dash = dash;
        if snap {
            self.off = [0.0; 2];
        }
    }

    /// The predicted position plus the decaying visual offset, and the yaw.
    pub fn drawn(&self) -> (f32, f32, f32) {
        (
            self.mv.x + self.off[0],
            self.mv.z + self.off[1],
            self.mv.yaw,
        )
    }

    pub fn state(&self) -> &AvatarMove {
        &self.mv
    }

    pub fn dashing(&self) -> bool {
        self.dash.is_some()
    }

    pub fn corrections(&self) -> u32 {
        self.corrections
    }
}
