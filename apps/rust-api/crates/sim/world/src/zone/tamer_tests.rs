//! The Tamer kit (issue #263, `docs/content/classes.md` §7) on the shipped content: each rule
//! its skills, forks and key passives add. Rapport's regen, hit rule and spending are in
//! `resource_tests`; the companion items' perks are in `variety_tests`.

use allocation_counter::measure;
use rb_sim_content::ids::PetId;

use super::skill_rule_tests::{Hero, close, db, near};
use super::strider_tests::{cast_on, dummy, potency, ready, status_of};
use super::warden_tests::{POST, give, life, with_key};
use crate::rpg::stats::StatId;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::MonsterSet;
use crate::zone::systems::pets::{self, DraftSource, PetTarget, Pets};
use crate::zone::systems::skills::CastRequest;
use crate::zone::systems::{combat, resource};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

/// Asserts that `a` is `b`.
#[track_caller]
fn eq(a: f32, b: f32) {
    assert!(close(a, b), "{a} is not {b}");
}

/// Asserts that `a` is within `by` of `b`.
#[track_caller]
fn about(a: f32, b: f32, by: f32) {
    assert!((a - b).abs() <= by, "{a} is not within {by} of {b}");
}

fn kind(key: &str) -> PetId {
    PetId(db().pets.find(key).unwrap() as u16)
}

/// A hero with `skill` ready and the companions `keys` out.
fn tamer(skill: &str, nodes: &[&str], keys: &[&str]) -> Hero {
    let mut h = Hero::with(skill, nodes);
    summon(&mut h, keys);
    h
}

fn summon(h: &mut Hero, keys: &[&str]) {
    let a = h.i();
    for key in keys {
        pets::summon(&mut h.w, a, kind(key), 1);
    }
    h.w.tick();
}

/// The pool slot of the companion in roster entry `i`.
fn pet_slot(h: &Hero, i: usize) -> usize {
    Pets::slot_of(h.i(), i)
}

/// Puts the companion in entry `i` beside monster `m` and keeps it from attacking by itself.
fn park(h: &mut Hero, i: usize, m: MonsterRef) {
    let (x, z) = h.foe_at(m);
    let p = pet_slot(h, i);
    let pet = &mut h.w.pets.list[p];
    assert!(pet.live(), "entry {i}");
    pet.x = x - 0.9;
    pet.z = z + 0.3 * i as f32;
    pet.cd = 1000.0;
    pet.action = false;
}

/// Keeps the first `n` companions from attacking, so they earn no Rapport.
fn still(h: &mut Hero, n: usize) {
    for i in 0..n {
        let p = pet_slot(h, i);
        h.w.pets.list[p].cd = 1000.0;
        h.w.pets.list[p].action = false;
    }
}

/// One blow of every companion in reach of `m`, for `coef` of a hit; how many struck.
fn pack_hits(h: &mut Hero, m: MonsterRef, coef: f32) -> u32 {
    let mut set = MonsterSet::EMPTY;
    set.insert(usize::from(m.slot));
    let a = h.i();
    pets::pet_strike(&mut h.w, a, &set, usize::from(m.slot), coef)
}

/// The hero's own blow of 10 on `m`.
fn own_hit(h: &mut Hero, m: MonsterRef) {
    let a = h.i();
    let hit = combat::HeroHit {
        skill: None,
        element: rb_sim_content::common::Element::Physical,
        tags: &[],
        base: 10.0,
        more: 0.0,
        crit_bonus: 0.0,
        crit_more: 0.0,
        from_x: h.at().0,
        from_z: h.at().1,
        params: None,
        triggers: false,
    };
    combat::hero_hit(&mut h.w, a, usize::from(m.slot), &hit);
}

/// Direct blows on `m` in this tick's events.
fn blows_now(h: &Hero, m: MonsterRef) -> usize {
    h.w.events()
        .iter()
        .filter(|e| {
            e.kind == ZoneEventKind::Damage
                && e.other == m.slot
                && e.flags & event_flags::TO_MONSTER != 0
                && e.flags & event_flags::DOT == 0
        })
        .count()
}

fn point(h: &mut Hero, m: MonsterRef) {
    let a = h.i();
    pets::point(&mut h.w, a, usize::from(m.slot), 3.0);
}

fn pointed(h: &Hero, m: MonsterRef) -> bool {
    pets::pointed(&h.w, h.i(), usize::from(m.slot))
}

#[test]
fn lash_points_its_first_foe_and_the_pack_turns_to_it() {
    let mut h = tamer("lash", &[], &["blotmastiff"]);
    let near_one = dummy(&mut h, 1.5, 1.5);
    let lashed = dummy(&mut h, 3.0, 0.0);
    cast_on(&mut h, lashed);
    h.run(0.6);
    assert!(pointed(&h, lashed) && !pointed(&h, near_one));
    assert!(h.foe_has(lashed, "pointed"));
    let p = pet_slot(&h, 0);
    assert_eq!(h.w.pets.list[p].target, PetTarget::Monster(lashed));
    // Pointing another foe takes the status off the first.
    point(&mut h, near_one);
    assert!(h.foe_has(near_one, "pointed") && !h.foe_has(lashed, "pointed"));
    h.run(3.2);
    assert!(!pointed(&h, near_one));
}

#[test]
fn companions_hit_a_pointed_foe_a_fifth_harder_for_one_more_rapport() {
    // Two heroes of one seed: the same rolls, one foe Pointed.
    let blow = |on: bool| {
        let mut h = tamer("lash", &[], &["blotmastiff"]);
        let m = dummy(&mut h, 2.0, 0.0);
        park(&mut h, 0, m);
        if on {
            point(&mut h, m);
        }
        h.set(40.0);
        let hp = life(&h, m);
        assert_eq!(pack_hits(&mut h, m, 4.0), 1);
        (hp - life(&h, m), h.res() - 40.0)
    };
    let (plain, plain_gain) = blow(false);
    let (on, on_gain) = blow(true);
    assert!((on / plain - 1.2).abs() < 0.03, "{on} / {plain}");
    eq(plain_gain, 2.0);
    eq(on_gain, 3.0);
}

#[test]
fn sic_costs_rapport_and_frenzy_grows_with_the_pack() {
    // 0.35 haste (#266); Frenzy adds 0.2 for each of the two companions.
    for (nodes, haste) in [(&[][..], 0.35), (&["sic:a"][..], 0.75)] {
        let mut h = tamer("sic", nodes, &["blotmastiff", "quillfinch"]);
        let m = dummy(&mut h, 5.0, 0.0);
        ready(&mut h, "sic");
        h.set(50.0);
        still(&mut h, 2);
        cast_on(&mut h, m);
        h.run(0.5);
        about(h.res(), 30.0, 1.5);
        let rush = h.w.pets.owners[h.i()].rush;
        eq(rush.haste, haste);
        assert!(rush.left > 3.0 && rush.slow == 0.0);
    }
}

#[test]
fn hamstring_makes_their_hits_slow_while_sic_lasts() {
    let mut h = tamer("sic", &["sic:b"], &["blotmastiff"]);
    let m = dummy(&mut h, 5.0, 0.0);
    ready(&mut h, "sic");
    h.set(50.0);
    cast_on(&mut h, m);
    h.run(0.5);
    park(&mut h, 0, m);
    pack_hits(&mut h, m, 1.0);
    eq(potency(&h, m, "slow"), 0.3);
}

#[test]
fn pack_leader_keeps_a_third_companion_out() {
    // Pack Leader no longer cheapens spenders; its place is the third companion slot. The shared
    // bar it adds is in `pack_tests`.
    let mut h = tamer("sic", &[], &["blotmastiff", "quillfinch"]);
    with_key(&mut h, "pack_leader");
    h.w.tick();
    summon(&mut h, &["hatchbeetle"]);
    h.w.tick();
    let live =
        h.w.pets
            .list
            .iter()
            .filter(|p| p.live() && p.owner == h.slot())
            .count();
    assert_eq!(live, 3);
}

#[test]
fn pounce_needs_a_foe_and_a_companion_and_the_mastiff_knocks_it_down() {
    let mut h = Hero::new("pounce");
    let m = dummy(&mut h, 6.0, 0.0);
    h.set(50.0);
    cast_on(&mut h, m);
    h.run(0.6);
    assert!(h.res() >= 50.0, "no companion: nothing is spent");
    assert_eq!(life(&h, m), POST);

    summon(&mut h, &["blotmastiff"]);
    ready(&mut h, "pounce");
    h.set(50.0);
    let slot = h.slot();
    h.w.apply(&[ZoneCommand {
        avatar: slot,
        kind: ZoneCommandKind::Cast(CastRequest {
            slot: 1,
            target: None,
            point: Some((h.at().0 - 6.0, h.at().1)),
        }),
    }]);
    h.run(0.4);
    assert!(h.res() >= 50.0, "no foe: nothing is spent");

    ready(&mut h, "pounce");
    h.set(50.0);
    let start = h.at();
    cast_on(&mut h, m);
    h.run(0.4);
    about(h.res(), 25.0, 3.0);
    assert!(life(&h, m) < POST);
    assert!(h.foe_has(m, "stun"));
    let pet = h.w.pets.list[pet_slot(&h, 0)];
    let (x, z) = h.foe_at(m);
    assert!(near((pet.x, pet.z), (x, z), 2.5), "it leapt on the foe");
    assert!((h.at().0 - start.0).abs() < 0.1, "the caster stays");
}

#[test]
fn pile_on_strengthens_each_leap_and_leap_with_them_brings_the_caster() {
    let dealt = |nodes: &[&str]| {
        let mut h = tamer("pounce", nodes, &["blotmastiff", "quillfinch"]);
        let m = dummy(&mut h, 6.0, 0.0);
        ready(&mut h, "pounce");
        h.set(50.0);
        cast_on(&mut h, m);
        h.run(0.35);
        let dealt = POST - life(&h, m);
        h.run(0.5);
        (dealt, (h.foe_at(m).0 - h.at().0).abs())
    };
    let (plain, gap) = dealt(&[]);
    let (piled, _) = dealt(&["pounce:a"]);
    assert!(piled > plain * 1.15, "{piled} > {plain}");
    let (_, beside) = dealt(&["pounce:b"]);
    assert!(gap > 5.0 && beside < 2.5, "{gap}, {beside}");
}

#[test]
fn whipcrack_brings_in_every_companion_in_reach() {
    let mut h = tamer("whipcrack", &[], &[]);
    // Without its main branch, whose one companion would leave nothing to count.
    let a = h.i();
    h.w.avatars.sheet[a].branches.main = None;
    h.w.avatars.dirty[a] = true;
    h.w.tick();
    summon(&mut h, &["blotmastiff", "quillfinch"]);
    let m = dummy(&mut h, 2.2, 0.0);
    park(&mut h, 0, m);
    park(&mut h, 1, m);
    ready(&mut h, "whipcrack");
    h.set(50.0);
    cast_on(&mut h, m);
    let mut blows = 0;
    for _ in 0..12 {
        h.run(0.05);
        blows += blows_now(&h, m);
    }
    assert_eq!(blows, 3, "the crack and both companions");
}

#[test]
fn bound_lands_the_pack_with_the_caster() {
    for fork in [None, Some("bound:a"), Some("bound:b")] {
        let nodes: Vec<&str> = fork.into_iter().collect();
        let mut h = tamer("bound", &nodes, &["blotmastiff", "quillfinch"]);
        for i in 0..2 {
            let p = pet_slot(&h, i);
            h.w.pets.list[p].x -= 7.0;
        }
        let m = dummy(&mut h, 7.0, 1.0);
        ready(&mut h, "bound");
        assert!(h.cast_at(1, 6.0, 0.0));
        h.run(0.8);
        assert!(life(&h, m) < POST, "{fork:?}: the landing hits");
        for i in 0..2 {
            let pet = h.w.pets.list[pet_slot(&h, i)];
            assert!(near((pet.x, pet.z), h.at(), 4.0), "{fork:?}: entry {i}");
        }
        match fork {
            Some("bound:a") => assert!(h.foe_has(m, "stun")),
            Some(_) => eq(potency(&h, m, "slow"), 0.3),
            None => assert!(!h.foe_has(m, "slow")),
        }
    }
}

#[test]
fn bonded_hand_answers_a_shared_hit_with_a_tandem_strike() {
    let mut h = tamer("lash", &[], &["blotmastiff"]);
    with_key(&mut h, "bonded_hand");
    h.w.tick();
    assert!(h.w.avatars.build[h.i()].totals.add_of(StatId::Tandem) > 0.0);
    let m = dummy(&mut h, 2.0, 0.0);
    park(&mut h, 0, m);
    give(&mut h, m, "stun", 30.0, 0.0);
    let count = |h: &mut Hero, act: &dyn Fn(&mut Hero)| {
        let before = blows_now(h, m);
        act(h);
        blows_now(h, m) - before
    };
    h.run(0.05);
    // The owner alone, twice: no strike.
    assert_eq!(count(&mut h, &|h| own_hit(h, m)), 1);
    assert_eq!(count(&mut h, &|h| own_hit(h, m)), 1);
    // The companion joins: its blow and the Tandem strike, which spends both marks.
    assert_eq!(
        count(&mut h, &|h| {
            pack_hits(h, m, 1.0);
        }),
        2
    );
    assert_eq!(
        count(&mut h, &|h| {
            pack_hits(h, m, 1.0);
        }),
        1
    );
    // The owner answers the companion too.
    assert_eq!(count(&mut h, &|h| own_hit(h, m)), 2);
    // Past the window nothing answers.
    own_hit(&mut h, m);
    h.run(0.8);
    park(&mut h, 0, m);
    assert_eq!(
        count(&mut h, &|h| {
            pack_hits(h, m, 1.0);
        }),
        1
    );
}

#[test]
fn a_lone_great_beast_points_the_foes_it_bites() {
    // With the great beast as the main branch, a second kind is never drawn: the beast stays alone.
    for pack in [&["blotmastiff"][..], &["blotmastiff", "quillfinch"]] {
        let mut h = Hero::with("lash", &[]);
        let i = h.i();
        h.w.avatars.sheet[i].branches.main = Some(rb_sim_content::ids::BranchId(
            db().branches.find("great_beast").unwrap() as u16,
        ));
        h.w.avatars.dirty[i] = true;
        h.w.tick();
        summon(&mut h, pack);
        with_key(&mut h, "great_beast");
        h.w.tick();
        let m = dummy(&mut h, 2.0, 0.0);
        park(&mut h, 0, m);
        pack_hits(&mut h, m, 1.0);
        assert!(pointed(&h, m), "{pack:?}");
    }
}

#[test]
fn heavy_ink_thickens_the_mastiff_and_its_bite_taunts() {
    let build = |nodes: &[&str]| {
        let mut h = tamer("sketch_mastiff", nodes, &["blotmastiff"]);
        let m = dummy(&mut h, 2.0, 0.0);
        park(&mut h, 0, m);
        pack_hits(&mut h, m, 1.0);
        let p = pet_slot(&h, 0);
        (h.w.pets.list[p].max_hp, h.foe_has(m, "taunted"))
    };
    let (plain, plain_taunt) = build(&[]);
    let (heavy, heavy_taunt) = build(&["sketch_mastiff:a"]);
    assert!(!plain_taunt && heavy_taunt);
    assert!((heavy / plain - 1.3).abs() < 0.02, "{heavy} / {plain}");
}

#[test]
fn a_sketchs_own_enhance_strengthens_that_kind_only() {
    let mut h = tamer("sketch_finch", &[], &["blotmastiff", "quillfinch"]);
    let a = h.i();
    let damage = |h: &Hero, i: usize| {
        let p = pet_slot(h, i);
        pets::numbers(&h.w, a, p, h.w.pets.list[p].kind)
            .unwrap()
            .damage
    };
    let (hound, finch) = (damage(&h, 0), damage(&h, 1));
    with_key(&mut h, "sketch_finch+");
    h.w.tick();
    eq(damage(&h, 0), hound);
    assert!((damage(&h, 1) / finch - 1.15).abs() < 0.001);
}

#[test]
fn night_moth_blinds_and_a_blinded_blow_can_miss() {
    let mut h = tamer("sketch_moth", &["sketch_moth:b"], &["smudgemoth"]);
    // Not stunned: the foe must wake and fight for the pack to go for it.
    let m = dummy(&mut h, 2.0, 0.0);
    own_hit(&mut h, m);
    let mut seen = false;
    for _ in 0..100 {
        h.run(0.05);
        seen |= h.foe_has(m, "blinded");
    }
    assert!(seen);
    eq(status_of(&h, m, "blinded").map_or(0.2, |s| s.potency), 0.2);
    // A sure blindness always misses; none never does.
    let slot = usize::from(m.slot);
    h.w.monsters.statuses[slot].clear();
    assert!(!combat::blinded(&mut h.w, slot));
    give(&mut h, m, "blinded", 3.0, 1.0);
    assert!(combat::blinded(&mut h.w, slot));
}

#[test]
fn bold_strokes_turns_all_rapport_into_companion_damage() {
    for (nodes, seconds, shared) in [
        (&[][..], 8.0, false),
        (&["bold_strokes:a"][..], 12.0, false),
        (&["bold_strokes:b"][..], 8.0, true),
    ] {
        let mut h = tamer("bold_strokes", nodes, &["blotmastiff"]);
        ready(&mut h, "bold_strokes");
        h.set(80.0);
        assert!(h.cast());
        h.run(0.5);
        about(h.res(), 0.0, 2.0);
        let boost = h.w.pets.owners[h.i()].boost;
        about(boost.more, 0.8, 0.02);
        about(boost.left, seconds, 0.5);
        assert_eq!(h.has("boldstrokes"), shared, "{nodes:?}");
        if shared {
            let own = h.w.avatars.statuses[h.i()]
                .get(super::skill_rule_tests::status_id("boldstrokes"))
                .unwrap()
                .potency;
            about(own, 0.4, 0.01);
        }
    }
}

#[test]
fn bold_strokes_needs_some_rapport() {
    let mut h = tamer("bold_strokes", &[], &["blotmastiff"]);
    h.set(0.0);
    assert!(!h.cast());
}

#[test]
fn overflowing_sketches_a_guest_finch_for_the_ults_length() {
    for (nodes, guests) in [(&[][..], 0), (&["crowded_margin:b"][..], 1)] {
        let mut h = tamer("crowded_margin", nodes, &["blotmastiff"]);
        ready(&mut h, "crowded_margin");
        assert!(h.cast());
        h.run(0.8);
        let count = |h: &Hero| {
            h.w.pets
                .list
                .iter()
                .filter(|p| p.live() && p.soldier.is_some_and(|s| s.source == DraftSource::Guest))
                .count()
        };
        assert_eq!(count(&h), guests, "{nodes:?}");
        h.run(11.0);
        assert_eq!(count(&h), 0);
    }
}

#[test]
fn rapport_gains_nothing_from_the_pet_rule_twice_within_its_wait() {
    let mut h = tamer("lash", &[], &["blotmastiff"]);
    let a = h.i();
    h.set(10.0);
    resource::pet_hit(&mut h.w, a, 1.0);
    resource::pet_hit(&mut h.w, a, 1.0);
    eq(h.res(), 13.0);
}

/// The Tamer's new paths allocate nothing in the tick: pointing, the strikes, the leaps, the
/// guest, Tandem and the blind.
#[test]
fn the_tamer_kit_allocates_nothing_in_the_tick() {
    let nodes = [
        "sic:a",
        "whipcrack:b",
        "pounce:b",
        "bound:b",
        "sketch_moth:b",
        "sketch_mastiff:a",
        "bold_strokes:b",
        "crowded_margin:b",
    ];
    for key in ["bonded_hand", "great_beast", "pack_leader"] {
        let mut h = tamer("lash", &nodes, &["blotmastiff", "smudgemoth"]);
        with_key(&mut h, key);
        h.w.tick();
        let load = [
            "lash",
            "sic",
            "whipcrack",
            "pounce",
            "bold_strokes",
            "bound",
            "heel",
            "crowded_margin",
            "lash",
        ];
        let mut cast = 0;
        for (n, skill) in load.iter().enumerate() {
            ready(&mut h, skill);
            let (x, z) = h.at();
            let mut first = None;
            for k in 0..3 {
                let m = dummy_at(&mut h, x + 2.0, z - 1.0 + k as f32);
                first.get_or_insert(m);
            }
            h.set(100.0);
            let i = h.i();
            h.w.avatars.life[i].hp = h.w.avatars.life[i].max_hp;
            h.w.tick();
            let target = first;
            let me = h.slot();
            let command = [ZoneCommand {
                avatar: me,
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: 1,
                    target,
                    point: target.map(|m| h.foe_at(m)),
                }),
            }];
            for tick in 0..40 {
                h.w.avatars.life[i].hp = h.w.avatars.life[i].max_hp;
                let info = measure(|| {
                    if tick == 0 {
                        h.w.apply(&command);
                    }
                    h.w.tick();
                });
                assert_eq!(
                    info.count_total, 0,
                    "{key}, {skill} ({n}), tick {tick}: {info:?}"
                );
                cast +=
                    h.w.events()
                        .iter()
                        .filter(|e| e.kind == ZoneEventKind::SkillCast && e.actor == me)
                        .count();
            }
        }
        assert!(cast >= load.len() - 1, "{key}: {cast} casts");
    }
}

/// A [`dummy`] at a world position.
fn dummy_at(h: &mut Hero, x: f32, z: f32) -> MonsterRef {
    let at = super::skill_rule_tests::AT;
    dummy(h, x - at.0, z - at.1)
}
