//! The Great Beast branch (`docs/content/class-branches.md`, Tamer) on the shipped content: one Blot
//! Mastiff for the whole roster, Ram, Back to Back, beast_step, One Life Between Two, and the
//! numbers the forks of Ram and Back to Back compile to.

use rb_sim_content::common::Element;
use rb_sim_content::ids::{BranchId, ParamId, PetId, SkillId};

use super::skill_rule_tests::{Hero, db};
use super::warden_tests::{POST, life, post, with_key};
use crate::rpg::stats::StatId;
use crate::zone::state::{MonsterRef, NONE};
use crate::zone::systems::{combat, pets};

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

/// Puts `skill` in bar slot 1, ready, and casts it at `dx, dz`. False when it was not cast.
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

/// Sets the hero's main branch to `key`, as a choice at the branch screen would.
fn set_main(h: &mut Hero, key: &str) {
    let i = h.i();
    let branch = db().branches.find(key).expect(key);
    h.w.avatars.sheet[i].branches.main = Some(BranchId(branch as u16));
    h.w.avatars.dirty[i] = true;
    h.w.tick();
}

/// Summons the hero's Blot Mastiff and returns its pool slot.
fn beast_out(h: &mut Hero) -> usize {
    let a = h.i();
    pets::summon(&mut h.w, a, kind("blotmastiff"), 1);
    h.w.tick();
    (0..h.w.pets.list.len())
        .find(|&p| h.w.pets.list[p].live() && h.w.pets.list[p].owner == h.slot())
        .expect("the great beast")
}

fn live_pets(h: &Hero) -> usize {
    h.w.pets
        .list
        .iter()
        .filter(|p| p.live() && p.owner == h.slot())
        .count()
}

/// The compiled value of param `key` on `skill` of the hero, if it has one.
fn compiled(h: &Hero, skill_key: &str, key: &str) -> Option<f32> {
    let pid = ParamId(db().params.find(key).expect(key) as u16);
    h.w.avatars.build[h.i()]
        .skill(skill(skill_key))
        .and_then(|s| s.params.get(pid))
}

/// The Rapport-free damage a Lash does to a foe the hero fights, half a second on.
fn lash_damage(h: &mut Hero) -> f32 {
    let m = prey(h, 2.0, 0.0);
    assert!(use_skill(h, "lash", 2.0, 0.0), "the lash is cast");
    h.run(0.5);
    POST - life(h, m)
}

#[test]
fn with_the_great_beast_one_mastiff_is_the_roster_and_no_other_kind_is_drawn() {
    let mut h = Hero::with("sketch_finch", &[]);
    set_main(&mut h, "great_beast");
    let a = h.i();
    pets::summon(&mut h.w, a, kind("blotmastiff"), 1);
    pets::summon(&mut h.w, a, kind("quillfinch"), 1);
    h.w.tick();
    assert_eq!(live_pets(&h), 1);
    let beast =
        h.w.pets
            .list
            .iter()
            .find(|p| p.live() && p.owner == h.slot());
    assert!(beast.is_some_and(|p| p.kind == kind("blotmastiff")));
    assert!(
        !use_skill(&mut h, "sketch_finch", 2.0, 0.0),
        "a finch is not a great beast"
    );
    assert_eq!(live_pets(&h), 1);
}

#[test]
fn ram_charges_the_lane_and_knocks_down_the_foe_in_it() {
    let mut h = Hero::with("ram", &[]);
    set_main(&mut h, "great_beast");
    beast_out(&mut h);
    let m = prey(&mut h, 5.0, 0.0);
    // A command aims at the foe the caster has in its sights.
    let i = h.i();
    h.w.avatars.act[i].target = Some(m);
    let before = life(&h, m);
    // Ram costs 15 Rapport, and a fresh hero holds none.
    h.set(50.0);
    assert!(use_skill(&mut h, "ram", 5.0, 0.0));
    h.run(1.0);
    assert!(life(&h, m) < before, "the beast's blow lands in the lane");
    assert!(h.foe_has(m, "stun"), "and knocks it down");
}

#[test]
fn ram_and_back_to_back_forks_compile_to_their_numbers() {
    type Case = (&'static str, &'static str, &'static [(&'static str, f32)]);
    let cases: &[Case] = &[
        ("ram:a", "ram", &[("stopFirst", 1.0)]),
        ("ram:b", "ram", &[("stun", 0.0), ("readySwap", 1.0)]),
        (
            "back_to_back:a",
            "back_to_back",
            &[("duration", 15.0), ("tetherBreak", 4.0), ("drain", 4.0)],
        ),
        (
            "back_to_back:b",
            "back_to_back",
            &[
                ("tetherBreak", 10.0),
                ("tetherNear", 10.0),
                ("duration", 4.0),
                ("tetherShare", 0.75),
                ("tetherOneWay", 1.0),
            ],
        ),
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

#[test]
fn back_to_back_splits_a_blow_between_the_avatar_and_its_beast() {
    let mut h = Hero::with("back_to_back", &[]);
    set_main(&mut h, "great_beast");
    let p = beast_out(&mut h);
    let (x, z) = h.at();
    (h.w.pets.list[p].x, h.w.pets.list[p].z) = (x + 1.5, z);
    h.set(100.0);
    assert!(use_skill(&mut h, "back_to_back", 0.0, 0.0));
    // Only a monster's blow is shared (`hurt_avatar`); the beast is kept from dying meanwhile.
    h.w.pets.list[p].max_hp = 1.0e5;
    h.w.pets.list[p].hp = 1.0e5;
    let m = post(&mut h, -9.0, 9.0);
    h.w.monsters.info[usize::from(m.slot)].atk = 40.0;
    let a = h.i();
    let (me0, it0) = (h.hp(), h.w.pets.list[p].hp);
    let s = combat::striker(&h.w, usize::from(m.slot));
    combat::hurt_avatar(&mut h.w, s, a, 1.0, false, Element::Physical);
    let me = me0 - h.hp();
    let it = it0 - h.w.pets.list[p].hp;
    assert!(me > 0.0 && it > 0.0, "{me} {it}");
    assert!(
        (me - it).abs() <= 1.5,
        "the blow is split in half: {me} {it}"
    );
}

#[test]
fn beast_step_is_faster_beside_the_beast_than_far_from_it() {
    let mut h = Hero::with("lash", &[]);
    with_key(&mut h, "beast_step");
    set_main(&mut h, "great_beast");
    let p = beast_out(&mut h);
    let a = h.i();
    let speed = |h: &mut Hero, dx: f32| {
        let (x, z) = (h.w.pets.list[p].x, h.w.pets.list[p].z);
        h.w.avatars.mv[a].x = x + dx;
        h.w.avatars.mv[a].z = z;
        h.w.avatars.dirty[a] = true;
        h.w.tick();
        h.w.avatars.build[a].totals.add_of(StatId::MoveSpeed)
    };
    let near = speed(&mut h, 1.0);
    let far = speed(&mut h, 8.0);
    assert!((near - far - 0.08).abs() < 1e-3, "{near} {far}");
}

#[test]
fn a_lethal_blow_fells_the_beast_and_the_lash_then_hits_harder() {
    let mut base = Hero::with("lash", &[]);
    with_key(&mut base, "great_beast");
    set_main(&mut base, "great_beast");
    let plain = lash_damage(&mut base);

    let mut h = Hero::with("lash", &[]);
    with_key(&mut h, "great_beast");
    set_main(&mut h, "great_beast");
    beast_out(&mut h);
    let a = h.i();
    combat::damage_avatar(&mut h.w, a, 1_000_000, NONE, Element::Physical, 0);
    assert!(!h.w.avatars.life[a].dead, "the avatar lives");
    assert!(crate::zone::systems::pets::orders::gone(&h.w, a));
    assert_eq!(live_pets(&h), 0);
    let without = lash_damage(&mut h);
    assert!(
        without > plain * 1.5 && without < plain * 1.7,
        "{plain} then {without}"
    );
}
