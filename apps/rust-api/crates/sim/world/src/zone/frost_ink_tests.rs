//! The Frost-Ink branch (`docs/content/class-branches.md`, the Mực Đóng Băng section) on the
//! shipped content: Frost Rule, Hammer-Tap, the Ice Lance forks, Permafrost, Frost Shard and the
//! two branch passives.

use rb_sim_content::common::Element;
use rb_sim_content::ids::BranchId;
use rb_sim_rng::Pcg32;

use crate::rpg::stats::StatId;
use crate::zone::state::MonsterRef;
use crate::zone::systems::skills::Aim;
use crate::zone::systems::{combat, placed, skills};
use crate::zone::world::{ZoneEventKind, event_flags};

use super::skill_rule_tests::{AT, Hero, skill_id};
use super::warden_tests::{blows, give, post, with_key};

/// Holds monsters where they stand; a stun does not stop `move_foe`.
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

/// Walks a foe from `from` to `to` in steps, so that it crosses whatever lies between.
fn walk(h: &mut Hero, m: MonsterRef, from: (f32, f32), to: (f32, f32)) {
    for k in 1..=4 {
        let t = k as f32 / 4.0;
        move_foe(
            h,
            m,
            from.0 + (to.0 - from.0) * t,
            from.1 + (to.1 - from.1) * t,
        );
        h.run(0.1);
    }
}

/// Lays a line of `skill` from `(dx, -4)` to `(dx, 4)` as its cast does (no cooldown, no cast).
fn lay_line(h: &mut Hero, skill: &str, dx: f32) {
    let aim = Aim {
        x: AT.0 + dx,
        z: AT.1,
        dir_x: 1.0,
        dir_z: 0.0,
        target: None,
    };
    let c = skills::free_ctx(&h.w, h.slot(), skill_id(skill), aim).unwrap();
    placed::lay(
        &mut h.w,
        &c,
        (AT.0 + dx, AT.1 - 4.0),
        (AT.0 + dx, AT.1 + 4.0),
    );
}

fn lines(h: &Hero) -> usize {
    h.w.placed(h.slot()).count()
}

fn set_branch(h: &mut Hero, key: &str) {
    let i = h.i();
    let db = super::skill_rule_tests::db();
    h.w.avatars.sheet[i].branches.main = Some(BranchId(db.branches.find(key).expect(key) as u16));
    h.w.avatars.dirty[i] = true;
    h.w.tick();
}

fn set_slot(h: &mut Hero, slot: usize, key: &str) {
    let i = h.i();
    h.w.avatars.sheet[i].bar[slot] = Some(skill_id(key));
}

fn step(h: &mut Hero, seconds: f32) {
    h.run(seconds);
}

/// Damage `m` takes in the next `seconds`.
fn dealt(h: &mut Hero, m: MonsterRef, seconds: f32) -> f32 {
    blows(h, m, seconds).iter().sum::<u32>() as f32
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
// Frost Rule

#[test]
fn frost_rule_lays_a_line_and_chills_and_slows_a_crossing_foe() {
    let mut h = Hero::new("frost_rule");
    let m = h.foe(2.0, 0.0);
    pin(&mut h, &[m]);
    assert!(h.cast_at(1, 4.0, 0.0));
    h.run(0.3);
    assert_eq!(lines(&h), 1);
    assert!(!h.foe_has(m, "chill"), "nothing crossed yet");
    walk(&mut h, m, (2.0, 0.0), (6.0, 0.0));
    h.run(0.2);
    assert!(h.foe_has(m, "chill"));
    assert!(h.foe_has(m, "slow"));
}

#[test]
fn frost_rule_holds_two_lines() {
    let mut h = Hero::new("frost_rule");
    lay_line(&mut h, "frost_rule", 1.0);
    lay_line(&mut h, "frost_rule", 2.0);
    assert_eq!(lines(&h), 2);
    lay_line(&mut h, "frost_rule", 3.0);
    assert_eq!(lines(&h), 2, "the oldest goes");
}

#[test]
fn snap_frost_freezes_on_the_first_crossing_and_clears_the_line() {
    let mut h = Hero::with("frost_rule", &["frost_rule:a"]);
    let near = h.foe(2.0, 0.0);
    let far = h.foe(2.0, 1.5);
    pin(&mut h, &[near, far]);
    assert!(h.cast_at(1, 4.0, 0.0));
    h.run(0.3);
    assert!(!h.foe_has(near, "chill"), "no chill before the snap");
    walk(&mut h, near, (2.0, 0.0), (6.0, 0.0));
    h.run(0.2);
    assert!(h.foe_has(near, "freeze"));
    assert!(h.foe_has(far, "freeze"), "within 2 m of the line");
    assert_eq!(lines(&h), 0, "the line is gone");
}

#[test]
fn crossbar_lays_two_crossed_lines_that_count_as_one() {
    let mut h = Hero::with("frost_rule", &["frost_rule:b"]);
    assert!(h.cast_at(1, 4.0, 0.0));
    h.run(0.2);
    assert_eq!(lines(&h), 2, "two arms");
    // The X is one rule: with one line beside it, both fit under the two-line cap (3 marks).
    lay_line(&mut h, "frost_rule", -3.0);
    assert_eq!(lines(&h), 3, "X and a line");
    lay_line(&mut h, "frost_rule", -5.0);
    assert_eq!(lines(&h), 2, "a third rule pushes the oldest, the X, out");
}

// ---------------------------------------------------------------------------------------------
// Ice Lance

#[test]
fn ice_lance_splits_through_a_frozen_foe() {
    let peak = |frozen: bool| {
        let mut h = Hero::new("icelance");
        let f = h.foe(3.0, 0.0);
        pin(&mut h, &[f]);
        if frozen {
            give(&mut h, f, "freeze", 3.0, 0.0);
        }
        h.set(60.0);
        assert!(h.cast_at(1, 8.0, 0.0));
        let mut most = 0;
        for _ in 0..60 {
            h.run(0.05);
            most = most.max(h.w.skills().shots().len());
        }
        most
    };
    assert_eq!(peak(false), 1);
    assert_eq!(peak(true), 3);
}

#[test]
fn rime_beam_leaves_a_line_that_chills_a_crossing_foe() {
    let mut h = Hero::with("icelance", &["icelance:a"]);
    let m = h.foe(5.0, -2.0);
    pin(&mut h, &[m]);
    h.set(60.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    h.run(1.0);
    assert!(h.w.skills().shots().is_empty(), "a beam, no missile");
    assert_eq!(lines(&h), 1);
    walk(&mut h, m, (5.0, -2.0), (5.0, 2.0));
    h.run(0.2);
    assert!(h.foe_has(m, "chill"));
}

#[test]
fn rime_beam_line_counts_toward_frost_rules_two() {
    let mut h = Hero::with("icelance", &["icelance:a"]);
    h.set(60.0);
    assert!(h.cast_at(1, 9.0, 0.0));
    h.run(1.0);
    assert_eq!(lines(&h), 1);
    lay_line(&mut h, "frost_rule", 3.0);
    assert_eq!(lines(&h), 2);
    lay_line(&mut h, "frost_rule", 5.0);
    assert_eq!(lines(&h), 2, "the beam's line is the oldest and goes");
}

#[test]
fn quench_cuts_fire_cooldowns_on_an_element_change() {
    let ember_cd = |quench: bool| {
        let mut h = Hero::with("emberbolt", if quench { &["icelance:b"] } else { &[] });
        set_slot(&mut h, 2, "icelance");
        set_branch(&mut h, "frost_ink");
        h.set(100.0);
        let ord = usize::from(h.w.skills.ordinal[skill_id("emberbolt").index()]);
        let m = h.foe(4.0, 0.0);
        pin(&mut h, &[m]);
        assert!(h.cast_at(1, 4.0, 0.0));
        h.run(0.6);
        let i = h.i();
        h.w.skills.avatars[i].cooldowns[ord] = 200;
        assert!(h.cast_at(2, 4.0, 0.0));
        h.run(0.8);
        h.w.skills.avatars[i].cooldowns[ord]
    };
    let (with, without) = (ember_cd(true), ember_cd(false));
    let saved = i32::from(without) - i32::from(with);
    assert!(
        (28..=32).contains(&saved),
        "1.5 s is 30 ticks, saved {saved} ({with} vs {without})"
    );
}

#[test]
fn a_lance_after_frost_deals_thirty_percent_less() {
    let dealt = |second: bool| {
        let mut h = Hero::with("icelance", &["icelance:b"]);
        set_branch(&mut h, "frost_ink");
        h.set(100.0);
        let a = h.foe(4.0, 0.0);
        let b = h.foe(4.0, 1.5);
        pin(&mut h, &[a, b]);
        h.w.rng_combat = Pcg32::new(42, 1);
        assert!(h.cast_at(1, 8.0, 0.0));
        let first = dealt(&mut h, a, 1.5);
        if !second {
            return first;
        }
        h.set(100.0);
        h.w.rng_combat = Pcg32::new(42, 1);
        assert!(h.cast_at(1, 8.0, 3.0));
        dealt(&mut h, b, 1.5)
    };
    // The first lance has no element before it, so only the second is less.
    let first = dealt(false);
    let second = dealt(true);
    let ratio = second / first;
    assert!((0.6..=0.8).contains(&ratio), "{ratio}");
}

// ---------------------------------------------------------------------------------------------
// Hammer-Tap

#[test]
fn hammer_tap_eats_chill_and_hits_harder() {
    let eaten_and_dealt = |chilled: bool| {
        let mut h = Hero::new("hammer_tap");
        let m = post(&mut h, 1.5, 0.0);
        if chilled {
            give(&mut h, m, "chill", 3.0, 0.5);
        }
        h.w.rng_combat = Pcg32::new(42, 1);
        assert!(h.cast_at(1, 1.5, 0.0));
        let d = dealt(&mut h, m, 1.5);
        (d, !h.foe_has(m, "chill"))
    };
    let (plain, _) = eaten_and_dealt(false);
    let (hit, eaten) = eaten_and_dealt(true);
    assert!(eaten, "the Chill is gone");
    let ratio = hit / plain;
    assert!((1.6..=2.0).contains(&ratio), "{ratio}");
}

#[test]
fn hammer_tap_enhance_heals_for_each_foe_eaten() {
    // Life regenerates fast, so the two heroes are compared tick by tick: the eat is the gap.
    let trace = |enhance: bool| {
        let mut h = Hero::with("hammer_tap", if enhance { &["hammer_tap+"] } else { &[] });
        let m = post(&mut h, 1.5, 0.0);
        give(&mut h, m, "chill", 3.0, 0.5);
        let i = h.i();
        // `Hero::run` holds life at max, so the ticks run bare. `healLess` 1 stops regeneration (a
        // blow's heal is not held back by it), so the life stays where it is set after the first tick.
        h.w.avatars.build[i].totals.add[StatId::HealLess.index()] = 1.0;
        h.w.tick();
        h.w.avatars.life[i].hp = h.w.avatars.life[i].max_hp * 0.1;
        assert!(h.cast_at(1, 1.5, 0.0));
        let mut out = Vec::new();
        for _ in 0..30 {
            out.push((h.w.avatars.life[i].hp, h.w.avatars.life[i].max_hp));
            h.w.tick();
        }
        out
    };
    let (base, with) = (trace(false), trace(true));
    let gain = base
        .iter()
        .zip(&with)
        .map(|(b, w)| (w.0 - b.0) / w.1)
        .fold(0.0_f32, f32::max);
    assert!((0.008..0.012).contains(&gain), "{gain}");
}

#[test]
fn clean_break_strikes_only_the_target_for_double() {
    let mut h = Hero::with("hammer_tap", &["hammer_tap:a"]);
    let a = post(&mut h, 1.5, 0.0);
    let b = post(&mut h, 1.5, 0.8);
    pin(&mut h, &[a, b]);
    assert!(h.cast_at(1, 1.5, 0.0));
    let hit = struck(&mut h, &[a, b], 1.5);
    assert_eq!(hit, [true, false]);

    let mut base = Hero::with("hammer_tap", &[]);
    let c = post(&mut base, 1.5, 0.0);
    let d = post(&mut base, 1.5, 0.8);
    pin(&mut base, &[c, d]);
    base.w.rng_combat = Pcg32::new(42, 1);
    assert!(base.cast_at(1, 1.5, 0.0));
    let plain = dealt(&mut base, c, 1.5);
    let mut fork = Hero::with("hammer_tap", &["hammer_tap:a"]);
    let e = post(&mut fork, 1.5, 0.0);
    pin(&mut fork, &[e]);
    fork.w.rng_combat = Pcg32::new(42, 1);
    assert!(fork.cast_at(1, 1.5, 0.0));
    let doubled = dealt(&mut fork, e, 1.5);
    let ratio = doubled / plain;
    assert!((1.7..=2.3).contains(&ratio), "{ratio}");
}

#[test]
fn line_break_strikes_foes_by_a_frost_rule_wherever_you_stand() {
    let mut h = Hero::with("hammer_tap", &["hammer_tap:b"]);
    lay_line(&mut h, "frost_rule", 8.0);
    let m = post(&mut h, 8.0, 1.0);
    pin(&mut h, &[m]);
    assert!(h.cast_at(1, 1.0, 0.0));
    assert_eq!(
        struck(&mut h, &[m], 1.5),
        [true],
        "eight metres off, by the line"
    );
    assert_eq!(lines(&h), 0, "the line that struck goes out");
}

// ---------------------------------------------------------------------------------------------
// Permafrost, Frost Shard and the branch passives

#[test]
fn permafrost_never_overheats() {
    let mut h = Hero::new("icelance");
    with_key(&mut h, "shatter");
    set_branch(&mut h, "frost_ink");
    let i = h.i();
    combat::gain(&mut h.w, i, 100.0, false);
    assert_eq!(h.w.avatars.life[i].overflow, 0.0);
    assert!(!h.has("overheat"));
}

#[test]
fn permafrost_third_change_freezes_and_same_element_adds_nothing() {
    let freezes = |casts: &[u8]| {
        let mut h = Hero::with("emberbolt", &[]);
        with_key(&mut h, "shatter");
        set_slot(&mut h, 2, "icelance");
        set_branch(&mut h, "frost_ink");
        let m = h.foe(4.0, 0.0);
        pin(&mut h, &[m]);
        let mut frozen = false;
        for &slot in casts {
            h.set(100.0);
            assert!(h.cast_at(slot, 4.0, 0.0));
            step(&mut h, 1.0);
            frozen |= h.foe_has(m, "freeze");
            step(&mut h, 1.5);
        }
        frozen
    };
    // Fire, Frost (change 1), Fire (change 2), Frost (change 3): Freeze on the last.
    assert!(!freezes(&[1, 2, 1]));
    assert!(freezes(&[1, 2, 1, 2]));
    // Fire, Frost, Frost, Frost: the same element adds nothing, so no Freeze.
    assert!(!freezes(&[1, 2, 2, 2]));
}

#[test]
fn frostshard_is_not_a_beat() {
    let mut h = Hero::with("emberbolt", &[]);
    with_key(&mut h, "shatter");
    set_slot(&mut h, 2, "frostshard");
    set_branch(&mut h, "frost_ink");
    h.set(100.0);
    let m = h.foe(4.0, 0.0);
    pin(&mut h, &[m]);
    assert!(h.cast_at(1, 4.0, 0.0));
    step(&mut h, 1.2);
    assert!(h.cast_at(2, 4.0, 0.0));
    step(&mut h, 1.2);
    let i = h.i();
    assert!(matches!(
        h.w.skills.switches[i].alt_element,
        Some(Element::Fire)
    ));
    assert_eq!(h.w.skills.switches[i].alt_count, 0);
}

#[test]
fn a_gale_step_across_an_own_frost_line_counts_as_a_beat() {
    let mut h = Hero::with("galestep", &[]);
    with_key(&mut h, "shatter");
    set_slot(&mut h, 2, "icelance");
    set_branch(&mut h, "frost_ink");
    lay_line(&mut h, "frost_rule", 2.0);
    h.set(100.0);
    assert!(
        h.cast_at(2, 4.0, 0.0),
        "the lance: frost, the first element"
    );
    step(&mut h, 1.2);
    assert!(h.cast_at(1, 4.0, 0.0));
    step(&mut h, 0.3);
    let i = h.i();
    // The dash crosses its own frost line: the element changes and counts once.
    let s = &h.w.skills.switches[i];
    assert!(
        matches!(s.alt_element, Some(Element::Fire)),
        "{:?}",
        s.alt_element
    );
    assert_eq!(s.alt_count, 1);
}

#[test]
fn frost_pendulum_holds_heat_two_seconds_longer() {
    let left = |pendulum: bool| {
        let mut h = Hero::with(
            "frostshard",
            if pendulum { &["frost_pendulum"] } else { &[] },
        );
        set_branch(&mut h, "frost_ink");
        // The decay starts 5 s after the last cast (7 s with the Pendulum).
        assert!(h.cast_at(1, 6.0, 0.0));
        h.run(0.8);
        h.set(40.0);
        h.run(5.7);
        h.res()
    };
    assert!(left(false) < 40.0, "decays from 5 s idle: {}", left(false));
    assert!(
        (left(true) - 40.0).abs() < 0.01,
        "waits to 7 s: {}",
        left(true)
    );
}

#[test]
fn frost_shard_edge_adds_damage_to_slowed_foes() {
    let dealt_by = |slowed: bool, edge: bool| {
        let mut h = Hero::with("hammer_tap", if edge { &["frost_shard_edge"] } else { &[] });
        // A bigger hit, so that the 12% is more than a rounding step.
        let i = h.i();
        h.w.avatars.build[i].totals.add[StatId::DmgFrost.index()] = 4.0;
        let m = post(&mut h, 1.5, 0.0);
        if slowed {
            give(&mut h, m, "slow", 3.0, 0.3);
        }
        h.w.rng_combat = Pcg32::new(42, 1);
        h.w.rng_combat = Pcg32::new(42, 1);
        assert!(h.cast_at(1, 1.5, 0.0));
        dealt(&mut h, m, 1.5)
    };
    let ratio = dealt_by(true, true) / dealt_by(true, false);
    assert!((1.08..=1.16).contains(&ratio), "{ratio}");
    // Not slowed: no edge.
    assert!((dealt_by(false, true) / dealt_by(false, false) - 1.0).abs() < 0.01);
}
