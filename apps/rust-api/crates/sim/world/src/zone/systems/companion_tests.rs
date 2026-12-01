//! The story companion (mmo.md §13.10): unlocked by its quest's flag, out only while its avatar
//! is solo, three roles with their trees and gear, and a save that brings it back.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use rb_sim_content::common::{Element, MonsterRank, Rarity};
use rb_sim_content::ids::{ClassId, ItemBaseId, MonsterId};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;

use super::*;
use crate::rpg::build::CharacterSheet;
use crate::zone::systems::combat;
use crate::zone::systems::pets::PetTarget;
use crate::zone::systems::pets::tests::{db, open_ground, world};
use crate::zone::systems::pvp::Duel;
use crate::zone::world::{InvOp, ZoneCommand, ZoneCommandKind, ZoneEventKind, event_flags};

const GUARD: u8 = 0;
const ARCHER: u8 = 1;
const MENDER: u8 = 2;

fn sheet(class: &str, level: u8) -> CharacterSheet {
    let class = ClassId(db().classes.find(class).unwrap() as u16);
    let mut rng = Pcg32::new(2, 1);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), class, &mut rng, &mut uid);
    s.level = level;
    s
}

fn unlock(w: &mut ZoneWorld, a: usize) {
    let flag = db().flags.find(UNLOCK_FLAG).unwrap();
    let mut log = *w.quests(a as u16).unwrap();
    log.flags.set(flag);
    w.set_quests(a as u16, &log);
}

/// A solo avatar of `class` at `level` with its companion out.
fn hired(class: &str, level: u8) -> (ZoneWorld, usize, usize, (f32, f32)) {
    let mut w = world(7);
    let (x, z) = open_ground();
    let a = w.join_avatar(&sheet(class, level), x, z).unwrap() as usize;
    unlock(&mut w, a);
    w.tick();
    let p = w.pets.companion_slot(a);
    (w, a, p, (x, z))
}

fn take(w: &mut ZoneWorld, a: usize, role: u8, nodes: &[u8]) {
    assert_eq!(set_role(w, a, role), OpResult::Ok);
    for &n in nodes {
        assert_eq!(learn(w, a, n), OpResult::Ok, "node {n}");
    }
    w.tick();
}

/// A sproutling whose life does not run out.
fn dummy(w: &mut ZoneWorld, x: f32, z: f32) -> usize {
    let id = MonsterId(db().monsters.find("sproutling").unwrap() as u16);
    let m = w
        .spawn_monster(id, MonsterRank::Normal, 30, x, z)
        .unwrap()
        .slot as usize;
    w.monsters.life[m].max_hp = 1.0e9;
    w.monsters.life[m].hp = 1.0e9;
    m
}

fn item(uid: u64, base: &str, rarity: Rarity, ilvl: u16) -> ItemInstance {
    let base = ItemBaseId(db().item_bases.find(base).unwrap() as u16);
    ItemInstance::new(uid, base, rarity, ilvl)
}

/// A base of `slot` in the content.
fn base_of(slot: BaseSlot) -> &'static str {
    &db()
        .item_bases
        .rows()
        .iter()
        .find(|b| b.slot == slot)
        .unwrap()
        .key
}

fn body_numbers(w: &ZoneWorld, a: usize) -> PetNumbers {
    numbers(w, a, usize::from(w.pets.hired[a].role)).unwrap()
}

#[test]
fn it_comes_only_after_its_quest_and_never_to_a_tamer() {
    let mut w = world(7);
    let (x, z) = open_ground();
    let a = w.join_avatar(&sheet("warden", 12), x, z).unwrap() as usize;
    w.tick();
    let p = w.pets.companion_slot(a);
    assert!(!w.pets.list[p].used);
    assert_eq!(w.companion_view(a as u16), None);
    assert_eq!(set_role(&mut w, a, ARCHER), OpResult::Disabled);
    unlock(&mut w, a);
    w.tick();
    assert!(w.pets.list[p].live());
    assert_eq!(role_of(w.pets.list[p].kind), Some(0));

    let (w, a, p, _) = hired("tamer", 12);
    assert!(!w.pets.list[p].used, "a tamer keeps its pets instead");
    assert_eq!(w.companion_view(a as u16), None);
}

#[test]
fn it_follows_a_solo_avatar() {
    let (mut w, a, p, (x, z)) = hired("warden", 12);
    w.avatars.mv[a].z = z + 10.0;
    for _ in 0..80 {
        w.tick();
    }
    let body = &w.pets.list[p];
    assert!(
        len2(body.x - x, body.z - (z + 10.0)) < 4.0 * 4.0,
        "{body:?}"
    );
}

#[test]
fn it_steps_back_in_a_party_and_returns_with_its_life() {
    let (mut w, a, p, _) = hired("warden", 12);
    w.pets.list[p].hp = w.pets.list[p].max_hp * 0.5;
    w.set_party(a as u16, 7);
    w.tick();
    assert!(!w.pets.list[p].used);
    assert!(w.companion_view(a as u16).unwrap().stepped_back);
    for _ in 0..40 {
        w.tick();
    }
    assert!(!w.pets.list[p].used, "it stays back while the party lasts");
    w.set_party(a as u16, 0);
    w.tick();
    let body = &w.pets.list[p];
    assert!(body.live());
    let frac = body.hp / body.max_hp;
    assert!((frac - 0.5).abs() < 0.02, "{frac}");
    assert!(!w.companion_view(a as u16).unwrap().stepped_back);
}

#[test]
fn it_keeps_out_of_player_fights() {
    let (mut w, a, p, (x, z)) = hired("warden", 12);
    let b = w.join_avatar(&sheet("warden", 12), x + 3.0, z).unwrap() as usize;
    let hp = w.pets.list[p].hp;
    pets::hit_by_avatar(&mut w, b, p, 500.0, rb_sim_content::common::Element::Fire);
    assert_eq!(w.pets.list[p].hp, hp);
    w.pvp.per[a].duel = Duel {
        with: b as u16,
        phase: DuelPhase::Fight,
        ..Duel::NONE
    };
    assert!(stepped_back(&w, a), "a duel is between two players");
}

#[test]
fn a_guard_draws_monsters_onto_itself_and_sweeps_with_its_last_node() {
    let (mut w, a, p, (x, z)) = hired("warden", 40);
    take(&mut w, a, GUARD, &[0, 1, 2, 3]);
    let m = dummy(&mut w, x + 2.0, z);
    let mut drew = false;
    for _ in 0..200 {
        w.avatars.life[a].hp = w.avatars.life[a].max_hp;
        w.pets.list[p].hp = w.pets.list[p].max_hp;
        w.avatars.act[a].target = w.monster_ref(m as u16);
        w.tick();
        drew |= usize::from(w.monsters.ai[m].pet) == p + 1;
    }
    assert!(drew, "the guard holds the monster's attention");
    // The sweep: a second foe beside the target is hit by the same swing.
    let (mx, mz) = (w.monsters.pos[m].x, w.monsters.pos[m].z);
    let other = dummy(&mut w, mx + 0.8, mz);
    w.pets.list[p].x = mx - 1.0;
    w.pets.list[p].z = mz;
    w.pets.list[p].target = PetTarget::Monster(w.monster_ref(m as u16).unwrap());
    let n = body_numbers(&w, a);
    let d = &db().companions.get(0).unwrap().body;
    let before = w.monsters.life[other].hp;
    pets::land_attack(&mut w, a, p, d, &n);
    assert!(w.monsters.life[other].hp < before);
}

/// Issue #294: the client tells the companion's blows from its avatar's by this bit.
#[test]
fn its_blows_are_marked_as_its_own_and_the_avatars_are_not() {
    let (mut w, a, p, (x, z)) = hired("warden", 40);
    take(&mut w, a, GUARD, &[0, 1, 2, 3]);
    let m = dummy(&mut w, x + 2.0, z);
    dummy(&mut w, x + 2.8, z);
    w.pets.list[p].x = x + 1.0;
    w.pets.list[p].z = z;
    w.pets.list[p].target = PetTarget::Monster(w.monster_ref(m as u16).unwrap());
    let n = body_numbers(&w, a);
    let d = &db().companions.get(usize::from(GUARD)).unwrap().body;
    let marks = |w: &ZoneWorld, from: usize| -> Vec<bool> {
        w.events()[from..]
            .iter()
            .filter(|e| e.kind == ZoneEventKind::Damage)
            .map(|e| {
                assert_eq!(usize::from(e.actor), a, "the avatar has the credit");
                e.flags & event_flags::BY_COMPANION != 0
            })
            .collect()
    };
    let from = w.events().len();
    pets::land_attack(&mut w, a, p, d, &n);
    let swing = marks(&w, from);
    assert!(swing.len() >= 2, "the bite and its sweep");
    assert!(swing.iter().all(|&mine| mine));
    let from = w.events().len();
    combat::damage_monster(&mut w, m, 10, Some(a as u16), Element::Physical, 0);
    assert_eq!(marks(&w, from), [false]);
}

#[test]
fn an_archer_shoots_from_afar_and_pierces_with_its_last_node() {
    let (mut w, a, p, (x, z)) = hired("warden", 40);
    take(&mut w, a, ARCHER, &[0, 1, 2, 3]);
    assert_eq!(role_of(w.pets.list[p].kind), Some(usize::from(ARCHER)));
    let m = dummy(&mut w, x + 5.0, z);
    let behind = dummy(&mut w, x + 7.0, z);
    w.pets.list[p].x = x;
    w.pets.list[p].z = z;
    w.pets.list[p].target = PetTarget::Monster(w.monster_ref(m as u16).unwrap());
    let n = body_numbers(&w, a);
    let d = &db().companions.get(usize::from(ARCHER)).unwrap().body;
    let (first, second) = (w.monsters.life[m].hp, w.monsters.life[behind].hp);
    pets::land_attack(&mut w, a, p, d, &n);
    assert!(w.monsters.life[m].hp < first, "five units away");
    assert!(w.monsters.life[behind].hp < second, "and through");
}

#[test]
fn a_mender_heals_its_avatar_and_itself_and_shields_with_its_last_node() {
    let (mut w, a, p, _) = hired("warden", 40);
    take(&mut w, a, MENDER, &[0, 1, 2, 3]);
    let n = body_numbers(&w, a);
    let d = &db().companions.get(usize::from(MENDER)).unwrap().body;
    let max = w.avatars.life[a].max_hp;
    w.avatars.life[a].hp = max * 0.4;
    w.avatars.life[a].barrier = 0.0;
    pets::land_attack(&mut w, a, p, d, &n);
    assert!(w.avatars.life[a].hp > max * 0.4);
    assert!(w.avatars.life[a].barrier > 0.0, "the dry margin");
    w.avatars.life[a].hp = max;
    w.pets.list[p].hp = w.pets.list[p].max_hp * 0.3;
    let before = w.pets.list[p].hp;
    pets::land_attack(&mut w, a, p, d, &n);
    assert!(w.pets.list[p].hp > before, "it mends itself");
}

#[test]
fn tree_points_come_with_levels_and_nodes_need_the_ones_before() {
    let (mut w, a, _, _) = hired("warden", 8);
    assert_eq!(learn(&mut w, a, 1), OpResult::Locked);
    assert_eq!(learn(&mut w, a, 0), OpResult::Ok);
    assert_eq!(learn(&mut w, a, 0), OpResult::MaxRank);
    assert_eq!(learn(&mut w, a, 1), OpResult::NoPoints);
    assert_eq!(learn(&mut w, a, 9), OpResult::NothingThere);
    w.avatars.sheet[a].level = 18;
    assert_eq!(learn(&mut w, a, 1), OpResult::Ok);
    // Each role keeps its own picks.
    assert_eq!(set_role(&mut w, a, ARCHER), OpResult::Ok);
    assert_eq!(w.companion_view(a as u16).unwrap().free, 2);
    assert_eq!(reset_tree(&mut w, a), OpResult::NothingToRefund);
    assert_eq!(set_role(&mut w, a, GUARD), OpResult::Ok);
    assert_eq!(w.companion_view(a as u16).unwrap().picks, 0b11);
    assert_eq!(reset_tree(&mut w, a), OpResult::Ok);
    assert_eq!(w.companion_view(a as u16).unwrap().free, 2);
    // A save's picks the tree or the points do not allow are dropped.
    let def = db().companions.get(0).unwrap();
    assert_eq!(legal_picks(def, 0b1000, 4), 0, "no path to it");
    assert_eq!(legal_picks(def, 0b1111, 2), 0b0011);
}

#[test]
fn the_weapon_adds_damage_and_the_relic_life_through_the_inventory_ops() {
    let (mut w, a, p, _) = hired("warden", 20);
    let plain = body_numbers(&w, a);
    let bag = &mut w.avatars.sheet[a].inventory.bag;
    *bag = [None; BAG_SIZE];
    // A staff: no warden weapon, and the companion takes it all the same.
    bag[0] = Some(item(900, base_of(BaseSlot::Weapon), Rarity::Rare, 20));
    bag[1] = Some(item(901, base_of(BaseSlot::Amulet), Rarity::Magic, 10));
    bag[2] = Some(item(902, base_of(BaseSlot::Helm), Rarity::Magic, 10));
    bag[3] = Some(item(903, base_of(BaseSlot::Ring), Rarity::Magic, 60));
    assert_eq!(equip(&mut w, a, 2), OpResult::WrongSlot);
    assert_eq!(equip(&mut w, a, 3), OpResult::CannotEquip);
    assert_eq!(equip(&mut w, a, 9), OpResult::NothingThere);
    // Through the avatar's command, as the client sends it.
    w.apply(&[ZoneCommand {
        avatar: a as u16,
        kind: ZoneCommandKind::Inventory(InvOp::CompanionEquip { bag: 0 }),
    }]);
    w.tick();
    assert_eq!(equip(&mut w, a, 1), OpResult::Ok);
    let inv = &w.avatars.sheet[a].inventory;
    assert_eq!(inv.companion[WEAPON].unwrap().uid, 900);
    assert_eq!(inv.companion[RELIC].unwrap().uid, 901);
    assert!(inv.bag[0].is_none() && inv.bag[1].is_none());
    let geared = body_numbers(&w, a);
    // Rare at level: +20 %. Magic at half the level: +7.5 %.
    assert!((geared.damage / plain.damage - 1.20).abs() < 0.001);
    assert!((geared.max_hp / plain.max_hp - 1.075).abs() < 0.001);
    w.tick();
    assert!((w.pets.list[p].max_hp - geared.max_hp).abs() < 0.1);
    assert_eq!(unequip(&mut w, a, 0), OpResult::Ok);
    assert_eq!(w.avatars.sheet[a].inventory.bag[0].unwrap().uid, 900);
    assert_eq!(unequip(&mut w, a, 0), OpResult::NothingThere);
    let bag = &mut w.avatars.sheet[a].inventory.bag;
    for (i, s) in bag.iter_mut().enumerate() {
        *s = Some(item(
            1000 + i as u64,
            base_of(BaseSlot::Helm),
            Rarity::Common,
            1,
        ));
    }
    assert_eq!(unequip(&mut w, a, 1), OpResult::BagFull);
}

#[test]
fn a_fallen_companion_gets_up_after_its_timer() {
    let (mut w, a, p, _) = hired("warden", 12);
    pets::owner_fell(&mut w, a);
    assert!(w.pets.list[p].dead);
    assert!(w.pets.hired[a].down > 0);
    assert_eq!(w.companion_view(a as u16).unwrap().hp, 0.0);
    let ticks = w.pets.hired[a].down;
    for _ in 0..ticks / 2 {
        w.tick();
    }
    assert!(!w.pets.list[p].live());
    for _ in 0..ticks {
        w.tick();
    }
    assert!(w.pets.list[p].live());
}

#[test]
fn its_save_round_trips_role_tree_life_and_the_down_timer() {
    let (mut w, a, p, (x, z)) = hired("warden", 40);
    take(&mut w, a, ARCHER, &[0, 2]);
    w.pets.list[p].hp = w.pets.list[p].max_hp * 0.25;
    let saved = w.companion_save(a as u16);
    assert_eq!(saved.role, ARCHER);
    assert_eq!(saved.picks, [0, 0b101, 0]);
    assert!((saved.hp - 0.25).abs() < 0.001);

    // Another room: the sheet (with the gear) and the quest flag come from the same record.
    let mut next = world(9);
    let sheet = w.avatars.sheet[a];
    let b = next.join_avatar(&sheet, x, z).unwrap() as usize;
    unlock(&mut next, b);
    next.set_companion(b as u16, &saved);
    assert_eq!(next.companion_save(b as u16), saved);
    next.tick();
    let body = next.pets.list[next.pets.companion_slot(b)];
    assert!(body.live());
    assert_eq!(role_of(body.kind), Some(usize::from(ARCHER)));
    assert!((body.hp / body.max_hp - 0.25).abs() < 0.01);

    pets::owner_fell(&mut w, a);
    let down = w.companion_save(a as u16);
    assert!(down.down_s > 1.0);
    next.set_companion(b as u16, &down);
    next.tick();
    assert!(!next.pets.list[next.pets.companion_slot(b)].used);
    let left = next.companion_save(b as u16).down_s;
    assert!(left > 0.0 && left <= down.down_s);
}

#[test]
fn leaving_empties_the_body_for_the_next_avatar() {
    let (mut w, a, p, (x, z)) = hired("warden", 12);
    assert_eq!(set_role(&mut w, a, MENDER), OpResult::Ok);
    w.leave(a as u16);
    assert!(!w.pets.list[p].used);
    let b = w.join_avatar(&sheet("warden", 12), x, z).unwrap() as usize;
    assert_eq!(b, a);
    w.tick();
    assert!(!w.pets.list[p].used);
    assert_eq!(w.companion_save(b as u16), CompanionSave::EMPTY);
}
