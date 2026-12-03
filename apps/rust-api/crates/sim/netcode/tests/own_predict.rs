//! The own hero's roll in the predictor (`docs/specs/mmo.md` §9.3): predicted only when the server
//! will take it, kept while it is on its way there, and taken back softly when it is refused.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use rb_sim_netcode::InputFrame;
use rb_sim_netcode::zone::{OwnPredictor, ZEntity, ZKind, ZoneQuant, zflags};
use rb_sim_world::zone::EVADE_DISTANCE;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

const DT: f32 = 0.05;
const SPEED: f32 = 5.4;
const EAST: Option<(f32, f32)> = Some((1.0, 0.0));

struct Rig {
    t: ZoneTerrain,
    q: ZoneQuant,
    p: OwnPredictor,
    at: (f32, f32),
}

impl Rig {
    /// Standing on open ground after tick 50.
    fn new(ready: u32) -> Self {
        let t =
            ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256);
        let open = |x: i32, z: i32| {
            (-8..=8).all(|i| (-2..=2).all(|j| t.is_walkable((x + i) as f32, (z + j) as f32)))
        };
        let (x, z) = (-100..100)
            .flat_map(|x| (-100..100).map(move |z| (x, z)))
            .find(|&(x, z)| open(x, z))
            .expect("open ground");
        let at = (x as f32, z as f32);
        let mut r = Self {
            t,
            q: ZoneQuant::new((-1024, -1024)),
            p: OwnPredictor::new(DT),
            at,
        };
        r.p.set_evade_ready(ready);
        let own = r.own(0.0, 0);
        r.p.reset(&r.q, &own, 50, SPEED, 0.45);
        r
    }

    /// The server's record, `dx` east of the start.
    fn own(&self, dx: f32, flags: u16) -> ZEntity {
        ZEntity {
            id: 0,
            generation: 1,
            kind: ZKind::Avatar as u8,
            x: self.q.pos(self.at.0 + dx, 0),
            y: self.q.pos(self.at.1, 1),
            hp: 255,
            flags,
            ..ZEntity::default()
        }
    }

    fn step(&mut self, tick: u32, evade: Option<(f32, f32)>) {
        self.p
            .step(&self.t, tick, &InputFrame::default(), evade, None);
    }

    fn reconcile(&mut self, tick: u32, dx: f32, flags: u16) -> f32 {
        let own = self.own(dx, flags);
        self.p.reconcile(&self.t, &self.q, &own, tick, None)
    }

    fn moved(&self) -> f32 {
        self.p.state().x - self.at.0
    }
}

#[test]
fn a_press_the_server_would_refuse_predicts_nothing() {
    // On cooldown up to the end of tick 100.
    let mut r = Rig::new(100);
    for t in 51..=100 {
        assert!(!r.p.evade_ready(t));
        r.step(t, EAST);
    }
    assert!(r.moved().abs() < 1e-3, "{}", r.moved());
    assert!(r.p.evade_ready(101));
    r.step(101, EAST);
    assert!(r.p.dashing());
    for t in 102..=110 {
        assert!(!r.p.evade_ready(t), "its own cooldown runs");
        r.step(t, EAST);
    }
    assert!((r.moved() - EVADE_DISTANCE).abs() < 0.05, "{}", r.moved());
}

#[test]
fn a_stopped_hero_or_one_in_a_skill_dash_does_not_roll() {
    for flags in [zflags::HELD, zflags::DASHING] {
        let mut r = Rig::new(0);
        r.step(51, None);
        r.reconcile(51, 0.0, flags);
        assert!(!r.p.evade_ready(52));
        r.step(52, EAST);
        assert!(r.moved().abs() < 1e-3);
        r.reconcile(52, 0.0, 0);
        assert!(r.p.evade_ready(53));
    }
}

#[test]
fn a_roll_that_reaches_the_server_late_is_not_taken_back() {
    let mut r = Rig::new(0);
    r.step(51, EAST);
    for t in 52..=56 {
        r.step(t, None);
    }
    // The server has run tick 52 without it, and has not answered it.
    r.reconcile(52, 0.0, 0);
    for t in 57..=58 {
        r.step(t, None);
    }
    assert_eq!(r.p.corrections(), 0);
    // It started on tick 53 there.
    r.p.evade_answered(53, true);
    r.p.evade_started(53, 1.0, 0.0);
    r.p.set_evade_ready(53 + 79);
    r.reconcile(53, 1.1, zflags::DASHING);
    r.reconcile(57, EVADE_DISTANCE, 0);
    assert_eq!(r.p.corrections(), 0);
    assert!((r.moved() - EVADE_DISTANCE).abs() < 0.05, "{}", r.moved());
    assert!(!r.p.evade_ready(132));
    assert!(r.p.evade_ready(133));
}

#[test]
fn a_refused_roll_glides_back() {
    let mut r = Rig::new(0);
    r.step(51, EAST);
    for t in 52..=58 {
        r.step(t, None);
    }
    r.p.evade_answered(52, false);
    let err = r.reconcile(53, 0.0, 0);
    assert!((err - EVADE_DISTANCE).abs() < 0.05, "{err}");
    assert!(r.moved().abs() < 0.05);
    // Drawn where it was, then closer each tick.
    let mut last = r.p.drawn().0 - r.at.0;
    assert!((last - EVADE_DISTANCE).abs() < 0.05, "{last}");
    for t in 59..=70 {
        r.step(t, None);
        let now = r.p.drawn().0 - r.at.0;
        assert!(now < last && now > 0.6 * last, "{now} after {last}");
        last = now;
    }
    assert!(last < 0.1, "{last}");
}

#[test]
fn small_errors_are_closed_without_a_correction() {
    let mut r = Rig::new(0);
    for t in 51..=90 {
        r.step(t, None);
        r.reconcile(t, 0.12, 0);
    }
    assert_eq!(r.p.corrections(), 0);
    assert!((r.moved() - 0.12).abs() < 0.02, "{}", r.moved());
}

/// A cast turns the hero on the server; standing still there is no position to correct with it.
#[test]
fn a_hero_standing_still_turns_as_the_server_turned_it() {
    let mut r = Rig::new(0);
    for t in 51..=56 {
        r.step(t, None);
    }
    let mut own = r.own(0.0, zflags::LOCK_YAW);
    own.yaw = r.q.yaw(1.2);
    r.p.reconcile(&r.t, &r.q, &own, 54, None);
    assert_eq!(r.p.corrections(), 0);
    assert!((r.p.drawn().2 - 1.2).abs() < 0.03, "{}", r.p.drawn().2);
}
