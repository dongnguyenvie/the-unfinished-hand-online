//! The starter kit (reference `state/character.ts` `newCharacter`), as data the API reads without
//! the sim's `ContentDb` (a module may not depend on `crates/sim`). The test below keeps it in
//! step with `content/classes.json`, `content/item_bases.json` and `content/looks.json`: a class
//! added to the content needs its row here.

use std::collections::BTreeMap;

use rb_game_ticket::mmo::{
    BAR_SIZE, CharacterStateDto, EQUIP_SLOTS, FILL_AT_LOAD, ItemDto, ItemSource, JourneyDto, Place,
    RestDto, TallyDto, WaypointDto, tree_version,
};

/// One creatable class. Cyborg (starts at 99) is not creatable at launch (§20).
#[derive(Debug, Clone, Copy)]
pub struct StarterClass {
    /// The `classes` key.
    pub id: &'static str,
    /// Skills at rank 1 (`start`).
    pub start: &'static [&'static str],
    /// `(item base, equip slot)` (`gear`, each in its base's first slot).
    pub gear: &'static [(&'static str, &'static str)],
    /// The skill bar (`bar`, else `start`).
    pub bar: &'static [&'static str],
    /// The resource a new character holds: [`FILL_AT_LOAD`] for a pool that starts full
    /// (`resource.start_full`), else a number below its `max`.
    pub start_resource: i32,
}

pub const CLASSES: &[StarterClass] = &[
    StarterClass {
        id: "warden",
        start: &["strike", "cleave"],
        gear: &[("sword", "mainhand"), ("jerkin", "chest")],
        bar: &["strike", "cleave"],
        start_resource: 0,
    },
    StarterClass {
        id: "emberwright",
        start: &["spark", "emberbolt"],
        gear: &[("staff", "mainhand"), ("robe", "chest")],
        bar: &["spark", "emberbolt"],
        start_resource: 0,
    },
    StarterClass {
        id: "strider",
        start: &["quickshot", "arrowfan"],
        gear: &[("shortbow", "mainhand"), ("jerkin", "chest")],
        bar: &["quickshot", "arrowfan"],
        start_resource: FILL_AT_LOAD,
    },
    StarterClass {
        id: "glossator",
        start: &["inkflick", "strikethrough"],
        gear: &[("quill", "mainhand"), ("robe", "chest")],
        bar: &["inkflick", "strikethrough"],
        start_resource: 0,
    },
    StarterClass {
        id: "tamer",
        start: &["lash", "sketch_mastiff"],
        gear: &[("rawhide_lash", "mainhand"), ("jerkin", "chest")],
        bar: &["lash", "sketch_mastiff"],
        // Rapport starts at half (`docs/content/classes.md` §7).
        start_resource: 50,
    },
];

/// The locked class the debug kit can open to one account (`/debug/unlock`): never in a release.
#[cfg(feature = "debug-tools")]
pub const CYBORG: StarterClass = StarterClass {
    id: "cyborg",
    start: &["pulselaser", "attentionbeam"],
    gear: &[("armcannon", "mainhand"), ("plating", "chest")],
    bar: &[
        "pulselaser",
        "attentionbeam",
        "gradientdescent",
        "firewall",
        "phaseshift",
        "scalinglaw",
    ],
    start_resource: FILL_AT_LOAD,
};

/// `state` at the level class `c` begins at.
#[cfg(feature = "debug-tools")]
pub fn at_start_level(c: &StarterClass, mut state: CharacterStateDto) -> CharacterStateDto {
    if c.id == CYBORG.id {
        state.level = 99;
    }
    state
}

/// `(look key, kind)` of the creatable looks (house cloaks are worn, not picked).
pub const LOOKS: &[(&str, &str)] = &[
    ("tunic_brick", "tunic"),
    ("tunic_slate", "tunic"),
    ("hair_ink", "hair"),
    ("hair_straw", "hair"),
    ("tunic_vermilion", "tunic"),
    ("tunic_moss", "tunic"),
    ("tunic_ochre", "tunic"),
    ("tunic_plum", "tunic"),
    ("tunic_teal", "tunic"),
    ("tunic_charcoal", "tunic"),
    ("hair_umber", "hair"),
    ("hair_wheat", "hair"),
    ("hair_auburn", "hair"),
    ("hair_silver", "hair"),
    ("hair_honey", "hair"),
    ("tunic_fern", "tunic"),
    ("hair_bramble", "hair"),
    ("tunic_indigo", "tunic"),
    ("tunic_rose", "tunic"),
    ("tunic_sand", "tunic"),
    ("tunic_pine", "tunic"),
    ("tunic_bone", "tunic"),
    ("tunic_rust", "tunic"),
    ("hair_russet", "hair"),
    ("hair_ash", "hair"),
    ("hair_rose", "hair"),
    ("hair_indigo", "hair"),
    ("hair_snow", "hair"),
    ("hair_moss", "hair"),
    ("face_cheerful", "face"),
    ("face_determined", "face"),
    ("face_squint", "face"),
    ("face_grin", "face"),
    ("face_worried", "face"),
    ("face_wonder", "face"),
    ("style_classic", "hair_style"),
    ("style_crop", "hair_style"),
    ("style_long", "hair_style"),
    ("style_topknot", "hair_style"),
    ("style_braids", "hair_style"),
    ("style_curls", "hair_style"),
    ("style_shaved", "hair_style"),
    ("style_bob", "hair_style"),
    ("cloak_short_red", "cloak"),
    ("cloak_long_slate", "cloak"),
    ("cloak_long_moss", "cloak"),
    ("cloak_ragged_ochre", "cloak"),
    ("cloak_short_ink", "cloak"),
    ("cloak_ragged_plum", "cloak"),
];

/// Reference values of a new character.
pub const START_GOLD: u64 = 20;
pub const START_POTIONS: u16 = 4;
pub const START_ZONE: &str = "ow:0:0";
pub const START_POS: (f32, f32) = (3.5, 6.5);
/// Starter items: common, item level 1, no affixes.
pub const STARTER_DURABILITY: u16 = 100;
/// Hearthmere, the first waystone.
pub const HOME: (f32, f32, &str) = (0.0, 0.0, "hearthmere");

pub fn class(id: &str) -> Option<&'static StarterClass> {
    CLASSES.iter().find(|c| c.id == id)
}

pub fn look_ok(key: &str, kind: &str) -> bool {
    LOOKS.iter().any(|(k, t)| *k == key && *t == kind)
}

/// The saved state of a new character of `c`.
pub fn starter_state(c: &StarterClass) -> CharacterStateDto {
    let mut bar: Vec<Option<String>> = c.bar.iter().map(|s| Some((*s).to_owned())).collect();
    bar.resize(BAR_SIZE, None);
    let home = WaypointDto {
        x: HOME.0,
        z: HOME.1,
        name: HOME.2.to_owned(),
    };
    CharacterStateDto {
        level: 1,
        xp: 0,
        gold: START_GOLD,
        skill_ranks: c.start.iter().map(|s| ((*s).to_owned(), 1)).collect(),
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
        bar,
        materials: BTreeMap::new(),
        gems: BTreeMap::new(),
        potions: START_POTIONS,
        potion_tier: 0,
        companion: Default::default(),
        journey: JourneyDto {
            ways: vec![home.clone()],
            waystone: Some(home),
            tier_unlocked: 1,
            tree_version: tree_version(c.id),
            ..JourneyDto::default()
        },
        flags: Vec::new(),
        tally: TallyDto::default(),
        faction: None,
        pk_mode: 0,
        pk_points: 0,
        pk_decay_s: 0,
        zone_key: START_ZONE.to_owned(),
        pos_x: START_POS.0,
        pos_z: START_POS.1,
        hp: FILL_AT_LOAD,
        resource: c.start_resource,
        played_s: 0,
    }
}

/// The starter gear of `c` with `uids` (one per gear row), equipped.
pub fn starter_items(c: &StarterClass, uids: &[u64]) -> Vec<ItemDto> {
    c.gear
        .iter()
        .zip(uids)
        .map(|((base, slot), uid)| ItemDto {
            uid: *uid,
            place: Place::Equip,
            slot: EQUIP_SLOTS.iter().position(|s| s == slot).unwrap_or(0) as u16,
            base: (*base).to_owned(),
            rarity: 0,
            ilvl: 1,
            quality: 0,
            affixes: Vec::new(),
            aspect: None,
            unique_id: None,
            set_id: None,
            class: Some(c.id.to_owned()),
            sockets: Vec::new(),
            upgrade: 0,
            durability: STARTER_DURABILITY,
            durability_max: STARTER_DURABILITY,
            bound: true,
            source: ItemSource::Starter,
            power_roll: None,
            rare_name: None,
            reroll_slot: None,
            reroll_count: 0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;
    use serde_json::Value;

    fn content(table: &str) -> Option<Vec<Value>> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../../content")
            .join(format!("{table}.json"));
        let text = std::fs::read_to_string(&p).ok()?;
        serde_json::from_str(&text).ok()
    }

    fn strs(v: &Value) -> Vec<String> {
        v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The table above matches the content: every creatable class, its kit and the looks.
    #[test]
    fn starter_table_matches_content() {
        let (Some(classes), Some(bases), Some(looks)) =
            (content("classes"), content("item_bases"), content("looks"))
        else {
            eprintln!("skipped: content/ not found");
            return;
        };
        let creatable: Vec<&Value> = classes.iter().filter(|c| c["id"] != "cyborg").collect();
        assert_eq!(
            creatable.len(),
            CLASSES.len(),
            "a class without a starter row"
        );
        for c in creatable {
            let id = c["id"].as_str().unwrap();
            let row = class(id).unwrap_or_else(|| panic!("no starter row for {id}"));
            assert_eq!(strs(&c["start"]), row.start, "{id} start");
            let bar = if c["bar"].is_array() {
                &c["bar"]
            } else {
                &c["start"]
            };
            assert_eq!(strs(bar), row.bar, "{id} bar");
            let full = c["resource"]["start_full"].as_bool().unwrap_or(false);
            match row.start_resource {
                FILL_AT_LOAD => assert!(full, "{id} resource"),
                0 => assert!(!full, "{id} resource"),
                n => {
                    let max = c["resource"]["max"].as_f64().unwrap();
                    assert!(
                        full && n > 0 && f64::from(n) < max,
                        "{id} resource {n} of {max}"
                    );
                }
            }
            let gear = strs(&c["gear"]);
            assert_eq!(gear.len(), row.gear.len(), "{id} gear");
            for (base, (rbase, rslot)) in gear.iter().zip(row.gear) {
                assert_eq!(base, rbase, "{id} gear");
                let b = bases.iter().find(|b| b["id"] == base.as_str()).unwrap();
                let slot = match b["slot"].as_str().unwrap() {
                    "weapon" => "mainhand",
                    "ring" => "ring1",
                    s => s,
                };
                assert_eq!(slot, *rslot, "{id} {base} slot");
                assert!(EQUIP_SLOTS.contains(rslot));
            }
        }
        let wanted: Vec<(String, String)> = looks
            .iter()
            .filter(|l| l["house"].is_null())
            .map(|l| {
                (
                    l["id"].as_str().unwrap().to_owned(),
                    l["kind"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        let have: Vec<(String, String)> = LOOKS
            .iter()
            .map(|(k, t)| ((*k).to_owned(), (*t).to_owned()))
            .collect();
        assert_eq!(have, wanted);
    }

    #[test]
    fn warden_kit() {
        let w = class("warden").unwrap();
        let s = starter_state(w);
        assert_eq!(s.bar.len(), BAR_SIZE);
        assert_eq!(s.bar[1].as_deref(), Some("cleave"));
        assert_eq!(s.skill_ranks.get("strike"), Some(&1));
        // A new character is on today's trees: no refund line at its first load.
        assert_eq!(s.journey.tree_version, tree_version("warden"));
        // Every class has a number of its own.
        assert!(CLASSES.iter().all(|c| tree_version(c.id) >= 6));
        assert_eq!((s.hp, s.resource), (FILL_AT_LOAD, 0));
        let items = starter_items(w, &[7, 8]);
        assert_eq!(items[0].slot, 8);
        assert_eq!(items[1].slot, 1);
        assert!(class("cyborg").is_none());
        assert!(look_ok("hair_ink", "hair") && !look_ok("hair_ink", "tunic"));
    }
}
