//! The Emberwright kit (issue #261, `docs/content/classes.md` §4) on the shipped content: each
//! rule its skills, forks, synergies, key passives and aspects add. The Heat rules themselves
//! are in `resource_tests` and `skill_rule_tests`.

use allocation_counter::measure;
use rb_sim_content::combat::TriggerOn;
use rb_sim_content::common::{Element, SkillTag};

use super::skill_rule_tests::{AT, Hero, close, db, skill_id};
use super::warden_tests::{
    barrier, blows, dead, give, hurt, life, post, strike_hero, with_aspect, with_key,
};
use crate::rpg::stats::StatId;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::{MAX_CAST_TAGS, cast_tags};
use crate::zone::systems::skills::fire_triggers;
use crate::zone::systems::{combat, resource};
use crate::zone::world::{ZoneEventKind, event_flags};

/// Casts bar slot 1 toward `dx, dz` and runs `seconds`.
fn cast_run(h: &mut Hero, dx: f32, dz: f32, seconds: f32) {
    assert!(h.cast_at(1, dx, dz), "cast");
    h.run(seconds);
}

fn overheated(h: &Hero) -> bool {
    h.has("overheat")
}

/// Takes the hero into Overheat the way a cast that fills the last points does.
fn overheat(h: &mut Hero) {
    h.set(99.0);
    let a = h.i();
    combat::gain(&mut h.w, a, 5.0, false);
}

/// The ticks, from now, until the hero's cast has come to its hit point.
fn to_hit_point(h: &mut Hero) {
    while h.w.avatars.act[h.i()].cast.is_some_and(|c| !c.struck) {
        h.run(0.05);
    }
}

fn element(h: &Hero, skill: &str) -> Element {
    h.w.avatars.build[h.i()]
        .skill(skill_id(skill))
        .unwrap()
        .element
}

fn total(v: &[u32]) -> f32 {
    v.iter().sum::<u32>() as f32
}

fn move_foe(h: &mut Hero, m: MonsterRef, dx: f32, dz: f32) {
    let i = usize::from(m.slot);
    h.w.monsters.pos[i].x = AT.0 + dx;
    h.w.monsters.pos[i].z = AT.1 + dz;
}

/// Holds monsters where they stand: a test of a shape wants no walking in.
fn pin(h: &mut Hero, foes: &[MonsterRef]) {
    for &m in foes {
        give(h, m, "stun", 30.0, 0.0);
    }
}

// ---------------------------------------------------------------------------------------------
// Basics

#[test]
fn shatter_bursts_only_on_a_chilled_foe() {
    let mut h = Hero::with("frostshard", &["frostshard:a"]);
    let m = post(&mut h, 5.0, 0.0);
    let beside = post(&mut h, 6.0, 1.0);
    pin(&mut h, &[m, beside]);
    cast_run(&mut h, 5.0, 0.0, 1.0);
    assert!(
        hurt(&h, m) && !hurt(&h, beside),
        "the first shard only chills"
    );
    cast_run(&mut h, 5.0, 0.0, 1.0);
    assert!(hurt(&h, beside), "a chilled foe shatters");
}

#[test]
fn kindle_bursts_only_on_a_burning_foe() {
    let mut h = Hero::with("cinderling", &["cinderling:b"]);
    let m = post(&mut h, 5.0, 0.0);
    let beside = post(&mut h, 6.0, 1.0);
    pin(&mut h, &[m, beside]);
    cast_run(&mut h, 5.0, 0.0, 1.0);
    assert!(
        h.foe_has(m, "burn") && !hurt(&h, beside),
        "the first only lights"
    );
    cast_run(&mut h, 5.0, 0.0, 1.0);
    assert!(hurt(&h, beside), "the burning foe burst");
}

#[test]
fn hoarfrost_is_a_short_cone_and_trefoil_a_fan() {
    let mut h = Hero::with("frostshard", &["frostshard:b"]);
    assert!(h.cast_at(1, 5.0, 0.0));
    to_hit_point(&mut h);
    assert_eq!(h.w.skills().shots().len(), 3);
    h.run(0.6);
    assert!(h.w.skills().shots().is_empty(), "it does not fly far");

    let mut h = Hero::with("emberbolt", &["emberbolt:a"]);
    assert!(h.cast_at(1, 5.0, 0.0));
    assert!((h.res() - 15.0).abs() < 1.0e-3, "{}", h.res());
    to_hit_point(&mut h);
    assert_eq!(h.w.skills().shots().len(), 3);
}

// ---------------------------------------------------------------------------------------------
// Ice Lance

#[test]
fn three_ember_bolts_feed_one_lance() {
    let mut h = Hero::new("icelance");
    // Synergy: 45 Heat from three bolts, 30 vented into one lance for 45% more.
    h.set(45.0);
    assert!(h.cast_at(1, 8.0, 0.0));
    assert!(close(h.res(), 15.0), "{}", h.res());
    to_hit_point(&mut h);
    let more = h.w.skills().shots()[0].ctx.more;
    assert!(close(more, 0.45), "{more}");
}

#[test]
fn rime_is_a_beam_that_vents_over_its_ticks() {
    let mut h = Hero::with("icelance", &["icelance:a"]);
    let m = post(&mut h, 6.0, 0.0);
    pin(&mut h, &[m]);
    h.set(40.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert!(close(h.res(), 40.0), "nothing is vented at the cast");
    let mut held = Vec::new();
    let mut hits = 0;
    for _ in 0..20 {
        hits += blows(&mut h, m, 0.05).len();
        if held.last() != Some(&h.res()) {
            held.push(h.res());
        }
    }
    assert!(h.w.skills().shots().is_empty(), "no missile");
    assert_eq!(hits, 4);
    assert!(close(h.res(), 10.0), "30 over the four: {held:?}");
    assert!(held.len() >= 4, "bit by bit: {held:?}");
}

#[test]
fn a_rime_beam_stops_venting_when_the_heat_is_gone() {
    let mut h = Hero::with("icelance", &["icelance:a"]);
    let m = post(&mut h, 6.0, 0.0);
    h.set(12.0);
    assert!(h.cast_at(1, 6.0, 0.0));
    assert_eq!(blows(&mut h, m, 1.0).len(), 4, "it still strikes");
    assert!(close(h.res(), 0.0), "{}", h.res());
}

#[test]
fn quenching_splits_a_lance_that_vents_thirty() {
    let shots = |heat: f32| {
        let mut h = Hero::new("icelance");
        with_aspect(&mut h, "quenching");
        h.set(heat);
        assert!(h.cast_at(1, 8.0, 0.0));
        to_hit_point(&mut h);
        h.w.skills().shots().len()
    };
    assert_eq!((shots(29.0), shots(45.0)), (1, 3));

    // On Rime the beam splits by what it is about to vent.
    let mut h = Hero::with("icelance", &["icelance:a"]);
    with_aspect(&mut h, "quenching");
    let side = post(&mut h, 6.0, 1.9);
    let ahead = post(&mut h, 6.0, 0.0);
    pin(&mut h, &[side, ahead]);
    h.set(45.0);
    cast_run(&mut h, 6.0, 0.0, 1.0);
    assert!(hurt(&h, ahead) && hurt(&h, side), "three heads");
}

// ---------------------------------------------------------------------------------------------
// Chain Lightning

#[test]
fn grounding_stuns_where_the_chain_ends() {
    let mut h = Hero::with("chainlightning", &["chainlightning:b"]);
    let line = [
        post(&mut h, 4.0, 0.0),
        post(&mut h, 8.0, 0.0),
        post(&mut h, 12.0, 0.0),
    ];
    cast_run(&mut h, 4.0, 0.0, 0.8);
    assert!(line.iter().all(|&m| hurt(&h, m)));
    let stunned: Vec<bool> = line.iter().map(|&m| h.foe_has(m, "stun")).collect();
    assert_eq!(stunned, [false, false, true]);
}

// ---------------------------------------------------------------------------------------------
// Frost Ward

#[test]
fn glaze_sends_frost_back_off_the_barrier() {
    let mut h = Hero::with("frostward", &["frostward:a"]);
    // Out of the ring's reach.
    let m = post(&mut h, 10.0, 0.0);
    h.set(100.0);
    cast_run(&mut h, 1.0, 0.0, 0.5);
    assert!(barrier(&h) > 0.0 && !hurt(&h, m));
    let a = h.i();
    let before = life(&h, m);
    combat::damage_avatar(&mut h.w, a, 100, m.slot, Element::Physical, 0);
    assert!(
        close(before - life(&h, m), 60.0),
        "{}",
        before - life(&h, m)
    );
    assert!(h.foe_has(m, "chill"));
    let frost = h.w.events().iter().any(|e| {
        e.kind == ZoneEventKind::Damage && e.other == m.slot && e.a == Element::Frost as u32 as f32
    });
    assert!(frost, "it comes back as frost");
}

#[test]
fn cold_snap_reaches_farther_and_raises_no_barrier() {
    let reach = |nodes: &[&str]| {
        let mut h = Hero::with("frostward", nodes);
        let m = post(&mut h, 5.2, 0.0);
        pin(&mut h, &[m]);
        h.set(100.0);
        cast_run(&mut h, 1.0, 0.0, 0.5);
        (hurt(&h, m), barrier(&h) > 0.0, h.res())
    };
    assert_eq!(reach(&[]), (false, true, 0.0));
    assert_eq!(reach(&["frostward:b"]), (true, false, 0.0));
}

#[test]
fn glaciers_heart_keeps_the_barrier_until_it_breaks() {
    let lasts = |aspect: bool| {
        let mut h = Hero::new("frostward");
        if aspect {
            with_aspect(&mut h, "glacier");
        }
        h.set(100.0);
        cast_run(&mut h, 1.0, 0.0, 30.0);
        h
    };
    assert!(close(barrier(&lasts(false)), 0.0));
    let mut h = lasts(true);
    assert!(barrier(&h) > 0.0);
    strike_hero(&mut h, 1_000_000);
    assert!(close(barrier(&h), 0.0) && !h.has("warded"));
}

// ---------------------------------------------------------------------------------------------
// Flame Wreath, Ember Step

#[test]
fn updraft_hastes_only_while_overheated() {
    let mut h = Hero::with("flamewreath", &["flamewreath:b"]);
    let speed = |h: &Hero| {
        let d = &h.w.avatars.build[h.i()].derived;
        (d.move_speed, d.attack_speed)
    };
    h.run(0.1);
    let calm = speed(&h);
    h.set(90.0);
    cast_run(&mut h, 1.0, 0.0, 0.2);
    assert!(overheated(&h));
    let hot = speed(&h);
    assert!(close(hot.0, calm.0 + 0.3), "{calm:?} → {hot:?}");
    assert!(close(hot.1, calm.1 + 0.15), "{calm:?} → {hot:?}");
    h.run(5.0);
    assert!(!overheated(&h));
    assert!(close(speed(&h).0, calm.0));
}

#[test]
fn flashpoint_stuns_where_the_step_lands() {
    let stuns = |nodes: &[&str]| {
        let mut h = Hero::with("emberstep", nodes);
        let m = post(&mut h, 5.0, 0.0);
        cast_run(&mut h, 5.0, 0.0, 0.4);
        (hurt(&h, m), h.foe_has(m, "stun"))
    };
    assert_eq!(stuns(&[]), (true, false));
    assert_eq!(stuns(&["emberstep:b"]), (true, true));
}

// ---------------------------------------------------------------------------------------------
// Vent

#[test]
fn vent_grows_two_percent_a_point() {
    let blow = |heat: f32| {
        let mut h = Hero::new("vent");
        let m = post(&mut h, 2.0, 0.0);
        h.set(heat);
        assert!(h.cast_at(1, 2.0, 0.0));
        let dealt = total(&blows(&mut h, m, 0.6));
        assert!(close(h.res(), 0.0), "all of it");
        dealt
    };
    // The same seed rolls the same blow: 100 Heat triples it.
    let ratio = blow(100.0) / blow(0.0);
    assert!((ratio - 3.0).abs() < 0.2, "{ratio}");
}

#[test]
fn frost_vent_converts_and_freezes_from_eighty() {
    let freezes = |nodes: &[&str], heat: f32| {
        let mut h = Hero::with("vent", nodes);
        let m = post(&mut h, 2.0, 0.0);
        h.set(heat);
        cast_run(&mut h, 2.0, 0.0, 0.5);
        h.foe_has(m, "freeze")
    };
    assert!(freezes(&["vent:a"], 80.0));
    assert!(!freezes(&["vent:a"], 79.0));
    assert!(!freezes(&[], 100.0), "fire does not freeze");

    let mut h = Hero::with("vent", &["vent:a"]);
    assert_eq!(element(&h, "vent"), Element::Frost);
    assert_eq!(element(&Hero::new("vent"), "vent"), Element::Fire);
    let def = db().skills.get(skill_id("vent").index()).unwrap();
    let mut buf = [SkillTag::Basic; MAX_CAST_TAGS];
    let tags = cast_tags(def, Element::Frost, &mut buf);
    assert!(tags.contains(&SkillTag::Frost) && !tags.contains(&SkillTag::Fire));
    assert_eq!(tags.len(), def.tags.len());

    // Its hits say frost.
    let m = post(&mut h, 2.0, 0.0);
    h.set(10.0);
    assert!(h.cast_at(1, 2.0, 0.0));
    let mut seen = Vec::new();
    for _ in 0..10 {
        h.run(0.05);
        seen.extend(
            h.w.events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Damage && e.other == m.slot)
                .map(|e| e.a),
        );
    }
    assert_eq!(seen, [Element::Frost as u32 as f32]);
}

#[test]
fn chimney_is_a_column_toward_the_aim() {
    let mut h = Hero::with("vent", &["vent:b"]);
    let ahead = post(&mut h, 5.6, 0.0);
    let far = post(&mut h, 8.0, 0.0);
    let aside = post(&mut h, 0.0, 3.0);
    let behind = post(&mut h, -3.0, 0.0);
    pin(&mut h, &[ahead, far, aside, behind]);
    h.set(50.0);
    cast_run(&mut h, 6.0, 0.0, 0.5);
    let hit: Vec<bool> = [ahead, far, aside, behind]
        .iter()
        .map(|&m| hurt(&h, m))
        .collect();
    assert_eq!(hit, [true, false, false, false]);
}

#[test]
fn vent_ends_an_overheat() {
    let mut h = Hero::new("vent");
    overheat(&mut h);
    assert!(overheated(&h));
    cast_run(&mut h, 1.0, 0.0, 0.5);
    assert!(!overheated(&h) && close(h.res(), 0.0));
}

#[test]
fn the_wreath_carries_an_overheat_to_vent() {
    // Synergy: the wreath makes Overheat safe, Inkfall falls twice in it, Vent ends it.
    let mut h = Hero::new("flamewreath");
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[2] = Some(skill_id("inkfall"));
    sheet.bar[3] = Some(skill_id("vent"));
    h.w.set_sheet(h.slot(), &sheet);
    h.set(85.0);
    cast_run(&mut h, 1.0, 0.0, 0.5);
    assert!(overheated(&h));
    h.at_full_life();
    assert!(h.cast_at(2, 4.0, 0.0));
    assert!(close(h.hp(), h.max_hp()), "no self-burn under the wreath");
    let blasts = h.run(2.0);
    assert!(blasts >= 2, "Inkfall fell twice: {blasts}");
    assert!(overheated(&h));
    assert!(h.cast_at(3, 4.0, 0.0));
    h.run(0.5);
    assert!(!overheated(&h) && close(h.res(), 0.0));
}

// ---------------------------------------------------------------------------------------------
// Ultimates

#[test]
fn the_eye_of_the_storm_hits_harder() {
    let ratio = |nodes: &[&str]| {
        let mut h = Hero::with("firestorm", nodes);
        let inner = post(&mut h, 1.5, 0.0);
        let outer = post(&mut h, -5.5, 0.0);
        pin(&mut h, &[inner, outer]);
        assert!(h.cast_at(1, 1.0, 0.0));
        let (mut a, mut b) = (0, 0);
        for _ in 0..200 {
            h.run(0.05);
            for e in h.w.events() {
                if e.kind == ZoneEventKind::Damage && e.flags & event_flags::DOT == 0 {
                    a += u32::from(e.other == inner.slot) * e.value;
                    b += u32::from(e.other == outer.slot) * e.value;
                }
            }
        }
        a as f32 / b as f32
    };
    let (plain, eye) = (ratio(&[]), ratio(&["firestorm:b"]));
    assert!(eye > plain * 1.2, "{plain} → {eye}");
}

#[test]
fn glacial_shell_counts_the_frozen_up_to_five() {
    let shell = |foes: u32| {
        let mut h = Hero::with("deepfreeze", &["deepfreeze:a"]);
        for i in 0..foes {
            post(&mut h, 3.0, i as f32 - 3.0);
        }
        cast_run(&mut h, 1.0, 0.0, 0.5);
        barrier(&h) / (h.max_hp() * h.w.avatars.build[h.i()].derived.barrier_gen)
    };
    assert!(close(shell(0), 0.0));
    assert!(close(shell(3), 0.24), "{}", shell(3));
    assert!(close(shell(7), 0.4), "{}", shell(7));
}

#[test]
fn the_storm_is_called_down_on_foes() {
    let mut h = Hero::new("stormcall");
    let m = post(&mut h, 7.0, 0.0);
    pin(&mut h, &[m]);
    assert!(h.cast_at(1, 7.0, 0.0));
    assert_eq!(blows(&mut h, m, 3.0).len(), 10, "every bolt finds it");
}

#[test]
fn a_bolt_follows_its_foe_and_takes_another_when_it_falls() {
    let mut h = Hero::new("stormcall");
    let walker = post(&mut h, 3.0, 0.0);
    pin(&mut h, &[walker]);
    assert!(h.cast_at(1, 3.0, 0.0));
    move_foe(&mut h, walker, 0.0, 7.0);
    assert_eq!(blows(&mut h, walker, 3.0).len(), 10);

    let mut h = Hero::new("stormcall");
    let first = post(&mut h, 2.0, 0.0);
    let second = post(&mut h, -6.0, 0.0);
    pin(&mut h, &[first, second]);
    assert!(h.cast_at(1, 2.0, 0.0));
    let a = h.slot();
    combat::damage_monster(
        &mut h.w,
        usize::from(first.slot),
        2_000_000,
        Some(a),
        Element::Storm,
        0,
    );
    assert!(dead(&h, first));
    assert_eq!(blows(&mut h, second, 3.0).len(), 10);
}

#[test]
fn every_twenty_heat_calls_one_more_bolt() {
    let bolts = |heat: f32| {
        let mut h = Hero::new("stormcall");
        h.set(heat);
        assert!(h.cast_at(1, 3.0, 0.0));
        assert!(close(h.res(), heat), "storm leaves Heat alone");
        h.run(3.5)
    };
    assert_eq!(bolts(19.0), 10);
    assert_eq!(bolts(40.0), 12);
    assert_eq!(bolts(99.0), 14);
}

#[test]
fn static_charge_vents_with_each_bolt() {
    let mut h = Hero::with("stormcall", &["stormcall:b"]);
    h.set(60.0);
    assert!(h.cast_at(1, 3.0, 0.0));
    // Bolts land from 0.8 s in (cast, then 0.3 s and one each 0.18 s).
    let landed = h.run(1.2);
    assert!(landed >= 3, "{landed}");
    assert!(
        close(h.res(), 60.0 - 4.0 * landed as f32),
        "{} {landed}",
        h.res()
    );

    let mut h = Hero::with("stormcall", &["stormcall:b"]);
    overheat(&mut h);
    cast_run(&mut h, 3.0, 0.0, 1.5);
    assert!(!overheated(&h), "a vent ends the Overheat");
}

// ---------------------------------------------------------------------------------------------
// Key passives

#[test]
fn conflagration_stretches_overheat_and_halves_its_burn() {
    let run = |key: bool| {
        let mut h = Hero::new("spark");
        if key {
            with_key(&mut h, "conflagration");
        }
        overheat(&mut h);
        h.run(0.1);
        let fire = h.w.avatars.build[h.i()].totals.more_of(StatId::DmgFire);
        h.at_full_life();
        assert!(h.cast_at(1, 4.0, 0.0));
        let burnt = (h.max_hp() - h.hp()) / h.max_hp();
        h.run(4.4);
        (fire, burnt, overheated(&h))
    };
    let (fire, burnt, still) = run(false);
    assert!(
        close(fire, 1.3) && (burnt - 0.03).abs() < 0.003 && !still,
        "{fire} {burnt}"
    );
    let (fire, burnt, still) = run(true);
    assert!(close(fire, 1.3 * 1.25), "{fire}");
    assert!((burnt - 0.015).abs() < 0.003, "{burnt}");
    assert!(still, "six seconds");
}

#[test]
fn permafrost_freezes_on_a_vent_of_forty() {
    let freezes = |heat: f32| {
        // Searing: a Cauterize with a blow of its own, venting all it holds.
        let mut h = Hero::with("mend", &["mend:a"]);
        with_key(&mut h, "shatter");
        let m = post(&mut h, 2.0, 0.0);
        h.set(heat);
        cast_run(&mut h, 2.0, 0.0, 0.5);
        let more = h.w.avatars.build[h.i()].totals.more_of(StatId::DmgVsFrozen);
        assert!(close(more, 1.25));
        h.foe_has(m, "freeze")
    };
    assert!(freezes(40.0));
    assert!(!freezes(39.0));
}

#[test]
fn frozen_damage_counts_only_the_frozen() {
    let dealt = |status: &str| {
        let mut h = Hero::new("vent");
        with_key(&mut h, "shatter");
        let m = post(&mut h, 2.0, 0.0);
        give(&mut h, m, status, 10.0, 0.0);
        h.set(0.0);
        assert!(h.cast_at(1, 2.0, 0.0));
        total(&blows(&mut h, m, 0.6))
    };
    let ratio = dealt("freeze") / dealt("stun");
    assert!((ratio - 1.25).abs() < 0.1, "{ratio}");
}

#[test]
fn living_storm_crits_more_when_hot_and_vents_on_a_storm_crit() {
    let mut h = Hero::new("spark");
    h.set(50.0);
    let plain = h.before("spark").crit;
    with_key(&mut h, "livingstorm");
    h.set(50.0);
    let living = h.before("spark").crit;
    assert!(
        close(plain, 0.075) && close(living, 0.175),
        "{plain} {living}"
    );
    assert!(close(h.before("emberbolt").crit, 0.0), "storm only");

    let a = h.i();
    let crit = |h: &mut Hero, tag| {
        fire_triggers(&mut h.w, a, TriggerOn::Crit, None, &[tag], None);
    };
    crit(&mut h, SkillTag::Fire);
    assert!(close(h.res(), 50.0));
    crit(&mut h, SkillTag::Storm);
    assert!(close(h.res(), 47.0), "{}", h.res());

    overheat(&mut h);
    crit(&mut h, SkillTag::Storm);
    assert!(!overheated(&h) && close(h.res(), 97.0), "{}", h.res());
}

#[test]
fn overflow_vents_half_the_heat_as_a_nova_and_never_overheats() {
    let mut h = Hero::new("cinderling");
    with_key(&mut h, "overflow");
    // Behind the hero: only a nova reaches it.
    let m = post(&mut h, -3.0, 0.0);
    h.set(95.0);
    cast_run(&mut h, 8.0, 0.0, 0.1);
    assert!(close(h.res(), 50.0), "{}", h.res());
    assert!(!overheated(&h) && hurt(&h, m));

    // Firestorm cannot make it Overheat either.
    let mut h = Hero::new("firestorm");
    with_key(&mut h, "overflow");
    h.set(20.0);
    cast_run(&mut h, 1.0, 0.0, 0.2);
    assert!(!overheated(&h) && h.res() < 21.0, "{}", h.res());
}

#[test]
fn kiln_heart_opens_an_overheat_with_a_nova() {
    let opens = |skill: &str, aspect: bool| {
        let mut h = Hero::new(skill);
        if aspect {
            with_aspect(&mut h, "kilnheart");
        }
        // Behind the hero, past every bolt it aims ahead; Firestorm's first tick is later.
        let m = post(&mut h, -3.5, 0.0);
        h.set(95.0);
        assert!(h.cast_at(1, 8.0, 0.0));
        (hurt(&h, m), overheated(&h))
    };
    assert_eq!(opens("cinderling", false), (false, true));
    assert_eq!(opens("cinderling", true), (true, true));
    assert_eq!(opens("firestorm", true), (true, true));
}

// ---------------------------------------------------------------------------------------------
// The cut skills

#[test]
fn rime_lance_and_blizzard_are_gone() {
    for key in ["glaciate", "blizzard"] {
        assert!(db().skills.find(key).is_none(), "{key}");
    }
    let class = db().skills.get(skill_id("vent").index()).unwrap().class;
    let own = db().skills.rows().iter().filter(|s| s.class == class);
    assert_eq!(own.count(), 17);
    assert!(db().statuses.find("overflow").is_none());
}

// ---------------------------------------------------------------------------------------------
// No allocation

#[test]
fn the_new_rules_do_not_allocate() {
    for (skill, nodes) in [
        ("icelance", "icelance:a"),
        ("vent", "vent:b"),
        ("stormcall", "stormcall:b"),
        ("chainlightning", "chainlightning:b"),
        ("frostshard", "frostshard:a"),
        ("deepfreeze", "deepfreeze:a"),
        ("firestorm", "firestorm:b"),
    ] {
        let mut h = Hero::with(skill, &[nodes]);
        with_key(&mut h, "livingstorm");
        for i in 0..6 {
            post(&mut h, 3.0 + i as f32, 0.3 * i as f32);
        }
        h.run(1.0);
        h.set(100.0);
        let a = h.i();
        let info = measure(|| {
            let _ = h.cast_at(1, 5.0, 0.0);
            for _ in 0..60 {
                let l = &mut h.w.avatars.life[a];
                l.hp = l.max_hp;
                h.w.tick();
            }
            resource::vent(&mut h.w, a, 1.0);
        });
        assert_eq!(info.count_total, 0, "{skill}");
    }
}
