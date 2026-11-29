//! The gear of a wanderer (issue 116, docs/decisions.md): what a player of its level would wear.
//! Its kit's items follow its level; the armour and jewellery a player has picked up by then are
//! added in the slots that are still empty.

use rb_game_ticket::mmo::{EQUIP_SLOTS, ItemDto, ItemSource, Place};

use super::starter::STARTER_DURABILITY;

/// `(item base, equip slot, from level)`: plain bases, one per slot, in the order a player
/// usually fills them.
pub const WANDERER_GEAR: &[(&str, &str, u16)] = &[
    ("boots", "boots", 3),
    ("gloves", "gloves", 6),
    ("hood", "helm", 9),
    ("breeches", "legs", 12),
    ("amulet", "amulet", 18),
    ("ring", "ring1", 24),
    ("ring", "ring2", 32),
];

/// The highest level a wanderer is set to (`validate_save`: 1 to 99).
pub const WANDERER_LEVEL_MAX: u16 = 99;

/// The equip slot index of `slot`.
fn equip_slot(slot: &str) -> u16 {
    EQUIP_SLOTS.iter().position(|s| *s == slot).unwrap_or(0) as u16
}

/// The rows of [`WANDERER_GEAR`] a wanderer of `level` wears and lacks (`used`: equip slots
/// that hold an item).
pub fn missing_gear(level: u16, used: &[u16]) -> Vec<(&'static str, u16)> {
    WANDERER_GEAR
        .iter()
        .filter(|(_, _, from)| level >= *from)
        .map(|(base, slot, _)| (*base, equip_slot(slot)))
        .filter(|(_, slot)| !used.contains(slot))
        .collect()
}

/// Equipped, bound items of `ilvl` for `gear` (from [`missing_gear`]); `uids` has one per item.
pub fn wanderer_items(gear: &[(&str, u16)], ilvl: u16, uids: &[u64]) -> Vec<ItemDto> {
    gear.iter()
        .zip(uids)
        .map(|((base, slot), uid)| ItemDto {
            uid: *uid,
            place: Place::Equip,
            slot: *slot,
            base: (*base).to_owned(),
            rarity: 0,
            ilvl,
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
            bound: true,
            source: ItemSource::Drop,
            power_roll: None,
            rare_name: None,
            reroll_slot: None,
            reroll_count: 0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gear_follows_the_level_and_skips_worn_slots() {
        assert!(missing_gear(1, &[]).is_empty());
        let boots = equip_slot("boots");
        assert_eq!(
            missing_gear(7, &[]),
            vec![("boots", boots), ("gloves", equip_slot("gloves"))]
        );
        assert_eq!(missing_gear(7, &[boots]).len(), 1);
        assert_eq!(missing_gear(99, &[]).len(), WANDERER_GEAR.len());
        let items = wanderer_items(&missing_gear(7, &[]), 7, &[11, 12]);
        assert_eq!(items.len(), 2);
        assert!(
            items
                .iter()
                .all(|i| i.ilvl == 7 && i.bound && i.place == Place::Equip)
        );
    }
}
