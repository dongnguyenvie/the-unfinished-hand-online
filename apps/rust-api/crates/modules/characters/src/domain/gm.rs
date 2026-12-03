//! What a GM may give (P31): gold and plain items, sent by mail.

use rb_game_ticket::mmo::{ItemDto, ItemSource, MAIL_ITEMS_MAX, Place};

use super::starter::STARTER_DURABILITY;

/// The `item_bases` ids of the content. The module may not read the sim's content, so the
/// list is mirrored here and `gm_bases_match_content` keeps it in step.
pub const ITEM_BASES: [&str; 76] = [
    "sword",
    "axe",
    "mace",
    "greatsword",
    "greataxe",
    "staff",
    "wand",
    "shortbow",
    "armcannon",
    "dagger",
    "shield",
    "focus",
    "quiver",
    "hood",
    "jerkin",
    "plating",
    "robe",
    "gloves",
    "breeches",
    "boots",
    "amulet",
    "ring",
    "pen_sabre",
    "leaf_blade",
    "nib_sword",
    "kindling_hatchet",
    "amber_crescent",
    "register_stamp",
    "straightedge",
    "scraper_axe",
    "loaded_brush",
    "eel_lantern",
    "fir_bough",
    "lark_quill",
    "chalk_wand",
    "straw_longbow",
    "hog_recurve",
    "engravers_burin",
    "kite_board",
    "gate_shutter",
    "palette_shield",
    "brine_inkpot",
    "map_tube",
    "fisher_cap",
    "brim_hat",
    "umber_casque",
    "thorn_circlet",
    "studio_smock",
    "needle_mail",
    "bark_plate",
    "kiln_gauntlets",
    "weir_greaves",
    "gill_kilt",
    "tide_sandals",
    "spore_charm",
    "birch_locket",
    "resin_band",
    "rawhide_lash",
    "bone_whistle",
    "quill",
    "inkwell",
    "paper_steed",
    "ink_stag",
    "quillwing",
    "inkwell_steed",
    "blot_stag",
    "old_hog_steed",
    "amber_wing",
    "drowned_steed",
    "kiln_stag",
    "eraser_steed",
    "road_stag",
    "pumice_steed",
    "underline_stag",
    "widow_wing",
    "last_frame_wing",
];

/// The most gold of one gift.
pub const GIFT_GOLD_MAX: u64 = 10_000_000;
/// The highest item level of a gift.
pub const GIFT_ILVL_MAX: u16 = 60;

/// One item of a gift.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GiftItem {
    pub base: String,
    pub ilvl: u16,
}

/// Why a gift is refused: the request field and what is wrong with it.
pub fn validate_gift(gold: u64, items: &[GiftItem]) -> Result<(), (&'static str, &'static str)> {
    if gold == 0 && items.is_empty() {
        return Err(("body", "give gold or at least one item"));
    }
    if gold > GIFT_GOLD_MAX {
        return Err(("body.gold", "too much gold"));
    }
    if items.len() > MAIL_ITEMS_MAX {
        return Err(("body.items", "too many items for one mail"));
    }
    for i in items {
        if !ITEM_BASES.contains(&i.base.as_str()) {
            return Err(("body.items", "unknown item base"));
        }
        if i.ilvl == 0 || i.ilvl > GIFT_ILVL_MAX {
            return Err(("body.items", "item level out of range"));
        }
    }
    Ok(())
}

/// The mail rows of a valid gift: common, unbound items without affixes. `uids` has one per
/// item.
pub fn gift_items(items: &[GiftItem], uids: &[u64]) -> Vec<ItemDto> {
    items
        .iter()
        .zip(uids)
        .enumerate()
        .map(|(slot, (gift, uid))| ItemDto {
            uid: *uid,
            place: Place::Escrow,
            slot: slot as u16,
            base: gift.base.clone(),
            rarity: 0,
            ilvl: gift.ilvl,
            quality: 0,
            affixes: Vec::new(),
            aspect: None,
            unique_id: None,
            set_id: None,
            class: None,
            sockets: Vec::new(),
            upgrade: 0,
            durability: STARTER_DURABILITY,
            durability_max: STARTER_DURABILITY,
            bound: false,
            source: ItemSource::Gm,
            power_roll: None,
            rare_name: None,
            reroll_slot: None,
            reroll_count: 0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn gm_bases_match_content() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../../content/item_bases.json");
        let Ok(text) = std::fs::read_to_string(p) else {
            eprintln!("skipped: content/ not found");
            return;
        };
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        let mut content: Vec<&str> = rows.iter().filter_map(|r| r["id"].as_str()).collect();
        let mut ours = ITEM_BASES.to_vec();
        content.sort_unstable();
        ours.sort_unstable();
        assert_eq!(ours, content);
    }

    #[test]
    fn a_gift_is_checked() {
        let ring = GiftItem {
            base: "ring".into(),
            ilvl: 10,
        };
        assert!(validate_gift(5, &[]).is_ok());
        assert!(validate_gift(0, std::slice::from_ref(&ring)).is_ok());
        assert!(validate_gift(0, &[]).is_err());
        assert!(validate_gift(GIFT_GOLD_MAX + 1, &[]).is_err());
        let bad = GiftItem {
            base: "crown".into(),
            ..ring.clone()
        };
        assert!(validate_gift(0, &[bad]).is_err());
        assert!(validate_gift(0, &vec![ring; MAIL_ITEMS_MAX + 1]).is_err());
    }
}
