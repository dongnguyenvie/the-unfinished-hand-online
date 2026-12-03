//! The Storm-Nib branch (`docs/content/class-branches.md`, the Ngòi Sét section) on the shipped
//! content: each new skill, the forks of the storm skills it changes, the key passive and the
//! two branch passives.

use crate::zone::state::MonsterRef;
use crate::zone::systems::skills::{Aim, CastRequest};
use crate::zone::systems::{footwork, placed, skills};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

use super::skill_rule_tests::{AT, Hero, close, skill_id};
use super::warden_tests::{blows, give, hurt, post, with_key};

/// Holds monsters where they stand: a test of a shape wants no walking in.
fn pin(h: &mut Hero, foes: &[MonsterRef]) {
    for &m in foes {
        give(h, m, "stun", 30.0, 0.0);
    }
}

fn move_foe(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) {
    let i = usize::from(m.slot);
    h.w.monsters.pos[i].x = AT.0 + dx;
    h.w.monsters.pos[i].z = AT.1 + dz;
}

/// A nib `dx, dz` from the start point, laid as the Set the Nib cast lays it.
fn lay_nib(h: &mut Hero, dx: f32, dz: f32) {
    let mv = h.w.avatars.mv[h.i()];
    let (x, z) = (AT.0 + dx, AT.1 + dz);
    let d = rb_sim_math::sqrt(rb_sim_math::len2(x - mv.x, z - mv.z)).max(1.0e-3);
    let aim = Aim {
        x,
        z,
        dir_x: (x - mv.x) / d,
        dir_z: (z - mv.z) / d,
        target: None,
    };
    let c = skills::free_ctx(&h.w, h.slot(), skill_id("set_nib"), aim).unwrap();
    placed::lay(&mut h.w, &c, (x, z), (x, z));
}

/// The nibs of the hero, from the start point.
fn nibs(h: &Hero) -> Vec<((f32, f32), (f32, f32))> {
    let from = |p: (f32, f32)| (p.0 - AT.0, p.1 - AT.1);
    h.w.placed(h.slot())
        .map(|m| (from(m.from), from(m.to)))
        .collect()
}

/// Casts bar slot 1 at monster `m` and runs that tick.
fn cast_on(h: &mut Hero, m: MonsterRef) {
    h.w.apply(&[ZoneCommand {
        avatar: h.slot(),
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target: Some(m),
            point: None,
        }),
    }]);
    h.w.tick();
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

// ---------------------------------------------------------------------------------------------
// Set the Nib

#[test]
fn set_nib_pins_two_nibs_at_the_feet_and_no_third() {
    let mut h = Hero::new("set_nib");
    assert!(h.cast_at(1, 3.0, 0.0));
    h.run(0.5);
    assert_eq!(nibs(&h), [((0.0, 0.0), (0.0, 0.0))]);
    assert!(h.cast_at(1, 3.0, 0.0));
    h.run(0.5);
    assert_eq!(nibs(&h).len(), 2);
    assert!(!h.cast_at(1, 3.0, 0.0), "both charges are used");
}

#[test]
fn live_line_sends_lightning_between_two_nibs() {
    let line = |link: bool| {
        let mut h = Hero::with("set_nib", if link { &["set_nib:a"] } else { &[] });
        let on = post(&mut h, 3.0, 0.0);
        let a = post(&mut h, 3.0, 3.0);
        let b = post(&mut h, 3.0, -3.0);
        pin(&mut h, &[on, a, b]);
        cast_on(&mut h, a);
        h.run(0.5);
        cast_on(&mut h, b);
        h.run(0.5);
        hurt(&h, on)
    };
    assert!(line(true));
    assert!(!line(false));
}

#[test]
fn anchor_pin_always_sets_at_the_feet() {
    let mut h = Hero::with("set_nib", &["set_nib:b"]);
    let m = post(&mut h, 6.0, 2.0);
    pin(&mut h, &[m]);
    cast_on(&mut h, m);
    h.run(0.5);
    assert_eq!(nibs(&h), [((0.0, 0.0), (0.0, 0.0))]);
}

// ---------------------------------------------------------------------------------------------
// Ruled Bolt

#[test]
fn ruled_bolt_fires_a_beam_that_hits_a_foe_in_line() {
    let mut h = Hero::new("ruled_bolt");
    let m = post(&mut h, 8.0, 0.0);
    pin(&mut h, &[m]);
    assert!(h.cast_at(1, 8.0, 0.0));
    assert!(!blows(&mut h, m, 2.0).is_empty());
}

#[test]
fn forked_tip_forks_the_beam_from_a_nib_to_the_other() {
    let fork = |forked: bool| {
        let mut h = Hero::with("ruled_bolt", if forked { &["ruled_bolt:a"] } else { &[] });
        // Off the beam's line: only the fork from one nib to the other reaches it.
        let off = post(&mut h, 4.0, 3.0);
        pin(&mut h, &[off]);
        lay_nib(&mut h, 4.0, 0.0);
        lay_nib(&mut h, 4.0, 6.0);
        assert!(h.cast_at(1, 16.0, 0.0));
        struck(&mut h, &[off], 2.0)[0]
    };
    assert!(fork(true));
    assert!(!fork(false));
}

/// The damage of one Ruled Bolt cast on a foe 8 m east, from where the hero now stands.
fn ruled(h: &mut Hero) -> f32 {
    let at = h.at();
    let m = post(h, at.0 - AT.0 + 8.0, 0.0);
    pin(h, &[m]);
    assert!(h.cast_at(1, at.0 - AT.0 + 8.0, 0.0));
    blows(h, m, 3.0).iter().sum::<u32>() as f32
}

/// How much more `h` deals with the bolt after standing than on the move.
fn stood_over_moved(nodes: &[&str]) -> f32 {
    let at = |moved: bool| {
        let mut h = Hero::with("ruled_bolt", nodes);
        h.run(2.5);
        if moved {
            let i = h.i();
            h.w.avatars.mv[i].x += 0.5;
            h.run(0.05);
        }
        ruled(&mut h)
    };
    at(false) / at(true)
}

#[test]
fn ruled_bolt_deals_more_after_a_second_of_standing() {
    let ratio = stood_over_moved(&[]);
    assert!((1.25..1.45).contains(&ratio), "{ratio}");
}

#[test]
fn forked_tip_gives_up_the_stand_still_bonus() {
    let ratio = stood_over_moved(&["ruled_bolt:a"]);
    assert!((0.92..1.08).contains(&ratio), "{ratio}");
}

#[test]
fn overcharge_winds_up_longer_and_swings_more_with_standing() {
    // 1.9 standing, 0.8 on the move.
    let ratio = stood_over_moved(&["ruled_bolt:b"]);
    assert!((2.15..2.6).contains(&ratio), "{ratio}");
}

#[test]
fn anchor_pin_counts_as_standing_beside_a_nib() {
    let more = |nodes: &[&str], nib: f32| {
        let mut h = Hero::with("ruled_bolt", nodes);
        lay_nib(&mut h, nib, 0.0);
        let i = h.i();
        h.w.avatars.mv[i].x += 0.5;
        h.run(0.05);
        let params = h.w.avatars.build[i]
            .skill(skill_id("ruled_bolt"))
            .unwrap()
            .params;
        footwork::still_more(&h.w, i, &params)
    };
    assert!(close(more(&["set_nib:b"], 2.0), 0.35));
    assert!(close(more(&["set_nib:b"], 9.0), 0.0));
    assert!(close(more(&[], 2.0), 0.0));
}

// ---------------------------------------------------------------------------------------------
// Back to the Nib

#[test]
fn back_to_nib_needs_a_nib_and_dashes_to_it() {
    let mut h = Hero::new("back_to_nib");
    assert!(!h.cast_at(1, 4.0, 0.0), "no nib, no cast");
    lay_nib(&mut h, 9.0, 0.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    h.run(1.0);
    assert!(h.at().0 > AT.0 + 5.0, "{:?}", h.at());
}

#[test]
fn snap_back_puts_the_nib_where_the_dash_started() {
    let mut h = Hero::with("back_to_nib", &["back_to_nib:a"]);
    lay_nib(&mut h, 9.0, 0.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    h.run(1.0);
    assert_eq!(nibs(&h), [((0.0, 0.0), (0.0, 0.0))]);
}

#[test]
fn pull_back_flies_away_from_the_aim_and_brings_the_nib_along() {
    let mut h = Hero::with("back_to_nib", &["back_to_nib:b"]);
    lay_nib(&mut h, 5.0, 0.0);
    assert!(h.cast_at(1, 4.0, 0.0), "no nib needed for the far dash");
    h.run(1.0);
    let at = h.at();
    assert!(at.0 < AT.0 - 4.0, "{at:?}");
    let landed = nibs(&h)[0].0;
    assert!(
        (landed.0 - (at.0 - AT.0)).abs() < 1.0 && (landed.1 - (at.1 - AT.1)).abs() < 1.0,
        "{landed:?} {at:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// The storm skills the branch changes

#[test]
fn chain_bounce_hits_the_target_again_between_the_nib_and_it() {
    let hits = |nodes: &[&str]| {
        let mut h = Hero::with("chainlightning", nodes);
        lay_nib(&mut h, 2.0, 0.0);
        let m = post(&mut h, 5.0, 0.0);
        pin(&mut h, &[m]);
        cast_on(&mut h, m);
        blows(&mut h, m, 2.0).len()
    };
    assert_eq!(hits(&[]), 1);
    assert!(hits(&["chainlightning:b"]) >= 2);
}

#[test]
fn bare_jumps_of_arcing_nib_stop_after_two_without_a_nib() {
    let mut h = Hero::with("chainlightning", &["chainlightning:a"]);
    let foes: Vec<_> = (0..5)
        .map(|i| post(&mut h, 5.0 + 3.0 * i as f32, 0.0))
        .collect();
    pin(&mut h, &foes);
    cast_on(&mut h, foes[0]);
    let hit = struck(&mut h, &foes, 2.0);
    assert_eq!(hit.iter().filter(|&&b| b).count(), 3, "{hit:?}");
}

#[test]
fn anchored_storm_puts_a_ring_on_each_nib_and_none_at_the_feet() {
    let mut h = Hero::with("stormring", &["stormring:a"]);
    lay_nib(&mut h, 5.0, 0.0);
    lay_nib(&mut h, 0.0, 5.0);
    assert!(h.cast());
    h.run(0.5);
    let areas = h.w.skills().areas();
    assert_eq!(areas.len(), 2);
    assert!(
        areas
            .iter()
            .all(|a| !(close(a.x, AT.0) && close(a.z, AT.1)))
    );
}

#[test]
fn arc_trap_lies_for_ten_seconds_and_bursts_once_on_a_step() {
    let mut h = Hero::with("stormring", &["stormring:b"]);
    assert!(h.cast());
    h.run(6.0);
    assert_eq!(h.w.skills().traps().len(), 1, "the trap outlasts the ring");
    let m = post(&mut h, 6.0, 0.0);
    move_foe(&mut h, m, 1.0, 0.0);
    h.run(0.5);
    assert!(hurt(&h, m));
    assert_eq!(h.w.skills().traps().len(), 0, "it went off");
}

// ---------------------------------------------------------------------------------------------
// The key passive and the two passives

#[test]
fn living_storm_vents_to_fifty_and_its_triangle_hits_what_lies_between_the_nibs() {
    let mut h = Hero::new("set_nib");
    with_key(&mut h, "livingstorm");
    let between = post(&mut h, 4.0, 0.0);
    pin(&mut h, &[between]);
    lay_nib(&mut h, 4.0, -3.0);
    lay_nib(&mut h, 4.0, 3.0);
    h.set(99.0);
    let i = h.i();
    crate::zone::systems::combat::gain(&mut h.w, i, 5.0, false);
    h.run(0.2);
    assert!(!h.has("overheat"));
    assert!((h.res() - 50.0).abs() < 2.5, "{}", h.res());
    assert!(hurt(&h, between));
}

#[test]
fn rod_resonance_adds_crit_only_within_six_metres_of_a_nib() {
    let crit = |nib_at: Option<f32>| {
        let mut h = Hero::with("set_nib", &["storm_circuit"]);
        if let Some(x) = nib_at {
            lay_nib(&mut h, x, 0.0);
        }
        h.before("set_nib").crit
    };
    let bare = crit(None);
    assert!(close(crit(Some(4.0)) - bare, 0.05));
    assert!(close(crit(Some(8.0)) - bare, 0.0));
}

#[test]
fn grounded_nib_adds_ten_percent_to_ruled_bolt_at_sixty_heat() {
    let damage = |heat: f32| {
        let mut h = Hero::with("ruled_bolt", &["storm_ink"]);
        h.set(heat);
        let m = post(&mut h, 8.0, 0.0);
        pin(&mut h, &[m]);
        assert!(h.cast_at(1, 8.0, 0.0));
        blows(&mut h, m, 3.0).iter().sum::<u32>() as f32
    };
    let ratio = damage(60.0) / damage(30.0);
    assert!((1.08..1.12).contains(&ratio), "{ratio}");
}
