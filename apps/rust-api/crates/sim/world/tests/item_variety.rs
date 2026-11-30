//! Item variety (docs/content/variety.md): the drop tables of bases, uniques and sets across the
//! zones, and set bonuses in the compiled build.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::sync::LazyLock;

use rb_sim_content::common::{ItemKind, NpcRole, Rarity};
use rb_sim_content::ids::{ClassId, FlagId, ItemBaseId, MonsterId, UniqueId, ZoneId};
use rb_sim_content::quests::Action;
use rb_sim_content::{Content, ContentDb, Keyed};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::{CharacterSheet, compile_build, set_pieces};
use rb_sim_world::rpg::inventory::{EquipSlot, slots_for};
use rb_sim_world::rpg::items::{
    DropSource, ItemInstance, ROLL_HALF, RollOptions, aspect_value, base_drops, generate_item,
    unique_weight, usable_by,
};
use rb_sim_world::rpg::stats::StatId;
use rb_sim_world::zone::systems::vendors::{Vendor, stock_item, stock_size, vendor_at};
use rb_sim_world::zone::terrain::sites::SiteNpcRole;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneConfig, ZoneWorld};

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
    // 12 named uniques, and the two Tamer ones (#203).
    assert_eq!(named, 14, "named uniques with sources");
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
    // The Tamer's uniques (#203) in a pass of their own, so the rolls above keep their sequence.
    let tamer = [class("tamer")];
    let mut rng = Pcg32::new(11, 1);
    let mut bases = BTreeSet::new();
    let mut uniques = BTreeSet::new();
    for (classes, rolls) in [(&classes[..], 600u32), (&tamer[..], 150)] {
        for (zone, key, [lo, hi]) in placed() {
            for i in 0..rolls {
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
    }
    // Everything that can drop at random did, somewhere on the map. Mounts never roll as gear:
    // they drop by their own roll (`mount_drop`, tests/mounts.rs).
    for (i, b) in db().item_bases.rows().iter().enumerate() {
        if !b.special && b.kind != ItemKind::Mount {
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

/// Every regional base is sold by the towns of its zones and made by one recipe, and the chapter
/// flag a recipe waits on is one some quest or dialogue sets.
#[test]
fn every_regional_base_is_stocked_and_crafted() {
    let set_somewhere = |flag: FlagId| {
        let sets = |actions: &[Action]| actions.contains(&Action::SetFlag(flag));
        db().quests.rows().iter().any(|q| {
            q.stages
                .iter()
                .any(|s| sets(&s.on_enter) || sets(&s.on_complete))
        }) || db().dialogues.rows().iter().any(|d| {
            d.nodes
                .iter()
                .any(|n| sets(&n.actions) || n.choices.iter().any(|c| sets(&c.actions)))
        })
    };
    for (i, base) in db().item_bases.rows().iter().enumerate() {
        if base.zones.is_empty() {
            continue;
        }
        for zone in &base.zones {
            let tier = db().zones.get(zone.index()).unwrap().vendor_tier;
            let carried = &db().vendors.tier(tier).unwrap().bases;
            assert!(
                carried.contains(&ItemBaseId(i as u16)),
                "{}: tier {tier} towns do not carry it",
                base.key
            );
        }
        let made: Vec<_> = db()
            .recipes
            .rows()
            .iter()
            .filter(|r| r.base.index() == i)
            .collect();
        assert_eq!(made.len(), 1, "{}: one recipe", base.key);
        let recipe = made[0];
        assert!(
            recipe.ilvl[0] >= u16::from(base.levels[0]) && recipe.ilvl[1] <= 99,
            "{}: made below its level",
            recipe.key
        );
        if let Some(chapter) = recipe.chapter {
            let chapter = db().chapters.get(chapter.index()).unwrap();
            assert!(
                set_somewhere(chapter.done_flag),
                "{}: nothing sets the flag of chapter {}",
                recipe.key,
                chapter.key
            );
        }
    }
}

/// Each country has a smith in at least one of its zones, so its stock can be seen: a generated
/// village's, or a content NPC.
#[test]
#[ignore = "generates the terrain of a zone or more per country; run with --ignored after moving zones or villages"]
fn every_country_has_a_smith_to_sell_its_make() {
    let mut countries = BTreeSet::new();
    for base in db().item_bases.rows() {
        if !base.zones.is_empty() {
            countries.insert(base.zones.iter().map(|z| z.0).collect::<Vec<_>>());
        }
    }
    let mut without = Vec::new();
    for zones in countries {
        let smith = zones.iter().any(|&z| {
            let content = db().npcs.rows().iter().any(|n| {
                n.role == NpcRole::Smith
                    && db()
                        .areas
                        .get(n.area.index())
                        .is_some_and(|a| a.zone.0 == z)
            });
            if content {
                return true;
            }
            let [zx, zz] = db().zones.get(usize::from(z)).unwrap().at.unwrap();
            let terrain =
                ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, i32::from(zx), i32::from(zz));
            terrain
                .sites()
                .iter()
                .any(|s| s.npcs().iter().any(|n| n.role == SiteNpcRole::Smith))
        });
        if !smith {
            without.push(
                db().zones
                    .get(usize::from(zones[0]))
                    .unwrap()
                    .key()
                    .to_owned(),
            );
        }
    }
    assert!(without.is_empty(), "countries with no smith: {without:?}");
}

// The same cases as the client's `uniquePower` (apps/web/test/gear-art.test.ts): the market and the
// mailbox send a unique's roll, and the client words its value.
#[test]
fn a_unique_power_value_follows_its_roll_and_level() {
    let value = |key: &str, roll: u16, ilvl: u16| {
        let power = &db().uniques.get(unique(key).index()).unwrap().power;
        aspect_value(power.range, power.format, roll, ilvl)
    };
    let close = |a: f32, b: f32| assert!((a - b).abs() < 1e-4, "{a} is not {b}");
    close(value("redline", 0, 1), 0.7);
    close(value("redline", u16::MAX, 51), 1.44);
    close(value("redline", ROLL_HALF, 51), 1.140005);
    close(value("kitebreaker", u16::MAX, 60), 2.0);
    close(value("kitebreaker", 0, 60), 1.0);
}

/// Deepfir's generated zones have no village, so Hob's Halt has a smith of its own: on walkable
/// ground, selling the country's make.
#[test]
fn the_hobs_halt_smith_sells_deepfir_make() {
    let zone = db().zones.find("firstsnow").unwrap();
    let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, -1, -2);
    let mut config = ZoneConfig::overworld(31);
    config.spawning = false;
    let mut w = ZoneWorld::new(config, db(), terrain.clone()).unwrap();
    w.set_zone(ZoneId(zone as u16));
    w.tick();
    let def = db().npcs.find("hobs_smith").unwrap();
    let (index, x, z) = w
        .npcs()
        .list
        .iter()
        .enumerate()
        .find(|(_, n)| n.npc.is_some_and(|d| d.index() == def))
        .map(|(i, n)| (i as u16, n.x, n.z))
        .expect("the smith stands in the zone");
    for dx in -2..=2 {
        for dz in -2..=2 {
            assert!(
                terrain.is_walkable(x + dx as f32, z + dz as f32),
                "({x}, {z}) is not open ground"
            );
        }
    }
    let mut uid = 1;
    let mut sheet =
        CharacterSheet::new_starter(db(), class("warden"), &mut Pcg32::new(3, 1), &mut uid);
    sheet.level = 27;
    let a = w.join_avatar(&sheet, x + 0.5, z).unwrap();
    assert_eq!(vendor_at(&w, a as usize, index), Ok(Vendor::Smith));
    let mut sold = BTreeSet::new();
    let mut goods = *w.goods(a).unwrap();
    for key in 0..60 {
        goods.stock_key = key;
        w.set_goods(a, &goods);
        for i in 0..stock_size(db(), Vendor::Smith) {
            let item = stock_item(&w, a as usize, index, Vendor::Smith, i).unwrap();
            let base = db().item_bases.get(item.base.index()).unwrap();
            if !base.zones.is_empty() {
                sold.insert(base.key.clone());
            }
        }
    }
    // The mail is anyone's; the Fir Bough is an emberwright's staff.
    assert_eq!(sold.into_iter().collect::<Vec<_>>(), ["needle_mail"]);
}
