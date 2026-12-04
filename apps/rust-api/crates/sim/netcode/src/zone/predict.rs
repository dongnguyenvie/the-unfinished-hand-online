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
//! round trip later), the dash of a skill, and knockback.
//!
//! A cast made running (`run_cast`) slows the ticks `OwnerState` names, so its end is known ahead. Its start
//! is learned a round trip late; what that costs is small and closed bit by bit, not corrected.
//!
//! An evade is predicted only when the server will take it ([`OwnPredictor::evade_ready`]: the
//! server's own rule, with the cooldown of `OwnerState` counted on). It is sent stamped with its
//! tick, and the server rolls on that tick, so the replay meets the same roll. Until the server's
//! `Evade` event or its refusal is in, a roll that reached the server late is replayed from the
//! next tick on, not taken back.

use rb_sim_world::zone::systems::behaviors::{DashMove, step_dash};
use rb_sim_world::zone::systems::movement::{
    AvatarMove, CAST_SLOW, InputFrame as ZInput, input_flags, pursuit_input, step_avatar,
    step_pursuit,
};
use rb_sim_world::zone::systems::run_cast::RunCast;
use rb_sim_world::zone::systems::skills::{
    EVADE_DISTANCE, EVADE_SPEED, evade_cooldown, evade_ready, evade_start,
};
use rb_sim_world::zone::terrain::ZoneTerrain;

use crate::input::InputFrame;
use crate::zone::entity::{ZEntity, ZKind, ZoneQuant, zflags};
use crate::zone::replica::ZReplica;

/// Inputs kept for replay (3.2 s at 20 Hz): the lead, which a late server leaves up to 2 s too long
/// (`LeadController`), and a round trip.
pub const PREDICT_RING: usize = 64;
/// Errors up to this (world units), or up to half a tick's walk when that is more, are not
/// corrected: the prediction goes on and closes `DRIFT` of them a reconcile, less than a pixel.
const SNAP_EPSILON: f32 = 0.15;
const DRIFT: f32 = 0.1;
/// While a roll runs, up to this: one tick of a roll. One that starts a tick apart on the two
/// sides ends in the same place.
const DASH_EPSILON: f32 = 1.2;
/// The start of a running cast is learned up to this many ticks late without a correction (a round trip of
/// 150 ms with a lost segment), as far as that costs no more than `RUN_EPSILON`.
const RUN_LATE: f32 = 10.0;
const RUN_EPSILON: f32 = 0.5;
/// Ticks after a running cast in which its start's error still closes.
const RUN_SETTLE: u32 = 10;
/// Corrections above this snap at once (a teleport, a respawn). More than a roll and the walk of
/// a slow round trip: a refused roll glides back.
const SNAP_FAR: f32 = 6.0;
/// Visual offset decay rate (1/s): a third of it a tick at 20 Hz.
const SMOOTH_RATE: f32 = 8.0;
/// A client this many ticks behind the server catches up with its last input; further, it takes
/// the server's record.
const BEHIND_MAX: u32 = 4;
/// Ticks an unanswered evade is taken to be on its way.
const ROLL_WAIT: u32 = 20;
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
    /// The live monster (or avatar: a Scraper, a Scraper's foe) `id` in the newest frame of `replica`.
    pub fn of(replica: &ZReplica, id: u16) -> Option<Self> {
        let e = replica.get(id)?;
        let walks = e.kind == ZKind::Monster as u8 || e.kind == ZKind::Avatar as u8;
        if !walks || e.flags & zflags::DEAD != 0 {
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

/// What a tick steps: the walk, the roll and what decides whether one may start.
#[derive(Clone, Copy, Default)]
struct Body {
    mv: AvatarMove,
    dash: Option<DashMove>,
    /// The pursuit the steps walk (the server's, until a moving stick ends it).
    chase: Option<Chase>,
    /// The running cast, until an evade ends it.
    run: RunCast,
    /// The last tick of the evade cooldown (`OwnerState::evade_ready_tick`; 0 ready).
    ready: u32,
    /// The server's avatar runs a dash the client did not start (a skill): no roll before its end.
    held_by_dash: bool,
}

/// The evade sent last, until the server has finished or refused it.
#[derive(Clone, Copy)]
struct Roll {
    /// The tick it was predicted on and stamped with.
    tick: u32,
    dir: (f32, f32),
    /// The tick the server started it on (its `Evade` event).
    started: Option<u32>,
    /// The server tick that took the action.
    answered: Option<u32>,
}

pub struct OwnPredictor {
    body: Body,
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
    /// `OwnerState::run`.
    server_run: RunCast,
    /// `OwnerState::evade_ready_tick`.
    server_ready: u32,
    roll: Option<Roll>,
}

impl OwnPredictor {
    pub fn new(dt: f32) -> Self {
        Self {
            body: Body::default(),
            ring: [Step::default(); PREDICT_RING],
            newest: 0,
            started: false,
            off: [0.0; 2],
            dt,
            corrections: 0,
            pursuit: None,
            server_run: RunCast::default(),
            server_ready: 0,
            roll: None,
        }
    }

    /// Starts from the server's own record at `tick` (welcome, respawn, resync).
    pub fn reset(&mut self, q: &ZoneQuant, own: &ZEntity, tick: u32, speed: f32, radius: f32) {
        self.body = Body {
            mv: AvatarMove {
                x: q.world(own.x, 0),
                z: q.world(own.y, 1),
                yaw: q.world_yaw(own.yaw),
                radius,
                speed,
                slow: 1.0,
                held: false,
                lock_yaw: false,
            },
            dash: None,
            chase: self.pursuit,
            run: self.server_run,
            ready: self.server_ready,
            held_by_dash: false,
        };
        self.newest = tick;
        self.started = true;
        self.off = [0.0; 2];
        self.ring = [Step::default(); PREDICT_RING];
        self.roll = None;
    }

    pub fn started(&self) -> bool {
        self.started
    }

    /// Walk speed and radius from `OwnerState`.
    pub fn set_body(&mut self, speed: f32, radius: f32) {
        self.body.mv.speed = speed;
        self.body.mv.radius = radius;
    }

    /// The server's pursuit from `OwnerState` (`(target wire id, stop distance)`). The local
    /// steps take it at the next reconcile, which replays it from the delta's tick.
    pub fn set_pursuit(&mut self, pursuit: Option<(u16, f32)>) {
        self.pursuit = pursuit.map(|(target, stop)| Chase { target, stop });
    }

    /// The local steps take the server's pursuit now, not at the next reconcile: for a caller
    /// that knows the tick the server started it on (the parity runs).
    pub fn follow_pursuit(&mut self) {
        self.body.chase = self.pursuit;
    }

    /// The wire id of the target the local steps walk to ([`Self::step`]'s track).
    pub fn chasing(&self) -> Option<u16> {
        self.body.chase.map(|c| c.target)
    }

    /// The wire id of the server's pursuit target ([`Self::reconcile`]'s track).
    pub fn pursuing(&self) -> Option<u16> {
        self.pursuit.map(|c| c.target)
    }

    /// `OwnerState::run`: the next reconcile walks its ticks at its share.
    pub fn set_run_cast(&mut self, run: RunCast) {
        self.server_run = run;
    }

    /// `OwnerState::evade_ready_tick`: the next reconcile counts the cooldown from it.
    pub fn set_evade_ready(&mut self, ready: u32) {
        self.server_ready = ready;
    }

    /// Whether the server would take an evade on tick `tick`, as far as the client knows.
    pub fn evade_ready(&self, tick: u32) -> bool {
        self.started && Self::may_evade(&self.body, tick)
    }

    fn may_evade(b: &Body, tick: u32) -> bool {
        evade_ready(
            Self::cooldown_left(b, tick),
            0,
            b.dash.is_some() || b.held_by_dash,
            b.mv.held,
        )
    }

    /// The ticks of the cooldown left before tick `tick`.
    fn cooldown_left(b: &Body, tick: u32) -> u32 {
        (b.ready + 1).saturating_sub(tick)
    }

    /// The server answered the last evade on tick `tick`.
    pub fn evade_answered(&mut self, tick: u32, taken: bool) {
        let Some(r) = &mut self.roll else {
            return;
        };
        if taken {
            r.answered = Some(tick);
            return;
        }
        let s = &mut self.ring[r.tick as usize % PREDICT_RING];
        if s.tick == r.tick {
            s.evade = None;
        }
        self.roll = None;
    }

    /// The server's own avatar started to roll along `(x, z)` on tick `tick`.
    pub fn evade_started(&mut self, tick: u32, x: f32, z: f32) {
        match &mut self.roll {
            Some(r) if r.tick <= tick => r.started = Some(tick),
            _ => {
                self.roll = Some(Roll {
                    tick,
                    dir: (x, z),
                    started: Some(tick),
                    answered: Some(tick),
                });
            }
        }
    }

    /// Steps tick `tick` (the next one) with `input`, starting an evade along `evade` if given
    /// and possible ([`Self::evade_ready`]). `track` places the target of [`Self::chasing`].
    pub fn step(
        &mut self,
        terrain: &ZoneTerrain,
        tick: u32,
        input: &InputFrame,
        evade: Option<(f32, f32)>,
        track: Option<&PursuitTrack>,
    ) {
        if !self.started {
            return;
        }
        if tick > self.newest {
            let s = Step {
                tick,
                input: zone_input(input),
                evade,
            };
            self.run(terrain, s, track);
        }
        // The offset decays with time.
        let k = 1.0 - rb_sim_math::exp(-SMOOTH_RATE * self.dt);
        self.off[0] -= self.off[0] * k;
        self.off[1] -= self.off[1] * k;
    }

    /// Steps the own body one tick and keeps the step for the replay.
    fn run(&mut self, terrain: &ZoneTerrain, mut s: Step, track: Option<&PursuitTrack>) {
        // Kept as the direction it took: none is the facing, which the replay may not have.
        s.evade = Self::advance(terrain, &mut self.body, track, &s, self.dt);
        if let Some(dir) = s.evade {
            self.roll = Some(Roll {
                tick: s.tick,
                dir,
                started: None,
                answered: None,
            });
        }
        self.ring[s.tick as usize % PREDICT_RING] = s;
        self.newest = s.tick;
    }

    /// One tick as the server's `movement::run` steps it: a dash, else the stick, else the
    /// pursuit walk (a moving stick ends the pursuit). Returns the direction of a roll that
    /// started.
    fn advance(
        terrain: &ZoneTerrain,
        b: &mut Body,
        track: Option<&PursuitTrack>,
        s: &Step,
        dt: f32,
    ) -> Option<(f32, f32)> {
        let mut rolled = None;
        if let Some((dx, dz)) = s.evade
            && Self::may_evade(b, s.tick)
            && let Some(d) = evade_start(&mut b.mv, dx, dz)
        {
            b.dash = Some(d);
            b.run = RunCast::default();
            // Its first tick counts.
            b.ready = s.tick - 1 + u32::from(evade_cooldown(0, dt));
            rolled = Some((d.dir_x, d.dir_z));
        }
        if let Some(d) = &mut b.dash {
            if step_dash(terrain, &mut b.mv, d, dt) {
                b.dash = None;
            }
            return rolled;
        }
        if s.input.moving() {
            b.chase = None;
        } else if s.input.flags & input_flags::STAND == 0
            && let (Some(c), Some(t)) = (b.chase, track)
        {
            let (tx, tz) = t.at(s.tick, dt);
            let walk = pursuit_input(b.mv.x, b.mv.z, tx, tz, c.stop);
            step_pursuit(terrain, &mut b.mv, &walk, dt);
            return rolled;
        }
        let slow = b.mv.slow;
        b.mv.slow = b.run.slow_at(s.tick, slow);
        step_avatar(terrain, &mut b.mv, &s.input, dt);
        b.mv.slow = slow;
        rolled
    }

    /// The server's record at `tick` in terms of the last evade: its roll as far as it got, or
    /// the direction of one that is still on its way and starts on the next tick.
    fn meet_roll(&mut self, b: &mut Body, dashing: bool, tick: u32) -> Option<(f32, f32)> {
        let r = self.roll.filter(|r| r.tick <= tick)?;
        // The event, else the cooldown it started, else the flag (it comes in the delta, before
        // the other two).
        let cooldown = u32::from(evade_cooldown(0, self.dt));
        let cooled = (self.server_ready + 1)
            .checked_sub(cooldown)
            .filter(|&t| t >= r.tick);
        if let Some(start) = r.started.or(cooled).or(dashing.then_some(r.tick))
            && start <= tick
        {
            let left = EVADE_DISTANCE / EVADE_SPEED - (tick - start + 1) as f32 * self.dt;
            // As `step_dash` ends one.
            if left > 1.0e-4 {
                if dashing {
                    b.dash = Some(DashMove {
                        dir_x: r.dir.0,
                        dir_z: r.dir.1,
                        speed: EVADE_SPEED,
                        left,
                    });
                }
                b.ready = b.ready.max(start - 1 + cooldown);
            } else {
                self.roll = None;
            }
            return None;
        }
        let refused = r.answered.is_some_and(|at| tick >= at.max(r.tick));
        if refused || tick - r.tick > ROLL_WAIT {
            self.roll = None;
            return None;
        }
        Some(r.dir)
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
        if self.newest < tick && tick - self.newest <= BEHIND_MAX {
            // The client's tick runs late: it goes on as the server did, with the last input, so
            // that the two are compared on the same tick and the drawn hero keeps its pace.
            let last = self.ring[self.newest as usize % PREDICT_RING];
            let input = if last.tick == self.newest {
                last.input
            } else {
                ZInput::default()
            };
            for t in self.newest + 1..=tick {
                let s = Step {
                    tick: t,
                    input,
                    evade: None,
                };
                self.run(terrain, s, track);
            }
        }
        let mut b = self.body;
        b.mv.x = q.world(own.x, 0);
        b.mv.z = q.world(own.y, 1);
        b.mv.yaw = q.world_yaw(own.yaw);
        b.mv.held = own.flags & zflags::HELD != 0;
        b.mv.slow = if own.flags & zflags::SLOWED != 0 {
            CAST_SLOW
        } else {
            1.0
        };
        b.mv.lock_yaw = own.flags & zflags::LOCK_YAW != 0;
        b.chase = self.pursuit;
        b.run = self.server_run;
        b.ready = self.server_ready;
        b.dash = None;
        let dashing = own.flags & zflags::DASHING != 0;
        let mut late = self.meet_roll(&mut b, dashing, tick);
        b.held_by_dash = dashing && b.dash.is_none();
        if self.newest < tick || self.newest - tick >= PREDICT_RING as u32 {
            // Too far behind the server, or too far ahead to replay: take the server state.
            self.newest = self.newest.max(tick);
            self.body = b;
            self.off = [0.0; 2];
            return 0.0;
        }
        let track = track.filter(|_| b.chase.is_some());
        for t in tick + 1..=self.newest {
            let mut s = self.ring[t as usize % PREDICT_RING];
            if s.tick != t {
                continue;
            }
            s.evade = late.take().or(s.evade);
            Self::advance(terrain, &mut b, track, &s, self.dt);
        }
        let ex = self.body.mv.x - b.mv.x;
        let ez = self.body.mv.z - b.mv.z;
        let err = rb_sim_math::sqrt(ex * ex + ez * ez);
        let rolling = self.body.dash.is_some() || b.dash.is_some();
        let epsilon = if rolling {
            DASH_EPSILON
        } else {
            SNAP_EPSILON.max(0.5 * b.mv.speed * self.dt) + self.unseen(&b, tick)
        };
        if err > epsilon {
            self.corrections += 1;
            self.body = b;
            if err > SNAP_FAR {
                self.off = [0.0; 2];
            } else {
                self.off[0] += ex;
                self.off[1] += ez;
            }
        } else {
            // Keep what the server set (held, slowed, the cooldown, the facing), not the position or
            // the roll.
            let own = &mut self.body;
            own.mv.held = b.mv.held;
            own.mv.slow = b.mv.slow;
            own.mv.lock_yaw = b.mv.lock_yaw;
            own.chase = b.chase;
            own.run = b.run;
            // The server turned the hero to what it shoots at.
            if b.mv.lock_yaw && b.run.percent > 0 {
                own.mv.yaw = b.mv.yaw;
            }
            own.ready = b.ready;
            own.held_by_dash = b.held_by_dash;
            if !rolling {
                // A cast or a target in reach turns the hero on the server alone.
                own.mv.yaw = b.mv.yaw;
                own.mv.x -= ex * DRIFT;
                own.mv.z -= ez * DRIFT;
            }
        }
        err
    }

    /// What the start of the running cast may have cost until it was learned.
    fn unseen(&self, b: &Body, tick: u32) -> f32 {
        let run = self.server_run;
        if run.percent == 0 || tick > run.end.saturating_add(RUN_SETTLE) {
            return 0.0;
        }
        ((1.0 - run.share()) * b.mv.speed * self.dt * RUN_LATE).min(RUN_EPSILON)
    }

    /// The predicted position plus the decaying visual offset, and the yaw.
    pub fn drawn(&self) -> (f32, f32, f32) {
        (
            self.body.mv.x + self.off[0],
            self.body.mv.z + self.off[1],
            self.body.mv.yaw,
        )
    }

    pub fn state(&self) -> &AvatarMove {
        &self.body.mv
    }

    pub fn dashing(&self) -> bool {
        self.body.dash.is_some()
    }

    pub fn corrections(&self) -> u32 {
        self.corrections
    }
}
