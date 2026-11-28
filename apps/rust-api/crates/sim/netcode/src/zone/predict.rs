//! Own-avatar prediction (`docs/specs/mmo.md` §9.3): the client steps only its own avatar with
//! the server's `step_avatar` and `step_dash`, keeps a ring of its inputs, and on each
//! `ZoneDelta` replays the inputs after the delta's tick onto the server's own record. Small
//! corrections fold into a visual offset that decays, so the avatar never jumps.
//!
//! Not predicted: damage, loot, casts (the animation plays at once, hits wait for events), and
//! the server's walk toward a pursued target (the replay keeps the server position then).

use rb_sim_world::zone::systems::behaviors::{DashMove, step_dash};
use rb_sim_world::zone::systems::movement::{
    AvatarMove, InputFrame as ZInput, input_flags, step_avatar, yaw_from_dir,
};
use rb_sim_world::zone::systems::skills::{EVADE_DISTANCE, EVADE_SPEED};
use rb_sim_world::zone::terrain::ZoneTerrain;

use crate::input::InputFrame;
use crate::zone::entity::{ZEntity, ZoneQuant, zflags};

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
    }

    pub fn started(&self) -> bool {
        self.started
    }

    /// Walk speed and radius from `OwnerState`.
    pub fn set_body(&mut self, speed: f32, radius: f32) {
        self.mv.speed = speed;
        self.mv.radius = radius;
    }

    /// Steps tick `tick` (the next one) with `input`, starting an evade along `evade` if given.
    pub fn step(
        &mut self,
        terrain: &ZoneTerrain,
        tick: u32,
        input: &InputFrame,
        evade: Option<(f32, f32)>,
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
        Self::advance(terrain, &mut self.mv, &mut self.dash, &s, self.dt);
        // The offset decays with time.
        let k = 1.0 - rb_sim_math::exp(-SMOOTH_RATE * self.dt);
        self.off[0] -= self.off[0] * k;
        self.off[1] -= self.off[1] * k;
    }

    fn advance(
        terrain: &ZoneTerrain,
        mv: &mut AvatarMove,
        dash: &mut Option<DashMove>,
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
        } else {
            step_avatar(terrain, mv, &s.input, dt);
        }
    }

    /// Reconciles with the server's own record at `tick` (a `ZoneDelta` header tick): replays the
    /// inputs after it. Returns the correction distance.
    pub fn reconcile(
        &mut self,
        terrain: &ZoneTerrain,
        q: &ZoneQuant,
        own: &ZEntity,
        tick: u32,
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
        if self.newest < tick || self.newest - tick >= PREDICT_RING as u32 {
            // Behind the server or too far ahead to replay: take the server state.
            self.newest = self.newest.max(tick);
            self.apply(mv, dash, true);
            return 0.0;
        }
        for t in tick + 1..=self.newest {
            let s = self.ring[t as usize % PREDICT_RING];
            if s.tick != t {
                continue;
            }
            Self::advance(terrain, &mut mv, &mut dash, &s, self.dt);
        }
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
