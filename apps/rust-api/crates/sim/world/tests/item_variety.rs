//! Item variety (docs/content/variety.md): the drop tables of bases, uniques and sets across the
//! zones, and set bonuses in the compiled build.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::sync::LazyLock;

use rb_sim_content::common::{ItemKind, Rarity};
use rb_sim_content::ids::{ClassId, ItemBaseId, MonsterId, UniqueId, ZoneId};
use rb_sim_content::{Content, ContentDb, Keyed};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::{CharacterSheet, compile_build, set_pieces};
use rb_sim_world::rpg::inventory::{EquipSlot, slots_for};
use rb_sim_world::rpg::items::{
    DropSource, ItemInstance, RollOptions, base_drops, generate_item, unique_weight, usable_by,
};
use rb_sim_world::rpg::stats::StatId;

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn db() -> &'static ContentDb {
    &CONTENT.db
}

/// The 49 zones of the map.
fn placed() -> impl Iterator<Item = (ZoneId, &'static str, [u8; 2])> {
    db().zones
        .rows()
        .iter()
        .enumerate()
        .filter(|(_, z)| z.at.is_some() && !z.jail)
        .map(|(i, z)| (ZoneId(i as u16), z.key(), z.band))
}

fn unique(key: &str) -> UniqueId {
    UniqueId(db().uniques.find(key).unwrap() as u16)
}

fn class(key: &str) -> ClassId {
    ClassId(db().classes.find(key).unwrap() as u16)
}

fn here(zone: ZoneId) -> DropSource {
    DropSource {
        zone: Some(zone),
        monster: None,
    }
}

#[test]
fn every_zone_has_bases_of_its_own_in_its_level_band() {
    assert_eq!(placed().count(), 49);
    for (zone, key, [lo, hi]) in placed() {
        let regional = db().item_bases.rows().iter().any(|b| {
            !b.zones.is_empty() && (lo..=hi).any(|l| base_drops(b, u16::from(l), here(zone)))
        });
        assert!(regional, "{key}: no regional base drops at {lo}..={hi}");
    }
}

#[test]
fn the_new_content_has_the_asked_for_size() {
    let regional = db()
        .item_bases
        .rows()
        .iter()
        .filter(|b| !b.zones.is_empty())
        .count();
    assert!(regional >= 30, "{regional} new bases");
    let named = db()
        .uniques
        .rows()
        .iter()
        .filter(|u| u.set.is_none() && !(u.zones.is_empty() && u.monsters.is_empty()))
        .count();
    assert_eq!(named, 12, "named uniques with sources");
    assert_eq!(db().item_sets.len(), 4);
    for i in 0..db().item_sets.len() {
        let pieces = db()
            .uniques
            .rows()
            .iter()
            .filter(|u| u.set.is_some_and(|s| s.index() == i))
            .count();
        assert_eq!(pieces, 3, "set {i}");
    }
}

#[test]
fn random_drops_keep_to_level_bands_zones_and_sources() {
    let classes = ["warden", "emberwright", "strider", "glossator"].map(class);
    let mut rng = Pcg32::new(11, 1);
    let mut bases = BTreeSet::new();
    let mut uniques = BTreeSet::new();
    for (zone, key, [lo, hi]) in placed() {
        for i in 0..600u32 {
            let level = u16::from(lo) + (i % u32::from(hi - lo + 1)) as u16;
            let rarity = if i % 3 == 0 {
                Rarity::Unique
            } else {
                Rarity::Rare
            };
            let item = generate_item(
                db(),
                &mut rng,
                u64::from(i + 1),
                &RollOptions {
                    ilvl: level,
                    rarity: Some(rarity),
                    // Every third roll is a unique: the class turns over three times slower.
                    class_id: Some(classes[(i / 3) as usize % classes.len()]),
                    source: here(zone),
                    ..RollOptions::default()
                },
            );
            if let Some(u) = item.unique {
                let def = db().uniques.get(u.index()).unwrap();
                assert!(
                    unique_weight(def, level, here(zone)) > 0.0,
                    "{key} {level}: unique {}",
                    def.key
                );
                uniques.insert(u.0);
            } else {
                let def = db().item_bases.get(item.base.index()).unwrap();
                assert!(
                    base_drops(def, level, here(zone)),
                    "{key} {level}: base {}",
                    def.key
                );
                assert!(!def.special, "{}", def.key);
                bases.insert(item.base.0);
            }
        }
    }
    // Everything that can drop at random did, somewhere on the map.
    for (i, b) in db().item_bases.rows().iter().enumerate() {
        if !b.special {
            assert!(bases.contains(&(i as u16)), "base {} never dropped", b.key);
        }
    }
    for (i, u) in db().uniques.rows().iter().enumerate() {
        // Some uniques come only from a monster (below).
        if !u.zones.is_empty() || u.monsters.is_empty() {
            assert!(
                uniques.contains(&(i as u16)),
                "unique {} never dropped",
                u.key
            );
        }
    }
}

#[test]
fn a_sourced_unique_comes_from_its_zones_and_monsters_only() {
    let redline = db().uniques.get(unique("redline").index()).unwrap();
    let colossus = MonsterId(db().monsters.find("overdrawn_colossus").unwrap() as u16);
    let sanguine = ZoneId(db().zones.find("redfield").unwrap() as u16);
    let meadow = ZoneId(db().zones.find("larkmeadow").unwrap() as u16);
    let boss = DropSource {
        zone: None,
        monster: Some(colossus),
    };
    assert!(unique_weight(redline, 60, here(sanguine)) > 0.0);
    assert!(unique_weight(redline, 60, boss) > 0.0);
    assert_eq!(unique_weight(redline, 60, here(meadow)), 0.0);
    assert_eq!(unique_weight(redline, 60, DropSource::default()), 0.0);
    assert_eq!(
        unique_weight(redline, 20, here(sanguine)),
        0.0,
        "below its level"
    );
    // The old uniques have no sources and still come from anywhere.
    let starglass = db().uniques.get(unique("starglass").index()).unwrap();
    assert!(unique_weight(starglass, 30, DropSource::default()) > 0.0);
    // Naming a unique (a quest reward) ignores sources.
    let item = generate_item(
        db(),
        &mut Pcg32::new(5, 1),
        1,
        &RollOptions {
            ilvl: 3,
            rarity: Some(Rarity::Unique),
            unique: Some(unique("redline")),
            ..RollOptions::default()
        },
    );
    assert_eq!(item.unique, Some(unique("redline")));
}

#[test]
fn a_level_past_the_cap_still_rolls_a_base() {
    let any = db()
        .item_bases
        .rows()
        .iter()
        .filter(|b| base_drops(b, 120, DropSource::default()))
        .count();
    assert!(any > 0);
}

#[test]
fn every_class_finds_a_weapon_in_every_zone() {
    for (zone, key, [lo, _]) in placed() {
        for name in ["warden", "emberwright", "strider"] {
            let cls = db().classes.get(class(name).index()).unwrap();
            let found = db().item_bases.rows().iter().enumerate().any(|(i, b)| {
                b.kind == ItemKind::Weapon
                    && !b.special
                    && usable_by(cls, ItemBaseId(i as u16), b)
                    && base_drops(b, u16::from(lo), here(zone))
            });
            assert!(found, "{key}: nothing for {name}");
        }
    }
}

fn piece(uid: u64, key: &str) -> ItemInstance {
    let u = unique(key);
    let base = db().uniques.get(u.index()).unwrap().base;
    let mut item = ItemInstance::new(uid, base, Rarity::Unique, 45);
    item.unique = Some(u);
    item
}

fn wear(sheet: &mut CharacterSheet, item: ItemInstance) {
    let slot = db().item_bases.get(item.base.index()).unwrap().slot;
    sheet
        .inventory
        .equipment
        .set(slots_for(slot)[0], Some(item));
}

/// The compiled value of `stat` for `sheet`.
fn total(sheet: &CharacterSheet, stat: StatId) -> f32 {
    compile_build(db(), &sheet.build_input())
        .totals
        .add_of(stat)
}

#[test]
fn set_bonuses_come_with_two_and_three_pieces() {
    let mut uid = 1;
    let mut sheet =
        CharacterSheet::new_starter(db(), class("warden"), &mut Pcg32::new(3, 1), &mut uid);
    let set = db().item_sets.find("sepia_oath").unwrap();
    let pieces = [
        piece(10, "sepia_casque"),
        piece(11, "sepia_grips"),
        piece(12, "sepia_gate"),
    ];
    // What the pieces give by themselves, one at a time.
    let alone: f32 = pieces
        .iter()
        .map(|p| {
            let mut one = sheet;
            wear(&mut one, *p);
            total(&one, StatId::ArmorPct) - total(&sheet, StatId::ArmorPct)
        })
        .sum();
    let bare = total(&sheet, StatId::ArmorPct);
    let rules_bare = compile_build(db(), &sheet.build_input()).triggers().len();

    wear(&mut sheet, pieces[0]);
    assert_eq!(set_pieces(db(), &sheet.inventory.equipment)[set], 1);
    wear(&mut sheet, pieces[1]);
    wear(&mut sheet, pieces[2]);
    assert_eq!(set_pieces(db(), &sheet.inventory.equipment)[set], 3);
    // Two pieces: +20 % armor on top of the pieces' own affixes.
    let with = total(&sheet, StatId::ArmorPct) - bare;
    assert!((with - alone - 0.2).abs() < 1e-4, "{with} vs {alone}");
    // Three pieces: the barrier trigger.
    let three = compile_build(db(), &sheet.build_input()).triggers().len();
    assert_eq!(three, rules_bare + 1);

    // Two pieces keep the armor and lose the trigger.
    sheet.inventory.equipment.take(EquipSlot::Offhand);
    let build = compile_build(db(), &sheet.build_input());
    assert_eq!(build.triggers().len(), rules_bare);
}

#[test]
fn the_same_piece_worn_twice_counts_once() {
    let mut uid = 1;
    let mut sheet =
        CharacterSheet::new_starter(db(), class("warden"), &mut Pcg32::new(3, 1), &mut uid);
    let ring = piece(20, "starglass");
    sheet.inventory.equipment.set(EquipSlot::Ring1, Some(ring));
    sheet.inventory.equipment.set(EquipSlot::Ring2, Some(ring));
    // A set piece in two slots (rings here stand in: no ring set exists yet).
    let mut road = piece(21, "road_token");
    road.uid = 22;
    sheet.inventory.equipment.set(EquipSlot::Ring1, Some(road));
    sheet.inventory.equipment.set(EquipSlot::Amulet, Some(road));
    let set = db().item_sets.find("long_walk").unwrap();
    assert_eq!(set_pieces(db(), &sheet.inventory.equipment)[set], 1);
}
