// Ported from Brushwild (MIT) src/game/rules/inventory.ts — see THIRD_PARTY_NOTICES.md
//! Fixed-size bag (`33`), equipment (`11`, the mount last), stash-tab (`50`), and material (`64`) rules:
//! equip/unequip with two-handed offhand eviction, bag sorting, stash transfer, and comparison.

use core::cmp::Ordering;

use rb_sim_content::ContentDb;
use rb_sim_content::common::BaseSlot;
use rb_sim_content::ids::{ClassId, GemId, MaterialId};

use crate::rpg::items::{EquipError, ItemInstance, can_equip, item_power, rarity_rank};

/// Character bag slot count (`character.ts` `BAG_SIZE = 33`).
pub const BAG_SIZE: usize = 33;

/// Equipped gear slot count (`types.ts` `EQUIP_SLOTS`, plus the mount, `mmo.md` §13.3).
pub const EQUIP_SLOT_COUNT: usize = 11;

/// The story companion's gear slots (`mmo.md` §13.10): its weapon, then its relic.
pub const COMPANION_SLOTS: usize = 2;

/// Slots per account stash tab (`character.ts` `STASH_TAB_SIZE = 50`).
pub const STASH_TAB_SIZE: usize = 50;

/// Account stash tab count (`mmo.md` §4.1: `3 × 50`).
pub const STASH_TABS: usize = 3;

/// Maximum distinct material ids (`mmo.md` §8.2: `materials [_; 64]`).
pub const MATERIAL_CAP: usize = 64;

/// Maximum distinct gem ids (`5 kinds × 5 grades = 25`, padded to 64).
pub const GEM_CAP: usize = 64;

/// Every equipment slot (`EQUIP_SLOTS` in `types.ts`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum EquipSlot {
    Helm = 0,
    Chest = 1,
    Gloves = 2,
    Legs = 3,
    Boots = 4,
    Amulet = 5,
    Ring1 = 6,
    Ring2 = 7,
    Mainhand = 8,
    Offhand = 9,
    /// The mount (`mmo.md` §13.3): speed out of combat, never combat stats.
    Mount = 10,
}

impl EquipSlot {
    pub const ALL: [EquipSlot; EQUIP_SLOT_COUNT] = [
        EquipSlot::Helm,
        EquipSlot::Chest,
        EquipSlot::Gloves,
        EquipSlot::Legs,
        EquipSlot::Boots,
        EquipSlot::Amulet,
        EquipSlot::Ring1,
        EquipSlot::Ring2,
        EquipSlot::Mainhand,
        EquipSlot::Offhand,
        EquipSlot::Mount,
    ];

    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Valid [`EquipSlot`]s for a [`BaseSlot`] (`slotsFor` in `content/items.ts`).
#[inline]
pub const fn slots_for(slot: BaseSlot) -> &'static [EquipSlot] {
    match slot {
        BaseSlot::Helm => &[EquipSlot::Helm],
        BaseSlot::Chest => &[EquipSlot::Chest],
        BaseSlot::Gloves => &[EquipSlot::Gloves],
        BaseSlot::Legs => &[EquipSlot::Legs],
        BaseSlot::Boots => &[EquipSlot::Boots],
        BaseSlot::Amulet => &[EquipSlot::Amulet],
        BaseSlot::Ring => &[EquipSlot::Ring1, EquipSlot::Ring2],
        BaseSlot::Weapon => &[EquipSlot::Mainhand],
        BaseSlot::Offhand => &[EquipSlot::Offhand],
        BaseSlot::Mount => &[EquipSlot::Mount],
    }
}

/// Worn gear across the 11 [`EquipSlot`]s.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Equipment {
    slots: [Option<ItemInstance>; EQUIP_SLOT_COUNT],
}

impl Equipment {
    #[inline]
    pub const fn new() -> Self {
        Self {
            slots: [None; EQUIP_SLOT_COUNT],
        }
    }

    #[inline]
    pub const fn get(&self, slot: EquipSlot) -> Option<&ItemInstance> {
        self.slots[slot.index()].as_ref()
    }

    #[inline]
    pub fn set(&mut self, slot: EquipSlot, item: Option<ItemInstance>) {
        self.slots[slot.index()] = item;
    }

    #[inline]
    pub fn take(&mut self, slot: EquipSlot) -> Option<ItemInstance> {
        self.slots[slot.index()].take()
    }

    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = (EquipSlot, &ItemInstance)> + '_ {
        EquipSlot::ALL
            .into_iter()
            .filter_map(|s| self.get(s).map(|it| (s, it)))
    }
}

/// Fixed-size character inventory (bag + worn equipment + crafting materials + gems).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Inventory {
    pub bag: [Option<ItemInstance>; BAG_SIZE],
    pub equipment: Equipment,
    /// What the story companion holds: never the avatar's stats, never lost at death.
    pub companion: [Option<ItemInstance>; COMPANION_SLOTS],
    pub materials: [u32; MATERIAL_CAP],
    pub gems: [u32; GEM_CAP],
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

impl Inventory {
    #[inline]
    pub const fn new() -> Self {
        Self {
            bag: [None; BAG_SIZE],
            equipment: Equipment::new(),
            companion: [None; COMPANION_SLOTS],
            materials: [0; MATERIAL_CAP],
            gems: [0; GEM_CAP],
        }
    }
}

/// Why an inventory operation was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InventoryError {
    NothingThere,
    UnknownClass,
    CannotEquip(EquipError),
    WrongSlot,
    BagTooFullForOtherHand,
    NothingWorn,
    BagFull,
    StashFull,
}

/// Counts empty slots in `slots` (`freeSlots` in `inventory.ts`).
#[inline]
pub fn free_slots(slots: &[Option<ItemInstance>]) -> u16 {
    let mut n = 0u16;
    for s in slots {
        if s.is_none() {
            n += 1;
        }
    }
    n
}

/// Returns the first empty slot index in `slots` (`firstFree` in `inventory.ts`).
#[inline]
pub fn first_free(slots: &[Option<ItemInstance>]) -> Option<u16> {
    slots.iter().position(Option::is_none).map(|i| i as u16)
}

/// Places `item` into the first free slot of `bag`, returning its index if it fit.
#[inline]
pub fn add_to_bag(bag: &mut [Option<ItemInstance>; BAG_SIZE], item: ItemInstance) -> Option<u16> {
    let idx = first_free(bag)?;
    bag[idx as usize] = Some(item);
    Some(idx)
}

/// Picks the default [`EquipSlot`] for `item`, preferring an empty ring slot when applicable.
pub fn default_slot(
    db: &ContentDb,
    equipment: &Equipment,
    item: &ItemInstance,
) -> Option<EquipSlot> {
    let base = db.item_bases.get(item.base.index())?;
    let candidates = slots_for(base.slot);
    candidates
        .iter()
        .copied()
        .find(|&s| equipment.get(s).is_none())
        .or_else(|| candidates.first().copied())
}

#[inline]
fn is_two_handed(db: &ContentDb, item: Option<&ItemInstance>) -> bool {
    item.and_then(|it| db.item_bases.get(it.base.index()))
        .is_some_and(|b| b.hands == Some(2))
}

/// Equips the item at `bag_index` into `slot` (or [`default_slot`]), handling two-handed eviction.
pub fn equip_from_bag(
    db: &ContentDb,
    class_id: ClassId,
    level: u8,
    inv: &mut Inventory,
    bag_index: u16,
    slot: Option<EquipSlot>,
) -> Result<(), InventoryError> {
    let b_idx = bag_index as usize;
    if b_idx >= BAG_SIZE {
        return Err(InventoryError::NothingThere);
    }
    let Some(mut item) = inv.bag[b_idx] else {
        return Err(InventoryError::NothingThere);
    };
    let Some(cls) = db.classes.get(class_id.index()) else {
        return Err(InventoryError::UnknownClass);
    };
    can_equip(db, cls, &item, level).map_err(InventoryError::CannotEquip)?;

    let Some(base) = db.item_bases.get(item.base.index()) else {
        return Err(InventoryError::CannotEquip(EquipError::UnknownItem));
    };
    let Some(target) = slot.or_else(|| default_slot(db, &inv.equipment, &item)) else {
        return Err(InventoryError::WrongSlot);
    };
    if !slots_for(base.slot).contains(&target) {
        return Err(InventoryError::WrongSlot);
    }

    let prev = inv.equipment.get(target).copied();
    let mut evict = None;
    if target == EquipSlot::Mainhand
        && is_two_handed(db, Some(&item))
        && inv.equipment.get(EquipSlot::Offhand).is_some()
    {
        evict = Some(EquipSlot::Offhand);
    }
    if target == EquipSlot::Offhand && is_two_handed(db, inv.equipment.get(EquipSlot::Mainhand)) {
        evict = Some(EquipSlot::Mainhand);
    }
    if evict.is_some() {
        let room = free_slots(&inv.bag) + u16::from(prev.is_none());
        if room < 1 {
            return Err(InventoryError::BagTooFullForOtherHand);
        }
    }

    inv.bag[b_idx] = prev;
    item.fresh = false;
    inv.equipment.set(target, Some(item));
    if let Some(ev) = evict
        && let Some(other) = inv.equipment.take(ev)
    {
        let _ = add_to_bag(&mut inv.bag, other);
    }
    Ok(())
}

/// Unequips `slot` into `to_index` (if empty) or the first free bag slot (`unequip` in `inventory.ts`).
pub fn unequip(
    inv: &mut Inventory,
    slot: EquipSlot,
    to_index: Option<u16>,
) -> Result<(), InventoryError> {
    let Some(item) = inv.equipment.get(slot).copied() else {
        return Err(InventoryError::NothingWorn);
    };
    let dst = match to_index {
        Some(i) if (i as usize) < BAG_SIZE && inv.bag[i as usize].is_none() => Some(i),
        _ => first_free(&inv.bag),
    };
    let Some(idx) = dst else {
        return Err(InventoryError::BagFull);
    };
    inv.bag[idx as usize] = Some(item);
    inv.equipment.set(slot, None);
    Ok(())
}

#[inline]
const fn slot_order(slot: BaseSlot) -> u8 {
    match slot {
        BaseSlot::Weapon => 0,
        BaseSlot::Offhand => 1,
        BaseSlot::Helm => 2,
        BaseSlot::Chest => 3,
        BaseSlot::Gloves => 4,
        BaseSlot::Legs => 5,
        BaseSlot::Boots => 6,
        BaseSlot::Amulet => 7,
        BaseSlot::Ring => 8,
        BaseSlot::Mount => 9,
    }
}

#[inline]
fn compare_bag_items(db: &ContentDb, a: &ItemInstance, b: &ItemInstance) -> Ordering {
    let sa = db
        .item_bases
        .get(a.base.index())
        .map_or(u8::MAX, |x| slot_order(x.slot));
    let sb = db
        .item_bases
        .get(b.base.index())
        .map_or(u8::MAX, |x| slot_order(x.slot));
    sa.cmp(&sb)
        .then_with(|| rarity_rank(b.rarity).cmp(&rarity_rank(a.rarity)))
        .then_with(|| item_power(b).cmp(&item_power(a)))
}

/// Compacts and sorts `bag` in-place by slot kind, descending rarity, and descending item power,
/// using stable insertion sort (zero heap allocation).
pub fn sort_bag(db: &ContentDb, bag: &mut [Option<ItemInstance>; BAG_SIZE]) {
    let mut len = 0usize;
    for i in 0..BAG_SIZE {
        if let Some(it) = bag[i].take() {
            bag[len] = Some(it);
            len += 1;
        }
    }
    for i in 1..len {
        let Some(cur) = bag[i] else {
            continue;
        };
        let mut j = i;
        while j > 0 {
            let Some(prev) = bag[j - 1] else {
                break;
            };
            if compare_bag_items(db, &prev, &cur) == Ordering::Greater {
                bag[j] = Some(prev);
                j -= 1;
            } else {
                break;
            }
        }
        bag[j] = Some(cur);
    }
}

/// Moves `bag[bag_index]` into the first empty slot of `stash_tab` (`toStash` in `inventory.ts`).
pub fn to_stash(
    bag: &mut [Option<ItemInstance>; BAG_SIZE],
    stash_tab: &mut [Option<ItemInstance>],
    bag_index: u16,
) -> Result<(), InventoryError> {
    let idx = bag_index as usize;
    if idx >= BAG_SIZE {
        return Err(InventoryError::NothingThere);
    }
    let Some(item) = bag[idx] else {
        return Err(InventoryError::NothingThere);
    };
    let Some(dst) = first_free(stash_tab) else {
        return Err(InventoryError::StashFull);
    };
    stash_tab[dst as usize] = Some(item);
    bag[idx] = None;
    Ok(())
}

/// Moves `stash_tab[stash_index]` into the first empty slot of `bag` (`fromStash` in `inventory.ts`).
pub fn from_stash(
    bag: &mut [Option<ItemInstance>; BAG_SIZE],
    stash_tab: &mut [Option<ItemInstance>],
    stash_index: u16,
) -> Result<(), InventoryError> {
    let idx = stash_index as usize;
    if idx >= stash_tab.len() {
        return Err(InventoryError::NothingThere);
    }
    let Some(item) = stash_tab[idx] else {
        return Err(InventoryError::NothingThere);
    };
    let Some(dst) = first_free(bag) else {
        return Err(InventoryError::BagFull);
    };
    bag[dst as usize] = Some(item);
    stash_tab[idx] = None;
    Ok(())
}

/// Current count of `id` in `materials`.
#[inline]
pub fn material_count(materials: &[u32; MATERIAL_CAP], id: MaterialId) -> u32 {
    materials.get(id.index()).copied().unwrap_or(0)
}

/// Adds `n` units of `id` to `materials`.
#[inline]
pub fn add_material(materials: &mut [u32; MATERIAL_CAP], id: MaterialId, n: u32) {
    if let Some(slot) = materials.get_mut(id.index()) {
        *slot = slot.saturating_add(n);
    }
}

/// Spends `n` units of `id` from `materials`, returning `false` if insufficient.
#[inline]
pub fn spend_material(materials: &mut [u32; MATERIAL_CAP], id: MaterialId, n: u32) -> bool {
    let Some(slot) = materials.get_mut(id.index()) else {
        return false;
    };
    if *slot < n {
        return false;
    }
    *slot -= n;
    true
}

/// Current count of `id` in `gems`.
#[inline]
pub fn gem_count(gems: &[u32; GEM_CAP], id: GemId) -> u32 {
    gems.get(id.index()).copied().unwrap_or(0)
}

/// Adds `n` units of `id` to `gems`.
#[inline]
pub fn add_gem(gems: &mut [u32; GEM_CAP], id: GemId, n: u32) {
    if let Some(slot) = gems.get_mut(id.index()) {
        *slot = slot.saturating_add(n);
    }
}

/// Spends `n` units of `id` from `gems`, returning `false` if insufficient.
#[inline]
pub fn spend_gem(gems: &mut [u32; GEM_CAP], id: GemId, n: u32) -> bool {
    let Some(slot) = gems.get_mut(id.index()) else {
        return false;
    };
    if *slot < n {
        return false;
    }
    *slot -= n;
    true
}

/// Finds the worn item to compare `item` against in tooltips (`compareTarget` in `inventory.ts`).
pub fn compare_target<'a>(
    db: &ContentDb,
    equipment: &'a Equipment,
    item: &ItemInstance,
) -> Option<&'a ItemInstance> {
    let base = db.item_bases.get(item.base.index())?;
    let slots = slots_for(base.slot);
    if slots.len() > 1 {
        let mut weakest: Option<&'a ItemInstance> = None;
        for &s in slots {
            let worn = equipment.get(s)?;
            match weakest {
                None => weakest = Some(worn),
                Some(prev) if item_power(worn) < item_power(prev) => weakest = Some(worn),
                Some(_) => {}
            }
        }
        return weakest;
    }
    equipment.get(*slots.first()?)
}
