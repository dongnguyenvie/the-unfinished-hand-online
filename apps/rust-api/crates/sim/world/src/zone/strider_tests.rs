//! The Strider kit (issue #262, `docs/content/classes.md` §5) on the shipped content: each
//! rule its skills, forks, synergies, key passives and aspects add. Breath's regen, loss and
//! refills, and Tumble's Steady, are in `resource_tests` and `skill_rule_tests`.

use allocation_counter::measure;
use rb_sim_content::common::{Element, MonsterRank, SkillTag};

use super::skill_rule_tests::{AT, Hero, close, near, skill_id, status_id};
use super::warden_tests::{POST, blows, give, hurt, life, post, with_aspect, with_key};
use crate::rpg::damage::StatusInstance;
use crate::zone::state::MonsterRef;
use crate::zone::systems::{combat, status};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

/// Casts bar slot 1 toward `dx, dz` and runs `seconds`.
fn cast_run(h: &mut Hero, dx: f32, dz: f32, seconds: f32) {
    assert!(h.cast_at(1, dx, dz), "cast");
    h.run(seconds);
}

/// Puts `skill` in bar slot 1 and takes every cooldown off.
pub(super) fn ready(h: &mut Hero, skill: &str) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = Some(skill_id(skill));
    h.w.set_sheet(h.slot(), &sheet);
    let i = h.i();
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// Targets `m`, then casts bar slot 1 at where it stands.
pub(super) fn cast_on(h: &mut Hero, m: MonsterRef) {
    let (x, z) = h.foe_at(m);
    let slot = h.slot();
    h.w.apply(&[ZoneCommand {
        avatar: slot,
        kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
            slot: 1,
            target: Some(m),
            point: Some((x, z)),
        }),
    }]);
    h.w.tick();
}

/// Holds monsters where they stand: a test of a shape wants no walking in.
fn pin(h: &mut Hero, foes: &[MonsterRef]) {
    for &m in foes {
        give(h, m, "stun", 30.0, 0.0);
    }
}

/// A [`post`] that stands still, with no stun on it.
pub(super) fn dummy(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = post(h, dx, dz);
    h.w.monsters.info[usize::from(m.slot)].speed_mul = 0.0;
    m
}

pub(super) fn status_of(h: &Hero, m: MonsterRef, key: &str) -> Option<StatusInstance> {
    h.w.monsters.statuses[usize::from(m.slot)]
        .get(status_id(key))
        .copied()
}

fn marked(h: &Hero, m: MonsterRef) -> bool {
    status_of(h, m, "marked").is_some()
}

pub(super) fn potency(h: &Hero, m: MonsterRef, key: &str) -> f32 {
    status_of(h, m, key).map_or(0.0, |s| s.potency)
}

fn mark(h: &mut Hero, m: MonsterRef) {
    give(h, m, "marked", 8.0, 0.3);
}

/// The hero kills `m`.
fn kill(h: &mut Hero, m: MonsterRef) {
    let a = Some(h.slot());
    combat::damage_monster(
        &mut h.w,
        usize::from(m.slot),
        10_000_000,
        a,
        Element::Physical,
        0,
    );
}

/// One sure critical strike of the hero on `m`, from no skill.
fn crit_hit(h: &mut Hero, m: MonsterRef) {
    let a = h.i();
    combat::hero_hit(
        &mut h.w,
        a,
        usize::from(m.slot),
        &combat::HeroHit {
            skill: None,
            element: Element::Physical,
            tags: &[SkillTag::Physical],
            base: 10.0,
            more: 0.0,
            crit_bonus: 1.0,
            crit_more: 0.0,
            from_x: AT.0,
            from_z: AT.1,
            params: None,
            triggers: true,
        },
    );
}

fn stacks(h: &Hero, key: &str) -> u8 {
    h.w.avatars.statuses[h.i()]
        .get(status_id(key))
        .map_or(0, |s| s.stacks)
}

/// Where the roll ends, from the start point.
fn rolled(h: &Hero) -> (f32, f32) {
    (h.at().0 - AT.0, h.at().1 - AT.1)
}

// ---------------------------------------------------------------------------------------------
// Basics and core

#[test]
fn ricochet_bounces_a_quick_shot_to_one_more() {
    let hits = |nodes: &[&str]| {
        let mut h = Hero::with("quickshot", nodes);
        let first = dummy(&mut h, 5.0, 0.0);
        let beside = dummy(&mut h, 5.0, 3.0);
        cast_run(&mut h, 5.0, 0.0, 1.0);
        (hurt(&h, first), hurt(&h, beside))
    };
    assert_eq!(hits(&[]), (true, false));
    assert_eq!(hits(&["quickshot:b"]), (true, true));
}

#[test]
fn burst_pod_bursts_only_on_a_poisoned_foe() {
    let mut h = Hero::with("thornshot", &["thornshot:b"]);
    let m = dummy(&mut h, 5.0, 0.0);
    let beside = dummy(&mut h, 5.0, 1.6);
    cast_run(&mut h, 5.0, 0.0, 1.0);
    assert!(
        h.foe_has(m, "poison") && !hurt(&h, beside),
        "the first only poisons"
    );
    ready(&mut h, "thornshot");
    cast_run(&mut h, 5.0, 0.0, 1.0);
    assert!(hurt(&h, beside), "the poisoned foe burst");
}

/// The damage-over-time events on `m` of at least `at` over `seconds`.
fn cashed(h: &mut Hero, m: MonsterRef, at: u32, seconds: f32) -> usize {
    let mut n = 0;
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.run(0.05);
        n +=
            h.w.events()
                .iter()
                .filter(|e| {
                    e.kind == ZoneEventKind::Damage
                        && e.other == m.slot
                        && e.flags & event_flags::DOT != 0
                        && e.value >= at
                })
                .count();
    }
    n
}

#[test]
fn venom_burst_pays_out_the_poison_of_the_marked() {
    let run = |quarry: bool| {
        let mut h = Hero::new("venomburst");
        let m = dummy(&mut h, 5.0, 0.0);
        give(&mut h, m, "poison", 5.0, 1000.0);
        if quarry {
            mark(&mut h, m);
        }
        // A Bleed is not part of it.
        give(&mut h, m, "bleed", 5.0, 3.0);
        assert!(h.cast_at(1, 5.0, 0.0));
        let paid = cashed(&mut h, m, 2000, 1.2);
        (
            paid,
            h.foe_has(m, "bleed"),
            potency(&h, m, "poison") < 1000.0,
        )
    };
    assert_eq!(run(true), (1, true, true));
    assert_eq!(run(false), (0, true, false));
}

#[test]
fn only_lingering_leaves_a_pool_that_slows_for_six_seconds() {
    let pool = |nodes: &[&str]| {
        let mut h = Hero::with("venomburst", nodes);
        cast_run(&mut h, 5.0, 0.0, 1.0);
        let a = h.w.skills().areas()[0];
        let m = dummy(&mut h, 5.0, 0.0);
        h.run(0.6);
        (a.left > 4.0, h.foe_has(m, "slow"))
    };
    assert_eq!(pool(&[]), (false, false));
    assert_eq!(pool(&["venomburst:b"]), (true, true));
}

#[test]
fn flurry_is_six_bleeding_cuts_and_fang_of_night_loves_the_held() {
    let cuts = |nodes: &[&str], held: bool| {
        let mut h = Hero::with("shadowfang", nodes);
        // No crits, so two runs compare blow for blow.
        let i = h.i();
        h.w.avatars.build[i].derived.crit_chance = -1.0;
        let m = dummy(&mut h, 1.4, 0.0);
        if held {
            give(&mut h, m, "stun", 5.0, 0.0);
        }
        assert!(h.cast_at(1, 1.4, 0.0));
        let v = blows(&mut h, m, 1.2);
        (v.len(), v.iter().sum::<u32>() as f32, h.foe_has(m, "bleed"))
    };
    let (plain, flurry) = (cuts(&[], false), cuts(&["shadowfang:a"], false));
    assert_eq!((plain.0, plain.2), (3, false));
    assert_eq!((flurry.0, flurry.2), (6, true));
    // Six at half are three whole.
    assert!(
        (flurry.1 - plain.1).abs() < plain.1 * 0.2,
        "{plain:?} {flurry:?}"
    );
    let (free, held) = (
        cuts(&["shadowfang:b"], false),
        cuts(&["shadowfang:b"], true),
    );
    assert!(held.1 > free.1 * 1.3, "{free:?} {held:?}");
}

// ---------------------------------------------------------------------------------------------
// Defensive

#[test]
fn a_snare_holds_the_first_foe_alone_and_marks_it() {
    let mut h = Hero::new("snaretrap");
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(1.0);
    let first = dummy(&mut h, 6.0, 0.5);
    let second = dummy(&mut h, 6.0, -1.5);
    h.run(0.2);
    assert!(hurt(&h, first) && !hurt(&h, second));
    assert!(h.foe_has(first, "rooted") && !h.foe_has(second, "rooted"));
    assert!(!h.foe_has(first, "stun"), "it can still strike");
    assert!(close(potency(&h, first, "marked"), 0.3));
    assert!(!marked(&h, second));
    assert!(h.foe_left(first, "rooted") <= 2.0);
}

#[test]
fn noose_line_lays_three_snares_and_venom_snare_poisons() {
    let mut h = Hero::with("snaretrap", &["snaretrap:a"]);
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(0.6);
    let mut across: Vec<f32> = h.w.skills().traps().iter().map(|t| t.z - AT.1).collect();
    across.sort_by(f32::total_cmp);
    assert_eq!(across.len(), 3);
    assert!(
        close(across[0], -2.4) && close(across[1], 0.0) && close(across[2], 2.4),
        "a line across the aim: {across:?}"
    );

    let mut h = Hero::with("snaretrap", &["snaretrap:b"]);
    cast_run(&mut h, 6.0, 0.0, 1.0);
    let m = dummy(&mut h, 6.0, 0.0);
    h.run(0.2);
    assert!(h.foe_has(m, "poison"));
}

#[test]
fn caltrops_drop_at_the_feet_unless_scattered() {
    let lay = |nodes: &[&str]| {
        let mut h = Hero::with("caltrops", nodes);
        cast_run(&mut h, 6.0, 0.0, 0.5);
        let a = h.w.skills().areas()[0];
        (a.x - AT.0, a.z - AT.1)
    };
    assert_eq!(lay(&[]), (0.0, 0.0));
    let (x, z) = lay(&["caltrops:b"]);
    assert!(close(x, 6.0) && close(z, 0.0), "{x} {z}");

    let mut h = Hero::new("caltrops");
    let m = dummy(&mut h, 1.5, 0.0);
    cast_run(&mut h, 6.0, 0.0, 1.0);
    assert!(h.foe_has(m, "vulnerable") && h.foe_has(m, "slow"));
}

// ---------------------------------------------------------------------------------------------
// Mobility

#[test]
fn tumble_moves_the_mark_to_the_foe_it_faces() {
    let mut h = Hero::new("tumble");
    let old = dummy(&mut h, -6.0, 0.0);
    let ahead = dummy(&mut h, 8.0, 1.0);
    mark(&mut h, old);
    cast_run(&mut h, 4.0, 0.0, 0.1);
    assert!(!marked(&h, old) && marked(&h, ahead));
    assert!(close(potency(&h, ahead, "marked"), 0.3));
    assert!(status_of(&h, ahead, "marked").unwrap().left < 8.0);

    // With no Mark out, none is made.
    let mut h = Hero::new("tumble");
    let ahead = dummy(&mut h, 8.0, 0.0);
    cast_run(&mut h, 4.0, 0.0, 0.1);
    assert!(!marked(&h, ahead));
}

#[test]
fn doubleback_fires_one_free_quick_shot_at_the_nearest_as_the_roll_ends() {
    let shot = |nodes: &[&str]| {
        let mut h = Hero::with("tumble", nodes);
        // Rolling east: the nearer foe when it ends is the one ahead.
        let ahead = dummy(&mut h, 8.0, 0.0);
        let behind = dummy(&mut h, -4.0, 0.0);
        h.set(10.0);
        cast_run(&mut h, 4.0, 0.0, 1.0);
        (hurt(&h, ahead), hurt(&h, behind), h.has("nocked"))
    };
    assert_eq!(shot(&[]), (false, false, true));
    // The free shot leaves the nocked one for the next shot.
    assert_eq!(shot(&["tumble:a"]), (true, false, true));
}

#[test]
fn doubling_back_shoots_every_foe_within_six_paces() {
    let mut h = Hero::new("tumble");
    with_aspect(&mut h, "doublingback");
    // The roll ends about 5.5 paces east.
    let near_ones = [
        dummy(&mut h, 9.0, 0.0),
        dummy(&mut h, 5.5, 4.0),
        dummy(&mut h, 1.0, 0.0),
    ];
    let far = dummy(&mut h, -3.0, 0.0);
    cast_run(&mut h, 4.0, 0.0, 1.0);
    assert!(close(rolled(&h).0, 5.5), "{:?}", rolled(&h));
    for m in near_ones {
        assert!(hurt(&h, m), "{m:?}");
    }
    assert!(!hurt(&h, far));
}

#[test]
fn caltrop_roll_leaves_a_trail_that_slows() {
    let trail = |nodes: &[&str]| {
        let mut h = Hero::with("tumble", nodes);
        cast_run(&mut h, 4.0, 0.0, 0.5);
        let patches = h.w.skills().areas().len();
        let m = dummy(&mut h, 2.4, 0.0);
        h.run(0.6);
        (patches > 1, h.foe_has(m, "slow"), hurt(&h, m))
    };
    assert_eq!(trail(&[]), (false, false, false));
    assert_eq!(trail(&["tumble:b"]), (true, true, true));
}

#[test]
fn reel_in_drags_the_hooked_foe_over_but_swings_to_a_boss() {
    let mut h = Hero::with("grapple", &["grapple:a"]);
    let m = post(&mut h, 6.0, 0.0);
    h.set(0.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(h.res() >= 25.0, "it refills as it lands: {}", h.res());
    assert!(near(h.at(), AT, 0.1), "the hero stays");
    assert!(near(h.foe_at(m), AT, 1.6), "{:?}", h.foe_at(m));
    assert!(hurt(&h, m) && h.foe_has(m, "vulnerable"));

    let mut h = Hero::with("grapple", &["grapple:a"]);
    let boss = h.spawn(MonsterRank::Boss, 6.0, 0.0);
    cast_run(&mut h, 6.0, 0.0, 0.6);
    assert!(near(h.at(), h.foe_at(boss), 2.5), "{:?}", h.at());
}

// ---------------------------------------------------------------------------------------------
// Mastery

#[test]
fn fire_arrows_are_fire_and_burn() {
    let rain = |nodes: &[&str]| {
        let mut h = Hero::with("rainofarrows", nodes);
        let m = dummy(&mut h, 6.0, 0.0);
        assert!(h.cast_at(1, 6.0, 0.0));
        let mut elements = Vec::new();
        for _ in 0..30 {
            h.run(0.05);
            elements.extend(
                h.w.events()
                    .iter()
                    .filter(|e| {
                        e.kind == ZoneEventKind::Damage
                            && e.other == m.slot
                            && e.flags & event_flags::DOT == 0
                    })
                    .map(|e| e.a),
            );
        }
        let fire = Element::Fire as u32 as f32;
        assert!(!elements.is_empty());
        (elements.iter().all(|&e| e == fire), h.foe_has(m, "burn"))
    };
    assert_eq!(rain(&[]), (false, false));
    assert_eq!(rain(&["rainofarrows:b"]), (true, true));
}

#[test]
fn a_new_hunters_mark_lifts_the_old() {
    let mut h = Hero::new("huntersmark");
    let first = dummy(&mut h, 6.0, 0.0);
    let second = dummy(&mut h, -6.0, 0.0);
    cast_on(&mut h, first);
    h.run(0.6);
    assert!(marked(&h, first) && !marked(&h, second));
    ready(&mut h, "huntersmark");
    cast_on(&mut h, second);
    h.run(0.6);
    assert!(!marked(&h, first) && marked(&h, second));
}

#[test]
fn the_mark_jumps_to_the_nearest_foe_when_the_quarry_dies() {
    let mut h = Hero::new("huntersmark");
    let quarry = dummy(&mut h, 6.0, 0.0);
    let near_one = dummy(&mut h, 9.0, 0.0);
    let farther = dummy(&mut h, 13.0, 0.0);
    let out = dummy(&mut h, -20.0, 0.0);
    give(&mut h, quarry, "marked", 5.0, 0.45);
    h.run(1.0);
    kill(&mut h, quarry);
    assert!(marked(&h, near_one) && !marked(&h, farther) && !marked(&h, out));
    let s = status_of(&h, near_one, "marked").unwrap();
    assert!(close(s.potency, 0.45) && s.left < 4.1, "{s:?}");
    // On again, and with nobody within ten paces it is gone.
    kill(&mut h, near_one);
    assert!(marked(&h, farther));
    kill(&mut h, farther);
    assert!(!marked(&h, out));
}

#[test]
fn a_mark_does_not_jump_without_hunters_mark() {
    let mut h = Hero::new("snaretrap");
    let a = h.i();
    let mut sheet = h.w.avatars.sheet[a];
    let tree = crate::rpg::tree::build_tree(super::skill_rule_tests::db(), sheet.class_id);
    assert!(
        sheet
            .tree
            .set_by_key(super::skill_rule_tests::db(), &tree, "huntersmark", 0)
    );
    h.w.set_sheet(h.slot(), &sheet);
    let quarry = dummy(&mut h, 6.0, 0.0);
    let beside = dummy(&mut h, 8.0, 0.0);
    mark(&mut h, quarry);
    kill(&mut h, quarry);
    assert!(!marked(&h, beside));
}

#[test]
fn pack_hunt_marks_a_pack_at_half_and_deep_mark_gives_breath_for_its_crits() {
    let mut h = Hero::with("huntersmark", &["huntersmark:a"]);
    let pack = [dummy(&mut h, 6.0, 0.0), dummy(&mut h, 8.0, 1.0)];
    let far = dummy(&mut h, 13.0, 0.0);
    cast_on(&mut h, pack[0]);
    h.run(0.6);
    for m in pack {
        assert!(close(potency(&h, m, "marked"), 0.15));
    }
    assert!(!marked(&h, far));

    let mut h = Hero::with("huntersmark", &["huntersmark:b"]);
    let m = dummy(&mut h, 6.0, 0.0);
    cast_on(&mut h, m);
    h.run(0.6);
    assert!(close(potency(&h, m, "marked"), 0.45));
    h.set(10.0);
    crit_hit(&mut h, m);
    assert!(close(h.res(), 15.0), "{}", h.res());
    let other = dummy(&mut h, -6.0, 0.0);
    crit_hit(&mut h, other);
    assert!(close(h.res(), 15.0), "only the Mark: {}", h.res());
}

#[test]
fn longdraw_spends_all_breath_and_is_a_sure_crit_only_when_steady() {
    let draw = |breath: f32| {
        let mut h = Hero::new("longdraw");
        h.set(breath);
        h.cast_at(1, 8.0, 0.0).then(|| {
            let ctx = h.w.skills.avatars[h.i()].winding.unwrap();
            (ctx.more, ctx.crit >= 1.0, h.res() < 2.0)
        })
    };
    let (more, sure, empty) = draw(100.0).unwrap();
    assert!(close(more, 1.0) && sure && empty, "{more} {sure} {empty}");
    let (more, sure, empty) = draw(50.0).unwrap();
    assert!(close(more, 0.5) && !sure && empty, "{more} {sure} {empty}");
    assert!(draw(19.0).is_none(), "it needs 20");
}

#[test]
fn through_and_through_pierces_all_and_pinning_holds() {
    let line = |nodes: &[&str]| {
        let mut h = Hero::with("longdraw", nodes);
        let foes = [
            dummy(&mut h, 4.0, 0.0),
            dummy(&mut h, 7.0, 0.0),
            dummy(&mut h, 10.0, 0.0),
            dummy(&mut h, 13.0, 0.0),
        ];
        h.set(50.0);
        cast_run(&mut h, 8.0, 0.0, 2.0);
        (
            foes.iter().filter(|&&m| hurt(&h, m)).count(),
            h.foe_has(foes[0], "stun"),
        )
    };
    assert_eq!(line(&[]), (1, false));
    assert_eq!(line(&["longdraw:a"]), (4, false));
    let mut h = Hero::with("longdraw", &["longdraw:b"]);
    let m = dummy(&mut h, 4.0, 0.0);
    h.set(50.0);
    cast_run(&mut h, 4.0, 0.0, 1.2);
    assert!(h.foe_has(m, "rooted"));
    assert!(h.foe_left(m, "rooted") > 1.0);
}

#[test]
fn quarrys_end_pays_the_breath_back_when_longdraw_kills_the_mark() {
    let left = |aspect: bool, quarry: bool| {
        let mut h = Hero::new("longdraw");
        if aspect {
            with_aspect(&mut h, "quarrysend");
        }
        let m = dummy(&mut h, 4.0, 0.0);
        h.w.monsters.life[usize::from(m.slot)].hp = 1.0;
        if quarry {
            mark(&mut h, m);
        }
        h.set(90.0);
        cast_run(&mut h, 4.0, 0.0, 1.2);
        assert!(h.w.monsters.life[usize::from(m.slot)].dead);
        h.res()
    };
    assert!(left(true, true) > 99.0, "{}", left(true, true));
    assert!(left(true, false) < 40.0, "{}", left(true, false));
    assert!(left(false, true) < 40.0, "{}", left(false, true));
}

// ---------------------------------------------------------------------------------------------
// Ultimates

#[test]
fn hawks_eye_is_always_steady_and_its_crits_mark() {
    let mut h = Hero::new("hawkseye");
    let m = dummy(&mut h, 6.0, 0.0);
    crit_hit(&mut h, m);
    assert!(!marked(&h, m), "not without it");
    cast_run(&mut h, 1.0, 0.0, 0.4);
    h.set(0.0);
    assert!(h.before("quickshot").steady, "Steady on no Breath");
    crit_hit(&mut h, m);
    assert!(close(potency(&h, m, "marked"), 0.3));
    h.run(8.0);
    h.set(0.0);
    assert!(!h.before("quickshot").steady && !h.has("hawkeye"));
}

#[test]
fn keen_hits_crits_harder_and_second_breath_pays_each_kill() {
    let crit_mult = |nodes: &[&str]| {
        let mut h = Hero::with("hawkseye", nodes);
        cast_run(&mut h, 1.0, 0.0, 0.4);
        h.w.avatars.build[h.i()].derived.crit_mult
    };
    assert!(close(crit_mult(&["hawkseye:a"]) - crit_mult(&[]), 0.5));

    let paid = |nodes: &[&str], on: bool| {
        let mut h = Hero::with("hawkseye", nodes);
        let m = dummy(&mut h, 6.0, 0.0);
        if on {
            cast_run(&mut h, 1.0, 0.0, 0.4);
        }
        h.set(10.0);
        kill(&mut h, m);
        h.res() - 10.0
    };
    let plain = paid(&[], true);
    assert!(close(paid(&["hawkseye:b"], true) - plain, 25.0));
    assert!(close(paid(&["hawkseye:b"], false), plain), "only while on");
}

#[test]
fn long_night_makes_each_part_two_seconds_longer() {
    let night = |nodes: &[&str]| {
        let mut h = Hero::with("nightfall", nodes);
        let m = dummy(&mut h, 3.0, 0.0);
        assert!(h.cast());
        for _ in 0..20 {
            h.w.tick();
            if hurt(&h, m) {
                break;
            }
        }
        let haste = h.w.avatars.statuses[h.i()]
            .get(status_id("haste"))
            .map_or(0.0, |s| s.dur);
        (h.foe_left(m, "stun"), h.foe_left(m, "vulnerable"), haste)
    };
    let (short, long) = (night(&[]), night(&["nightfall:a"]));
    let scale = {
        let h = Hero::new("nightfall");
        h.w.avatars.build[h.i()].derived.status_duration
    };
    assert!(close(long.0 - short.0, 2.0 * scale), "{short:?} {long:?}");
    assert!(close(long.1 - short.1, 2.0 * scale), "{short:?} {long:?}");
    assert!(close(long.2 - short.2, 2.0), "{short:?} {long:?}");
}

// ---------------------------------------------------------------------------------------------
// Key passives and aspects

/// Whether a cast at `breath` is Steady.
fn steady_at(h: &mut Hero, breath: f32) -> bool {
    h.set(breath);
    h.before("quickshot").steady
}

#[test]
fn precision_and_fletchers_patience_lower_the_steady_line() {
    let line = |key: bool, aspect: bool| {
        let mut h = Hero::new("quickshot");
        if key {
            with_key(&mut h, "precision");
        }
        if aspect {
            with_aspect(&mut h, "fletcher");
        }
        h.run(0.1);
        (1..=100)
            .find(|&v| steady_at(&mut h, v as f32))
            .unwrap_or(0)
    };
    assert_eq!(line(false, false), 80);
    assert_eq!(line(true, false), 70);
    assert_eq!(line(false, true), 60);
    assert_eq!(line(true, true), 60, "the lower of the two, not their sum");
}

#[test]
fn precision_makes_steady_crits_hit_forty_percent_harder() {
    let cast = |key: bool, breath: f32| {
        let mut h = Hero::new("longdraw");
        if key {
            with_key(&mut h, "precision");
        }
        h.set(breath);
        assert!(h.cast_at(1, 8.0, 0.0));
        h.w.skills.avatars[h.i()].winding.unwrap().crit_more
    };
    assert!(close(cast(true, 70.0), 0.4));
    assert!(close(cast(true, 69.0), 0.0));
    assert!(close(cast(false, 100.0), 0.0));

    // And it reaches the blow: the same sure crit, 40% harder.
    let blow = |crit_more: f32| {
        let mut h = Hero::new("quickshot");
        let m = dummy(&mut h, 3.0, 0.0);
        h.w.rng_combat = rb_sim_rng::Pcg32::new(9, 9);
        let a = h.i();
        let mult = h.w.avatars.build[a].derived.crit_mult;
        let before = life(&h, m);
        combat::hero_hit(
            &mut h.w,
            a,
            usize::from(m.slot),
            &combat::HeroHit {
                skill: None,
                element: Element::Physical,
                tags: &[SkillTag::Physical],
                base: 1000.0,
                more: 0.0,
                crit_bonus: 1.0,
                crit_more,
                from_x: AT.0,
                from_z: AT.1,
                params: None,
                triggers: false,
            },
        );
        (before - life(&h, m), mult)
    };
    let (plain, _) = blow(0.0);
    let (harder, _) = blow(0.4);
    assert!(
        (harder / plain - 1.4).abs() < 0.01,
        "{plain} → {harder} of {POST}"
    );
}

#[test]
fn venomous_stacks_to_ten() {
    let top = |key: bool| {
        let mut h = Hero::new("thornshot");
        if key {
            with_key(&mut h, "venomous");
        }
        let m = dummy(&mut h, 6.0, 0.0);
        for _ in 0..14 {
            give(&mut h, m, "poison", 5.0, 1.0);
        }
        status_of(&h, m, "poison").unwrap().stacks
    };
    assert_eq!((top(false), top(true)), (5, 10));
}

#[test]
fn venomous_spreads_every_stack_without_growing_them() {
    let mut h = Hero::new("thornshot");
    with_key(&mut h, "venomous");
    let first = dummy(&mut h, 6.0, 0.0);
    let pack = [
        dummy(&mut h, 8.0, 0.0),
        dummy(&mut h, 6.0, 2.0),
        dummy(&mut h, 4.0, 0.0),
    ];
    let far = dummy(&mut h, 16.0, 0.0);
    for _ in 0..7 {
        give(&mut h, first, "poison", 5.0, 10.0);
    }
    // One of them is poisoned already, and weaker.
    give(&mut h, pack[0], "poison", 5.0, 10.0);
    kill(&mut h, first);
    for m in pack {
        let s = status_of(&h, m, "poison").unwrap();
        assert!(s.stacks == 7 && close(s.potency, 70.0), "{s:?}");
    }
    assert!(!h.foe_has(far, "poison"));
    // Passing it round a pack does not feed it.
    kill(&mut h, pack[0]);
    kill(&mut h, pack[1]);
    let s = status_of(&h, pack[2], "poison").unwrap();
    assert!(s.stacks == 7 && close(s.potency, 70.0), "{s:?}");
}

#[test]
fn night_walker_took_ambusher() {
    for skill in ["tumble", "smokepouch"] {
        let mut h = Hero::new(skill);
        with_key(&mut h, "nightwalker");
        assert!(h.cast());
        assert_eq!(stacks(&h, "ambush"), 3, "{skill}");
    }
}

// ---------------------------------------------------------------------------------------------
// Synergies

#[test]
fn snare_tumble_longdraw_ends_the_quarry_and_the_mark_jumps() {
    let mut h = Hero::new("snaretrap");
    assert!(h.cast_at(1, 7.0, 0.0));
    h.run(1.0);
    let prey = dummy(&mut h, 7.0, 0.0);
    let next = dummy(&mut h, 9.0, 3.0);
    h.run(0.2);
    assert!(marked(&h, prey));
    // Roll aside: Steady, the Mark kept.
    ready(&mut h, "tumble");
    h.set(30.0);
    cast_run(&mut h, 0.0, -4.0, 0.6);
    assert!(h.has("steady") && marked(&h, prey));
    ready(&mut h, "longdraw");
    let i = usize::from(prey.slot);
    h.w.monsters.life[i].hp = 5.0;
    h.set(60.0);
    cast_on(&mut h, prey);
    assert!(h.w.skills.avatars[h.i()].winding.unwrap().crit >= 1.0);
    h.run(1.4);
    assert!(h.w.monsters.life[i].dead && marked(&h, next));
}

#[test]
fn three_thorn_shots_are_paid_out_by_a_venom_burst_on_the_quarry() {
    let mut h = Hero::new("thornshot");
    let prey = dummy(&mut h, 5.0, 0.0);
    for _ in 0..3 {
        ready(&mut h, "thornshot");
        cast_run(&mut h, 5.0, 0.0, 0.7);
    }
    assert_eq!(status_of(&h, prey, "poison").unwrap().stacks, 3);
    mark(&mut h, prey);
    let held = status_of(&h, prey, "poison").unwrap();
    let rest = (held.potency * held.left * 0.5) as u32;
    ready(&mut h, "venomburst");
    assert!(h.cast_at(1, 5.0, 0.0));
    assert_eq!(cashed(&mut h, prey, rest.max(2), 0.9), 1);
}

#[test]
fn smoke_fang_tumble_cuts_while_steady_and_rolls_out() {
    let mut h = Hero::new("smokepouch");
    let m = dummy(&mut h, 1.4, 0.0);
    h.set(5.0);
    assert!(h.cast());
    h.run(0.4);
    assert!(h.res() > 99.0 && h.before("shadowfang").steady);
    assert!(close(
        h.w.monsters.threat[usize::from(m.slot)].get(h.slot()),
        0.0
    ));
    ready(&mut h, "shadowfang");
    cast_run(&mut h, 1.4, 0.0, 0.6);
    assert!(hurt(&h, m));
    ready(&mut h, "tumble");
    cast_run(&mut h, -4.0, 0.0, 0.3);
    assert!(h.has("steady") && h.at().0 < AT.0 - 4.0);
}

// ---------------------------------------------------------------------------------------------
// The tick

/// The new paths in the tick (the jump, the move, the free shots, the trail, the reel, the
/// snare, the cash-in, the spread, the crit and kill hooks) with the forks, keys and aspects
/// that reach them.
#[test]
fn the_striders_forks_and_keys_do_not_allocate() {
    for key in ["precision", "venomous", "nightwalker"] {
        let nodes = [
            "quickshot:b",
            "thornshot:b",
            "venomburst:b",
            "shadowfang:a",
            "snaretrap:a",
            "caltrops:b",
            "tumble:a",
            "grapple:a",
            "rainofarrows:b",
            "huntersmark:b",
            "longdraw:a",
            "hawkseye:b",
        ];
        let mut h = Hero::with("tumble", &nodes);
        with_key(&mut h, key);
        let aspect = match key {
            "precision" => "quarrysend",
            "venomous" => "fletcher",
            _ => "doublingback",
        };
        with_aspect(&mut h, aspect);
        let load = [
            "huntersmark",
            "hawkseye",
            "snaretrap",
            "thornshot",
            "venomburst",
            "tumble",
            "grapple",
            "longdraw",
            "caltrops",
            "rainofarrows",
            "shadowfang",
            "quickshot",
            "smokepouch",
            "nightfall",
        ];
        let mut cast = 0;
        for (n, skill) in load.iter().enumerate() {
            ready(&mut h, skill);
            // A pack about to die of its poison, and one that lasts.
            let mut first = None;
            for k in 0..4 {
                let m = h.foe(2.0 + (n % 2) as f32, -1.5 + k as f32);
                give(&mut h, m, "poison", 4.0, 50.0);
                give(&mut h, m, "marked", 4.0, 0.3);
                h.w.monsters.life[usize::from(m.slot)].hp = 40.0 + 400.0 * (k % 2) as f32;
                // The packs add up over the loads: their blows of one tick would fell the hero.
                h.w.monsters.info[usize::from(m.slot)].atk = 0.0;
                first.get_or_insert(m);
            }
            h.set(100.0);
            h.at_full_life();
            h.w.tick();
            let me = h.slot();
            let command = [ZoneCommand {
                avatar: me,
                kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
                    slot: 1,
                    target: None,
                    point: Some((h.at().0 + 3.0, h.at().1)),
                }),
            }];
            for tick in 0..60 {
                h.at_full_life();
                let info = measure(|| {
                    if tick == 0 {
                        h.w.apply(&command);
                    }
                    h.w.tick();
                });
                assert_eq!(info.count_total, 0, "{key}, {skill}, tick {tick}: {info:?}");
                cast +=
                    h.w.events()
                        .iter()
                        .filter(|e| e.kind == ZoneEventKind::SkillCast && e.actor == me)
                        .count();
            }
        }
        assert!(cast >= load.len(), "{key}: only {cast} casts");
    }
}

#[test]
fn the_longshot_synergy_replays_to_the_same_state() {
    let run = || {
        let mut h = Hero::with("longdraw", &["longdraw:a"]);
        with_key(&mut h, "precision");
        let foes: Vec<_> = (0..6)
            .map(|i| h.spawn(MonsterRank::Normal, 4.0 + i as f32, 0.0))
            .collect();
        for &m in &foes {
            mark(&mut h, m);
        }
        pin(&mut h, &foes);
        status::apply_avatar(&mut h.w, 0, status_id("hawkeye"), 8.0, 0.0, 1);
        h.set(100.0);
        h.cast();
        h.run(3.0);
        h.w.state_hash()
    };
    assert_eq!(run(), run());
}
