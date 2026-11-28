//! What an avatar wears, as other players draw it (docs/content/variety.md): one `u16` per
//! visible piece, sent in the avatar's `EntityInfo`.
//!
//! A piece is `row (9 bits) | unique (1 bit) | item tier (3 bits) | rarity (3 bits)`, the row
//! one of `item_bases` or, with the unique bit, of `uniques`; [`NO_PIECE`] is an empty slot.

use rb_sim_content::ContentDb;
use rb_sim_world::rpg::inventory::{EquipSlot, Equipment};
use rb_sim_world::rpg::items::{ItemInstance, tier_index};

/// The drawn slots, in wire order. Amulets and rings are too small to see.
pub const GEAR_LOOK_SLOTS: [EquipSlot; 7] = [
    EquipSlot::Mainhand,
    EquipSlot::Offhand,
    EquipSlot::Helm,
    EquipSlot::Chest,
    EquipSlot::Gloves,
    EquipSlot::Legs,
    EquipSlot::Boots,
];

pub const GEAR_PIECES: usize = GEAR_LOOK_SLOTS.len();
pub const NO_PIECE: u16 = 0xFFFF;

pub type GearLook = [u16; GEAR_PIECES];
pub const BARE: GearLook = [NO_PIECE; GEAR_PIECES];

const ROW_MASK: u16 = 0x01FF;
const UNIQUE_BIT: u16 = 1 << 9;
const TIER_SHIFT: u16 = 10;
const RARITY_SHIFT: u16 = 13;

fn piece(db: &ContentDb, item: &ItemInstance) -> u16 {
    let (row, unique) = match item.unique {
        Some(u) => (u.0, UNIQUE_BIT),
        None => (item.base.0, 0),
    };
    let tier = u16::from(tier_index(db, item.ilvl)).min(6);
    (row & ROW_MASK) | unique | (tier << TIER_SHIFT) | ((item.rarity as u16) << RARITY_SHIFT)
}

/// The appearance of `equipment`.
pub fn gear_look(db: &ContentDb, equipment: &Equipment) -> GearLook {
    let mut out = BARE;
    for (o, slot) in out.iter_mut().zip(GEAR_LOOK_SLOTS) {
        if let Some(item) = equipment.get(slot) {
            *o = piece(db, item);
        }
    }
    out
}

/// A 16-bit digest of `look`: the high half of an avatar's `EntityInfo.look`, so a client sees
/// from a frame that the gear changed.
pub fn gear_digest(look: &GearLook) -> u16 {
    let mut h = 0x811c_9dc5u32;
    for p in look {
        for b in p.to_le_bytes() {
            h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
        }
    }
    (h >> 16) as u16 ^ h as u16
}
