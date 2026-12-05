//! Shared fixtures for `zone::convert` round-trip tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::OnceLock;

use rb_game_room::zone::{SaveReason, SaveTicket};
use rb_game_ticket::mmo::{
    AffixDto, AspectDto, BAR_SIZE, BoonDto, CharacterDto, CharacterStateDto, FILL_AT_LOAD, ItemDto,
    ItemSource, JourneyDto, LookDto, Place, RestDto, SatchelDto, StockDto, TallyDto, ZoneMarksDto,
    tree_version,
};
use rb_sim_content::{Content, ContentDb};
use rb_sim_world::zone::terrain::biomes::BIOMES;

use super::parse_id;

pub(super) const CHAR: &str = "0190a7a0-0000-7000-8000-000000000001";
pub(super) const USER: &str = "0190a7a0-0000-7000-8000-0000000000aa";
pub(super) const ZONE: &str = "ow:0:0";

pub(super) fn db() -> &'static ContentDb {
    static C: OnceLock<Content> = OnceLock::new();
    &C.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path)
            .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
        Content::decode(&bytes).expect("valid content.bin")
    })
    .db
}

pub(super) fn row(uid: u64, place: Place, slot: u16, base: usize) -> ItemDto {
    let db = db();
    ItemDto {
        uid,
        place,
        slot,
        base: db.item_bases.get(base).unwrap().key.clone(),
        rarity: 0,
        ilvl: 7,
        quality: 0,
        affixes: Vec::new(),
        aspect: None,
        unique_id: None,
        set_id: None,
        class: None,
        sockets: Vec::new(),
        upgrade: 0,
        durability: 100,
        durability_max: 100,
        bound: false,
        source: ItemSource::Drop,
        power_roll: None,
        rare_name: None,
        reroll_slot: None,
        reroll_count: 0,
    }
}

/// A character with every kind of saved item state: a rare with affixes (one greater, one
/// with a skill) and a name, a legendary with an aspect, a sacred unique with a power
/// roll, a worn item at 37/80 durability with sockets and an upgrade, a bound starter;
/// materials, a buy-back entry, today's stock marks, this zone's journey, a boon and a
/// satchel.
pub(super) fn character() -> CharacterDto {
    let db = db();
    let mut rare = row(11, Place::Bag, 0, 0);
    rare.rarity = 2;
    rare.rare_name = Some([3, 9]);
    rare.affixes = vec![
        AffixDto {
            id: db.affixes.get(0).unwrap().key.clone(),
            roll: 1234,
            greater: true,
            skill: None,
        },
        AffixDto {
            id: db.affixes.get(1).unwrap().key.clone(),
            roll: 65535,
            greater: false,
            skill: Some(db.skills.get(0).unwrap().key.clone()),
        },
    ];
    let mut legendary = row(12, Place::Bag, 4, 1);
    legendary.rarity = 3;
    legendary.aspect = Some(AspectDto {
        id: db.aspects.get(0).unwrap().key.clone(),
        roll: 40000,
    });
    let mut unique = row(13, Place::Bag, 32, 2);
    unique.rarity = 4;
    unique.quality = 1;
    unique.unique_id = Some(db.uniques.get(0).unwrap().key.clone());
    unique.power_roll = Some(9000);
    let mut worn = row(14, Place::Equip, 1, 3);
    worn.durability = 37;
    worn.durability_max = 80;
    worn.sockets = vec![Some("vermilion_grain".into()), None];
    worn.upgrade = 4;
    worn.set_id = Some("set_a".into());
    worn.class = Some(db.classes.get(0).unwrap().key.clone());
    worn.source = ItemSource::Vendor;
    let mut starter = row(15, Place::Equip, 8, 4);
    starter.bound = true;
    starter.source = ItemSource::Starter;
    let mut sold = row(16, Place::Bag, 0, 5);
    sold.rarity = 1;
    let mut zones = BTreeMap::new();
    zones.insert(
        ZONE.to_owned(),
        ZoneMarksDto {
            sites: vec![0, 5, 700],
            finds: vec![2],
            known_sites: vec![9],
            known_finds: vec![3, 4],
            attuned: Some(5),
        },
    );
    zones.insert(
        "ow:1:0".to_owned(),
        ZoneMarksDto {
            sites: vec![1],
            ..ZoneMarksDto::default()
        },
    );
    let mut materials = BTreeMap::new();
    materials.insert(db.materials.get(0).unwrap().key.clone(), 12);
    materials.insert(db.materials.get(2).unwrap().key.clone(), 1);
    let mut sold_marks = vec![0u8; 64];
    sold_marks[3] = 0b101;
    CharacterDto {
        character_id: CHAR.into(),
        user_id: USER.into(),
        name: "Ink".into(),
        class: db.classes.get(0).unwrap().key.clone(),
        look: LookDto::default(),
        realm: 0,
        account_max_level: 9,
        lease_epoch: 4,
        state: CharacterStateDto {
            level: 9,
            xp: 17,
            gold: 1234,
            skill_ranks: BTreeMap::new(),
            bonus_points: 0,
            stat_points: 0,
            attributes: BTreeMap::new(),
            mastery_level: 0,
            mastery_xp: 0,
            mastery_board: BTreeMap::new(),
            loadouts: Vec::new(),
            world_tier: 1,
            rested_xp: 0,
            rest: RestDto::default(),
            bar: vec![None; BAR_SIZE],
            materials,
            gems: BTreeMap::new(),
            potions: 3,
            potion_tier: 1,
            companion: Default::default(),
            journey: JourneyDto {
                zones,
                lands: vec![BIOMES[0].key.to_owned(), BIOMES[3].key.to_owned()],
                boon: Some(BoonDto {
                    id: db.boons.get(0).unwrap().key.clone(),
                    left: 30,
                }),
                satchel: Some(SatchelDto {
                    x: 4.0,
                    z: -2.0,
                    n: 55,
                    zone: ZONE.into(),
                }),
                stock: Some(StockDto {
                    day: 20_000,
                    zone: ZONE.into(),
                    sold: sold_marks,
                }),
                buy_back: vec![sold],
                tier_unlocked: 1,
                tree_version: tree_version("warden"),
                ..JourneyDto::default()
            },
            flags: Vec::new(),
            tally: TallyDto::default(),
            faction: None,
            pk_mode: 0,
            pk_points: 0,
            pk_decay_s: 0,
            zone_key: ZONE.into(),
            pos_x: 1.0,
            pos_z: 2.0,
            hp: FILL_AT_LOAD,
            resource: -1,
            played_s: 0,
        },
        items: vec![rare, legendary, unique, worn, starter],
        stash: Vec::new(),
        quests: Vec::new(),
        done_quests: Vec::new(),
        vendettas: Vec::new(),
        party_id: None,
        guild_id: None,
        guild_house: None,
        reputation: 0,
        guild_rank: 0,
        mail: Vec::new(),
        market_open: 0,
        entry: None,
        announce_login: false,
        wanderer: false,
        scraper: false,
    }
}

pub(super) fn ticket(seq: u64) -> SaveTicket {
    SaveTicket {
        slot: 0,
        character_id: parse_id(CHAR).unwrap(),
        epoch: 4,
        seq,
        reason: SaveReason::Periodic,
        requires_seq: 0,
        trade: None,
        transfer: None,
    }
}

pub(super) fn sorted(mut v: Vec<ItemDto>) -> Vec<ItemDto> {
    v.sort_by_key(|i| i.uid);
    v
}

pub(super) fn keys(bar: &[&str]) -> Vec<Option<String>> {
    let mut out: Vec<_> = bar.iter().map(|k| Some((*k).to_owned())).collect();
    out.resize(BAR_SIZE, None);
    out
}

pub(super) fn ranks(rows: &[(&str, u8)]) -> BTreeMap<String, u8> {
    rows.iter().map(|&(k, r)| (k.to_owned(), r)).collect()
}
