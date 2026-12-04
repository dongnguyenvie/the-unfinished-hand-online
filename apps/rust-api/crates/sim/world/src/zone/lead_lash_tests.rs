//! The Lead-Lash branch (`docs/content/class-branches.md`, Tamer) on the shipped content: The Lead
//! and its line, Lash with its Rapport, Whipcrack with Long Lash, Reel In, The Whole String, Set Them
//! On, the one companion the branch keeps, and the numbers each fork compiles to.

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{BranchId, ParamId, SkillId};

use super::skill_rule_tests::{AT, Hero, db};
use super::warden_tests::{POST, life, post};
use crate::zone::state::MonsterRef;
use crate::zone::systems::pets;
use crate::zone::systems::tether::Tied;

fn skill(key: &str) -> SkillId {
    SkillId(db().skills.find(key).expect(key) as u16)
}

/// Makes `m` a foe the hero (avatar `a`) fights.
fn engage(h: &mut Hero, m: MonsterRef) {
    let a = h.slot();
    let i = usize::from(m.slot);
    h.w.monsters.threat[i].add(a, 1.0);
    h.w.monsters.ai[i].provoked = true;
    h.w.monsters.ai[i].target = a;
}

/// A monster that outlives the test, does no harm and never moves on its own.
fn dummy(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = post(h, dx, dz);
    let i = usize::from(m.slot);
    h.w.monsters.info[i].speed_mul = 0.0;
    h.w.monsters.ai[i].scd = 1.0e9;
    m
}

/// A [`dummy`] the hero fights.
fn prey(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = dummy(h, dx, dz);
    engage(h, m);
    m
}

/// A boss the hero fights, with the life of [`POST`].
fn boss(h: &mut Hero, dx: f32) -> MonsterRef {
    let m = h.spawn(MonsterRank::Boss, dx, 0.0);
    let i = usize::from(m.slot);
    h.w.monsters.life[i].max_hp = POST;
    h.w.monsters.life[i].hp = POST;
    h.w.monsters.info[i].atk = 0.0;
    h.w.monsters.info[i].speed_mul = 0.0;
    h.w.monsters.ai[i].scd = 1.0e9;
    engage(h, m);
    m
}

/// Puts `skill` in bar slot 1, ready, and casts it at `dx, dz`. False when it was not cast.
fn use_skill(h: &mut Hero, key: &str, dx: f32, dz: f32) -> bool {
    let i = h.i();
    let mut sheet = h.w.avatars.sheet[i];
    sheet.bar[1] = Some(skill(key));
    h.w.set_sheet(h.slot(), &sheet);
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
    let did = h.cast_at(1, dx, dz);
    // The line is laid when the cast lands.
    h.run(0.4);
    did
}

fn tied(h: &Hero) -> Vec<Tied> {
    h.w.tethered(h.slot()).collect()
}

/// Sets the hero's main branch to `key`, as a choice at the branch screen would.
fn set_main(h: &mut Hero, key: &str) {
    let db = db();
    let i = h.i();
    h.w.avatars.sheet[i].branches.main = Some(BranchId(db.branches.find(key).expect(key) as u16));
    h.w.avatars.dirty[i] = true;
    h.w.tick();
}

/// The compiled value of param `key` on `skill` of the hero, if it has one.
fn compiled(h: &Hero, skill_key: &str, key: &str) -> Option<f32> {
    let pid = ParamId(db().params.find(key).expect(key) as u16);
    h.w.avatars.build[h.i()]
        .skill(skill(skill_key))
        .and_then(|s| s.params.get(pid))
}

// ---------------------------------------------------------------------------------------------
// The Lead and its line

#[test]
fn the_lead_holds_a_fought_foe_and_drains_rapport_while_it_lasts() {
    let mut h = Hero::with("the_lead", &[]);
    let m = prey(&mut h, 6.0, 0.0);
    assert!(use_skill(&mut h, "the_lead", 6.0, 0.0));
    assert_eq!(tied(&h), [Tied::Monster(m)]);
    // Drain 5 and the branch's regen 2, a second.
    h.set(50.0);
    h.run(1.0);
    assert_eq!(tied(&h), [Tied::Monster(m)]);
    let fell = 50.0 - h.res();
    assert!((fell - 3.0).abs() < 0.5, "{fell}");
}

// ---------------------------------------------------------------------------------------------
// Lash on the held foe

/// The Rapport a Lash gains over half a second with The Lead holding a foe: the Lash lands on the
/// held foe, or on another foe beside it.
fn lash_gain(nodes: &[&str], on_held: bool) -> f32 {
    let mut h = Hero::with("the_lead", nodes);
    let held = prey(&mut h, 2.0, 0.0);
    let other = prey(&mut h, 0.0, 2.0);
    assert!(use_skill(&mut h, "the_lead", 2.0, 0.0));
    assert_eq!(tied(&h), [Tied::Monster(held)]);
    let _ = other;
    h.set(20.0);
    let (dx, dz) = if on_held { (2.0, 0.0) } else { (0.0, 2.0) };
    assert!(h.cast_at(0, dx, dz));
    h.run(0.5);
    h.res() - 20.0
}

#[test]
fn a_lash_on_the_held_foe_gives_twelve_rapport_and_lash_grip_gives_fifteen() {
    let bare = lash_gain(&[], true) - lash_gain(&[], false);
    assert!((bare - 12.0).abs() < 0.05, "{bare}");
    let grip = lash_gain(&["lash_grip"], true) - lash_gain(&["lash_grip"], false);
    assert!((grip - 15.0).abs() < 0.05, "{grip}");
}

#[test]
fn long_lash_makes_whipcrack_hit_the_held_foe_twelve_per_cent_harder() {
    let hit = |nodes: &[&str]| {
        let mut h = Hero::with("the_lead", nodes);
        let m = post(&mut h, 2.0, 0.0);
        engage(&mut h, m);
        assert!(use_skill(&mut h, "the_lead", 2.0, 0.0));
        h.set(100.0);
        assert!(use_skill(&mut h, "whipcrack", 2.0, 0.0));
        h.run(0.5);
        POST - life(&h, m)
    };
    let (plain, long) = (hit(&[]), hit(&["lash_reach"]));
    assert!(plain > 0.0);
    // Damage is whole points, so the bonus is checked to within one point.
    assert!((long - plain * 1.12).abs() <= 1.0, "{plain} {long}");
}

// ---------------------------------------------------------------------------------------------
// Reel In, The Whole String, Set Them On

#[test]
fn reel_in_leaps_to_the_held_foe_and_is_not_cast_without_a_line() {
    let mut h = Hero::with("reel_in", &[]);
    prey(&mut h, 7.0, 0.0);
    assert!(!h.cast_at(1, -5.0, 0.0), "no line");
    assert!(use_skill(&mut h, "the_lead", 7.0, 0.0));
    assert!(use_skill(&mut h, "reel_in", -5.0, 0.0), "whatever the aim");
    h.run(0.6);
    let x = h.at().0 - AT.0;
    assert!(x > 5.0 && x < 6.6, "{x}");
}

#[test]
fn the_whole_string_holds_five_and_no_more() {
    let mut h = Hero::with("the_string", &[]);
    for i in 0..6 {
        prey(&mut h, 4.0 + i as f32 * 0.5, i as f32 - 3.0);
    }
    assert!(use_skill(&mut h, "the_string", 5.0, 0.0));
    assert_eq!(tied(&h).len(), 5);
}

#[test]
fn set_them_on_gives_a_lone_boss_one_blow_and_then_rests() {
    let mut h = Hero::with("set_them_on", &[]);
    let m = boss(&mut h, 3.0);
    assert!(use_skill(&mut h, "the_lead", 3.0, 0.0));
    assert!(use_skill(&mut h, "set_them_on", 3.0, 0.0));
    let once = POST - life(&h, m);
    assert!(once > 0.0);
    assert!(!h.foe_has(m, "miraged"));
    assert!(
        !use_skill(&mut h, "set_them_on", 3.0, 0.0),
        "resting for 10 s"
    );
    assert!((POST - life(&h, m) - once).abs() < 0.01);
}

// ---------------------------------------------------------------------------------------------
// One companion

#[test]
fn with_lead_lash_as_main_a_tamer_keeps_one_companion() {
    let mut h = Hero::with("lash", &[]);
    set_main(&mut h, "lead_lash");
    let a = h.slot();
    let i = h.i();
    assert_eq!(pets::slots(&h.w, i), 1);
    pets::summon(&mut h.w, i, pet_kind("blotmastiff"), 1);
    pets::summon(&mut h.w, i, pet_kind("blotmastiff"), 1);
    h.w.tick();
    let kept =
        h.w.pets
            .list
            .iter()
            .filter(|p| p.live() && p.owner == a)
            .count();
    assert_eq!(kept, 1);
}

fn pet_kind(key: &str) -> rb_sim_content::ids::PetId {
    rb_sim_content::ids::PetId(db().pets.find(key).expect(key) as u16)
}

// ---------------------------------------------------------------------------------------------
// Forks

/// A fork node, the skill it is on, and the params it must compile to.
type Case = (&'static str, &'static str, &'static [(&'static str, f32)]);

#[test]
fn each_fork_compiles_to_its_numbers() {
    let cases: &[Case] = &[
        (
            "the_lead:a",
            "the_lead",
            &[("tetherHit", 0.6), ("drain", 7.0)],
        ),
        (
            "the_lead:b",
            "the_lead",
            &[
                ("tetherReach", 4.0),
                ("tetherBreak", 16.0),
                ("drain", 3.0),
                ("tetherPull", 0.0),
            ],
        ),
        (
            "set_them_on:a",
            "set_them_on",
            &[("setOn", 6.0), ("setOnSnap", 1.0), ("setOnBlowMul", 1.5)],
        ),
        (
            "set_them_on:b",
            "set_them_on",
            &[("setOnPack", 4.0), ("setOnPackRange", 5.0)],
        ),
        ("reel_in:a", "reel_in", &[("tetherOver", 4.0)]),
        ("reel_in:b", "reel_in", &[("tetherPass", 6.0)]),
        (
            "the_string:a",
            "the_string",
            &[("tetherTangle", 0.5), ("duration", 5.0)],
        ),
        (
            "the_string:b",
            "the_string",
            &[("tetherPull", 0.0), ("tetherTurn", 4.0), ("setOnBlow", 0.6)],
        ),
        ("whipcrack:a", "whipcrack", &[("tetherGather", 5.0)]),
        ("whipcrack:b", "whipcrack", &[("tetherKeepTurn", 1.5)]),
    ];
    for &(node, key, want) in cases {
        let h = Hero::with(key, &[node]);
        for &(param, v) in want {
            let got = compiled(&h, key, param);
            assert!(
                got.is_some_and(|g| (g - v).abs() < 1e-4),
                "{node} {param}: {got:?}, not {v}"
            );
        }
    }
}
