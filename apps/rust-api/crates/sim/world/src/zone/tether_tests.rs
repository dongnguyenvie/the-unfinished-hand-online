//! The tethers (`docs/specs/mmo.md` §15.14, issue #403) on a fixture: the shipped content with the
//! Tamer's rows of the two branches that tie lines, at numbers of the tests' own. Their upgrade forks
//! are the fixture rows' upgrades, written as content would write them.

use std::sync::OnceLock;

use allocation_counter::measure;
use rb_sim_content::combat::{
    Behavior, Effect, ParamDef, ParamOp, Power, ResourceRule, SkillDef, Targeting,
};
use rb_sim_content::common::{Element, MonsterRank, SkillCategory};
use rb_sim_content::ids::{ParamId, SkillId};
use rb_sim_content::num::Num;
use rb_sim_content::{ContentDb, Table};

use super::skill_rule_tests::{AT, Hero, db, status_id};
use super::warden_tests::{POST, life, post};
use crate::rpg::tree::build_tree;
use crate::zone::state::{AiState, MonsterRef, NONE};
use crate::zone::systems::pvp::{PkMode, PvpRestore};
use crate::zone::systems::tether::{self, NO_END, Tied, end_kind, rule};
use crate::zone::systems::zones::{self, ZoneEntry, ZoneTarget};
use crate::zone::systems::{combat, pets, status};
use crate::zone::world::{ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

/// The parameter names the tethers read, which `content/params.json` gets with the first row that
/// uses one.
const PARAMS: [&str; 34] = [
    "tether",
    "tetherBreak",
    "tetherPvpBreak",
    "tetherSlack",
    "tetherPull",
    "tetherCount",
    "tetherLess",
    "tetherSlow",
    "tetherNear",
    "tetherShare",
    "tetherLeap",
    "onTether",
    "setOn",
    "setOnEvery",
    "setOnBlow",
    "tetherAlly",
    "tetherSplash",
    "tetherSplashRange",
    "tetherSplashFoes",
    "tetherReach",
    "tetherOneWay",
    "tetherHit",
    "tetherHitMax",
    "tetherTangle",
    "tetherTurn",
    "tetherOver",
    "tetherPass",
    "tetherGather",
    "tetherGatherMax",
    "tetherKeepTurn",
    "setOnPack",
    "setOnPackRange",
    "setOnSnap",
    "setOnBlowMul",
];

fn param(db: &ContentDb, key: &str) -> ParamId {
    ParamId(db.params.find(key).expect(key) as u16)
}

fn set(db: &ContentDb, s: &mut SkillDef, params: &[(&str, f32)]) {
    for &(key, v) in params {
        let id = param(db, key);
        s.params.0.retain(|(k, _)| *k != id);
        s.params.0.push((id, v));
    }
    s.params.0.sort_by_key(|(k, _)| *k);
}

/// One upgrade fork: what it sets (`false`) or adds (`true`) on its own skill.
fn fork(db: &ContentDb, skill: SkillId, rows: &[(&str, bool, f32)]) -> Power {
    Power {
        effects: rows
            .iter()
            .map(|&(key, add, v)| Effect::Param {
                skill: Some(skill),
                tag: None,
                key: param(db, key),
                op: if add { ParamOp::Add } else { ParamOp::Set },
                value: Num::constant(v),
            })
            .collect(),
    }
}

fn fixture() -> &'static ContentDb {
    static DB: OnceLock<ContentDb> = OnceLock::new();
    DB.get_or_init(|| {
        let old = db();
        let mut new = old.clone();
        let mut params = old.params.rows().to_vec();
        for key in PARAMS {
            if old.params.find(key).is_none() {
                params.push(ParamDef {
                    key: key.to_owned(),
                });
            }
        }
        new.params = Table::new(params);

        // A monster fights only once somebody picked the fight.
        let mut monsters = old.monsters.rows().to_vec();
        monsters[old.monsters.find("cragling").unwrap()].aggro = 0.0;
        new.monsters = Table::new(monsters);

        let tamer = old.classes.find("tamer").unwrap();
        let mut classes = old.classes.rows().to_vec();
        classes[tamer].resource.rules = vec![ResourceRule::OnTetherHit {
            amount: 12.0,
            icd: 0.0,
        }];
        new.classes = Table::new(classes);

        let mut rows = old.skills.rows().to_vec();
        let find = |key: &str| old.skills.find(key).expect(key);
        // The tests have their own rows and resource rules, whatever branches the Tamer ships.
        let class = old.classes.find("tamer").unwrap();
        for s in rows.iter_mut().filter(|s| s.class.index() == class) {
            s.branch = None;
        }
        let bound = rows[find("bound")].clone();
        // A new row from Bound's, with the test's own numbers.
        let mut add = |key: &str,
                       behavior: Behavior,
                       targeting: Targeting,
                       range: f32,
                       numbers: &[(&str, f32)],
                       forks: [&[(&str, bool, f32)]; 2]| {
            let at = rows.iter().position(|s| s.key == key).unwrap_or(rows.len());
            let id = SkillId(at as u16);
            let mut s = bound.clone();
            s.key = key.to_owned();
            s.category = SkillCategory::Core;
            s.behavior = behavior;
            s.targeting = targeting;
            s.range = range;
            s.players = targeting != Targeting::Own;
            s.params.0.clear();
            set(&new, &mut s, &[("castTime", 0.2)]);
            set(&new, &mut s, numbers);
            s.upgrades = forks.map(|f| fork(&new, id, f));
            if at < rows.len() {
                rows[at] = s;
            } else {
                rows.push(s);
            }
        };
        add(
            "back_to_back",
            Behavior::Tether,
            Targeting::Own,
            0.0,
            &[("tether", 1.0), ("tetherBreak", 6.0), ("duration", 6.0)],
            [
                &[
                    ("duration", false, 15.0),
                    ("tetherBreak", false, 4.0),
                    ("drain", false, 4.0),
                ],
                &[
                    ("tetherBreak", false, 10.0),
                    ("tetherNear", false, 10.0),
                    ("duration", false, 4.0),
                    ("tetherShare", false, 0.75),
                    ("tetherOneWay", false, 1.0),
                ],
            ],
        );
        add(
            "the_lead",
            Behavior::Tether,
            Targeting::Enemy,
            8.0,
            &[
                ("tether", 2.0),
                ("tetherBreak", 12.0),
                ("tetherPvpBreak", 8.0),
                ("drain", 5.0),
                ("tetherLess", 0.1),
            ],
            [
                &[("tetherHit", false, 0.6), ("drain", false, 7.0)],
                &[
                    ("tetherReach", false, 4.0),
                    ("tetherBreak", false, 16.0),
                    ("drain", false, 3.0),
                    ("tetherPull", false, 0.0),
                ],
            ],
        );
        add(
            "the_string",
            Behavior::Tether,
            Targeting::Direction,
            8.0,
            &[
                ("tether", 2.0),
                ("tetherCount", 5.0),
                ("duration", 6.0),
                ("tetherBreak", 12.0),
                ("tetherPvpBreak", 8.0),
            ],
            [
                &[("tetherTangle", false, 0.5), ("duration", false, 5.0)],
                &[
                    ("tetherPull", false, 0.0),
                    ("tetherTurn", false, 4.0),
                    ("setOnBlow", false, 0.6),
                ],
            ],
        );
        add(
            "set_them_on",
            Behavior::Tether,
            Targeting::Direction,
            14.0,
            &[("setOn", 3.0), ("setOnEvery", 10.0), ("setOnBlow", 0.6)],
            [
                &[
                    ("setOn", false, 6.0),
                    ("setOnSnap", false, 1.0),
                    ("setOnBlowMul", false, 1.5),
                ],
                &[("setOnPack", false, 4.0), ("setOnPackRange", false, 5.0)],
            ],
        );
        add(
            "reel_in",
            Behavior::Leap,
            Targeting::Direction,
            12.0,
            &[
                ("tetherLeap", 1.0),
                ("distance", 8.0),
                ("radius", 2.6),
                ("coef", 0.8),
            ],
            [&[("tetherOver", false, 4.0)], &[("tetherPass", false, 6.0)]],
        );
        let whip = find("whipcrack");
        set(
            &new,
            &mut rows[whip],
            &[("onTether", 1.0), ("radius", 3.0), ("cost", 0.0)],
        );
        rows[whip].upgrades = [
            fork(
                &new,
                SkillId(whip as u16),
                &[("tetherGather", false, 5.0), ("more", true, -0.25)],
            ),
            fork(
                &new,
                SkillId(whip as u16),
                &[("tetherKeepTurn", false, 1.5)],
            ),
        ];

        // Bonded Hand: the held foe counts as a companion.
        let hand = old.key_passives.find("bonded_hand").unwrap();
        let mut keys = old.key_passives.rows().to_vec();
        let lead = SkillId(rows.iter().position(|s| s.key == "the_lead").unwrap() as u16);
        let bonded = [
            ("tetherAlly", false, 1.0),
            ("tetherSplash", false, 0.5),
            ("tetherSplashRange", false, 3.0),
            ("tetherSplashFoes", false, 4.0),
        ];
        keys[hand].effects.extend(fork(&new, lead, &bonded).effects);
        new.key_passives = Table::new(keys);
        new.skills = Table::new(rows);
        new
    })
}

fn hero(skill: &str) -> Hero {
    Hero::on(fixture(), skill, &[], false)
}

/// A hero with fork `node` (`the_lead:a`).
fn forked(node: &str) -> Hero {
    let skill = node.split(':').next().unwrap();
    Hero::on(fixture(), skill, &[node], false)
}

fn id(key: &str) -> SkillId {
    SkillId(fixture().skills.find(key).expect(key) as u16)
}

/// Puts `skill` in bar slot 1, ready.
fn take_up(h: &mut Hero, skill: &str) {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.bar[1] = Some(id(skill));
    h.w.set_sheet(h.slot(), &sheet);
    let i = h.i();
    h.w.skills.avatars[i].cooldowns = Default::default();
    h.w.avatars.act[i].cast = None;
}

/// Casts `skill` at `dx, dz` and runs past its hit point. False when it was not cast.
fn cast(h: &mut Hero, skill: &str, dx: f32, dz: f32) -> bool {
    take_up(h, skill);
    let did = h.cast_at(1, dx, dz);
    h.run(0.4);
    did
}

/// A monster that outlives the test, does no harm and only moves when it is moved.
fn dummy(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = post(h, dx, dz);
    let i = usize::from(m.slot);
    h.w.monsters.info[i].speed_mul = 0.0;
    h.w.monsters.ai[i].scd = 1.0e9;
    m
}

/// Avatar `a` picks a fight with `m`.
fn engage(h: &mut Hero, a: u16, m: MonsterRef) {
    let i = usize::from(m.slot);
    h.w.monsters.threat[i].add(a, 1.0);
    h.w.monsters.ai[i].provoked = true;
    h.w.monsters.ai[i].target = a;
}

/// A [`dummy`] the hero fights.
fn prey(h: &mut Hero, dx: f32, dz: f32) -> MonsterRef {
    let m = dummy(h, dx, dz);
    let a = h.slot();
    engage(h, a, m);
    m
}

fn boss(h: &mut Hero, dx: f32) -> MonsterRef {
    let m = h.spawn(MonsterRank::Boss, dx, 0.0);
    let i = usize::from(m.slot);
    h.w.monsters.life[i].max_hp = POST;
    h.w.monsters.life[i].hp = POST;
    h.w.monsters.info[i].atk = 0.0;
    h.w.monsters.info[i].speed_mul = 0.0;
    h.w.monsters.ai[i].scd = 1.0e9;
    let a = h.slot();
    engage(h, a, m);
    m
}

fn tied(h: &Hero) -> Vec<Tied> {
    h.w.tethered(h.slot()).collect()
}

/// Moves the hero by `step` a tick for `ticks`, its life and resource topped up.
fn walk(h: &mut Hero, step: (f32, f32), ticks: u32) {
    for _ in 0..ticks {
        let i = h.i();
        h.w.avatars.mv[i].x += step.0;
        h.w.avatars.mv[i].z += step.1;
        h.set(100.0);
        h.at_full_life();
        h.w.tick();
    }
}

fn stand(h: &mut Hero, seconds: f32) {
    walk(h, (0.0, 0.0), (seconds * 20.0).ceil() as u32);
}

fn x_of(h: &Hero, m: MonsterRef) -> f32 {
    h.foe_at(m).0 - AT.0
}

fn miraged(h: &Hero, m: MonsterRef) -> bool {
    h.foe_has(m, "miraged")
}

fn lost(h: &Hero, m: MonsterRef) -> f32 {
    POST - life(h, m)
}

/// A second player `dx` east, both free to fight.
fn rival(h: &mut Hero, dx: f32) -> u16 {
    let mut sheet = h.w.avatars.sheet[h.i()];
    sheet.level = 50;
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

// ---------------------------------------------------------------------------------------------
// The drag

#[test]
fn walking_away_drags_a_fought_foe_and_an_idle_one_cannot_be_hooked() {
    let mut h = hero("the_lead");
    let m = dummy(&mut h, 6.0, 0.0);
    assert!(!cast(&mut h, "the_lead", 6.0, 0.0), "an idle foe");
    assert_eq!((tied(&h), h.res()), (vec![], 100.0));
    let a = h.slot();
    engage(&mut h, a, m);
    assert!(cast(&mut h, "the_lead", 6.0, 0.0));
    assert_eq!(tied(&h), [Tied::Monster(m)]);
    // Coming closer drags nothing; walking past where it was hooked does.
    walk(&mut h, (0.2, 0.0), 5);
    assert!((x_of(&h, m) - 6.0).abs() < 0.01);
    walk(&mut h, (-0.2, 0.0), 25);
    assert!((x_of(&h, m) - 2.0).abs() < 0.3, "{}", x_of(&h, m));
}

#[test]
fn a_party_members_foe_can_be_hooked() {
    let mut h = hero("the_lead");
    let sheet = h.w.avatars.sheet[h.i()];
    let b = h.w.join_avatar(&sheet, AT.0, AT.1 + 2.0).unwrap();
    let m = dummy(&mut h, 6.0, 0.0);
    engage(&mut h, b, m);
    assert!(!cast(&mut h, "the_lead", 6.0, 0.0), "a stranger's foe");
    h.w.set_party(h.slot(), 7);
    h.w.set_party(b, 7);
    assert!(cast(&mut h, "the_lead", 6.0, 0.0));
}

#[test]
fn an_elite_follows_at_half_speed_and_a_boss_stays_and_deals_less() {
    let moved = |rank| {
        let mut h = hero("the_lead");
        let m = h.spawn(rank, 6.0, 0.0);
        let i = usize::from(m.slot);
        h.w.monsters.life[i].hp = POST;
        h.w.monsters.life[i].max_hp = POST;
        h.w.monsters.info[i].atk = 0.0;
        h.w.monsters.info[i].speed_mul = 0.0;
        h.w.monsters.ai[i].scd = 1.0e9;
        let a = h.slot();
        engage(&mut h, a, m);
        assert!(cast(&mut h, "the_lead", 6.0, 0.0));
        walk(&mut h, (-0.4, 0.0), 10);
        6.0 - x_of(&h, m)
    };
    let (normal, elite) = (moved(MonsterRank::Normal), moved(MonsterRank::Elite));
    assert!(normal > 3.6, "{normal}");
    assert!((elite - 2.0).abs() < 0.2, "{elite}");

    let mut h = hero("the_lead");
    let m = boss(&mut h, 6.0);
    assert!(cast(&mut h, "the_lead", 6.0, 0.0));
    walk(&mut h, (-0.2, 0.0), 10);
    assert!((x_of(&h, m) - 6.0).abs() < 0.01);
    assert_eq!(tether::eased(&h.w, h.i(), m.slot, 1000), 900);
    walk(&mut h, (-1.0, 0.0), 8);
    assert!(tied(&h).is_empty());
    assert_eq!(tether::eased(&h.w, h.i(), m.slot, 1000), 1000);
}

#[test]
fn a_drag_stays_inside_the_leash_and_does_not_go_through_walls() {
    let mut h = hero("the_lead");
    let m = prey(&mut h, 6.0, 0.0);
    assert!(cast(&mut h, "the_lead", 6.0, 0.0));
    let leash = h.w.cfg.leash();
    let mut far = 0.0_f32;
    for _ in 0..90 {
        walk(&mut h, (-0.35, 0.0), 1);
        far = far.max(6.0 - x_of(&h, m));
        assert!(far <= leash, "{far}");
    }
    assert!(far > 15.0, "{far}");

    let mut h = Hero::on(fixture(), "the_lead", &[], true);
    let behind = prey(&mut h, 5.0, 0.0);
    assert!(!cast(&mut h, "the_lead", 5.0, 0.0), "through a wall");
    h.w.monsters.pos[usize::from(behind.slot)].x = AT.0 - 4.0;
    assert!(cast(&mut h, "the_lead", -4.0, 0.0));
    walk(&mut h, (0.5, 0.0), 14);
    assert!(h.foe_at(behind).0 < 93.0, "{}", h.foe_at(behind).0);
}

#[test]
fn a_line_ends_with_its_stretch_its_drain_its_time_and_either_end() {
    let hooked = |skill: &str| {
        let mut h = hero(skill);
        let m = prey(&mut h, 5.0, 0.0);
        assert!(cast(&mut h, skill, 5.0, 0.0));
        assert_eq!(tied(&h), [Tied::Monster(m)]);
        (h, m)
    };
    // Stretched.
    let (mut h, _) = hooked("the_lead");
    let i = h.i();
    h.w.avatars.mv[i].x -= 9.0;
    h.w.tick();
    assert!(tied(&h).is_empty());
    let gone =
        h.w.events()
            .iter()
            .find(|e| e.kind == ZoneEventKind::Tether)
            .unwrap();
    assert_eq!(gone.value & 0xFFFF, 0);
    // Out of resource: 5 a second.
    let (mut h, _) = hooked("the_lead");
    h.set(10.0);
    h.run(1.5);
    assert_eq!(tied(&h).len(), 1);
    h.run(1.0);
    assert!(tied(&h).is_empty() && h.res() >= 0.0);
    // Time up.
    let (mut h, _) = hooked("the_string");
    h.run(5.0);
    assert_eq!(tied(&h).len(), 1);
    h.run(1.0);
    assert!(tied(&h).is_empty());
    // The foe dies; its slot's next monster is not held.
    let (mut h, m) = hooked("the_lead");
    let a = h.slot();
    combat::damage_monster(
        &mut h.w,
        usize::from(m.slot),
        2_000_000,
        Some(a),
        Element::Physical,
        0,
    );
    h.w.tick();
    assert!(tied(&h).is_empty());
    // The caster falls.
    let (mut h, _) = hooked("the_lead");
    let i = h.i();
    combat::damage_avatar(&mut h.w, i, 1_000_000, NONE, Element::Physical, 0);
    assert!(tied(&h).is_empty());
    // The caster changes zone.
    let (mut h, _) = hooked("the_lead");
    let i = h.i();
    zones::leave(&mut h.w, i, ZoneTarget::Exit, ZoneEntry::Door { site: 0 });
    h.w.tick();
    assert!(tied(&h).is_empty());
    // The caster disconnects between two ticks: the next one tells it.
    let (mut h, _) = hooked("the_lead");
    let a = h.slot();
    h.w.leave(a);
    h.w.tick();
    assert!(
        h.w.events()
            .iter()
            .any(|e| e.kind == ZoneEventKind::Tether && e.actor == a && e.value & 0xFFFF == 0)
    );
    // The monster gives up.
    let (mut h, m) = hooked("the_lead");
    let i = usize::from(m.slot);
    h.w.monsters.ai[i].state = AiState::Home;
    h.w.monsters.ai[i].hx += 20.0;
    h.w.monsters.threat[i].clear();
    h.w.tick();
    assert!(tied(&h).is_empty());
}

#[test]
fn a_line_is_told_with_its_ends_and_again_while_it_holds() {
    let mut h = hero("the_lead");
    let m = prey(&mut h, 5.0, 0.0);
    take_up(&mut h, "the_lead");
    assert!(h.cast_at(1, 5.0, 0.0));
    let mut told = Vec::new();
    for _ in 0..90 {
        h.set(100.0);
        h.w.tick();
        told.extend(
            h.w.events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Tether)
                .copied(),
        );
    }
    assert!(told.len() >= 3, "{}", told.len());
    let e = told[0];
    assert_eq!((e.actor, e.other), (h.slot(), m.slot));
    assert_eq!(e.flags, event_flags::TO_MONSTER);
    assert_eq!((e.a, e.b), (12.0, f32::from(id("the_lead").0)));
    assert_eq!(e.value & 0xFFFF, u32::from(NO_END));
    assert_eq!(e.value >> 16 & 7, 0);
    assert_eq!(e.value >> 19 & 3, u32::from(rule::DRAG));
    assert_eq!(e.value >> 21 & 3, u32::from(end_kind::MONSTER));
}

#[test]
fn the_whole_string_holds_five_that_all_follow() {
    let mut h = hero("the_string");
    let foes: Vec<_> = (0..6)
        .map(|i| prey(&mut h, 4.0 + i as f32 * 0.5, i as f32 - 3.0))
        .collect();
    let from: Vec<_> = foes.iter().map(|&m| x_of(&h, m)).collect();
    assert!(cast(&mut h, "the_string", 5.0, 0.0));
    assert_eq!(tied(&h).len(), 5);
    walk(&mut h, (-0.25, 0.0), 24);
    let followed = foes
        .iter()
        .zip(&from)
        .filter(|&(&m, &x)| x - x_of(&h, m) > 3.0)
        .count();
    assert_eq!(followed, 5);
}

// ---------------------------------------------------------------------------------------------
// Players

#[test]
fn a_player_is_slowed_while_held_and_never_moved() {
    let mut h = hero("the_lead");
    let b = rival(&mut h, 5.0);
    assert!(cast(&mut h, "the_lead", 5.0, 0.0));
    assert_eq!(tied(&h), [Tied::Avatar(b)]);
    let slow = status_id("slow");
    let at = h.w.avatars.mv[usize::from(b)];
    walk(&mut h, (-0.2, 0.0), 12);
    let held = h.w.avatars.statuses[usize::from(b)].get(slow).copied();
    assert!(held.is_some_and(|s| s.potency <= 0.3 + 1.0e-6));
    let now = h.w.avatars.mv[usize::from(b)];
    assert_eq!((now.x, now.z), (at.x, at.z));
    // Past 8 m it lets go, and the slow runs out.
    walk(&mut h, (-0.2, 0.0), 8);
    assert!(tied(&h).is_empty());
    stand(&mut h, 0.7);
    assert!(!h.w.avatars.statuses[usize::from(b)].has(slow));
    // Nor is a player ever turned on anybody.
    walk(&mut h, (0.2, 0.0), 20);
    assert!(cast(&mut h, "the_lead", 5.0, 0.0));
    assert!(!cast(&mut h, "set_them_on", 5.0, 0.0));
    // A player who leaves is let go.
    h.w.leave(b);
    h.w.tick();
    assert!(tied(&h).is_empty());
}

// ---------------------------------------------------------------------------------------------
// The shared line

/// A hero with its Mastiff drawn and back to back with it, and a monster that hits for 200.
fn paired(node: Option<&str>) -> (Hero, usize, MonsterRef) {
    let mut h = match node {
        Some(node) => forked(node),
        None => hero("back_to_back"),
    };
    assert!(cast(&mut h, "sketch_mastiff", 2.0, 0.0));
    stand(&mut h, 1.5);
    h.set(100.0);
    let p = (0..h.w.pets.list.len())
        .find(|&p| h.w.pets.list[p].live() && h.w.pets.list[p].owner == h.slot())
        .expect("a mastiff");
    place(&mut h, p, 1.5);
    assert!(cast(&mut h, "back_to_back", 0.0, 0.0));
    let m = dummy(&mut h, -9.0, 9.0);
    h.w.monsters.info[usize::from(m.slot)].atk = 200.0;
    (h, p, m)
}

fn place(h: &mut Hero, p: usize, dx: f32) {
    let (x, z) = h.at();
    (h.w.pets.list[p].x, h.w.pets.list[p].z) = (x + dx, z);
    h.w.pets.list[p].max_hp = 1.0e5;
    h.w.pets.list[p].hp = 1.0e5;
}

/// What the hero and its companion lose to one blow of `m` that lands, on the hero or on the pet.
fn blow(h: &mut Hero, p: usize, m: MonsterRef, on_pet: bool) -> (f32, f32) {
    for _ in 0..50 {
        h.at_full_life();
        let i = h.i();
        let before = (h.hp(), h.w.pets.list[p].hp);
        let s = combat::striker(&h.w, usize::from(m.slot));
        if on_pet {
            pets::hurt_by_monster(&mut h.w, s, p, 1.0, false, Element::Physical);
        } else {
            combat::hurt_avatar(&mut h.w, s, i, 1.0, false, Element::Physical);
        }
        let took = (before.0 - h.hp(), before.1 - h.w.pets.list[p].hp);
        if took.0 > 0.0 || took.1 > 0.0 {
            return took;
        }
    }
    panic!("no blow landed");
}

#[test]
fn back_to_back_splits_every_blow_on_either_within_four_metres() {
    let (mut h, p, m) = paired(None);
    assert_eq!(tied(&h).len(), 1);
    place(&mut h, p, 3.0);
    for on_pet in [false, true] {
        let (me, it) = blow(&mut h, p, m, on_pet);
        assert!(me > 0.0 && (me - it).abs() <= 1.5, "{on_pet}: {me} {it}");
    }
    // Past 4 m the line holds but splits nothing; past 6 m it breaks.
    place(&mut h, p, 5.3);
    assert_eq!(blow(&mut h, p, m, false).1, 0.0);
    assert_eq!(blow(&mut h, p, m, true).0, 0.0);
    place(&mut h, p, 9.0);
    h.w.tick();
    assert!(tied(&h).is_empty());
    // 6 s.
    let (mut h, p, _) = paired(None);
    for _ in 0..130 {
        place(&mut h, p, 1.5);
        stand(&mut h, 0.05);
    }
    assert!(tied(&h).is_empty());
}

#[test]
fn firm_stand_breaks_at_four_and_trading_places_takes_one_way() {
    let (mut h, p, _) = paired(Some("back_to_back:a"));
    place(&mut h, p, 6.0);
    h.w.tick();
    assert!(tied(&h).is_empty());

    let (mut h, p, m) = paired(Some("back_to_back:b"));
    place(&mut h, p, 8.0);
    let (me, it) = blow(&mut h, p, m, false);
    assert!((it - 3.0 * me).abs() <= 4.0 && me > 0.0, "{me} {it}");
    assert_eq!(blow(&mut h, p, m, true).0, 0.0);
}

// ---------------------------------------------------------------------------------------------
// Set Them On

/// Two foes 1.2 m apart, the first held and able to hurt, the second the hero's foe too.
fn pair(h: &mut Hero) -> (MonsterRef, MonsterRef) {
    let a = prey(h, 2.0, 0.0);
    h.w.monsters.info[usize::from(a.slot)].atk = 100.0;
    let b = dummy(h, 3.4, 0.0);
    assert!(cast(h, "the_lead", 2.0, 0.0));
    assert_eq!(tied(h), [Tied::Monster(a)]);
    (a, b)
}

#[test]
fn a_held_foe_set_on_its_neighbour_strikes_it_and_rests_ten_seconds() {
    let mut h = hero("set_them_on");
    let (a, b) = pair(&mut h);
    assert!(cast(&mut h, "set_them_on", 2.0, 0.0));
    assert!(miraged(&h, a) && !miraged(&h, b));
    let hp = h.max_hp();
    let i = h.i();
    h.w.avatars.life[i].hp = hp;
    for _ in 0..50 {
        h.set(100.0);
        h.w.tick();
    }
    assert!(lost(&h, b) > 0.0, "it struck its neighbour");
    assert_eq!(h.hp(), hp, "and nobody else");
    assert!(!cast(&mut h, "set_them_on", 2.0, 0.0), "it rests");
    stand(&mut h, 10.0);
    assert!(cast(&mut h, "set_them_on", 2.0, 0.0));
}

#[test]
fn a_turned_foe_walks_to_the_neighbour_it_was_set_on() {
    let mut h = hero("set_them_on");
    let a = prey(&mut h, 2.0, 0.0);
    let i = usize::from(a.slot);
    h.w.monsters.info[i].atk = 100.0;
    h.w.monsters.info[i].speed_mul = 1.0;
    let b = dummy(&mut h, 2.0, 5.0);
    assert!(cast(&mut h, "the_lead", 2.0, 0.0));
    assert!(cast(&mut h, "set_them_on", 2.0, 0.0));
    stand(&mut h, 2.5);
    assert!(lost(&h, b) > 0.0, "{:?}", h.foe_at(a));
}

#[test]
fn a_lone_boss_takes_one_tandem_blow_instead() {
    let mut h = hero("set_them_on");
    let m = boss(&mut h, 3.0);
    assert!(cast(&mut h, "the_lead", 3.0, 0.0));
    assert!(cast(&mut h, "set_them_on", 3.0, 0.0));
    let once = lost(&h, m);
    assert!(once > 0.0 && !miraged(&h, m));
    assert!(!cast(&mut h, "set_them_on", 3.0, 0.0));
    assert_eq!(lost(&h, m), once);
}

#[test]
fn fierce_bite_snaps_the_line_when_the_turn_ends() {
    let mut h = forked("set_them_on:a");
    let (a, _) = pair(&mut h);
    assert!(cast(&mut h, "set_them_on", 2.0, 0.0));
    stand(&mut h, 4.5);
    assert!(miraged(&h, a) && tied(&h).len() == 1);
    stand(&mut h, 1.5);
    assert!(tied(&h).is_empty());
    // A lone boss: one blow, and the line snaps at once.
    let mut h = forked("set_them_on:a");
    let m = boss(&mut h, 3.0);
    assert!(cast(&mut h, "the_lead", 3.0, 0.0));
    assert!(cast(&mut h, "set_them_on", 3.0, 0.0));
    assert!(lost(&h, m) > 0.0 && tied(&h).is_empty());
}

#[test]
fn the_other_way_round_the_pack_attacks_the_held_one() {
    let mut h = forked("set_them_on:b");
    let a = prey(&mut h, 3.0, 0.0);
    let others: Vec<_> = (0..5)
        .map(|i| {
            let m = prey(&mut h, 3.0 + (i as f32 - 2.0) * 0.5, 1.3);
            h.w.monsters.info[usize::from(m.slot)].atk = 50.0;
            m
        })
        .collect();
    assert!(cast(&mut h, "the_lead", 3.0, 0.0));
    assert_eq!(tied(&h), [Tied::Monster(a)]);
    assert!(cast(&mut h, "set_them_on", 3.0, 0.0));
    assert!(!miraged(&h, a));
    assert_eq!(others.iter().filter(|&&m| miraged(&h, m)).count(), 4);
    stand(&mut h, 2.5);
    assert!(lost(&h, a) > 0.0);
    assert!(others.iter().all(|&m| lost(&h, m) == 0.0));
}

// ---------------------------------------------------------------------------------------------
// Leap, area, resource, companion

#[test]
fn reel_in_leaps_along_the_line_and_needs_one() {
    let mut h = hero("reel_in");
    prey(&mut h, 7.0, 0.0);
    assert!(!cast(&mut h, "reel_in", -5.0, 0.0), "no line");
    assert!(cast(&mut h, "the_lead", 7.0, 0.0));
    assert!(cast(&mut h, "reel_in", -5.0, 0.0), "whatever the aim");
    stand(&mut h, 0.6);
    let x = h.at().0 - AT.0;
    assert!((5.0..6.6).contains(&x), "{x}");
}

#[test]
fn vaulting_lash_lands_behind_the_foe_and_the_lead_passes_on() {
    let mut h = forked("reel_in:a");
    prey(&mut h, 5.0, 0.0);
    assert!(cast(&mut h, "the_lead", 5.0, 0.0));
    assert!(cast(&mut h, "reel_in", 5.0, 0.0));
    stand(&mut h, 0.6);
    let x = h.at().0 - AT.0;
    assert!((x - 9.0).abs() < 0.6, "{x}");

    let mut h = forked("reel_in:b");
    prey(&mut h, 5.0, 0.0);
    assert!(cast(&mut h, "the_lead", 5.0, 0.0));
    prey(&mut h, 5.0, 2.0);
    let elite = prey(&mut h, 5.0, -4.0);
    h.w.monsters.info[usize::from(elite.slot)].rank = MonsterRank::Elite;
    assert!(cast(&mut h, "reel_in", 5.0, 0.0));
    stand(&mut h, 0.6);
    assert_eq!(tied(&h), [Tied::Monster(elite)]);
}

#[test]
fn whipcrack_is_centred_on_the_held_foe() {
    let mut h = hero("whipcrack");
    let held = prey(&mut h, 6.0, 0.0);
    let by_it = dummy(&mut h, 7.5, 0.0);
    let by_me = dummy(&mut h, -1.5, 0.0);
    assert!(cast(&mut h, "the_lead", 6.0, 0.0));
    assert!(cast(&mut h, "whipcrack", -3.0, 0.0));
    assert!(lost(&h, held) > 0.0 && lost(&h, by_it) > 0.0);
    assert_eq!(lost(&h, by_me), 0.0);
    // Without a line it is the swing it was.
    let i = h.i();
    h.w.avatars.mv[i].x -= 20.0;
    h.w.tick();
    h.w.avatars.mv[i].x += 20.0;
    assert!(cast(&mut h, "whipcrack", -3.0, 0.0));
    assert!(lost(&h, by_me) > 0.0);
}

#[test]
fn whipcrack_forks_gather_the_pack_or_keep_the_turn() {
    let mut h = forked("whipcrack:a");
    let held = prey(&mut h, 6.0, 0.0);
    let far = dummy(&mut h, 6.0, 4.5);
    assert!(cast(&mut h, "the_lead", 6.0, 0.0));
    assert!(cast(&mut h, "whipcrack", 6.0, 0.0));
    let (a, b) = (h.foe_at(held), h.foe_at(far));
    assert!((a.1 - b.1).abs() < 1.6, "{a:?} {b:?}");
    assert!(lost(&h, far) > 0.0);

    let mut h = forked("whipcrack:b");
    let (a, b) = pair(&mut h);
    assert!(cast(&mut h, "set_them_on", 2.0, 0.0));
    let before = h.foe_left(a, "miraged");
    let hurt = lost(&h, a);
    assert!(cast(&mut h, "whipcrack", 2.0, 0.0));
    // Longer by 1.5 s, less the 0.4 s the cast took to run.
    assert!(h.foe_left(a, "miraged") > before + 0.9);
    assert_eq!(lost(&h, a), hurt);
    assert!(lost(&h, b) > 0.0);
    let longer = h.foe_left(a, "miraged");
    assert!(cast(&mut h, "whipcrack", 2.0, 0.0));
    assert!(h.foe_left(a, "miraged") < longer, "once a turn");
}

#[test]
fn lashing_the_held_foe_gives_resource() {
    let gain = |hooked: bool| {
        let mut h = hero("the_string");
        prey(&mut h, 2.0, 0.0);
        if hooked {
            assert!(cast(&mut h, "the_string", 2.0, 0.0));
        }
        h.set(20.0);
        assert!(h.cast_at(0, 2.0, 0.0));
        h.run(0.5);
        h.res() - 20.0
    };
    assert!((gain(true) - gain(false) - 12.0).abs() < 0.01);
}

#[test]
fn with_bonded_hand_the_held_foe_is_a_companion() {
    let mut h = hero("the_lead");
    let tree = build_tree(fixture(), h.w.avatars.sheet[0].class_id);
    let mut sheet = h.w.avatars.sheet[h.i()];
    assert!(sheet.tree.set_by_key(fixture(), &tree, "bonded_hand", 1));
    h.w.set_sheet(h.slot(), &sheet);
    let held = prey(&mut h, 2.0, 0.0);
    // Beside the held one and out of the lash's arc: only the splash reaches it.
    let beside = dummy(&mut h, 2.0, 2.4);
    let apart = dummy(&mut h, 2.0, 7.0);
    assert!(cast(&mut h, "the_lead", 2.0, 0.0));
    let (a, b) = (lost(&h, held), lost(&h, beside));
    assert!(h.cast_at(0, 2.0, 0.0));
    h.run(0.5);
    let (a, b) = (lost(&h, held) - a, lost(&h, beside) - b);
    assert!(a > 0.0 && (b - a * 0.5).abs() <= 1.0, "{a} {b}");
    assert_eq!(lost(&h, apart), 0.0);
    // The caster's blow and the held foe's on one monster: a Tandem strike.
    let i = h.i();
    assert!(!pets::tandem_mark(
        &mut h.w,
        i,
        usize::from(apart.slot),
        false
    ));
    tether::ally_struck(&mut h.w, i, usize::from(held.slot), usize::from(apart.slot));
    assert!(lost(&h, apart) > 0.0);
}

// ---------------------------------------------------------------------------------------------
// The other forks

#[test]
fn a_heavy_knot_bumps_what_the_foe_is_dragged_into() {
    let mut h = forked("the_lead:a");
    prey(&mut h, 6.0, 0.0);
    // Three on each side of the way.
    let others: Vec<_> = (0..6)
        .map(|i| {
            let side = if i % 2 == 0 { 1.2 } else { -1.2 };
            dummy(&mut h, 5.4 - (i / 2) as f32 * 1.2, side)
        })
        .collect();
    assert!(cast(&mut h, "the_lead", 6.0, 0.0));
    walk(&mut h, (-0.2, 0.0), 18);
    let bumped = others.iter().filter(|&&m| lost(&h, m) > 0.0).count();
    assert_eq!(bumped, 5, "five a second");
}

#[test]
fn a_slack_line_reaches_twelve_and_drags_nothing() {
    let mut h = forked("the_lead:b");
    let m = prey(&mut h, 11.5, 0.0);
    assert!(cast(&mut h, "the_lead", 11.5, 0.0));
    walk(&mut h, (-0.2, 0.0), 15);
    assert_eq!(tied(&h).len(), 1);
    assert!((x_of(&h, m) - 11.5).abs() < 0.01);
}

#[test]
fn a_tangled_pack_is_thrown_together_when_the_leads_end() {
    let mut h = forked("the_string:a");
    let a = prey(&mut h, 4.0, -4.0);
    let b = prey(&mut h, 4.0, 4.0);
    assert!(cast(&mut h, "the_string", 4.0, 0.0));
    stand(&mut h, 4.0);
    assert_eq!((tied(&h).len(), lost(&h, a)), (2, 0.0));
    stand(&mut h, 1.2);
    assert!(tied(&h).is_empty());
    assert!(lost(&h, a) > 0.0 && lost(&h, b) > 0.0);
    assert!((h.foe_at(a).1 - h.foe_at(b).1).abs() < 2.0);
}

#[test]
fn leads_that_turn_set_their_foes_on_each_other() {
    let mut h = forked("the_string:b");
    let a = prey(&mut h, 3.0, -0.6);
    let b = prey(&mut h, 3.0, 0.6);
    for m in [a, b] {
        h.w.monsters.info[usize::from(m.slot)].atk = 50.0;
    }
    assert!(cast(&mut h, "the_string", 3.0, 0.0));
    assert!(miraged(&h, a) && miraged(&h, b));
    stand(&mut h, 2.5);
    assert!(lost(&h, a) > 0.0 && lost(&h, b) > 0.0);
    assert!(
        !cast(&mut h, "set_them_on", 3.0, 0.0),
        "that was their turn"
    );
    let mut h = forked("the_string:b");
    let m = boss(&mut h, 3.0);
    assert!(cast(&mut h, "the_string", 3.0, 0.0));
    assert!(lost(&h, m) > 0.0 && !miraged(&h, m));
}

// ---------------------------------------------------------------------------------------------
// The tick

#[test]
fn lines_allocate_nothing_and_replay_to_the_same_state() {
    let run = |count: bool| {
        let mut h = forked("the_string:a");
        let tree = build_tree(fixture(), h.w.avatars.sheet[0].class_id);
        let mut sheet = h.w.avatars.sheet[h.i()];
        for node in ["bonded_hand", "the_lead:a", "reel_in:b", "whipcrack:a"] {
            assert!(sheet.tree.set_by_key(fixture(), &tree, node, 1));
        }
        h.w.set_sheet(h.slot(), &sheet);
        assert!(cast(&mut h, "sketch_mastiff", 2.0, 0.0));
        stand(&mut h, 1.0);
        let load = [
            "back_to_back",
            "the_lead",
            "set_them_on",
            "whipcrack",
            "reel_in",
            "the_string",
        ];
        for skill in load {
            let (x, z) = h.at();
            for k in 0..6 {
                let (dx, dz) = (x - AT.0 + 2.0 + k as f32 * 0.7, z - AT.1 + (k % 3) as f32);
                let m = prey(&mut h, dx, dz);
                h.w.monsters.info[usize::from(m.slot)].atk = 5.0;
            }
            take_up(&mut h, skill);
            h.set(100.0);
            let cmd = [ZoneCommand {
                avatar: h.slot(),
                kind: ZoneCommandKind::Cast(crate::zone::systems::skills::CastRequest {
                    slot: 1,
                    target: None,
                    point: Some((x + 3.0, z)),
                }),
            }];
            for t in 0..120 {
                h.at_full_life();
                h.set(100.0);
                let i = h.i();
                h.w.avatars.mv[i].x -= 0.04;
                let info = measure(|| {
                    if t == 0 {
                        h.w.apply(&cmd);
                    }
                    h.w.tick();
                });
                assert!(
                    !count || info.count_total == 0,
                    "{skill}, tick {t}: {info:?}"
                );
            }
        }
        h.w.state_hash()
    };
    assert_eq!(run(true), run(false));
}

/// Only blows are shared: damage over time stays where it is.
#[test]
fn damage_over_time_is_not_shared() {
    let (mut h, p, _) = paired(None);
    place(&mut h, p, 1.5);
    let burn = status_id("burn");
    let i = h.i();
    status::apply_avatar(&mut h.w, i, burn, 2.0, 20.0, 1);
    let mut ticked = 0;
    for _ in 0..30 {
        place(&mut h, p, 1.5);
        h.at_full_life();
        h.w.tick();
        let events = h.w.events();
        assert!(events.iter().all(|e| e.kind != ZoneEventKind::PetHurt));
        ticked += events
            .iter()
            .filter(|e| e.kind == ZoneEventKind::Damage && e.flags & event_flags::DOT != 0)
            .count();
    }
    assert!(ticked > 0);
}
