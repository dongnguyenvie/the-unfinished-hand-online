//! The Strider's Bramble branch (`docs/specs/mmo.md` §15.14, issue #403) on the shipped content:
//! traps and cords hold Breath back, Venom Wire and Trigger Flask give it back, doses are written
//! by Thorn Shot, cords and Rain of Arrows and popped by Venom Burst, and Dead End lays things
//! again. Every fork of the branch's rows is played once.

use super::skill_rule_tests::{AT, Hero, close, skill_id};
use super::strider_tests::{dummy, ready};
use super::warden_tests::with_key;
use crate::zone::state::MonsterRef;
use crate::zone::systems::skills::CastRequest;
use crate::zone::systems::{laid, tally};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind};

/// Puts `key` in bar slot `slot` (a slot other than the one the hero was built with) and takes
/// its cooldown off.
fn put(h: &mut Hero, slot: u8, key: &str) {
    let i = h.i();
    let mut sheet = h.w.avatars.sheet[i];
    sheet.bar[usize::from(slot)] = Some(skill_id(key));
    h.w.set_sheet(h.slot(), &sheet);
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// Casts bar slot `slot` at foe `m` and runs that tick.
fn cast_foe(h: &mut Hero, slot: u8, m: MonsterRef) {
    let me = h.slot();
    h.w.apply(&[ZoneCommand {
        avatar: me,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot,
            target: Some(m),
            point: None,
        }),
    }]);
    h.w.tick();
}

/// Breath the hero has now.
fn breath(h: &Hero) -> f32 {
    h.res()
}

/// The most Breath the hero has now, less what its laid traps and cords hold back.
fn most(h: &Hero) -> f32 {
    h.w.effective_max_resource(h.slot())
}

/// Doses the hero has on foe `m`.
fn doses(h: &Hero, m: MonsterRef) -> u8 {
    tally::on_monster(&h.w, h.i(), usize::from(m.slot))
}

/// Puts foe `m` at `dx, dz` (a cord is crossed, or a trap stepped on) and gives the marks a look
/// at it for a quarter second, as a walk does. Returns the Breath the hero gained meanwhile.
fn step(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) -> f32 {
    place(h, m, dx, dz);
    let before = breath(h);
    h.run(0.25);
    breath(h) - before
}

/// Puts foe `m` at `dx, dz` from the start point, and nothing more.
fn place(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) {
    let i = usize::from(m.slot);
    (h.w.monsters.pos[i].x, h.w.monsters.pos[i].z) = (AT.0 + dx, AT.1 + dz);
}

/// Runs ticks until `done` holds, and returns the Breath the hero gained in the tick that made it
/// hold.
fn until(h: &mut Hero, seconds: f32, done: impl Fn(&Hero) -> bool) -> f32 {
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        let (was, before) = (done(h), breath(h));
        h.w.tick();
        if !was && done(h) {
            return breath(h) - before;
        }
    }
    panic!("never done");
}

/// Damage the hero dealt to foe `m` in the events of the last tick.
fn damage_to(h: &Hero, m: MonsterRef) -> u32 {
    h.w.events()
        .iter()
        .filter(|e| e.kind == ZoneEventKind::Damage && e.other == m.slot)
        .map(|e| e.value)
        .sum()
}

/// Runs `seconds` and sums the damage the hero dealt to `m` in them.
fn dealt(h: &mut Hero, m: MonsterRef, seconds: f32) -> u32 {
    let mut total = 0;
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        h.w.tick();
        total += damage_to(h, m);
    }
    total
}

/// Gained Breath of a trap or cord giving back: its amount, plus the regen of the time it took.
fn back(gain: f32, amount: f32) -> bool {
    (gain - amount).abs() < 2.5
}

#[test]
fn a_trap_holds_twelve_breath_and_gives_twenty_back_when_sprung() {
    let mut h = Hero::new("snaretrap");
    let full = most(&h);
    h.set(full);
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(1.0);
    assert!(close(most(&h), full - 12.0), "{}", most(&h));
    h.set(0.0);
    let _m = h.foe(6.0, 0.0);
    let gain = until(&mut h, 1.0, |h| h.w.skills().traps().is_empty());
    assert!(back(gain, 20.0), "{gain}");
    assert!(close(most(&h), full));
}

#[test]
fn a_cord_holds_twelve_breath_and_gives_twenty_back_when_its_last_foe_crosses() {
    let mut h = Hero::new("trip_cord");
    let full = most(&h);
    h.set(full);
    let target = dummy(&mut h, 10.0, 0.0);
    cast_foe(&mut h, 1, target);
    h.run(0.8);
    assert!(close(most(&h), full - 12.0), "{}", most(&h));
    h.set(0.0);
    let foes: Vec<_> = (0..4).map(|i| dummy(&mut h, 2.0 + i as f32, 4.0)).collect();
    h.run(0.3);
    for (i, &m) in foes[..3].iter().enumerate() {
        step(&mut h, m, 2.0 + i as f32, -4.0);
    }
    assert_eq!(h.w.placed(h.slot()).count(), 1, "still lying after three");
    let gain = step(&mut h, foes[3], 5.0, -4.0);
    assert_eq!(h.w.placed(h.slot()).count(), 0, "spent after four");
    assert!(gain > 15.0, "{gain}");
    assert!(close(most(&h), full), "{}", most(&h));
}

#[test]
fn venom_wire_gives_breath_back_once_at_its_first_crossing_and_keeps_lying() {
    let mut h = Hero::with("trip_cord", &["trip_cord:a"]);
    let full = most(&h);
    h.set(full);
    let target = dummy(&mut h, 10.0, 0.0);
    cast_foe(&mut h, 1, target);
    h.run(0.8);
    assert!(close(most(&h), full - 12.0));
    h.set(0.0);
    let foes: Vec<_> = (0..7)
        .map(|i| dummy(&mut h, 2.0 + i as f32 * 0.5, 4.0))
        .collect();
    h.run(0.3);
    let first = step(&mut h, foes[0], 2.0, -4.0);
    assert!(first > 15.0, "first crossing gives back: {first}");
    assert!(close(most(&h), full), "the cord no longer holds");
    assert_eq!(h.w.placed(h.slot()).count(), 1, "the cord lies on");
    let second = step(&mut h, foes[1], 2.5, -4.0);
    assert!(second < 10.0, "no second give back: {second}");
    assert_eq!(doses(&h, foes[1]), 2, "two doses a foe");
    assert!(!h.foe_has(foes[1], "stun"), "Venom Wire does not stumble");
}

#[test]
fn at_most_four_traps_lie_at_once_and_hold_forty_eight() {
    let mut h = Hero::new("snaretrap");
    let full = most(&h);
    for k in 0..5 {
        ready(&mut h, "snaretrap");
        assert!(h.cast_at(1, 4.0 + 2.0 * k as f32, 0.0));
        h.run(0.2);
    }
    assert_eq!(h.w.skills().traps().len(), 4);
    assert!(close(most(&h), full - 48.0), "{}", most(&h));
}

#[test]
fn trigger_flask_springs_each_trap_it_touches_and_returns_only_twelve() {
    let mut h = Hero::with("venomburst", &["venomburst:b"]);
    let full = most(&h);
    put(&mut h, 2, "snaretrap");
    assert!(h.cast_at(2, 6.0, 0.0));
    h.run(1.0);
    assert!(close(most(&h), full - 12.0));
    h.set(60.0);
    assert!(h.cast_at(1, 6.0, 0.0), "venom burst cast");
    let gain = until(&mut h, 1.5, |h| h.w.skills().traps().is_empty());
    assert!(
        back(gain, 12.0),
        "the trap gives back the 12 it held: {gain}"
    );
    assert!(close(most(&h), full));
}

#[test]
fn thorn_cord_and_rain_write_doses_that_venom_burst_pops() {
    let mut h = Hero::new("thornshot");
    put(&mut h, 2, "venomburst");
    h.set(100.0);
    let m = dummy(&mut h, 6.0, 0.0);
    for _ in 0..2 {
        ready(&mut h, "thornshot");
        cast_foe(&mut h, 1, m);
        h.run(1.0);
    }
    assert_eq!(doses(&h, m), 2, "Thorn Shot writes one a hit");
    let rained = dummy(&mut h, 6.0, 2.0);
    ready(&mut h, "thornshot");
    cast_foe(&mut h, 1, rained);
    h.run(1.0);
    assert_eq!(doses(&h, rained), 1);
    // Rain of Arrows adds to the foe already dosed, and not to one that has none.
    let bare = dummy(&mut h, 7.0, 3.0);
    ready(&mut h, "rainofarrows");
    assert!(h.cast_at(1, 6.0, 2.0));
    h.run(1.6);
    assert!(
        doses(&h, rained) >= 2,
        "rain added a dose: {}",
        doses(&h, rained)
    );
    assert_eq!(doses(&h, bare), 0, "rain adds to dosed foes only");
    // Venom Burst pops all of them on every foe it hits.
    h.set(100.0);
    assert!(h.cast_at(2, 6.0, 0.0));
    let popped = dealt(&mut h, m, 1.0);
    assert_eq!(doses(&h, m), 0);
    assert_eq!(doses(&h, rained), 0);
    assert!(popped > 0);
}

#[test]
fn a_cord_writes_its_doses_on_the_foe_that_crosses() {
    let mut h = Hero::new("trip_cord");
    let target = dummy(&mut h, 10.0, 0.0);
    cast_foe(&mut h, 1, target);
    h.run(0.8);
    let m = dummy(&mut h, 2.0, 4.0);
    h.run(0.3);
    step(&mut h, m, 2.0, -4.0);
    assert_eq!(doses(&h, m), 1);
    assert!(h.foe_has(m, "stun"), "a plain cord stumbles");
}

#[test]
fn venomous_thorn_shot_writes_no_poison_and_its_doses_land_when_a_foe_steps_in_a_trap() {
    let mut h = Hero::new("thornshot");
    with_key(&mut h, "venomous");
    put(&mut h, 2, "snaretrap");
    let m = dummy(&mut h, 6.0, 0.0);
    cast_foe(&mut h, 1, m);
    h.run(1.0);
    assert!(!h.foe_has(m, "poison"), "no poison status");
    assert_eq!(doses(&h, m), 1);
    assert_eq!(dealt(&mut h, m, 1.0), 0, "the dose waits");
    assert!(h.cast_at(2, 9.0, 0.0));
    h.run(1.0);
    place(&mut h, m, 9.0, 0.0);
    let got = dealt(&mut h, m, 0.5);
    assert_eq!(doses(&h, m), 0, "the trap took it");
    assert!(got > 0, "it lands");
}

#[test]
fn pinning_thorn_takes_cooldown_off_the_traps_when_it_hits_a_held_foe_and_writes_no_dose() {
    let cooldown = |stunned: bool| {
        let mut h = Hero::with("thornshot", &["thornshot:a"]);
        put(&mut h, 2, "snaretrap");
        assert!(h.cast_at(2, 20.0, 0.0));
        h.run(0.2);
        let m = dummy(&mut h, 6.0, 0.0);
        if stunned {
            super::warden_tests::give(&mut h, m, "stun", 3.0, 0.0);
        }
        cast_foe(&mut h, 1, m);
        h.run(1.0);
        let snare = h.w.cooldown_left(h.slot(), skill_id("snaretrap"));
        (snare, doses(&h, m))
    };
    let (plain, d0) = cooldown(false);
    let (held, d1) = cooldown(true);
    assert!(close(plain - held, 0.6), "{plain} {held}");
    assert_eq!((d0, d1), (0, 0), "no dose");
}

#[test]
fn split_thorn_passes_its_dose_to_the_two_nearest_other_foes() {
    let mut h = Hero::with("thornshot", &["thornshot:b"]);
    let m = dummy(&mut h, 6.0, 0.0);
    let near = dummy(&mut h, 6.0, 2.0);
    let nearer = dummy(&mut h, 8.0, 0.0);
    let far = dummy(&mut h, 12.0, 0.0);
    cast_foe(&mut h, 1, m);
    h.run(1.0);
    assert_eq!(doses(&h, m), 0, "not to the one hit");
    assert_eq!(doses(&h, near), 1);
    assert_eq!(doses(&h, nearer), 1);
    assert_eq!(doses(&h, far), 0);
}

#[test]
fn snag_roots_the_first_foe_pulls_those_near_and_the_cord_is_gone() {
    let mut h = Hero::with("trip_cord", &["trip_cord:b"]);
    let target = dummy(&mut h, 10.0, 0.0);
    cast_foe(&mut h, 1, target);
    h.run(0.8);
    let first = dummy(&mut h, 3.0, 4.0);
    let near = dummy(&mut h, 4.0, -3.0);
    h.run(0.3);
    step(&mut h, first, 3.0, -4.0);
    assert!(h.foe_has(first, "rooted"), "rooted for 1.2 s");
    assert_eq!(h.w.placed(h.slot()).count(), 0, "the cord is gone");
    let (fx, fz) = h.foe_at(first);
    let (nx, nz) = h.foe_at(near);
    let d = rb_sim_math::sqrt(rb_sim_math::len2(nx - fx, nz - fz));
    assert!(d < 3.0, "pulled to the first: {d} m apart");
    let late = dummy(&mut h, 4.0, 4.0);
    h.run(0.3);
    step(&mut h, late, 4.0, -4.0);
    assert!(!h.foe_has(late, "rooted"), "no cord, no root");
}

#[test]
fn acid_splash_passes_two_doses_from_a_burst_foe_with_three_to_two_others() {
    let mut h = Hero::with("thornshot", &["venomburst:a"]);
    put(&mut h, 2, "venomburst");
    let m = dummy(&mut h, 6.0, 0.0);
    for _ in 0..3 {
        ready(&mut h, "thornshot");
        cast_foe(&mut h, 1, m);
        h.run(1.0);
    }
    assert_eq!(doses(&h, m), 3);
    let n1 = dummy(&mut h, 6.0, 3.6);
    let n2 = dummy(&mut h, 4.0, -3.0);
    h.set(100.0);
    assert!(h.cast_at(2, 6.0, 0.0));
    h.run(1.0);
    assert_eq!(doses(&h, m), 0);
    assert_eq!((doses(&h, n1), doses(&h, n2)), (2, 2));
}

#[test]
fn venom_rain_writes_a_dose_on_every_foe_inside_and_deals_no_damage() {
    let mut h = Hero::with("rainofarrows", &["rainofarrows:a"]);
    let m = dummy(&mut h, 6.0, 0.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    let dealt_total = dealt(&mut h, m, 1.3);
    assert!(doses(&h, m) >= 1, "a dose a second, dosed or not");
    assert_eq!(dealt_total, 0, "the arrows deal no damage");
}

#[test]
fn trap_shower_falls_on_the_own_trap_not_the_target() {
    let mut h = Hero::with("rainofarrows", &["rainofarrows:b"]);
    put(&mut h, 2, "snaretrap");
    h.set(100.0);
    assert!(h.cast_at(2, 6.0, 0.0));
    h.run(0.8);
    h.set(100.0);
    assert!(h.cast_at(1, -6.0, 0.0));
    h.run(0.6);
    let shown: Vec<(f32, f32, f32)> =
        h.w.skills()
            .areas()
            .iter()
            .map(|a| (a.x - AT.0, a.z - AT.1, a.r))
            .collect();
    let on_trap = shown
        .iter()
        .any(|&(x, z, r)| close(x, 6.0) && close(z, 0.0) && close(r, 2.0));
    assert!(on_trap, "a 2 m circle on the trap: {shown:?}");
}

#[test]
fn overgrown_lays_a_sprung_trap_again_under_the_nearest_unhit_foe() {
    let mut h = Hero::with("snaretrap", &["dead_end:a"]);
    put(&mut h, 2, "dead_end");
    assert!(h.cast_at(2, 0.0, 0.0));
    h.run(0.4);
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(1.0);
    let _hit = h.foe(6.0, 0.5);
    let other = h.foe(9.0, 0.0);
    h.run(0.3);
    let traps = h.w.skills().traps();
    assert_eq!(traps.len(), 1, "laid again");
    assert!(close(traps[0].x, h.foe_at(other).0) && close(traps[0].z, h.foe_at(other).1));
}

#[test]
fn blighted_snare_writes_two_doses_on_foes_near_each_trap_it_springs_and_lays_three_times() {
    let mut h = Hero::with("snaretrap", &["dead_end:b"]);
    put(&mut h, 2, "dead_end");
    assert!(h.cast_at(2, 0.0, 0.0));
    h.run(0.4);
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(1.0);
    let _hit = h.foe(6.0, 0.5);
    let near = h.foe(8.0, 0.0);
    let far = h.foe(11.0, 0.0);
    h.run(0.3);
    assert_eq!(doses(&h, near), 2);
    assert_eq!(doses(&h, far), 0);
    let i = h.i();
    assert_eq!(laid::again_left(&h.w, i), 2, "three laid, one used");
}

#[test]
fn dead_end_lays_a_sprung_trap_again_and_counts_down() {
    let mut h = Hero::new("snaretrap");
    put(&mut h, 2, "dead_end");
    assert!(h.cast_at(2, 0.0, 0.0));
    h.run(0.4);
    assert!(h.cast_at(1, 6.0, 0.0));
    h.run(1.0);
    let _hit = h.foe(6.0, 0.5);
    h.run(0.3);
    assert_eq!(h.w.skills().traps().len(), 1);
    assert_eq!(laid::again_left(&h.w, h.i()), 5);
}
