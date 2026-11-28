// Ported from Brushwild (MIT) src/game/systems/vendors.ts — see THIRD_PARTY_NOTICES.md
//! Vendors, inventory operations and durability (`docs/specs/mmo.md` §8.3 step 7, §13.5): what an
//! avatar owns beyond its sheet (gold, tonics, worn-slot durability, buy-back), vendor stock
//! rolled per character and day, and every `Inventory{op}` / `Vendor{op}` command. Results are
//! queued as outcomes and emitted as events at the start of the next tick.

use rb_sim_content::ContentDb;
use rb_sim_content::common::{BaseSlot, NpcRole, Rarity};
use rb_sim_content::ids::{BoonId, ItemBaseId, MaterialId};
use rb_sim_math::len2;
use rb_sim_rng::{Pcg32, hash_int, stream};

use crate::rpg::inventory::{
    BAG_SIZE, EQUIP_SLOT_COUNT, EquipSlot, Equipment, InventoryError, add_material, add_to_bag,
    equip_from_bag, first_free, material_count, sort_bag, spend_material, unequip,
};
use crate::rpg::items::{
    DropRank, ItemInstance, RarityOdds, RollOptions, generate_item, roll_rarity, salvage_yield,
    sell_value, usable_by,
};
use crate::zone::state::NONE;
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::stakes;
use crate::zone::world::{
    MAX_AVATARS, MAX_NPCS, ZoneCommand, ZoneCommandKind, ZoneEvent, ZoneEventKind, ZoneWorld,
    event_flags,
};

/// Items kept for buy-back (§13.5: the last 12 sold in the session).
pub const BUY_BACK: usize = 12;
/// Durability points of a fresh item.
pub const MAX_DURABILITY: u8 = 100;
/// Hits dealt or taken per durability point (§13.5).
pub const HITS_PER_POINT: u8 = 40;
/// Durability lost on a death (10 % of [`MAX_DURABILITY`]).
pub const DEATH_LOSS: u8 = 10;
/// How close an avatar must be to use an NPC (`dist <= 2.6` in `player.ts`).
pub const VENDOR_RANGE: f32 = 2.6;
/// Vendor price = item value × 4 (§13.5).
pub const BUY_MARKUP: u32 = 4;
/// Starting purse and tonics (`newCharacter`: 20 glint, 4 potions).
pub const START_GOLD: u32 = 20;
pub const START_POTIONS: u8 = 4;
/// Outcomes kept between two ticks; more are counted in `dropped`.
pub const MAX_OUTCOMES: usize = 256;

/// Op code groups: `group << 8 | index`.
pub const OP_INVENTORY: u16 = 0x00;
pub const OP_VENDOR: u16 = 0x01;

/// One tonic tier (`TONIC_TIERS`): what the alchemist charges and takes to brew the next one.
pub struct PotionTier {
    pub glint: u32,
    pub needs: &'static [(&'static str, u32)],
}

/// `POTION_TIERS[0]` is the starter tonic; `BrewTonic` moves the avatar to the next row.
pub const POTION_TIERS: [PotionTier; 5] = [
    PotionTier {
        glint: 0,
        needs: &[],
    },
    PotionTier {
        glint: 120,
        needs: &[("sprout_leaf", 6), ("puff_spore", 4)],
    },
    PotionTier {
        glint: 600,
        needs: &[("hog_bristle", 6), ("wisp_ember", 4)],
    },
    PotionTier {
        glint: 2400,
        needs: &[("crag_shard", 8), ("snap_claw", 6), ("inkstone", 1)],
    },
    PotionTier {
        glint: 9000,
        needs: &[("crag_shard", 14), ("wisp_ember", 10), ("inkstone", 3)],
    },
];

/// Gold per missing charge of an alchemist refill, by potion tier (§13.5 "cost by tier").
pub const REFILL_PER_CHARGE: [u32; 5] = [3, 9, 27, 81, 243];

/// `tier = 1 + potionTier * 0.25` scales the potion heal (`drink` in `player.ts`).
#[inline]
pub const fn potion_heal_mul(potion_tier: u8) -> f32 {
    1.0 + 0.25 * potion_tier as f32
}

/// Why an operation was refused (`Outcome.reason`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum OpResult {
    Ok = 0,
    NothingThere,
    NotNearVendor,
    UnknownVendor,
    WrongVendor,
    NoGold,
    BagFull,
    NothingWorn,
    CannotEquip,
    WrongSlot,
    NothingToRepair,
    NothingToRefill,
    AtMaxTier,
    MissingMaterials,
    NoStock,
    BoonActive,
    Bound,
    NoRoom,
}

/// `Action::Inventory{op}`: bag and equipment operations, valid anywhere.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InvOp {
    /// Equips the bag item into `slot` (or its default slot).
    Equip {
        bag: u16,
        slot: Option<EquipSlot>,
    },
    Unequip {
        slot: EquipSlot,
        to: Option<u16>,
    },
    /// Swaps two bag slots.
    Move {
        from: u16,
        to: u16,
    },
    Sort,
    /// Drops the bag item as a personal drop that never despawns.
    Discard {
        bag: u16,
    },
}

/// `Action::Vendor{op}`: only next to the matching NPC (§8.3 step 7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VendorOp {
    /// Buys stock item `item` of the vendor.
    Buy {
        item: u8,
    },
    Sell {
        bag: u16,
    },
    SellJunk,
    SellMaterials,
    /// Buys back entry `item` of the buy-back list (0 = most recent).
    BuyBack {
        item: u8,
    },
    Repair {
        slot: EquipSlot,
    },
    RepairAll,
    Salvage {
        bag: u16,
    },
    /// Alchemist: fills the tonic charges.
    Refill,
    /// Alchemist: brews the next tonic tier.
    BrewTonic,
    /// Tinker: one item of a slot, rolled as chest loot, for a price.
    Gamble {
        slot: BaseSlot,
    },
    /// Alchemist: a timed boon (`content/boons.json`, row `boon`).
    Tonic {
        boon: u8,
    },
}

impl InvOp {
    /// Code of the operation in [`Outcome::op`].
    pub const fn code(&self) -> u16 {
        OP_INVENTORY
            | match self {
                Self::Equip { .. } => 0,
                Self::Unequip { .. } => 1,
                Self::Move { .. } => 2,
                Self::Sort => 3,
                Self::Discard { .. } => 4,
            }
    }
}

impl VendorOp {
    /// Code of the operation in [`Outcome::op`].
    pub const fn code(&self) -> u16 {
        OP_VENDOR
            | match self {
                Self::Buy { .. } => 0,
                Self::Sell { .. } => 1,
                Self::SellJunk => 2,
                Self::SellMaterials => 3,
                Self::BuyBack { .. } => 4,
                Self::Repair { .. } => 5,
                Self::RepairAll => 6,
                Self::Salvage { .. } => 7,
                Self::Refill => 8,
                Self::BrewTonic => 9,
                Self::Gamble { .. } => 10,
                Self::Tonic { .. } => 11,
            }
    }
}

/// One finished operation: for the room (rejections, anti-cheat) and the event buffer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Outcome {
    pub avatar: u16,
    pub op: u16,
    pub result: OpResult,
    /// Gold spent or gained, 0 otherwise.
    pub value: u32,
}

/// Outcomes queued since the last tick.
#[derive(Clone, Debug)]
pub struct Outcomes {
    pub list: Vec<Outcome>,
    pub dropped: u32,
}

impl Outcomes {
    pub(crate) fn new() -> Self {
        Self {
            list: Vec::with_capacity(MAX_OUTCOMES),
            dropped: 0,
        }
    }
}

/// A town vendor (the reference roles with an operation).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vendor {
    Smith = 0,
    Alchemist = 1,
    Tinker = 2,
}

/// Stock rows per vendor; the tinker sells nothing (gamble only).
const STOCK_SIZE: [u8; 3] = [8, 4, 0];
/// Item slots each stocking vendor holds.
const STOCK_SLOTS: [&[BaseSlot]; 2] = [
    &[
        BaseSlot::Weapon,
        BaseSlot::Offhand,
        BaseSlot::Helm,
        BaseSlot::Chest,
        BaseSlot::Gloves,
        BaseSlot::Legs,
        BaseSlot::Boots,
    ],
    &[BaseSlot::Amulet, BaseSlot::Ring],
];
/// Stock rarity weights (common, magic, rare) per zone vendor tier 1..=3.
const STOCK_RARITY: [[u32; 3]; 3] = [[70, 30, 0], [40, 45, 15], [20, 50, 30]];
/// `sell_materials` keeps the crafting materials.
const KEEP_MATERIALS: [&str; 3] = ["scrap", "thread", "inkstone"];

/// What an avatar owns beyond its sheet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Goods {
    pub gold: u32,
    pub potions: u8,
    pub potion_tier: u8,
    /// Durability left in each equipped slot; 0 is broken (no stats until repaired).
    pub durability: [u8; EQUIP_SLOT_COUNT],
    /// Hits dealt or taken since the last durability point.
    wear: u8,
    /// The last 12 sold items; `[0]` is the most recent.
    pub buy_back: [Option<ItemInstance>; BUY_BACK],
    /// Bit `i` of `sold[npc]`: stock item `i` of that NPC was bought on `stock_day`.
    sold: [u8; MAX_NPCS],
    stock_day: u32,
}

impl Default for Goods {
    fn default() -> Self {
        Self::new()
    }
}

impl Goods {
    /// A new character's purse, tonics and fresh gear.
    pub const fn new() -> Self {
        Self {
            gold: START_GOLD,
            potions: START_POTIONS,
            potion_tier: 0,
            durability: [MAX_DURABILITY; EQUIP_SLOT_COUNT],
            wear: 0,
            buy_back: [None; BUY_BACK],
            sold: [0; MAX_NPCS],
            stock_day: 0,
        }
    }

    /// The `i`-th buy-back entry (0 = most recent), if any.
    #[inline]
    pub fn buy_back(&self, i: u8) -> Option<&ItemInstance> {
        self.buy_back.get(i as usize).and_then(Option::as_ref)
    }

    /// Repair price of `item` with `missing` durability: `ilvl × rarity factor × missing / max`
    /// (§13.5); the factor is the rarity's sell factor (`RARITY_INFO.sell`).
    pub fn repair_cost(&self, db: &ContentDb, item: &ItemInstance, missing: u8) -> u32 {
        let factor = db
            .item_rules
            .rarities
            .iter()
            .find(|r| r.rarity == item.rarity)
            .map_or(1.0, |r| r.sell);
        ((f32::from(item.ilvl) * factor * f32::from(missing)) / f32::from(MAX_DURABILITY)).ceil()
            as u32
    }

    fn push_buy_back(&mut self, item: ItemInstance) {
        for k in (1..BUY_BACK).rev() {
            self.buy_back[k] = self.buy_back[k - 1];
        }
        self.buy_back[0] = Some(item);
    }

    /// Starts a new stock day when the world day changed.
    fn sync_day(&mut self, day: u32) {
        if self.stock_day != day {
            self.stock_day = day;
            self.sold = [0; MAX_NPCS];
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Helpers

fn inv_err(e: InventoryError) -> OpResult {
    match e {
        InventoryError::NothingThere => OpResult::NothingThere,
        InventoryError::UnknownClass | InventoryError::CannotEquip(_) => OpResult::CannotEquip,
        InventoryError::WrongSlot => OpResult::WrongSlot,
        InventoryError::BagTooFullForOtherHand
        | InventoryError::BagFull
        | InventoryError::StashFull => OpResult::BagFull,
        InventoryError::NothingWorn => OpResult::NothingWorn,
    }
}

fn alive(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.used.get(a).copied().unwrap_or(false) && !w.avatars.life[a].dead
}

fn record(w: &mut ZoneWorld, a: usize, code: u16, result: OpResult, value: u32) {
    if w.outcomes.list.len() >= MAX_OUTCOMES {
        w.outcomes.dropped = w.outcomes.dropped.saturating_add(1);
        return;
    }
    w.outcomes.list.push(Outcome {
        avatar: a as u16,
        op: code,
        result,
        value,
    });
}

/// The worn item of `slot`, if any.
fn worn(w: &ZoneWorld, a: usize, slot: EquipSlot) -> Option<ItemInstance> {
    w.avatars.sheet[a].inventory.equipment.get(slot).copied()
}

/// Charges of the avatar's tonic belt.
fn charges(w: &ZoneWorld, a: usize) -> u8 {
    w.avatars.build[a].derived.potion_charges.max(0) as u8
}

/// The `n`-th base of `slots` that `cls` can use.
fn nth_usable(
    db: &ContentDb,
    cls: &rb_sim_content::combat::ClassDef,
    slots: &[BaseSlot],
    n: u32,
) -> Option<ItemBaseId> {
    let mut left = n;
    for (i, base) in db.item_bases.rows().iter().enumerate() {
        if !slots.contains(&base.slot) || !usable_by(cls, ItemBaseId(i as u16), base) {
            continue;
        }
        if left == 0 {
            return Some(ItemBaseId(i as u16));
        }
        left -= 1;
    }
    None
}

/// How many bases of `slots` `cls` can use.
fn usable_count(db: &ContentDb, cls: &rb_sim_content::combat::ClassDef, slots: &[BaseSlot]) -> u32 {
    db.item_bases
        .rows()
        .iter()
        .enumerate()
        .filter(|(i, b)| slots.contains(&b.slot) && usable_by(cls, ItemBaseId(*i as u16), b))
        .count() as u32
}

const STOCK_RARITIES: [Rarity; 3] = [Rarity::Common, Rarity::Magic, Rarity::Rare];

// ---------------------------------------------------------------------------------------------
// Read side

/// The purse of avatar `a`.
#[inline]
pub(crate) fn goods_mut(w: &mut ZoneWorld, a: usize) -> &mut Goods {
    &mut w.goods[a]
}

/// The purse, tonics and durability of avatar `slot`.
#[inline]
pub fn goods(w: &ZoneWorld, slot: u16) -> Option<&Goods> {
    let i = slot as usize;
    (i < MAX_AVATARS && w.avatars.used[i]).then(|| &w.goods[i])
}

/// The vendor behind NPC `npc`, when avatar `a` stands next to it.
pub fn vendor_at(w: &ZoneWorld, a: usize, npc: u16) -> Result<Vendor, OpResult> {
    let Some(n) = w.npcs.list.get(npc as usize) else {
        return Err(OpResult::UnknownVendor);
    };
    let v = &w.avatars.mv[a];
    if len2(v.x - n.x, v.z - n.z) > VENDOR_RANGE * VENDOR_RANGE {
        return Err(OpResult::NotNearVendor);
    }
    let role = match n.npc.and_then(|id| w.db.npcs.get(id.index())) {
        Some(def) => match def.role {
            NpcRole::Smith => Vendor::Smith,
            NpcRole::Alchemist => Vendor::Alchemist,
            NpcRole::Tinker => Vendor::Tinker,
            _ => return Err(OpResult::UnknownVendor),
        },
        // Site NPCs carry their role index (`SiteNpcRole`).
        None => match n.role {
            0 => Vendor::Alchemist,
            2 => Vendor::Smith,
            4 => Vendor::Tinker,
            _ => return Err(OpResult::UnknownVendor),
        },
    };
    Ok(role)
}

/// How many stock items `vendor` offers.
#[inline]
pub const fn stock_size(vendor: Vendor) -> u8 {
    STOCK_SIZE[vendor as usize]
}

#[inline]
fn stock_slots(vendor: Vendor) -> &'static [BaseSlot] {
    STOCK_SLOTS[(vendor as usize).min(1)]
}

fn stock_seed(a: usize, npc: u16, i: u8, day: u32) -> u32 {
    hash_int(
        a as i32,
        i32::from(npc),
        (day as i32) ^ (i32::from(i).wrapping_mul(0x45d9_f3b)),
    )
}

/// The `i`-th stock item of `npc` for avatar `a`: rolled from `hash(avatar, npc, world day, i)`
/// (§13.5), so it is the same on every lookup of the day and changes at the day rollover.
pub fn stock_item(
    w: &ZoneWorld,
    a: usize,
    npc: u16,
    vendor: Vendor,
    i: u8,
) -> Option<ItemInstance> {
    if i >= stock_size(vendor) {
        return None;
    }
    let db = w.db;
    let sheet = &w.avatars.sheet[a];
    let cls = db.classes.get(sheet.class_id.index())?;
    let seed = stock_seed(a, npc, i, stakes::world_day(w));
    let mut rng = Pcg32::new(u64::from(seed), stream::LOOT);
    let slots = stock_slots(vendor);
    let count = usable_count(db, cls, slots);
    if count == 0 {
        return None;
    }
    let base = nth_usable(db, cls, slots, rng.below(count))?;
    let tier = (w.cfg.vendor_tier.max(1) as usize).min(STOCK_RARITY.len()) - 1;
    let weights = STOCK_RARITY[tier];
    let total = weights.iter().sum::<u32>().max(1);
    let mut roll = rng.below(total);
    let mut rarity = Rarity::Rare;
    for (r, wt) in STOCK_RARITIES.iter().zip(weights) {
        if roll < wt {
            rarity = *r;
            break;
        }
        roll -= wt;
    }
    let level = u16::from(sheet.level.max(1));
    Some(generate_item(
        db,
        &mut rng,
        (1 << 63) | u64::from(seed),
        &RollOptions {
            ilvl: level,
            rarity: Some(rarity),
            base: Some(base),
            class_id: Some(sheet.class_id),
            tier: loot::world_tier(w),
            ..RollOptions::default()
        },
    ))
}

/// Whether stock item `i` of `npc` was bought by avatar `a` today.
pub fn stock_bought(w: &ZoneWorld, a: usize, npc: u16, i: u8) -> bool {
    let g = &w.goods[a];
    g.stock_day == stakes::world_day(w)
        && (npc as usize) < MAX_NPCS
        && g.sold[npc as usize] & (1 << (i & 7)) != 0
}

/// Vendor price of `item`.
pub fn stock_price(w: &ZoneWorld, item: &ItemInstance) -> u32 {
    sell_value(w.db, item).saturating_mul(BUY_MARKUP)
}

/// `gamblePrice`: `round(60 + level * 14)`.
pub fn gamble_price(level: u8) -> u32 {
    60 + u32::from(level) * 14
}

/// Price of the tonic boon `def`: one gold per ten seconds.
pub fn tonic_price(seconds: u32) -> u32 {
    (seconds / 10).max(1)
}

/// The gear that gives stats: worn items whose slot is not broken.
pub(crate) fn effective_gear(w: &ZoneWorld, a: usize) -> Equipment {
    let mut gear = w.avatars.sheet[a].inventory.equipment;
    let Some(g) = w.goods.get(a) else {
        return gear;
    };
    for (i, slot) in EquipSlot::ALL.iter().enumerate() {
        if g.durability[i] == 0 && gear.get(*slot).is_some() {
            gear.set(*slot, None);
        }
    }
    gear
}

// ---------------------------------------------------------------------------------------------
// Commands

/// `PickUp`, `Inventory{op}` and `Vendor{op}`: applied at once, between ticks.
pub fn apply_goods(w: &mut ZoneWorld, cmds: &[ZoneCommand]) {
    for c in cmds {
        let i = c.avatar as usize;
        if !alive(w, i) {
            continue;
        }
        match c.kind {
            ZoneCommandKind::PickUp { drop } => loot::want(w, i, drop),
            ZoneCommandKind::Inventory(op) => {
                let (result, value) = run_inventory(w, i, op);
                record(w, i, op.code(), result, value);
            }
            ZoneCommandKind::Vendor { npc, op } => {
                let (result, value) = run_vendor(w, i, npc, op);
                record(w, i, op.code(), result, value);
            }
            _ => {}
        }
    }
}

/// A fresh purse for avatar `a` (it joined).
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(g) = w.goods.get_mut(a) {
        *g = Goods::new();
    }
}

/// Restores the purse of avatar `a` from a save (P8 handoff).
pub fn set_goods(w: &mut ZoneWorld, slot: u16, goods: &Goods) {
    if let Some(g) = w.goods.get_mut(slot as usize) {
        *g = *goods;
    }
}

fn run_inventory(w: &mut ZoneWorld, a: usize, op: InvOp) -> (OpResult, u32) {
    match op {
        InvOp::Equip { bag, slot } => {
            let sheet = &mut w.avatars.sheet[a];
            let (class_id, level) = (sheet.class_id, sheet.level);
            match equip_from_bag(w.db, class_id, level, &mut sheet.inventory, bag, slot) {
                Ok(()) => {
                    w.avatars.dirty[a] = true;
                    (OpResult::Ok, 0)
                }
                Err(e) => (inv_err(e), 0),
            }
        }
        InvOp::Unequip { slot, to } => {
            let inv = &mut w.avatars.sheet[a].inventory;
            match unequip(inv, slot, to) {
                Ok(()) => {
                    w.avatars.dirty[a] = true;
                    (OpResult::Ok, 0)
                }
                Err(e) => (inv_err(e), 0),
            }
        }
        InvOp::Move { from, to } => {
            if from as usize >= BAG_SIZE || to as usize >= BAG_SIZE {
                return (OpResult::NothingThere, 0);
            }
            let bag = &mut w.avatars.sheet[a].inventory.bag;
            if bag[from as usize].is_none() && bag[to as usize].is_none() {
                return (OpResult::NothingThere, 0);
            }
            bag.swap(from as usize, to as usize);
            (OpResult::Ok, 0)
        }
        InvOp::Sort => {
            let bag = &mut w.avatars.sheet[a].inventory.bag;
            sort_bag(w.db, bag);
            (OpResult::Ok, 0)
        }
        InvOp::Discard { bag } => {
            let Some(item) = w.avatars.sheet[a]
                .inventory
                .bag
                .get(bag as usize)
                .copied()
                .flatten()
            else {
                return (OpResult::NothingThere, 0);
            };
            let v = w.avatars.mv[a];
            if loot::spawn(
                w,
                DropPayload::Item(item),
                a as u16,
                v.x,
                v.z,
                v.x + 0.8,
                v.z + 0.4,
                true,
            )
            .is_none()
            {
                return (OpResult::NoRoom, 0);
            }
            w.avatars.sheet[a].inventory.bag[bag as usize] = None;
            (OpResult::Ok, 0)
        }
    }
}

fn need_vendor(w: &ZoneWorld, a: usize, npc: u16, want: Vendor) -> Result<(), OpResult> {
    match vendor_at(w, a, npc) {
        Ok(v) if v == want => Ok(()),
        Ok(_) => Err(OpResult::WrongVendor),
        Err(e) => Err(e),
    }
}

/// Every worn item loses `n` durability; `true` when one broke.
fn wear_all(w: &mut ZoneWorld, a: usize, n: u8) -> bool {
    let mut broke = false;
    for (i, slot) in EquipSlot::ALL.iter().enumerate() {
        if worn(w, a, *slot).is_none() {
            continue;
        }
        let d = &mut w.goods[a].durability[i];
        if *d > 0 {
            *d = d.saturating_sub(n);
            broke |= *d == 0;
        }
    }
    broke
}

fn run_vendor(w: &mut ZoneWorld, a: usize, npc: u16, op: VendorOp) -> (OpResult, u32) {
    use OpResult::*;
    let vendor = match vendor_at(w, a, npc) {
        core::result::Result::Ok(v) => v,
        Err(e) => return (e, 0),
    };
    match op {
        VendorOp::Buy { item } => {
            if stock_bought(w, a, npc, item) {
                return (NoStock, 0);
            }
            let Some(it) = stock_item(w, a, npc, vendor, item) else {
                return (NoStock, 0);
            };
            let price = stock_price(w, &it);
            if w.goods[a].gold < price {
                return (NoGold, 0);
            }
            if first_free(&w.avatars.sheet[a].inventory.bag).is_none() {
                return (BagFull, 0);
            }
            w.goods[a].gold -= price;
            let day = stakes::world_day(w);
            w.goods[a].sync_day(day);
            w.goods[a].sold[npc as usize] |= 1 << (item & 7);
            let bag = &mut w.avatars.sheet[a].inventory.bag;
            let _ = add_to_bag(bag, it);
            (Ok, price)
        }
        VendorOp::Sell { bag } => {
            let Some(item) = w.avatars.sheet[a]
                .inventory
                .bag
                .get(bag as usize)
                .copied()
                .flatten()
            else {
                return (NothingThere, 0);
            };
            if item.bound {
                return (Bound, 0);
            }
            let value = sell_value(w.db, &item);
            w.avatars.sheet[a].inventory.bag[bag as usize] = None;
            w.goods[a].gold = w.goods[a].gold.saturating_add(value);
            w.goods[a].push_buy_back(item);
            (Ok, value)
        }
        VendorOp::SellJunk => {
            let mut total = 0u32;
            for i in 0..BAG_SIZE {
                let Some(item) = w.avatars.sheet[a].inventory.bag[i] else {
                    continue;
                };
                if item.junk {
                    total = total.saturating_add(sell_value(w.db, &item));
                    w.avatars.sheet[a].inventory.bag[i] = None;
                }
            }
            w.goods[a].gold = w.goods[a].gold.saturating_add(total);
            (if total > 0 { Ok } else { NothingThere }, total)
        }
        VendorOp::SellMaterials => {
            let mut total = 0u32;
            for i in 0..w
                .db
                .materials
                .len()
                .min(w.avatars.sheet[a].inventory.materials.len())
            {
                let Some(def) = w.db.materials.get(i) else {
                    continue;
                };
                let n = w.avatars.sheet[a].inventory.materials[i];
                if n == 0 || def.value == 0 || KEEP_MATERIALS.contains(&def.key.as_str()) {
                    continue;
                }
                total = total.saturating_add(def.value.saturating_mul(n));
                w.avatars.sheet[a].inventory.materials[i] = 0;
            }
            w.goods[a].gold = w.goods[a].gold.saturating_add(total);
            (if total > 0 { Ok } else { NothingThere }, total)
        }
        VendorOp::BuyBack { item } => {
            let Some(it) = w.goods[a].buy_back(item).copied() else {
                return (NothingThere, 0);
            };
            let price = sell_value(w.db, &it);
            if w.goods[a].gold < price {
                return (NoGold, 0);
            }
            if first_free(&w.avatars.sheet[a].inventory.bag).is_none() {
                return (BagFull, 0);
            }
            w.goods[a].gold -= price;
            let g = &mut w.goods[a];
            for k in item as usize..BUY_BACK - 1 {
                g.buy_back[k] = g.buy_back[k + 1];
            }
            g.buy_back[BUY_BACK - 1] = None;
            let bag = &mut w.avatars.sheet[a].inventory.bag;
            let _ = add_to_bag(bag, it);
            (Ok, price)
        }
        VendorOp::Repair { slot } => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Smith) {
                return (e, 0);
            }
            let Some(item) = worn(w, a, slot) else {
                return (NothingWorn, 0);
            };
            let i = slot.index();
            let missing = MAX_DURABILITY - w.goods[a].durability[i];
            if missing == 0 {
                return (NothingToRepair, 0);
            }
            let cost = w.goods[a].repair_cost(w.db, &item, missing);
            if w.goods[a].gold < cost {
                return (NoGold, 0);
            }
            w.goods[a].gold -= cost;
            let was_broken = w.goods[a].durability[i] == 0;
            w.goods[a].durability[i] = MAX_DURABILITY;
            if was_broken {
                w.avatars.dirty[a] = true;
            }
            (Ok, cost)
        }
        VendorOp::RepairAll => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Smith) {
                return (e, 0);
            }
            let mut total = 0u32;
            let mut broken = false;
            for (i, slot) in EquipSlot::ALL.iter().enumerate() {
                let Some(item) = worn(w, a, *slot) else {
                    continue;
                };
                let missing = MAX_DURABILITY - w.goods[a].durability[i];
                if missing == 0 {
                    continue;
                }
                total = total.saturating_add(w.goods[a].repair_cost(w.db, &item, missing));
                broken |= missing == MAX_DURABILITY;
            }
            if total == 0 {
                return (NothingToRepair, 0);
            }
            if w.goods[a].gold < total {
                return (NoGold, 0);
            }
            w.goods[a].gold -= total;
            w.goods[a].durability = [MAX_DURABILITY; EQUIP_SLOT_COUNT];
            if broken {
                w.avatars.dirty[a] = true;
            }
            (Ok, total)
        }
        VendorOp::Salvage { bag } => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Smith) {
                return (e, 0);
            }
            let Some(item) = w.avatars.sheet[a]
                .inventory
                .bag
                .get(bag as usize)
                .copied()
                .flatten()
            else {
                return (NothingThere, 0);
            };
            w.avatars.sheet[a].inventory.bag[bag as usize] = None;
            let yield_ = salvage_yield(w.db, &item);
            let materials = &mut w.avatars.sheet[a].inventory.materials;
            for &(id, n) in yield_.iter() {
                add_material(materials, id, u32::from(n));
            }
            (Ok, 0)
        }
        VendorOp::Refill => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Alchemist) {
                return (e, 0);
            }
            let full = charges(w, a);
            let missing = full.saturating_sub(w.goods[a].potions);
            if missing == 0 {
                return (NothingToRefill, 0);
            }
            let tier = w.goods[a].potion_tier.min(4) as usize;
            let cost = u32::from(missing) * REFILL_PER_CHARGE[tier];
            if w.goods[a].gold < cost {
                return (NoGold, 0);
            }
            w.goods[a].gold -= cost;
            w.goods[a].potions = full;
            (Ok, cost)
        }
        VendorOp::BrewTonic => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Alchemist) {
                return (e, 0);
            }
            let Some(next) = POTION_TIERS.get(w.goods[a].potion_tier as usize + 1) else {
                return (AtMaxTier, 0);
            };
            if w.goods[a].gold < next.glint {
                return (NoGold, 0);
            }
            let materials = &w.avatars.sheet[a].inventory.materials;
            for &(key, n) in next.needs {
                let have =
                    w.db.materials
                        .find(key)
                        .map_or(0, |i| material_count(materials, MaterialId(i as u16)));
                if have < n {
                    return (MissingMaterials, 0);
                }
            }
            for &(key, n) in next.needs {
                if let Some(i) = w.db.materials.find(key) {
                    spend_material(
                        &mut w.avatars.sheet[a].inventory.materials,
                        MaterialId(i as u16),
                        n,
                    );
                }
            }
            w.goods[a].gold -= next.glint;
            w.goods[a].potion_tier += 1;
            w.goods[a].potions = charges(w, a);
            (Ok, next.glint)
        }
        VendorOp::Gamble { slot } => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Tinker) {
                return (e, 0);
            }
            let level = w.avatars.sheet[a].level;
            let price = gamble_price(level);
            if w.goods[a].gold < price {
                return (NoGold, 0);
            }
            if first_free(&w.avatars.sheet[a].inventory.bag).is_none() {
                return (BagFull, 0);
            }
            let cls = match w.db.classes.get(w.avatars.sheet[a].class_id.index()) {
                Some(c) => c,
                None => return (NoStock, 0),
            };
            let Some(base) = nth_usable(w.db, cls, core::slice::from_ref(&slot), 0) else {
                return (NoStock, 0);
            };
            let mut rarity = roll_rarity(
                &mut w.rng_loot,
                &RarityOdds::new(1.4, DropRank::Chest, u16::from(level.max(1))),
            );
            if rarity == Rarity::Common {
                rarity = Rarity::Magic;
            }
            let uid = loot::take_uid(w);
            let item = generate_item(
                w.db,
                &mut w.rng_loot,
                uid,
                &RollOptions {
                    ilvl: u16::from(level.max(1)),
                    rarity: Some(rarity),
                    base: Some(base),
                    class_id: Some(w.avatars.sheet[a].class_id),
                    ..RollOptions::default()
                },
            );
            w.goods[a].gold -= price;
            let bag = &mut w.avatars.sheet[a].inventory.bag;
            let _ = add_to_bag(bag, item);
            (Ok, price)
        }
        VendorOp::Tonic { boon } => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Alchemist) {
                return (e, 0);
            }
            let Some(def) = w.db.boons.get(boon as usize) else {
                return (NothingThere, 0);
            };
            if crate::zone::systems::discover::has_boon(w, a) {
                return (BoonActive, 0);
            }
            let price = tonic_price(def.seconds);
            if w.goods[a].gold < price {
                return (NoGold, 0);
            }
            w.goods[a].gold -= price;
            crate::zone::systems::discover::grant_boon(w, a, BoonId(u16::from(boon)));
            (Ok, price)
        }
    }
}

/// The tick step: emits last tick's outcomes, then wears the gear of avatars that fought or died.
pub fn run(w: &mut ZoneWorld) {
    for o in w.outcomes.list.drain(..) {
        w.events.push(
            ZoneEvent::new(ZoneEventKind::OpResult, o.avatar, NONE)
                .value(u32::from(o.op))
                .ab(o.value as f32, 0.0)
                .flags(o.result as u8),
        );
    }
    let n = w.events.as_slice().len();
    for i in 0..n {
        let e = w.events.as_slice()[i];
        match e.kind {
            ZoneEventKind::Damage => {
                let who = if e.flags & event_flags::TO_MONSTER != 0 {
                    e.actor
                } else {
                    e.other
                };
                if who == NONE {
                    continue;
                }
                let a = who as usize;
                if a >= w.goods.len() {
                    continue;
                }
                let due = {
                    let g = &mut w.goods[a];
                    g.wear = g.wear.wrapping_add(1);
                    if g.wear >= HITS_PER_POINT {
                        g.wear = 0;
                        true
                    } else {
                        false
                    }
                };
                if due && wear_all(w, a, 1) {
                    w.avatars.dirty[a] = true;
                }
            }
            ZoneEventKind::AvatarDied => {
                let a = e.actor as usize;
                if a < w.goods.len() && wear_all(w, a, DEATH_LOSS) {
                    w.avatars.dirty[a] = true;
                }
            }
            _ => {}
        }
    }
}

/// Hashes what the avatars own.
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let g = &w.goods[a];
        h.u32(g.gold);
        h.u32(u32::from(g.potions));
        h.u32(u32::from(g.potion_tier));
        for d in g.durability {
            h.u32(u32::from(d));
        }
        for b in g.buy_back {
            h.u32(b.map_or(0, |it| it.uid as u32));
        }
        for s in g.sold {
            h.u32(u32::from(s));
        }
    }
    h.u32(w.outcomes.dropped);
}
