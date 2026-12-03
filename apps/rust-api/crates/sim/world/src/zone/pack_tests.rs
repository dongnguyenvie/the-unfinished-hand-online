//! The Pack branch (`docs/content/class-branches.md`, Tamer) on the shipped content: Fan Out toggles
//! the pack's stance, a Lash calls a fanned-out pack in, closed in it drains Rapport, the forks and
//! Keen Scent and Pack Fury compile to their numbers, and Pack Leader puts three companions on one
//! life bar.

use rb_sim_content::common::Element;
use rb_sim_content::ids::{ParamId, PetId, SkillId};

use super::skill_rule_tests::{AT, Hero, db};
use super::warden_tests::post;
use crate::zone::state::MonsterRef;
use crate::zone::systems::pets::orders::Stance;
use crate::zone::systems::{combat, pets};
use crate::zone::world::ZoneEventKind;

fn skill(key: &str) -> SkillId {
    SkillId(db().skills.find(key).expect(key) as u16)
}

fn kind(key: &str) -> PetId {
    PetId(db().pets.find(key).expect(key) as u16)
}

/// Makes `m` a foe the hero fights, that never moves nor hits.
fn prey(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = post(h, dx, dz);
    let i = usize::from(m.slot);
    h.w.monsters.info[i].speed_mul = 0.0;
    h.w.monsters.info[i].atk = 0.0;
    h.w.monsters.ai[i].scd = 1.0e9;
    let a = h.slot();
    h.w.monsters.threat[i].add(a, 1.0);
    h.w.monsters.ai[i].provoked = true;
    h.w.monsters.ai[i].target = a;
    m
}

/// Puts `key` in bar slot 1, ready, and casts it at `dx, dz`. False when it was not cast.
fn use_skill(h: &mut Hero, key: &str, dx: f32, dz: f32) -> bool {
    let i = h.i();
    let mut sheet = h.w.avatars.sheet[i];
    sheet.bar[1] = Some(skill(key));
    h.w.set_sheet(h.slot(), &sheet);
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
    let did = h.cast_at(1, dx, dz);
    h.run(0.4);
    did
}

/// Summons the pack's companions: a Blot Mastiff and a Quill Finch.
fn summon_pack(h: &mut Hero) {
    let a = h.i();
    pets::summon(&mut h.w, a, kind("blotmastiff"), 1);
    pets::summon(&mut h.w, a, kind("quillfinch"), 1);
    h.w.tick();
}

fn live_pets(h: &Hero) -> usize {
    h.w.pets
        .list
        .iter()
        .filter(|p| p.live() && p.owner == h.slot())
        .count()
}

fn stance(h: &Hero) -> Stance {
    h.w.pet_squad(h.slot()).expect("the pack").stance
}

/// The compiled value of param `key` on `skill` of the hero, if it has one.
fn compiled(h: &Hero, skill_key: &str, key: &str) -> Option<f32> {
    let pid = ParamId(db().params.find(key).expect(key) as u16);
    h.w.avatars.build[h.i()]
        .skill(skill(skill_key))
        .and_then(|s| s.params.get(pid))
}

/// One blow of every companion of the hero on monster `m`, for `coef` of a hit.
fn sweep(h: &mut Hero, m: MonsterRef, mult: f32) -> Vec<u32> {
    let i = usize::from(m.slot);
    h.w.monsters.info[i].atk = 40.0;
    let s = combat::striker(&h.w, i);
    let from = h.w.events().len();
    pets::area_hit(
        &mut h.w,
        s,
        AT.0,
        AT.1,
        30.0,
        mult,
        false,
        Element::Physical,
        None,
    );
    h.w.events()[from..]
        .iter()
        .filter(|e| e.kind == ZoneEventKind::PetHurt)
        .map(|e| e.value)
        .collect()
}

#[test]
fn fan_out_fans_the_pack_out_and_closes_it_in_and_a_lash_calls_it_in() {
    let mut h = Hero::with("fan_out", &[]);
    summon_pack(&mut h);
    let _m = prey(&mut h, 2.0, 0.0);
    let _far = prey(&mut h, -6.0, 0.0);
    assert!(use_skill(&mut h, "fan_out", 0.0, 0.0), "Fan Out is cast");
    assert_eq!(stance(&h), Stance::Fan);
    assert!(use_skill(&mut h, "fan_out", 0.0, 0.0));
    assert_eq!(stance(&h), Stance::Close);
    // Out again, then a Lash on a foe with Rapport held calls the pack in.
    assert!(use_skill(&mut h, "fan_out", 0.0, 0.0));
    assert_eq!(stance(&h), Stance::Fan);
    // Fan Out stays on bar slot 1 (the stance ends when it leaves the bar); Lash goes in slot 2.
    let i = h.i();
    let mut sheet = h.w.avatars.sheet[i];
    sheet.bar[2] = Some(skill("lash"));
    h.w.set_sheet(h.slot(), &sheet);
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
    h.set(50.0);
    assert!(h.cast_at(2, 2.0, 0.0), "the lash is cast");
    h.run(0.3);
    assert_eq!(stance(&h), Stance::Close, "the Point calls the pack in");
}

#[test]
fn closed_in_the_pack_drains_six_rapport_a_second_and_five_with_pack_fury() {
    // No foe: no companion strikes, so only the stance and the branch's regen move Rapport.
    let drain = |nodes: &[&str]| {
        let mut h = Hero::with("fan_out", nodes);
        summon_pack(&mut h);
        h.set(40.0);
        assert!(use_skill(&mut h, "fan_out", 0.0, 0.0));
        assert_eq!(stance(&h), Stance::Fan);
        h.set(40.0);
        h.run(1.0);
        let fan = h.res() - 40.0;
        assert!(use_skill(&mut h, "fan_out", 0.0, 0.0));
        assert_eq!(stance(&h), Stance::Close);
        h.set(40.0);
        h.run(1.0);
        let closed = h.res() - 40.0;
        // Out the regen is `fan`; closed in it is `closed = regen - drain`.
        fan - closed
    };
    let plain = drain(&[]);
    assert!((plain - 6.0).abs() < 0.3, "drains {plain} a second");
    let fury = drain(&["pack_throat"]);
    assert!((fury - 5.0).abs() < 0.3, "drains {fury} a second");
}

#[test]
fn keen_scent_is_compiled_into_fan_outs_stance_number() {
    let h = Hero::with("fan_out", &["pack_scent"]);
    let got = compiled(&h, "fan_out", "fanLess");
    assert!(
        got.is_some_and(|g| (g + 0.1).abs() < 1e-4),
        "fanLess {got:?}, not -0.1"
    );
}

#[test]
fn fan_out_forks_compile_to_their_numbers() {
    type Case = (&'static str, &'static [(&'static str, f32)]);
    let cases: &[Case] = &[
        (
            "fan_out:a",
            &[("fanFoes", 3.0), ("fanRadius", 2.5), ("fanLess", 0.3)],
        ),
        (
            "fan_out:b",
            &[("chaseRadius", 10.0), ("chaseFree", 3.0), ("drain", 8.0)],
        ),
    ];
    for &(node, want) in cases {
        let h = Hero::with("fan_out", &[node]);
        for &(param, v) in want {
            let got = compiled(&h, "fan_out", param);
            assert!(
                got.is_some_and(|g| (g - v).abs() < 1e-4),
                "{node} {param}: {got:?}, not {v}"
            );
        }
    }
}

#[test]
fn pack_leader_puts_three_companions_on_one_bar_and_all_fall_at_zero() {
    let mut h = Hero::with("fan_out", &["pack_leader"]);
    let a = h.i();
    for key in ["blotmastiff", "quillfinch", "hatchbeetle"] {
        pets::summon(&mut h.w, a, kind(key), 1);
    }
    h.w.tick();
    assert_eq!(live_pets(&h), 3);
    let m = post(&mut h, 8.0, 8.0);
    let hits = sweep(&mut h, m, 1.0);
    assert_eq!(hits.len(), 3, "a blow reaches all three, once each");
    // The three stand at one fraction of the shared bar.
    let fractions: Vec<f32> =
        h.w.pets
            .list
            .iter()
            .filter(|p| p.live() && p.owner == h.slot())
            .map(|p| p.hp / p.max_hp)
            .collect();
    assert_eq!(fractions.len(), 3);
    let first = fractions[0];
    assert!(first < 1.0);
    assert!(fractions.iter().all(|f| (f - first).abs() < 1.0e-3));
    // A sweep that empties the bar drops all three together, and the pack stays away.
    sweep(&mut h, m, 1000.0);
    assert_eq!(live_pets(&h), 0);
    assert!(h.w.pet_squad(h.slot()).expect("the pack").gone > 0);
}
