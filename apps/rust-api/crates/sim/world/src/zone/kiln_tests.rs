//! The Kiln branch (`docs/content/class-branches.md`, the Lò Than section) on the shipped content:
//! Crackle Glaze and its forks, the forks of Cinderling, Inkfall and Vent, the Kiln's overheat
//! hold, the key passive White-Hot and the passive Thick Ash.

use crate::zone::state::MonsterRef;
use crate::zone::systems::combat;
use crate::zone::world::{ZoneEventKind, event_flags};

use super::skill_rule_tests::{Hero, close};
use super::warden_tests::{barrier, blows, give, hurt, post, strike_hero, with_key};

/// Holds monsters where they stand: a test of a shape wants no walking in.
fn pin(h: &mut Hero, foes: &[MonsterRef]) {
    for &m in foes {
        give(h, m, "stun", 30.0, 0.0);
    }
}

/// Puts the hero into Overheat the way a cast that fills the last points does.
fn overheat(h: &mut Hero) {
    h.set(99.0);
    let a = h.i();
    combat::gain(&mut h.w, a, 5.0, false);
}

/// Runs `seconds` and tells which of `foes` took a direct blow.
fn struck(h: &mut Hero, foes: &[MonsterRef], seconds: f32) -> Vec<bool> {
    let mut out = vec![false; foes.len()];
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        for e in h.w.events() {
            if e.kind == ZoneEventKind::Damage
                && e.flags & event_flags::TO_MONSTER != 0
                && e.flags & event_flags::DOT == 0
            {
                for (k, m) in foes.iter().enumerate() {
                    out[k] |= e.other == m.slot;
                }
            }
        }
    }
    out
}

fn total(v: &[u32]) -> f32 {
    v.iter().sum::<u32>() as f32
}

// ---------------------------------------------------------------------------------------------
// Crackle Glaze

#[test]
fn crackle_glaze_barrier_grows_with_heat() {
    let shield = |heat: f32| {
        let mut h = Hero::new("crackle_glaze");
        h.set(heat);
        assert!(h.cast_at(1, 0.0, 0.0));
        h.run(0.6);
        barrier(&h)
    };
    let (cold, hot) = (shield(0.0), shield(100.0));
    assert!(cold > 0.0 && hot > cold * 1.5, "{cold} → {hot}");
}

#[test]
fn crackle_glaze_bursts_when_its_barrier_breaks() {
    let burst = |strike: u32| {
        let mut h = Hero::new("crackle_glaze");
        let m = post(&mut h, 2.0, 0.0);
        pin(&mut h, &[m]);
        h.set(100.0);
        assert!(h.cast_at(1, 0.0, 0.0));
        h.run(0.6);
        strike_hero(&mut h, strike);
        h.run(0.3);
        (hurt(&h, m), barrier(&h))
    };
    // A blow that stays inside the barrier does not burst it.
    let (hit, left) = burst(1);
    assert!(!hit && left > 0.0, "{left}");
    let (hit, left) = burst(1000);
    assert!(hit && left <= 0.0, "{left}");
}

#[test]
fn kiln_shell_holds_longer_and_does_not_burst() {
    let mut h = Hero::with("crackle_glaze", &["crackle_glaze:a"]);
    let m = post(&mut h, 2.0, 0.0);
    pin(&mut h, &[m]);
    h.set(100.0);
    assert!(h.cast_at(1, 0.0, 0.0));
    h.run(8.0);
    assert!(barrier(&h) > 0.0, "still up at 8 s");
    strike_hero(&mut h, 1000);
    h.run(0.3);
    assert!(!hurt(&h, m), "no burst");
}

#[test]
fn glass_shards_burst_when_they_run_out() {
    let mut h = Hero::with("crackle_glaze", &["crackle_glaze:b"]);
    let m = post(&mut h, 2.0, 0.0);
    pin(&mut h, &[m]);
    h.set(100.0);
    assert!(h.cast_at(1, 0.0, 0.0));
    h.run(1.5);
    assert!(!hurt(&h, m), "not yet run out");
    h.run(1.0);
    assert!(
        barrier(&h) <= 0.0 && hurt(&h, m),
        "the shards burst on expiry"
    );
}

#[test]
fn thick_ash_adds_barrier_from_eighty_heat() {
    let shield = |heat: f32, ash: bool| {
        let mut h = Hero::with("crackle_glaze", if ash { &["kiln_ash"] } else { &[] });
        h.set(heat);
        assert!(h.cast_at(1, 0.0, 0.0));
        h.run(0.6);
        barrier(&h)
    };
    assert!(close(shield(79.0, true), shield(79.0, false)), "below 80");
    let more = shield(80.0, true) / shield(80.0, false);
    assert!((more - 1.1).abs() < 0.02, "{more}");
}

// ---------------------------------------------------------------------------------------------
// Cinderling

#[test]
fn wide_spark_sweeps_a_ring_of_foes() {
    let hits = |nodes: &[&str]| {
        let mut h = Hero::with("cinderling", nodes);
        let ring: Vec<MonsterRef> = (0..6)
            .map(|k| {
                let a = k as f32 * std::f32::consts::FRAC_PI_3;
                let (sin, cos) = rb_sim_math::sin_cos(a);
                post(&mut h, 2.2 * cos, 2.2 * sin)
            })
            .collect();
        pin(&mut h, &ring);
        assert!(h.cast_at(1, 4.0, 0.0));
        struck(&mut h, &ring, 1.0).iter().filter(|&&x| x).count()
    };
    let (base, wide) = (hits(&[]), hits(&["cinderling:a"]));
    assert!(wide >= 2 && wide > base, "base {base}, wide {wide}");
}

#[test]
fn single_coal_reaches_a_foe_beyond_the_spark() {
    let reached = |nodes: &[&str]| {
        let mut h = Hero::with("cinderling", nodes);
        let m = post(&mut h, 8.0, 0.0);
        pin(&mut h, &[m]);
        assert!(h.cast_at(1, 8.0, 0.0));
        struck(&mut h, &[m], 1.0)[0]
    };
    assert!(!reached(&[]), "the spark stops short of 8 m");
    assert!(reached(&["cinderling:b"]), "the coal flies 10 m");
}

// ---------------------------------------------------------------------------------------------
// Inkfall

#[test]
fn thick_blot_drops_once_at_your_feet() {
    let mut h = Hero::with("inkfall", &["inkfall:a"]);
    let behind = post(&mut h, -2.0, 0.0);
    let far = post(&mut h, 9.0, 0.0);
    pin(&mut h, &[behind, far]);
    assert!(h.cast_at(1, 8.0, 0.0));
    h.run(1.8);
    assert!(hurt(&h, behind), "the drop lands at the feet, not the aim");
    assert!(!hurt(&h, far), "only one drop");
}

#[test]
fn split_ink_hits_a_lone_foe_twice_and_leaves_no_fire() {
    let mut h = Hero::with("inkfall", &["inkfall:b"]);
    let m = post(&mut h, 5.0, 0.0);
    pin(&mut h, &[m]);
    assert!(h.cast_at(1, 5.0, 0.0));
    let dealt = blows(&mut h, m, 2.0);
    assert_eq!(dealt.len(), 2, "{dealt:?}");
    assert!(dealt[1] < dealt[0], "the second is 50%: {dealt:?}");
    assert!(h.w.skills().areas().is_empty(), "no burning ground");
}

// ---------------------------------------------------------------------------------------------
// Vent and the hold

#[test]
fn overheat_holds_until_vent_or_thirty_percent() {
    let mut h = Hero::new("vent");
    overheat(&mut h);
    h.run(10.0);
    assert!(h.has("overheat"), "it holds past 4 s");
    assert!(h.cast_at(1, 2.0, 0.0));
    h.run(0.5);
    assert!(!h.has("overheat"), "a vent opens the door");

    let mut h = Hero::new("vent");
    overheat(&mut h);
    let max = h.max_hp();
    strike_hero(&mut h, (max * 0.75) as u32);
    h.w.tick();
    assert!(!h.has("overheat"), "down to 30 % ends it");
}

#[test]
fn residual_heat_leaves_sixty() {
    let mut h = Hero::with("vent", &["vent:b"]);
    overheat(&mut h);
    assert!(h.cast_at(1, 2.0, 0.0));
    h.run(0.6);
    assert!(close(h.res(), 60.0), "{}", h.res());
}

#[test]
fn vent_grows_with_each_cast_made_while_overheated() {
    // Basic casts made while Overheated count; Backdraft gives nothing below 5 of them.
    let dealt = |casts: u32, nodes: &[&str]| {
        let mut h = Hero::with("vent", nodes);
        let m = post(&mut h, 2.0, 0.0);
        pin(&mut h, &[m]);
        overheat(&mut h);
        for _ in 0..casts {
            h.cast_at(0, 3.0, 0.0);
            h.run(0.6);
        }
        assert!(h.cast_at(1, 2.0, 0.0));
        total(&blows(&mut h, m, 0.6))
    };
    let calm = dealt(0, &[]);
    assert!(
        dealt(4, &[]) > calm * 1.2,
        "plain vent counts from the first cast"
    );
    assert!(
        close(dealt(4, &["vent:a"]), calm),
        "Backdraft needs 5 casts"
    );
    assert!(dealt(5, &["vent:a"]) > calm * 1.3, "Backdraft from 5");
}

// ---------------------------------------------------------------------------------------------
// White-Hot

#[test]
fn white_hot_runs_kiln_cooldowns_twice_as_fast_while_overheated() {
    let recast = |hot: bool| {
        let mut h = Hero::new("flamewreath");
        with_key(&mut h, "conflagration");
        if hot {
            overheat(&mut h);
        }
        assert!(h.cast_at(1, 0.0, 0.0));
        h.run(10.5);
        h.cast_at(1, 0.0, 0.0)
    };
    assert!(!recast(false), "a 20 s cooldown is still running at 10 s");
    assert!(recast(true), "twice as fast while Overheated");
}
