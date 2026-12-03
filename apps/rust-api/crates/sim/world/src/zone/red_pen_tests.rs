//! The Glossator's Red-Pen branch (`docs/content/class-branches.md`) on the shipped content: the
//! three writers and their corrections, the finishers that spend them, and the forks that move
//! them. Corrections are read from the owned tally (`ZoneWorld::tally`): bit 0 Cut, 1 Red, 2 Ring.

use super::branch_mechanic_tests::rival;
use super::skill_rule_tests::{Hero, close, skill_id};
use super::warden_tests::{life, post, with_key};
use crate::zone::state::MonsterRef;
use crate::zone::systems::tally::Debtor;
use crate::zone::world::{ZoneEventKind, event_flags};

const CUT: u8 = 0b001;
const RED: u8 = 0b010;
const RING: u8 = 0b100;

/// Puts `skills` in bar slots 2 and after, so that they are cast from there.
fn bar(h: &mut Hero, skills: &[&str]) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    for (n, s) in skills.iter().enumerate() {
        sheet.bar[2 + n] = Some(skill_id(s));
    }
    h.w.set_sheet(h.slot(), &sheet);
}

/// The corrections `m` holds from the hero.
fn kinds(h: &Hero, m: MonsterRef) -> u8 {
    h.w.tally(h.slot())
        .find(|e| matches!(e.who, Debtor::Monster(x) if x.slot == m.slot))
        .map_or(0, |e| e.kinds)
}

/// The damage values of the direct hits on `m` over `seconds` that did not crit. A crit is a roll
/// of the hero's stats, which shifts with every draw before it, so a ratio is read from the rest.
fn plain_hits(h: &mut Hero, m: MonsterRef, seconds: f32) -> Vec<u32> {
    let mut out = Vec::new();
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        out.extend(
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == m.slot
                        && e.flags & event_flags::TO_MONSTER != 0
                        && e.flags & (event_flags::DOT | event_flags::CRIT) == 0
                })
                .map(|e| e.value),
        );
    }
    assert!(!out.is_empty(), "no plain hit on the foe");
    out
}

/// Casts bar slot `slot` at `(dx, dz)` and runs until the hero is free again.
fn cast(h: &mut Hero, slot: u8, dx: f32, dz: f32) {
    assert!(h.cast_at(slot, dx, dz), "slot {slot} was not cast");
    h.run(0.8);
}

/// A hero with Red-Pen `nodes` that writes the corrections of `slots` (bar slots 1 to 3: Two
/// Strokes, Rubric, Circle It) on one foe 1.5 m away, which it returns. The bar holds the other
/// Red-Pen skills from slot 2: Rubric 2, Circle It 3, Strikethrough 4, Hand It Back 5, Redline 6,
/// The Red Pen 7.
fn marked(nodes: &[&str], slots: &[u8], last: &str) -> (Hero, MonsterRef) {
    let mut h = Hero::with("nibstroke", nodes);
    bar(&mut h, &["rubric", "circle", "strikethrough", last]);
    let m = post(&mut h, 1.5, 0.0);
    for &s in slots {
        cast(&mut h, s, 1.5, 0.0);
    }
    (h, m)
}

// ---------------------------------------------------------------------------------------------
// Writers

#[test]
fn the_writers_write_one_correction_each_and_pay_ink_only_for_a_new_one() {
    let (mut h, m) = marked(&[], &[], "redline");
    h.set(0.0);
    cast(&mut h, 1, 1.5, 0.0);
    assert_eq!(kinds(&h, m), CUT);
    assert!(close(h.res(), 15.0), "{}", h.res());
    // The same correction again pays nothing.
    cast(&mut h, 1, 1.5, 0.0);
    assert_eq!(kinds(&h, m), CUT);
    assert!(close(h.res(), 15.0), "{}", h.res());
    cast(&mut h, 2, 1.5, 0.0);
    assert_eq!(kinds(&h, m), CUT | RED);
    assert!(close(h.res(), 30.0), "{}", h.res());
    cast(&mut h, 3, 1.5, 0.0);
    assert_eq!(kinds(&h, m), CUT | RED | RING);
    assert!(close(h.res(), 45.0), "{}", h.res());
}

#[test]
fn strikethrough_multiplies_by_the_corrections_and_clears_them() {
    let damage = |slots: &[u8]| {
        let (mut h, m) = marked(&[], slots, "redline");
        // One weapon number, so that two casts compare to the unit.
        let a = h.i();
        h.w.avatars.build[a].derived.weapon.min = 10_000.0;
        h.w.avatars.build[a].derived.weapon.max = 9_999.0;
        h.set(50.0);
        assert!(h.cast_at(4, 1.5, 0.0));
        let d: u32 = plain_hits(&mut h, m, 1.2).iter().sum();
        assert_eq!(kinds(&h, m), 0, "{slots:?} is not cleared");
        d as f32
    };
    let none = damage(&[]);
    for (slots, by) in [(&[1][..], 1.0), (&[1, 2], 1.6), (&[1, 2, 3], 2.6)] {
        let ratio = damage(slots) / none;
        assert!((ratio - by).abs() < 0.01, "{slots:?}: {ratio}");
    }
}

#[test]
fn a_player_is_corrected_and_struck_through_and_no_blow_takes_more_than_the_cap() {
    let mut h = Hero::with("nibstroke", &[]);
    bar(&mut h, &["rubric", "circle", "strikethrough", "redline"]);
    let b = rival(&mut h, 1.5);
    let held = |h: &Hero| {
        h.w.tally(h.slot())
            .find(|e| e.who == Debtor::Avatar(b))
            .map_or(0, |e| e.kinds)
    };
    let bi = usize::from(b);
    for (slot, kinds) in [(1, CUT), (2, CUT | RED), (3, CUT | RED | RING)] {
        let full = h.w.avatars.life[bi].max_hp;
        h.w.avatars.life[bi].hp = full;
        cast(&mut h, slot, 1.5, 0.0);
        assert_eq!(held(&h), kinds);
    }
    let a = h.i();
    h.w.avatars.build[a].derived.weapon.min = 10_000.0;
    h.w.avatars.build[a].derived.weapon.max = 9_999.0;
    let full = h.w.avatars.life[bi].max_hp;
    h.w.avatars.life[bi].hp = full;
    h.set(50.0);
    cast(&mut h, 4, 1.5, 0.0);
    assert_eq!(held(&h), 0, "struck through");
    let took = full - h.w.avatars.life[bi].hp;
    assert!(took > 0.0 && took <= full * 0.41, "{took} of {full}");
}

#[test]
fn overwrite_strikes_a_full_set_twice_and_keeps_its_last_correction() {
    let damage = |slots: &[u8], key: bool| {
        let (mut h, m) = marked(&[], slots, "redline");
        if key {
            with_key(&mut h, "overwrite");
        }
        h.set(50.0);
        assert!(h.cast_at(4, 1.5, 0.0));
        let d: u32 = plain_hits(&mut h, m, 1.2).iter().sum();
        (d, kinds(&h, m))
    };
    let (plain, _) = damage(&[1, 2, 3], false);
    let (twice, kept) = damage(&[1, 2, 3], true);
    assert_eq!(kept, RING, "the last correction stays");
    let ratio = twice as f32 / plain as f32;
    assert!((ratio - 2.0).abs() < 0.1, "{plain} then {twice}");

    let (plain, _) = damage(&[2], false);
    let (half, _) = damage(&[2], true);
    let ratio = half as f32 / plain as f32;
    assert!((ratio - 0.5).abs() < 0.1, "{plain} then {half}");
}

// ---------------------------------------------------------------------------------------------
// Two Strokes, Rubric, Circle It

#[test]
fn cross_cut_takes_time_off_the_cooldowns_of_a_foe_with_two_corrections() {
    let rubric_left = |nodes: &[&str]| {
        let (mut h, _m) = marked(nodes, &[3, 2], "redline");
        assert!(h.cast_at(1, 1.5, 0.0));
        h.run(0.5);
        h.w.cooldown_left(h.slot(), skill_id("rubric"))
    };
    let (plain, trimmed) = (rubric_left(&[]), rubric_left(&["nibstroke:a"]));
    assert!(
        (plain - trimmed - 0.4).abs() < 0.06,
        "{plain} then {trimmed}"
    );
}

#[test]
fn quick_flick_sends_the_second_stroke_to_the_nearest_foe_without_a_cut() {
    let cut = |nodes: &[&str]| {
        let mut h = Hero::with("nibstroke", nodes);
        let a = post(&mut h, 1.5, 0.0);
        let b = post(&mut h, 3.5, 0.0);
        assert!(h.cast_at(1, 1.5, 0.0));
        h.run(1.0);
        (kinds(&h, a), kinds(&h, b))
    };
    assert_eq!(cut(&[]), (CUT, 0));
    assert_eq!(cut(&["nibstroke:b"]), (CUT, CUT));
}

#[test]
fn closing_red_readies_rubric_when_red_completes_the_set() {
    let left = |nodes: &[&str]| {
        let (mut h, _m) = marked(nodes, &[1, 3], "redline");
        assert!(h.cast_at(2, 1.5, 0.0));
        h.run(0.5);
        h.w.cooldown_left(h.slot(), skill_id("rubric"))
    };
    assert!(left(&[]) > 1.0, "{}", left(&[]));
    assert_eq!(left(&["rubric:a"]), 0.0);
}

#[test]
fn blotch_writes_red_on_six_foes_standing_in_the_puddle_once_each() {
    let mut h = Hero::with("rubric", &["rubric:b"]);
    let foes: Vec<MonsterRef> = [
        (2.6, -0.8),
        (2.8, 0.4),
        (3.0, 0.0),
        (3.2, -0.5),
        (3.4, 0.6),
        (2.9, 0.9),
        (3.1, -1.0),
        (3.3, 0.2),
    ]
    .iter()
    .map(|&(x, z)| post(&mut h, x, z))
    .collect();
    assert!(h.cast_at(1, 2.8, 0.0));
    h.run(0.5);
    let red = |h: &Hero| foes.iter().filter(|&&m| kinds(h, m) & RED != 0).count();
    assert_eq!(red(&h), 6);
    h.run(2.0);
    assert_eq!(red(&h), 6, "a foe is written once");
}

#[test]
fn circle_it_rings_its_area_and_tight_ring_only_the_target() {
    let rings = |nodes: &[&str]| {
        let mut h = Hero::with("circle", nodes);
        let t = post(&mut h, 9.0, 0.0);
        let n = post(&mut h, 9.0, 2.0);
        assert!(h.cast_at(1, 9.0, 0.0));
        h.run(0.8);
        (kinds(&h, t), kinds(&h, n))
    };
    assert_eq!(rings(&[]), (RING, RING));
    assert_eq!(rings(&["circle:a"]), (RING, 0));
}

#[test]
fn tight_ring_keeps_ring_through_a_strikethrough() {
    let (mut h, m) = marked(&["circle:a"], &[1, 2, 3], "redline");
    h.set(50.0);
    assert!(h.cast_at(4, 1.5, 0.0));
    h.run(1.2);
    assert_eq!(kinds(&h, m), RING);
}

#[test]
fn double_circle_rings_the_caster_and_shrinks_the_ring_on_the_target() {
    let rings = |nodes: &[&str]| {
        let mut h = Hero::with("circle", nodes);
        let t = post(&mut h, 9.0, 0.0);
        let c = post(&mut h, 1.0, 0.0);
        assert!(h.cast_at(1, 9.0, 0.0));
        h.run(0.8);
        (kinds(&h, t), kinds(&h, c))
    };
    assert_eq!(rings(&[]), (RING, 0));
    assert_eq!(rings(&["circle:b"]), (RING, RING));
}

// ---------------------------------------------------------------------------------------------
// Redline

#[test]
fn redline_copies_the_corrections_of_the_foe_it_strikes_to_three_near_foes() {
    let (mut h, a) = marked(&[], &[1, 2], "redline");
    let near: Vec<MonsterRef> = [(4.0, 0.0), (3.0, 2.0), (3.0, -2.0)]
        .iter()
        .map(|&(x, z)| post(&mut h, x, z))
        .collect();
    cast(&mut h, 5, 1.5, 0.0);
    assert_eq!(kinds(&h, a), CUT | RED);
    for m in near {
        assert_eq!(kinds(&h, m), CUT | RED);
    }
}

#[test]
fn echoed_mark_pulls_the_corrections_of_foes_near_the_target_onto_it() {
    let pulled = |nodes: &[&str]| {
        let (mut h, b) = marked(nodes, &[1, 2], "redline");
        let a = post(&mut h, 5.0, 0.0);
        cast(&mut h, 5, 5.0, 0.0);
        (kinds(&h, a), kinds(&h, b))
    };
    assert_eq!(pulled(&[]), (0, CUT | RED));
    assert_eq!(pulled(&["redline:a"]), (CUT | RED, 0));
}

#[test]
fn ink_bleed_copies_to_five_foes_and_the_first_loses_its_own() {
    let (mut h, a) = marked(&["redline:b"], &[1, 2], "redline");
    let near: Vec<MonsterRef> = [
        (3.2, 0.0),
        (5.0, 2.0),
        (5.0, -2.0),
        (7.0, 0.0),
        (7.0, 2.0),
        (7.0, -2.0),
    ]
    .iter()
    .map(|&(x, z)| post(&mut h, x, z))
    .collect();
    cast(&mut h, 5, 1.5, 0.0);
    assert_eq!(kinds(&h, a), 0);
    let copies = near.iter().filter(|&&m| kinds(&h, m) == CUT | RED).count();
    assert_eq!(copies, 5);
}

// ---------------------------------------------------------------------------------------------
// Hand It Back

#[test]
fn hand_it_back_writes_the_missing_correction_on_the_foe_it_passes() {
    let (mut h, m) = marked(&[], &[1, 2], "hand_back");
    h.set(0.0);
    assert!(h.cast_at(5, 1.5, 0.0));
    h.run(0.5);
    assert_eq!(kinds(&h, m), CUT | RED | RING);
    assert!(close(h.res(), 15.0), "{}", h.res());
}

#[test]
fn final_grade_clears_a_full_set_under_the_dash_and_adds_two_seconds() {
    let after = |nodes: &[&str]| {
        let (mut h, m) = marked(nodes, &[1, 2, 3], "hand_back");
        h.set(0.0);
        assert!(h.cast_at(5, 1.5, 0.0));
        h.run(0.5);
        (
            h.w.cooldown_left(h.slot(), skill_id("hand_back")),
            kinds(&h, m),
            h.res(),
        )
    };
    let (cd_plain, k_plain, _) = after(&[]);
    let (cd_grade, k_grade, res_grade) = after(&["hand_back:a"]);
    assert_eq!(k_plain, CUT | RED | RING, "the dash writes nothing new");
    assert_eq!(k_grade, 0);
    assert!(close(res_grade, 0.0), "{res_grade}");
    assert!(
        (cd_grade - cd_plain - 2.0).abs() < 0.1,
        "{cd_plain} then {cd_grade}"
    );
}

#[test]
fn passing_grade_writes_one_missing_correction_on_up_to_four_foes_passed() {
    let written = |nodes: &[&str]| {
        let mut h = Hero::with("hand_back", nodes);
        let foes: Vec<MonsterRef> = [(2.0, 0.0), (3.5, 0.0), (5.0, 0.0), (6.5, 0.0)]
            .iter()
            .map(|&(x, z)| post(&mut h, x, z))
            .collect();
        assert!(h.cast_at(1, 2.0, 0.0));
        h.run(0.5);
        foes.iter().filter(|&&m| kinds(&h, m) == CUT).count()
    };
    assert_eq!(written(&[]), 1);
    assert_eq!(written(&["hand_back:b"]), 4);
}

// ---------------------------------------------------------------------------------------------
// The Red Pen

#[test]
fn the_red_pen_strikes_corrected_foes_within_twelve_metres_and_clears_them() {
    let (mut h, f1) = marked(&[], &[1, 2, 3], "redpen");
    // Circle It is cast again only after its cooldown: its ring lands on the far foe alone.
    // Its corrections lapse after 8 s without a blow: a cut refreshes them.
    h.run(6.5);
    cast(&mut h, 1, 1.5, 0.0);
    let f2 = post(&mut h, 8.0, 0.0);
    cast(&mut h, 3, 8.0, 0.0);
    assert_eq!(kinds(&h, f2), RING);
    let before = life(&h, f2);
    cast(&mut h, 5, 1.5, 0.0);
    h.run(1.5);
    assert_eq!(kinds(&h, f1), 0);
    assert_eq!(kinds(&h, f2), 0);
    assert!(life(&h, f2) < before, "the final strike reaches 8 m");
}

#[test]
fn final_mark_puts_every_final_strike_on_the_most_corrected_foe() {
    let struck_far = |nodes: &[&str]| {
        let (mut h, _f1) = marked(nodes, &[1, 2, 3], "redpen");
        // Its corrections lapse after 8 s without a blow: a cut refreshes them.
        h.run(6.5);
        cast(&mut h, 1, 1.5, 0.0);
        let f2 = post(&mut h, 8.0, 0.0);
        cast(&mut h, 3, 8.0, 0.0);
        let before = life(&h, f2);
        cast(&mut h, 5, 1.5, 0.0);
        h.run(1.5);
        life(&h, f2) < before
    };
    assert!(struck_far(&[]));
    assert!(!struck_far(&["redpen:a"]));
}

#[test]
fn lasting_mark_keeps_the_last_correction_on_the_survivors() {
    let kept = |nodes: &[&str]| {
        let (mut h, f1) = marked(nodes, &[1, 2, 3], "redpen");
        cast(&mut h, 5, 1.5, 0.0);
        h.run(1.5);
        kinds(&h, f1)
    };
    assert_eq!(kept(&[]), 0);
    assert_eq!(kept(&["redpen:b"]), RING);
}
