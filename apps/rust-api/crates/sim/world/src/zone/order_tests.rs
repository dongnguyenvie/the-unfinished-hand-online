//! Companion orders (`docs/specs/mmo.md` §15.17, issue #403, P8) on a fixture: the shipped
//! content with the Pack's and the Great Beast's rows at numbers of the tests' own. No shipped row
//! uses any of it; `tamer_tests` has the shipped Tamer.

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::{BranchDef, Effect, ParamOp, ResourceRule, SkillDef, Targeting, When};
use rb_sim_content::common::{Element, MonsterRank, SkillCategory};
use rb_sim_content::ids::{BranchId, ClassId, ParamId, PetId, SkillId, StatId as ContentStat};
use rb_sim_content::num::Num;
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, db, near};
use super::strider_tests::{cast_on, dummy};
use super::warden_tests::{dead, life, post};
use crate::rpg::stats::StatId;
use crate::rpg::tree::build_tree;
use crate::zone::state::MonsterRef;
use crate::zone::systems::behaviors::MonsterSet;
use crate::zone::systems::pets::orders::{self, Stance};
use crate::zone::systems::pets::{self, PetState, PetTarget, Pets};
use crate::zone::systems::pvp::{PkMode, PvpRestore};
use crate::zone::systems::vendors::OpResult;
use crate::zone::systems::{combat, resource};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};
use crate::zone::{ProgressOp, ZoneWorld};

const PACK: [&str; 3] = ["blotmastiff", "quillfinch", "hatchbeetle"];
const SKETCHES: [&str; 4] = [
    "sketch_mastiff",
    "sketch_finch",
    "sketch_beetle",
    "sketch_moth",
];

fn param(db: &ContentDb, key: &str) -> ParamId {
    ParamId(db.params.find(key).expect(key) as u16)
}

fn stat(db: &ContentDb, key: &str) -> ContentStat {
    ContentStat(db.stats.find(key).expect(key) as u16)
}

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = param(db, key);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

fn gives(db: &ContentDb, key: &str, value: f32) -> Effect {
    Effect::Stat {
        stat: stat(db, key),
        value: Num::constant(value),
        more: false,
        when: None,
    }
}

fn forks(db: &ContentDb, params: &[(&str, ParamOp, f32)], skill: SkillId) -> Vec<Effect> {
    params
        .iter()
        .map(|&(key, op, v)| Effect::Param {
            skill: Some(skill),
            tag: None,
            key: param(db, key),
            op,
            value: Num::constant(v),
        })
        .collect()
}

/// The Tamer with the Pack's and the Great Beast's rows. `branched`: three branches too, of
/// which `ram`'s (the beast) generates by Tandem blows only and takes its stats from the branch.
fn content(branched: bool) -> ContentDb {
    let old = db();
    let mut new = old.clone();
    let mut rows = old.skills.rows().to_vec();
    let find = |key: &str| old.skills.find(key).expect(key);
    // The tests have their own rows and branches, whatever the Tamer ships.
    let tamer = old.classes.find("tamer").unwrap();
    for s in rows.iter_mut().filter(|s| s.class.index() == tamer) {
        s.branch = None;
    }
    let place =
        |rows: &mut Vec<SkillDef>, s: SkillDef| match rows.iter().position(|r| r.key == s.key) {
            Some(at) => rows[at] = s,
            None => rows.push(s),
        };
    let slot_of = |rows: &[SkillDef], key: &str| {
        SkillId(rows.iter().position(|r| r.key == key).unwrap_or(rows.len()) as u16)
    };

    let mut fan = rows[find("sic")].clone();
    fan.key = "fan_out".to_owned();
    fan.category = SkillCategory::Defensive;
    fan.targeting = Targeting::Own;
    fan.params.0.clear();
    set(
        old,
        &mut fan,
        &[
            ("order", 4.0),
            ("castTime", 0.1),
            ("radius", 10.0),
            ("taunt", 2.0),
            ("closeMore", 0.25),
            ("drain", 6.0),
        ],
    );
    let me = slot_of(&rows, "fan_out");
    fan.upgrades[0].effects = forks(
        old,
        &[
            ("fanFoes", ParamOp::Set, 3.0),
            ("fanRadius", ParamOp::Set, 2.5),
            ("fanLess", ParamOp::Set, 0.3),
        ],
        me,
    );
    fan.upgrades[1].effects = forks(
        old,
        &[
            ("chaseRadius", ParamOp::Set, 10.0),
            ("chaseFree", ParamOp::Set, 3.0),
            ("drain", ParamOp::Set, 8.0),
        ],
        me,
    );
    place(&mut rows, fan);

    let mut ram = rows[find("pounce")].clone();
    ram.key = "ram".to_owned();
    ram.range = 13.0;
    ram.params.0.clear();
    set(
        old,
        &mut ram,
        &[
            ("order", 3.0),
            ("castTime", 0.1),
            ("length", 10.0),
            ("width", 1.0),
            ("speed", 20.0),
            ("petStrike", 1.5),
            ("stun", 1.5),
        ],
    );
    let me = slot_of(&rows, "ram");
    ram.upgrades[0].effects = forks(old, &[("stopFirst", ParamOp::Set, 1.0)], me);
    ram.upgrades[1].effects = forks(
        old,
        &[
            ("stun", ParamOp::Set, 0.0),
            ("readySwap", ParamOp::Set, 1.0),
        ],
        me,
    );
    // The same against players, aimed along a direction.
    let mut charge = ram.clone();
    charge.key = "ram_players".to_owned();
    charge.targeting = Targeting::Direction;
    charge.players = true;
    set(old, &mut charge, &[("petStrike", 50.0)]);
    place(&mut rows, ram);
    place(&mut rows, charge);

    set(old, &mut rows[find("lash")], &[("callIn", 1.0)]);
    for key in SKETCHES {
        set(old, &mut rows[find(key)], &[("sketchButton", 1.0)]);
    }
    set(
        old,
        &mut rows[find("sketch_mastiff")],
        &[("greatSize", 0.5)],
    );

    let mut keys = old.key_passives.rows().to_vec();
    let pack = old.key_passives.find("pack_leader").unwrap();
    keys[pack].effects = vec![gives(old, "petSlots", 1.0), gives(old, "sharedLife", 12.0)];
    let beast = old.key_passives.find("great_beast").unwrap();
    keys[beast].effects = vec![
        gives(old, "greatBeast", 3.0),
        gives(old, "beastInstead", 45.0),
        Effect::Stat {
            stat: stat(old, "dmgBasic"),
            value: Num::constant(0.6),
            more: true,
            when: Some(When::PetsGone),
        },
    ];

    if branched {
        let class = ClassId(old.classes.find("tamer").unwrap() as u16);
        let id = |rows: &[SkillDef], key: &str| {
            SkillId(rows.iter().position(|s| s.key == key).expect(key) as u16)
        };
        // In the places of the shipped three.
        let mut branches = old.branches.rows().to_vec();
        let places: Vec<usize> = (0..branches.len())
            .filter(|&i| branches[i].class == class)
            .collect();
        for (i, (key, first)) in [
            ("pack", "sketch_finch"),
            ("beast", "ram"),
            ("leash", "sketch_moth"),
        ]
        .into_iter()
        .enumerate()
        {
            let first = id(&rows, first);
            rows[first.index()].branch = Some(BranchId(places[i] as u16));
            let beast = key == "beast";
            branches[places[i]] = BranchDef {
                key: key.to_owned(),
                class,
                basic: id(&rows, "lash"),
                first,
                resource_rules: beast.then(|| vec![ResourceRule::OnTandem { amount: 30.0 }]),
                effects: if beast {
                    vec![gives(old, "greatBeast", 3.0)]
                } else {
                    Vec::new()
                },
                pvp: Default::default(),
            };
        }
        new.branches = Table::new(branches);
    }

    new.skills = Table::new(rows);
    new.key_passives = Table::new(keys);
    new
}

fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| content(false))
}

fn branched() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| content(true))
}

#[track_caller]
fn about(a: f32, b: f32, by: f32) {
    assert!((a - b).abs() <= by, "{a} is not within {by} of {b}");
}

fn kind(key: &str) -> PetId {
    PetId(db().pets.find(key).unwrap() as u16)
}

/// A hero of `db` with `skill` in slot 1, the tree nodes `nodes` and the companions `pack` out.
fn tamer_on(db: &'static ContentDb, skill: &str, nodes: &[&str], pack: &[&str]) -> Hero {
    let mut h = Hero::on(db, skill, nodes, false);
    h.w.tick();
    let a = h.i();
    for key in pack {
        pets::summon(&mut h.w, a, kind(key), 1);
    }
    h.w.tick();
    h
}

fn tamer(skill: &str, nodes: &[&str], pack: &[&str]) -> Hero {
    tamer_on(fixture(), skill, nodes, pack)
}

fn skill_of(h: &Hero, key: &str) -> SkillId {
    let db = h.w.content();
    SkillId(db.skills.find(key).expect(key) as u16)
}

/// `skill` into bar slot 1, ready.
fn take_up(h: &mut Hero, skill: &str) {
    let id = skill_of(h, skill);
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = Some(id);
    h.w.set_sheet(h.slot(), &sheet);
    ready(h);
}

fn ready(h: &mut Hero) {
    let i = h.i();
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// Casts bar slot 1 on the hero itself and lets it land.
fn cast_own(h: &mut Hero) -> bool {
    ready(h);
    let cast = h.cast();
    if cast {
        h.run(0.45);
    }
    cast
}

fn cast_at_foe(h: &mut Hero, m: MonsterRef) -> bool {
    ready(h);
    cast_on(h, m);
    let me = h.slot();
    h.w.events()
        .iter()
        .any(|e| e.kind == ZoneEventKind::SkillCast && e.actor == me)
}

fn slot(h: &Hero, i: usize) -> usize {
    Pets::slot_of(h.i(), i)
}

fn pet(h: &Hero, i: usize) -> pets::Pet {
    h.w.pets.list[slot(h, i)]
}

fn target(h: &Hero, i: usize) -> Option<MonsterRef> {
    match pet(h, i).target {
        PetTarget::Monster(m) => Some(m),
        _ => None,
    }
}

fn stance(h: &Hero) -> Stance {
    h.w.pet_squad(h.slot()).unwrap().stance
}

fn gone(h: &Hero) -> u32 {
    h.w.pet_squad(h.slot()).unwrap().gone
}

/// Keeps every companion from attacking by itself.
fn still(h: &mut Hero) {
    for i in 0..3 {
        let p = slot(h, i);
        h.w.pets.list[p].cd = 1000.0;
        h.w.pets.list[p].action = false;
    }
}

fn point(h: &mut Hero, m: MonsterRef) {
    let a = h.i();
    pets::point(&mut h.w, a, usize::from(m.slot), 3.0);
}

/// One blow of every companion in reach of `m`, for `coef` of a hit.
fn pack_hits(h: &mut Hero, m: MonsterRef, coef: f32) -> u32 {
    let mut set = MonsterSet::EMPTY;
    set.insert(usize::from(m.slot));
    let a = h.i();
    pets::pet_strike(&mut h.w, a, &set, usize::from(m.slot), coef)
}

/// Puts the companion of entry `i` beside `m`.
fn park(h: &mut Hero, i: usize, m: MonsterRef) {
    let (x, z) = h.foe_at(m);
    let p = slot(h, i);
    h.w.pets.list[p].x = x - 0.9;
    h.w.pets.list[p].z = z + 0.2 * i as f32;
}

/// What the strike of the whole pack takes off `m` with the world's dice as they are.
fn strikes(h: &mut Hero, m: MonsterRef) -> f32 {
    let rng = h.w.rng_combat;
    let before = life(h, m);
    assert!(pack_hits(h, m, 20.0) > 0);
    h.w.rng_combat = rng;
    before - life(h, m)
}

fn own_hit(h: &mut Hero, m: MonsterRef) {
    let a = h.i();
    let from = h.at();
    let hit = combat::HeroHit {
        skill: None,
        element: Element::Physical,
        tags: &[],
        base: 10.0,
        more: 0.0,
        crit_bonus: 0.0,
        crit_more: 0.0,
        from_x: from.0,
        from_z: from.1,
        params: None,
        triggers: false,
    };
    combat::hero_hit(&mut h.w, a, usize::from(m.slot), &hit);
}

fn kill(h: &mut Hero, m: MonsterRef) {
    let a = Some(h.slot());
    combat::damage_monster(
        &mut h.w,
        usize::from(m.slot),
        u32::MAX,
        a,
        Element::Physical,
        0,
    );
}

/// Runs `seconds` without topping up the hero's life.
fn wait(w: &mut ZoneWorld, seconds: f32) {
    for _ in 0..(seconds * 20.0).ceil() as u32 {
        w.tick();
    }
}

fn pool(h: &Hero) -> (f32, f32) {
    (0..3)
        .map(|i| pet(h, i))
        .filter(pets::Pet::live)
        .fold((0.0, 0.0), |s, p| (s.0 + p.hp, s.1 + p.max_hp))
}

/// Empties roster entry `i`.
fn let_go(h: &mut Hero, i: usize) {
    let (a, p) = (h.i(), slot(h, i));
    h.w.pets.list[p] = pets::Pet::EMPTY;
    h.w.pets.owners[a].roster[i] = pets::RosterEntry::EMPTY;
}

fn live(h: &Hero) -> usize {
    (0..3).filter(|&i| pet(h, i).live()).count()
}

/// A monster's area blow on every companion, for `mult` of its attack.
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

/// A second player `dx` east, both free to fight.
fn rival(h: &mut Hero, dx: f32) -> u16 {
    let sheet = h.w.avatars.sheet[h.i()];
    let b = h.w.join_avatar(&sheet, AT.0 + dx, AT.1).unwrap();
    for (slot, key) in [(h.slot(), 100), (b, 101)] {
        h.w.set_pvp(
            slot,
            &PvpRestore {
                mode: PkMode::Party as u8,
                key,
                ..PvpRestore::default()
            },
        );
    }
    h.w.tick();
    b
}

/// Three foes around the hero, far enough apart that no taunt of the net spans two.
fn ring(h: &mut Hero) -> [MonsterRef; 3] {
    [dummy(h, 6.0, 0.0), dummy(h, 0.0, 6.5), dummy(h, -7.0, 0.0)]
}

// ---------------------------------------------------------------------------------------------
// The pack fanned out and closed in

#[test]
fn fanned_out_each_companion_takes_its_own_foe_and_taunts_it() {
    let mut h = tamer("fan_out", &["full_page"], &PACK);
    let foes = ring(&mut h);
    still(&mut h);
    assert!(cast_own(&mut h));
    assert_eq!(stance(&h), Stance::Fan);
    let mut taken: Vec<u16> = (0..3).map(|i| target(&h, i).unwrap().slot).collect();
    taken.sort_unstable();
    taken.dedup();
    assert_eq!(taken.len(), 3, "each a different foe");
    for m in foes {
        about(h.foe_left(m, "taunted"), 1.6, 0.15);
    }
    // It keeps its foe, and the taunt is not laid again.
    h.run(2.2);
    assert!(foes.iter().all(|&m| !h.foe_has(m, "taunted")));
    // With fewer foes than companions they double up.
    kill(&mut h, foes[1]);
    kill(&mut h, foes[2]);
    h.run(0.2);
    assert!((0..3).all(|i| target(&h, i) == Some(foes[0])));
}

#[test]
fn closed_in_all_go_on_the_pointed_foe_hit_harder_and_drain() {
    let mut h = tamer("fan_out", &["full_page"], &PACK);
    let foes = ring(&mut h);
    still(&mut h);
    assert!(cast_own(&mut h));
    point(&mut h, foes[1]);
    h.set(60.0);
    assert!(cast_own(&mut h));
    assert_eq!(stance(&h), Stance::Close);
    point(&mut h, foes[1]);
    h.run(0.1);
    assert!((0..3).all(|i| target(&h, i) == Some(foes[1])));
    // A quarter harder than the same strikes with no order.
    for i in 0..3 {
        park(&mut h, i, foes[1]);
    }
    let closed = strikes(&mut h, foes[1]);
    let a = h.i();
    h.w.pets.squad_for_test(a).stance = Stance::Free;
    let free = strikes(&mut h, foes[1]);
    about(closed / free, 1.25, 0.01);
}

#[test]
fn closed_in_nothing_generates_and_the_resource_drains_until_they_go_out() {
    let mut h = tamer("fan_out", &["full_page"], &PACK);
    let m = dummy(&mut h, 3.0, 0.0);
    still(&mut h);
    let a = h.i();
    // What a second of the class's own rules does, fanned out.
    let second = |h: &mut Hero| {
        h.set(40.0);
        h.run(1.0);
        h.res() - 40.0
    };
    assert!(cast_own(&mut h));
    let out = second(&mut h);
    assert!(cast_own(&mut h));
    assert_eq!(stance(&h), Stance::Close);
    about(out - second(&mut h), 6.0, 0.2);
    // Neither a companion's hit nor the hero's own generation fills it.
    h.set(40.0);
    h.w.avatars.life[a].pet_icd = 0.0;
    park(&mut h, 0, m);
    assert!(pack_hits(&mut h, m, 1.0) > 0);
    combat::gain(&mut h.w, a, 10.0, true);
    assert_eq!(h.res(), 40.0);
    // Empty, they go out again; and with nothing to drain they cannot be called in.
    h.set(0.1);
    h.w.tick();
    assert_eq!(stance(&h), Stance::Fan);
    h.set(0.0);
    ready(&mut h);
    assert!(!h.cast(), "nothing to drain");
    // Out, a companion's hit builds.
    h.set(10.0);
    h.w.avatars.life[a].pet_icd = 0.0;
    park(&mut h, 0, m);
    assert!(pack_hits(&mut h, m, 1.0) > 0);
    assert!(h.res() > 10.0);
}

#[test]
fn lash_calls_the_pack_in_and_the_stance_ends_with_its_skill() {
    let mut h = tamer("fan_out", &["full_page"], &PACK);
    let m = dummy(&mut h, 2.0, 0.0);
    let far = dummy(&mut h, -6.0, 0.0);
    assert!(cast_own(&mut h));
    // A Point of a skill without `callIn` leaves them out.
    point(&mut h, far);
    h.run(0.2);
    assert_eq!(stance(&h), Stance::Fan);
    h.set(50.0);
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[2] = Some(skill_of(&h, "lash"));
    h.w.set_sheet(h.slot(), &sheet);
    h.w.apply(&[ZoneCommand {
        avatar: h.slot(),
        kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
            slot: 2,
            target: Some(m),
            point: None,
        }),
    }]);
    h.run(0.6);
    assert_eq!(stance(&h), Stance::Close);
    assert!((0..3).all(|i| target(&h, i) == Some(m)));
    take_up(&mut h, "sic");
    h.w.tick();
    assert_eq!(stance(&h), Stance::Free);
}

#[test]
fn a_wide_net_taunts_three_around_the_foe_and_hits_less() {
    let mut h = tamer("fan_out", &["fan_out:a"], &["blotmastiff"]);
    let knot = [
        dummy(&mut h, 6.0, 0.0),
        dummy(&mut h, 7.0, 1.0),
        dummy(&mut h, 7.0, -1.0),
        dummy(&mut h, 7.6, 0.0),
    ];
    still(&mut h);
    assert!(cast_own(&mut h));
    assert_eq!(knot.iter().filter(|&&m| h.foe_has(m, "taunted")).count(), 3);
    let m = target(&h, 0).unwrap();
    park(&mut h, 0, m);
    let out = strikes(&mut h, m);
    let a = h.i();
    h.w.pets.squad_for_test(a).stance = Stance::Free;
    about(out / strikes(&mut h, m), 0.7, 0.01);
}

#[test]
fn the_hunt_goes_for_the_next_foe_once_and_drains_nothing_for_a_while() {
    let mut h = tamer("fan_out", &["fan_out:b"], &["blotmastiff"]);
    let first = dummy(&mut h, 3.0, 0.0);
    let next = dummy(&mut h, 6.0, 0.0);
    let last = dummy(&mut h, 9.0, 0.0);
    still(&mut h);
    assert!(cast_own(&mut h));
    point(&mut h, first);
    h.set(80.0);
    assert!(cast_own(&mut h));
    point(&mut h, first);
    h.run(0.1);
    kill(&mut h, first);
    h.run(0.1);
    let a = h.i();
    assert!(pets::pointed(&h.w, a, usize::from(next.slot)));
    h.set(40.0);
    h.run(1.0);
    assert!(h.res() >= 40.0, "nothing drains: {}", h.res());
    // The one the hunt chose sets nothing off when it dies.
    h.run(2.5);
    kill(&mut h, next);
    h.run(0.1);
    assert!(!pets::pointed(&h.w, a, usize::from(last.slot)));
    let before = h.res();
    h.run(1.0);
    assert!(h.res() < before, "it drains on");
}

// ---------------------------------------------------------------------------------------------
// One life bar

#[test]
fn a_sweeping_blow_comes_off_the_one_bar_once_for_each_companion() {
    let mut h = tamer("sic", &["pack_leader"], &PACK);
    assert_eq!(live(&h), 3);
    let m = post(&mut h, 8.0, 8.0);
    let (before, max) = pool(&h);
    let hits = sweep(&mut h, m, 1.0);
    assert_eq!(hits.len(), 3, "once each");
    let total: u32 = hits.iter().sum();
    about(before - pool(&h).0, total as f32, 3.0);
    let f = pool(&h).0 / max;
    assert!(f < 1.0 && (0..3).all(|i| (pet(&h, i).hp / pet(&h, i).max_hp - f).abs() < 1.0e-3));
    // A blow on one comes off the bar of all: none falls alone.
    let (held, p) = (pool(&h).0, slot(&h, 1));
    let s = combat::striker(&h.w, usize::from(m.slot));
    let mult = 1.5 * pet(&h, 1).hp / 40.0;
    assert!(pets::hurt_by_monster(
        &mut h.w,
        s,
        p,
        mult,
        false,
        Element::Fire
    ));
    assert_eq!(live(&h), 3);
    assert!(
        held - pool(&h).0 > pet(&h, 1).hp * 0.9,
        "more than one holds"
    );
    // Sketching one again does not fill it.
    let f = pool(&h).0 / pool(&h).1;
    let a = h.i();
    pets::summon(&mut h.w, a, kind("blotmastiff"), 1);
    about(pool(&h).0 / pool(&h).1, f, 0.02);
}

#[test]
fn at_zero_the_pack_falls_together_and_nothing_brings_it_back_early() {
    let mut h = tamer("sketch_mastiff", &["pack_leader"], &PACK);
    let m = post(&mut h, 8.0, 8.0);
    still(&mut h);
    sweep(&mut h, m, 1000.0);
    assert_eq!(live(&h), 0);
    assert!(gone(&h) > 0);
    h.w.monsters.info[usize::from(m.slot)].atk = 0.0;
    h.run(1.0);
    ready(&mut h);
    assert!(!h.cast(), "nothing is sketched meanwhile");
    let a = h.i();
    pets::revive_all(&mut h.w, a);
    assert_eq!(live(&h), 0);
    // A save keeps the wait.
    let save = h.w.pet_save(h.slot());
    assert!(save.gone_s > 9.0);
    h.w.set_pets(h.slot(), &save);
    assert!(gone(&h) > 0 && live(&h) == 0);
    h.run(10.0);
    assert_eq!(live(&h), 0, "12 s");
    h.run(2.0);
    assert_eq!(live(&h), 3);
    let (hp, max) = pool(&h);
    about(hp, max, 0.01);
}

// ---------------------------------------------------------------------------------------------
// The great beast

#[test]
fn a_great_beast_is_the_only_companion_and_a_bigger_one() {
    let mut h = tamer("sketch_finch", &["full_page", "great_beast"], &[]);
    ready(&mut h);
    assert!(!h.cast(), "no finch beside a great beast");
    let a = h.i();
    pets::summon(&mut h.w, a, kind("blotmastiff"), 1);
    h.w.tick();
    assert_eq!(live(&h), 1);
    let usual = db().pets.rows()[kind("blotmastiff").index()].clone();
    about(pet(&h, 0).radius, usual.radius * usual.scale * 1.5, 1.0e-3);
    assert!(h.w.pet_is_great(slot(&h, 0)));
    // Others in the roster are let go.
    h.w.pets.owners[a].roster[1] = pets::RosterEntry {
        kind: Some(kind("quillfinch")),
        ..pets::RosterEntry::EMPTY
    };
    h.run(0.2);
    assert_eq!(live(&h), 1);
    assert!(h.w.pets.owners[a].roster[1].kind.is_none());
}

#[test]
fn a_blow_that_would_kill_fells_the_beast_instead() {
    let mut h = tamer("redraw", &["great_beast"], &["blotmastiff"]);
    let a = h.i();
    let bonus = |h: &Hero| h.w.avatars.build[h.i()].totals.more_of(StatId::DmgBasic);
    about(bonus(&h), 1.0, 1.0e-3);
    h.w.avatars.life[a].hp = 10.0;
    // Damage over time is no blow.
    combat::damage_avatar(
        &mut h.w,
        a,
        5,
        crate::zone::NONE,
        Element::Fire,
        event_flags::DOT,
    );
    assert!(pet(&h, 0).live());
    combat::damage_avatar(&mut h.w, a, 5000, crate::zone::NONE, Element::Physical, 0);
    assert!(!h.w.avatars.life[a].dead);
    assert!(h.w.avatars.life[a].hp >= 5.0);
    assert!(!pet(&h, 0).live());
    wait(&mut h.w, 1.0);
    about(bonus(&h), 1.6, 1.0e-3);
    // Redraw does not bring it back.
    assert!(cast_own(&mut h));
    assert_eq!(live(&h), 0);
    h.run(40.0);
    assert_eq!(live(&h), 0, "45 s");
    h.run(5.0);
    assert_eq!(live(&h), 1);
    about(bonus(&h), 1.0, 1.0e-3);
    // Without it the next such blow kills.
    let_go(&mut h, 0);
    combat::damage_avatar(
        &mut h.w,
        a,
        100_000,
        crate::zone::NONE,
        Element::Physical,
        0,
    );
    assert!(h.w.avatars.life[a].dead);
}

#[test]
fn a_beast_branch_is_fed_by_tandem_blows_alone() {
    let mut h = tamer_on(branched(), "ram", &[], &["blotmastiff"]);
    assert!(h.w.pet_is_great(slot(&h, 0)), "the branch's own effects");
    let m = dummy(&mut h, 3.0, 0.0);
    still(&mut h);
    park(&mut h, 0, m);
    let a = h.i();
    h.set(0.0);
    h.w.avatars.life[a].pet_icd = 0.0;
    assert!(pack_hits(&mut h, m, 1.0) > 0);
    resource::pet_hit(&mut h.w, a, 5.0);
    combat::gain(&mut h.w, a, 10.0, true);
    assert_eq!(h.res(), 0.0, "neither a pet's hit nor a cast's own");
    own_hit(&mut h, m);
    about(h.res(), 30.0 * h.w.avatars.build[a].derived.gen_mul, 1.0e-3);
    // Spent: the next blow of one side alone pays nothing.
    let after = h.res();
    own_hit(&mut h, m);
    assert_eq!(h.res(), after);
}

#[test]
fn the_ram_runs_its_lane_once_and_knocks_down_what_can_be() {
    let mut h = tamer("ram", &[], &["blotmastiff"]);
    still(&mut h);
    let p = slot(&h, 0);
    (h.w.pets.list[p].x, h.w.pets.list[p].z) = (AT.0 + 0.5, AT.1);
    let near_one = dummy(&mut h, 4.0, 0.0);
    let far_one = dummy(&mut h, 8.0, 0.6);
    let aside = dummy(&mut h, 6.0, 3.5);
    let past = dummy(&mut h, 13.5, 0.0);
    let boss = h.spawn(MonsterRank::Boss, 6.0, -0.8);
    let i = usize::from(boss.slot);
    h.w.monsters.info[i].atk = 0.0;
    h.w.monsters.info[i].speed_mul = 0.0;
    h.w.monsters.life[i].max_hp = super::warden_tests::POST;
    h.w.monsters.life[i].hp = super::warden_tests::POST;
    assert!(cast_at_foe(&mut h, near_one));
    let mut hits = [0; 5];
    let mut stunned = false;
    for _ in 0..20 {
        for (n, m) in [near_one, far_one, aside, past, boss]
            .into_iter()
            .enumerate()
        {
            hits[n] +=
                h.w.events()
                    .iter()
                    .filter(|e| {
                        e.kind == ZoneEventKind::Damage
                            && e.other == m.slot
                            && e.flags & event_flags::TO_MONSTER != 0
                            && e.flags & event_flags::DOT == 0
                    })
                    .count();
        }
        stunned |= h.foe_has(near_one, "stun");
        h.at_full_life();
        h.w.tick();
        still(&mut h);
    }
    assert_eq!(hits, [1, 1, 0, 0, 1]);
    assert!(stunned && !h.foe_has(boss, "stun"));
    assert!(h.w.pets.list[p].state != PetState::Charge);
    // Without a companion it is not cast.
    let_go(&mut h, 0);
    assert!(!cast_at_foe(&mut h, near_one));
}

#[test]
fn a_heavy_shoulder_stops_at_the_first_foe_and_carries_the_caster_there() {
    let mut h = tamer_on(branched(), "ram", &["ram:a"], &["blotmastiff"]);
    still(&mut h);
    let p = slot(&h, 0);
    (h.w.pets.list[p].x, h.w.pets.list[p].z) = (AT.0 + 0.5, AT.1);
    let second = dummy(&mut h, 8.0, 0.0);
    let first = dummy(&mut h, 5.0, 0.0);
    h.set(0.0);
    assert!(cast_at_foe(&mut h, second));
    h.run(1.0);
    assert!(life(&h, first) < super::warden_tests::POST);
    assert_eq!(life(&h, second), super::warden_tests::POST);
    assert!(near(h.at(), h.foe_at(first), 2.2), "{:?}", h.at());
    // One Tandem blow, though the hero struck nothing.
    let gen_mul = h.w.avatars.build[h.i()].derived.gen_mul;
    about(h.res(), 30.0 * gen_mul, 1.0e-3);
}

#[test]
fn a_ram_that_trades_places_readies_the_swap_once() {
    let mut h = tamer("ram", &["ram:b"], &["blotmastiff"]);
    still(&mut h);
    let p = slot(&h, 0);
    (h.w.pets.list[p].x, h.w.pets.list[p].z) = (AT.0 + 0.5, AT.1);
    let m = dummy(&mut h, 4.0, 0.0);
    dummy(&mut h, 7.0, 0.0);
    let scamper = skill_of(&h, "scamper");
    let i = h.i();
    let ord = usize::from(h.w.skills.ordinal[scamper.index()]);
    assert!(cast_at_foe(&mut h, m));
    h.w.skills.avatars[i].cooldowns[ord] = 100;
    h.run(0.2);
    assert_eq!(h.w.cooldown_ticks(h.slot(), scamper), 0);
    assert!(!h.foe_has(m, "stun"), "no knock-down");
    h.w.skills.avatars[i].cooldowns[ord] = 100;
    h.run(0.6);
    assert!(h.w.cooldown_ticks(h.slot(), scamper) > 0, "once a ram");
}

#[test]
fn a_ram_hurts_a_player_under_the_caps_and_moves_nobody() {
    let mut h = tamer("ram_players", &[], &["blotmastiff"]);
    still(&mut h);
    let b = rival(&mut h, 5.0);
    let j = usize::from(b);
    let p = slot(&h, 0);
    (h.w.pets.list[p].x, h.w.pets.list[p].z) = (AT.0 + 0.5, AT.1);
    let at = (h.w.avatars.mv[j].x, h.w.avatars.mv[j].z);
    let full = h.w.avatars.life[j].max_hp;
    h.w.avatars.life[j].hp = full;
    ready(&mut h);
    assert!(h.cast_at(1, 5.0, 0.0));
    let mut held = 0.0f32;
    for _ in 0..12 {
        h.w.tick();
        held = held.max(
            h.w.avatars.statuses[j]
                .get(h.w.keys.s.stun)
                .map_or(0.0, |s| s.left),
        );
    }
    let lost = full - h.w.avatars.life[j].hp;
    assert!(lost > 0.0 && lost <= full * 0.4 + 1.0, "{lost} of {full}");
    assert!(held > 0.0 && held <= 0.6, "{held}");
    assert!(near((h.w.avatars.mv[j].x, h.w.avatars.mv[j].z), at, 0.05));
}

#[test]
fn companions_hurt_players_by_the_scale_of_pvp_json() {
    assert_eq!(db().pvp.pet, 0.17);
    let lost = |scale: f32| {
        let mut new = content(false);
        new.pvp.pet = scale;
        let mut h = tamer_on(Box::leak(Box::new(new)), "sic", &[], &["blotmastiff"]);
        let b = rival(&mut h, 2.0);
        let a = h.i();
        let p = slot(&h, 0);
        h.w.pets.list[p].target = PetTarget::Avatar(b);
        h.w.pets.list[p].cd = 0.0;
        (h.w.pets.list[p].x, h.w.pets.list[p].z) = (AT.0 + 1.4, AT.1);
        pets::note_foe(&mut h.w, a, b);
        for _ in 0..40 {
            h.w.tick();
            let bite = h.w.events().iter().find(|e| {
                e.kind == ZoneEventKind::Damage
                    && e.other == b
                    && e.flags & event_flags::FROM_AVATAR != 0
            });
            if let Some(e) = bite {
                return e.value as f32;
            }
        }
        0.0
    };
    let (one, three) = (lost(0.17), lost(0.51));
    assert!(one > 0.0);
    about(three / one, 3.0, 0.4);
}

// ---------------------------------------------------------------------------------------------
// The Sketch button

fn roster(h: &mut Hero, kinds: &[&str]) -> OpResult {
    let mut picks = [None; 3];
    for (p, key) in picks.iter_mut().zip(kinds) {
        *p = Some(kind(key));
    }
    let a = h.i();
    orders::set_roster(&mut h.w, a, picks)
}

fn kinds_out(h: &Hero) -> Vec<PetId> {
    let mut out: Vec<PetId> = (0..3)
        .map(|i| pet(h, i))
        .filter(pets::Pet::live)
        .map(|p| p.kind)
        .collect();
    out.sort_unstable_by_key(|k| k.0);
    out
}

#[test]
fn the_sketch_button_draws_the_chosen_roster() {
    let mut h = tamer("sketch_mastiff", &["full_page"], &[]);
    // No roster: the skill's own companion, as ever.
    assert!(cast_own(&mut h));
    assert_eq!(kinds_out(&h), [kind("blotmastiff")]);
    assert_eq!(
        roster(&mut h, &["blotmastiff"; 2]),
        OpResult::Locked,
        "cap 1"
    );
    let want = ["quillfinch", "quillfinch", "hatchbeetle"];
    assert_eq!(roster(&mut h, &want), OpResult::Ok);
    assert!(cast_own(&mut h));
    let mut expected = want.map(kind);
    expected.sort_unstable_by_key(|k| k.0);
    assert_eq!(kinds_out(&h), expected);
    // All out: only the weakest is sketched again.
    let generations = |h: &Hero| [0, 1, 2].map(|i| pet(h, i).generation);
    let before = generations(&h);
    let p = slot(&h, 1);
    h.w.pets.list[p].hp *= 0.2;
    assert!(cast_own(&mut h));
    let after = generations(&h);
    assert_eq!((0..3).filter(|&i| before[i] != after[i]).count(), 1);
    assert_ne!(before[1], after[1]);
    // The save keeps the roster.
    let save = h.w.pet_save(h.slot());
    assert_eq!(save.picks, want.map(|k| Some(kind(k))));
    let again = h.w.pet_save(h.slot());
    h.w.set_pets(h.slot(), &again);
    assert_eq!(h.w.pet_squad(h.slot()).unwrap().roster, save.picks);
    // A skill not learned is no pick.
    let a = h.i();
    let mut sheet = h.w.avatars.sheet[a];
    let moth = skill_of(&h, "sketch_moth");
    let tree = build_tree(fixture(), sheet.class_id);
    sheet.tree.set_rank(tree.find_skill_node(moth).unwrap(), 0);
    h.w.set_sheet(h.slot(), &sheet);
    assert_eq!(roster(&mut h, &["smudgemoth"]), OpResult::Locked);
}

#[test]
fn the_roster_is_chosen_by_an_operation_and_the_button_holds_one_slot() {
    let mut h = tamer("sketch_mastiff", &[], &[]);
    let me = h.slot();
    let finch = skill_of(&h, "sketch_finch");
    let mastiff = skill_of(&h, "sketch_mastiff");
    let op = |w: &mut ZoneWorld, op| {
        w.apply(&[ZoneCommand {
            avatar: me,
            kind: ZoneCommandKind::Progress(op),
        }]);
        w.tick();
    };
    op(
        &mut h.w,
        ProgressOp::SetRoster {
            roster: [Some(kind("quillfinch")), None, None],
        },
    );
    assert_eq!(
        h.w.pet_squad(me).unwrap().roster,
        [Some(kind("quillfinch")), None, None]
    );
    // Another of the button's skills moves the button rather than taking a second slot.
    op(
        &mut h.w,
        ProgressOp::SetBar {
            slot: 3,
            skill: Some(finch),
        },
    );
    let bar = h.w.avatars.sheet[h.i()].bar;
    assert_eq!(bar[3], Some(finch));
    assert!(!bar.contains(&Some(mastiff)));
    let mut two = bar;
    two[4] = Some(mastiff);
    crate::rpg::sketch::one_button(fixture(), &mut two);
    assert_eq!((two[3], two[4]), (Some(finch), None));
}

// ---------------------------------------------------------------------------------------------
// The tick

#[test]
fn the_orders_allocate_nothing_in_the_tick() {
    for (nodes, count) in [
        (&["fan_out:a", "pack_leader"][..], false),
        (&["fan_out:a", "pack_leader"][..], true),
    ] {
        let mut h = tamer("fan_out", nodes, &PACK);
        let foes = ring(&mut h);
        let sheet = {
            let mut s = h.w.avatars.sheet[h.i()];
            s.bar[2] = Some(skill_of(&h, "ram"));
            s
        };
        h.w.set_sheet(h.slot(), &sheet);
        let me = h.slot();
        let cast = |slot, m: MonsterRef| {
            [ZoneCommand {
                avatar: me,
                kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
                    slot,
                    target: Some(m),
                    point: None,
                }),
            }]
        };
        let commands = [cast(1, foes[0]), cast(2, foes[0]), cast(1, foes[0])];
        for t in 0..120 {
            h.at_full_life();
            h.set(60.0);
            if t % 40 == 0 {
                ready(&mut h);
            }
            let info = measure(|| {
                if t % 40 == 0 {
                    h.w.apply(&commands[t / 40]);
                }
                h.w.tick();
            });
            assert!(!count || info.count_total == 0, "tick {t}: {info:?}");
        }
        assert!(
            foes.iter()
                .any(|&m| dead(&h, m) || life(&h, m) < super::warden_tests::POST)
        );
    }
}
