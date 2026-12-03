// Ported from Brushwild (MIT) src/game/systems/vendors.ts — see THIRD_PARTY_NOTICES.md
//! Vendors, inventory operations and durability (`docs/specs/mmo.md` §8.3 step 7, §13.5): what an
//! avatar owns beyond its sheet (gold and buy-back), vendor stock rolled per character and UTC
//! day, item durability, and every `Inventory{op}` / `Vendor{op}` command. `apply` latches the
//! commands; the vendor step of the next tick runs them and reports one [`Outcome`] each. Tonic
//! counts and the tonic tier live in `skills` (`ZoneWorld::potions`).

use crate::zone::systems::economy::{self, GoldReason};
use rb_sim_content::ContentDb;
use rb_sim_content::common::{BaseSlot, NpcRole, Rarity};
use rb_sim_content::ids::{BoonId, ItemBaseId};
use rb_sim_content::items::ItemBaseDef;
use rb_sim_content::world::{HOUSES, HouseDef, MountStock, StockRules, VendorRules, VendorTier};
use rb_sim_math::len2;
use rb_sim_rng::{Pcg32, hash_int, stream};

use crate::rpg::inventory::{
    BAG_SIZE, EquipSlot, Equipment, InventoryError, add_to_bag, equip_from_bag, first_free,
    material_count, sort_bag, spend_material, unequip,
};
use crate::rpg::items::{
    DropRank, DropSource, ItemInstance, ItemOrigin, MAX_DURABILITY, RarityOdds, RollOptions,
    base_drops, generate_item, is_mount, mount_item, required_level, roll_rarity, sell_value,
    usable_by,
};
use crate::zone::state::NONE;
use crate::zone::systems::crafting::{self, CraftOp};
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::mail::{self, MailOp};
use crate::zone::systems::market::{self, MarketOp};
use crate::zone::systems::progression::{self, ProgressOp};
use crate::zone::systems::{companion, discover, pvp};
use crate::zone::world::{
    MAX_AVATARS, MAX_NPCS, ZoneCommand, ZoneCommandKind, ZoneEvent, ZoneEventKind, ZoneWorld,
    event_flags,
};

/// Items kept for buy-back (§13.5: the last 12 sold in the session).
pub const BUY_BACK: usize = 12;
/// Hits dealt or taken per durability point (§13.5).
pub const HITS_PER_POINT: u8 = 40;
/// Durability lost on a death (10 % of [`MAX_DURABILITY`]).
pub const DEATH_LOSS: u8 = 10;
/// How close an avatar must be to use an NPC (`dist <= 2.6` in `player.ts`).
pub const VENDOR_RANGE: f32 = 2.6;
/// Starting purse (`newCharacter`: 20 glint).
pub const START_GOLD: u32 = 20;
/// Operations latched between two ticks; more are counted in `dropped`.
pub const MAX_OPS: usize = 256;
/// One vendor stock day: stock refreshes at 00:00 UTC (§13.5).
const STOCK_DAY_MS: u64 = 86_400_000;

// The op code of `Outcome::op` is `range | index`: each system that reports outcomes owns one
// range of 256 codes, listed here so two never share one. The next system takes `0x0600`.
/// [`InvOp`] codes: `0x0000..=0x00FF`.
pub const OP_INVENTORY: u16 = 0x0000;
/// [`VendorOp`] codes: `0x0100..=0x01FF`.
pub const OP_VENDOR: u16 = 0x0100;
/// `ProgressOp` codes (`progression`): `0x0200..=0x02FF`.
pub const OP_PROGRESS: u16 = 0x0200;
/// `TradeOp` codes (`trade`): `0x0300..=0x03FF`.
pub const OP_TRADE: u16 = 0x0300;
/// [`CraftOp`] codes (`crafting`): `0x0400..=0x04FF`.
pub const OP_CRAFTING: u16 = 0x0400;
/// `MarketOp` codes (`market`, `0x0500..=0x050F`) and mail (`mail`, `0x0510..=0x05FF`).
pub const OP_MARKET: u16 = 0x0500;

/// Tonic tiers: the starter and four the alchemist brews. Their costs and the refill prices are
/// in `content/vendors.json`.
pub const POTION_TIERS: usize = 5;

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
    // Progression (P17).
    NoPoints,
    MaxRank,
    /// A tree or board rule is in the way.
    Locked,
    NothingToRefund,
    NotSafe,
    Disabled,
    /// Meditation is for characters well under the account's highest level.
    TooHigh,
    DailyCap,
    /// Damage was dealt or taken too recently.
    InCombat,
    // Crafting (P19).
    WrongRarity,
    NoSockets,
    MaxSockets,
    /// Town vendors and the market clerk turn red names of 3 points or more away (P27, §15.3).
    Outlaw,
    // Market and mail (P21).
    /// A price of 0 or above `market::MAX_PRICE`.
    BadPrice,
    /// `market::MAX_LISTINGS` open listings already.
    TooManyListings,
    /// Too many market or mail operations wait for the save.
    Busy,
    /// No such mail in the mailbox.
    NoMail,
    /// The second branch has no more slots on the bar.
    SecondFull,
    /// The hero's level is too low.
    TooLow,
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
    /// Marks or unmarks the bag item as junk (`Sell junk` sells the marked ones).
    Junk {
        bag: u16,
        junk: bool,
    },
    /// Drops the bag item as a personal drop that never despawns.
    Discard {
        bag: u16,
    },
    /// The story companion's role (`content/companions.json` row).
    CompanionRole {
        role: u8,
    },
    /// Takes node `node` of the current role's tree.
    CompanionLearn {
        node: u8,
    },
    /// Gives back the current role's tree points.
    CompanionReset,
    /// Gives the companion the bag item (a weapon, or an amulet or ring).
    CompanionEquip {
        bag: u16,
    },
    CompanionUnequip {
        slot: u8,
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
    /// Sells every unbound item marked as junk.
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
                Self::Junk { .. } => 5,
                Self::CompanionRole { .. } => 6,
                Self::CompanionLearn { .. } => 7,
                Self::CompanionReset => 8,
                Self::CompanionEquip { .. } => 9,
                Self::CompanionUnequip { .. } => 10,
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

/// An operation waiting for the vendor step.
#[derive(Clone, Copy, Debug)]
enum Op {
    Inventory(InvOp),
    Progress(ProgressOp),
    Vendor { npc: u16, op: VendorOp },
    Craft(CraftOp),
    Market(MarketOp),
    Mail(MailOp),
}

/// The latched operations, and the results of those the last tick ran.
#[derive(Clone, Debug)]
pub struct Ops {
    queue: Vec<(u16, Op)>,
    pub results: Vec<Outcome>,
    /// Operations refused because the queue was full.
    pub dropped: u32,
}

impl Ops {
    pub(crate) fn new() -> Self {
        Self {
            queue: Vec::with_capacity(MAX_OPS),
            results: Vec::with_capacity(MAX_OPS),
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

/// `sell_materials` keeps what the forge spends: the upgrade, imprint and reroll materials
/// (`crafting::upgrade_materials` and the rest), the socket burin and the ward scroll (mmo.md §13.6).
const KEEP_MATERIALS: [&str; 8] = [
    "scrap",
    "thread",
    "inkstone",
    "soot",
    "oak_gall",
    "lampblack",
    crafting::ADD_SOCKET_MATERIAL,
    crafting::WARD_MATERIAL,
];

/// What an avatar owns beyond its sheet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Goods {
    pub gold: u32,
    /// A stable id of the character: vendor stock is rolled from it. The room sets it with the
    /// save; until then it is the avatar slot.
    pub stock_key: u32,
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
    /// A new character's purse.
    pub const fn new() -> Self {
        Self {
            gold: START_GOLD,
            stock_key: 0,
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

    /// The stock day and the per-NPC bought bits of that day (saved, so a rejoin does not
    /// restock what was bought).
    pub fn stock_marks(&self) -> (u32, &[u8; MAX_NPCS]) {
        (self.stock_day, &self.sold)
    }

    /// Restores [`Self::stock_marks`] from a save; missing NPCs stay unbought.
    pub fn set_stock_marks(&mut self, day: u32, sold: &[u8]) {
        self.stock_day = day;
        self.sold = [0; MAX_NPCS];
        for (d, s) in self.sold.iter_mut().zip(sold) {
            *d = *s;
        }
    }

    fn push_buy_back(&mut self, item: ItemInstance) {
        for k in (1..BUY_BACK).rev() {
            self.buy_back[k] = self.buy_back[k - 1];
        }
        self.buy_back[0] = Some(item);
    }

    /// Starts a new stock day when the day changed.
    fn sync_day(&mut self, day: u32) {
        if self.stock_day != day {
            self.stock_day = day;
            self.sold = [0; MAX_NPCS];
        }
    }
}

/// Repair price of `item`: `ilvl × rarity factor × missing / max` (§13.5); the factor is the
/// rarity's sell factor (`RARITY_INFO.sell`).
pub fn repair_cost(db: &ContentDb, item: &ItemInstance) -> u32 {
    let factor = db
        .item_rules
        .rarities
        .iter()
        .find(|r| r.rarity == item.rarity)
        .map_or(1.0, |r| r.sell);
    let missing = MAX_DURABILITY.saturating_sub(item.durability);
    ((f32::from(item.ilvl) * factor * f32::from(missing)) / f32::from(MAX_DURABILITY)).ceil() as u32
}

/// The house of avatar `a` (its row in `houses.json`) and its reputation; `None` before the
/// sorting.
fn studio(w: &ZoneWorld, a: usize) -> Option<(usize, u32)> {
    let log = w.quests.logs.get(a)?;
    let h = usize::from(log.house);
    (h < HOUSES).then(|| (h, u32::try_from(log.rep).unwrap_or(0)))
}

/// The house of avatar `a`, when it holds this territory (§15.7).
fn holding_house(w: &ZoneWorld, a: usize) -> Option<&HouseDef> {
    let (h, _) = studio(w, a)?;
    if w.territory_owner().map(usize::from) != Some(h) {
        return None;
    }
    w.db.houses.get(h)
}

/// What avatar `a` pays to repair `item`: [`repair_cost`] less the holding house's
/// `holding_repair_off` (Sepia's cheaper repair, saga "When it holds a territory").
pub fn repair_cost_for(w: &ZoneWorld, a: usize, item: &ItemInstance) -> u32 {
    let full = repair_cost(w.db, item);
    let off = holding_house(w, a).map_or(0, |h| u64::from(h.holding_repair_off.min(100)));
    full - (u64::from(full) * off / 100) as u32
}

/// The rarity stock row `i` of a `size`-row stock is pinned to for avatar `a`, if any: the
/// ghost-shop's First-Draft piece in row 0, then the Studio tiers its reputation reached, the
/// highest in the last row (§11.4).
fn pinned_rarity(w: &ZoneWorld, a: usize, size: u8, i: u8) -> Option<Rarity> {
    let (_, rep) = studio(w, a)?;
    if i == 0 && holding_house(w, a).is_some_and(|h| h.holding_ghost_stock) {
        return Some(Rarity::Legendary);
    }
    let tiers = &w.db.vendors.studio_stock;
    let reached = tiers.iter().take_while(|t| rep >= t.min_rep).count();
    let from_end = usize::from(size.checked_sub(1)?.checked_sub(i)?);
    (from_end < reached).then(|| tiers[reached - 1 - from_end].rarity)
}

/// The stock day of the shared clock.
#[inline]
pub fn stock_day(w: &ZoneWorld) -> u32 {
    (w.unix_ms / STOCK_DAY_MS) as u32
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

/// The worn item of `slot`, if any.
fn worn(w: &ZoneWorld, a: usize, slot: EquipSlot) -> Option<ItemInstance> {
    w.avatars.sheet[a].inventory.equipment.get(slot).copied()
}

/// Charges of the avatar's tonic belt.
fn charges(w: &ZoneWorld, a: usize) -> u16 {
    w.avatars.build[a].derived.potion_charges.max(0) as u16
}

/// The tonic tier of avatar `a`, within [`POTION_TIERS`].
fn tonic_tier(w: &ZoneWorld, a: usize) -> u8 {
    w.potion_tier(a as u16).min(POTION_TIERS as u8 - 1)
}

/// Whether base `i` is in `slots`, usable by `cls`, made for `level` and this zone and, for
/// vendor stock, one of `carried`.
fn offered(
    cls: &rb_sim_content::combat::ClassDef,
    slots: &[BaseSlot],
    carried: Option<&[ItemBaseId]>,
    at: (u16, DropSource),
    i: usize,
    base: &ItemBaseDef,
) -> bool {
    let id = ItemBaseId(i as u16);
    slots.contains(&base.slot)
        && usable_by(cls, id, base)
        && base_drops(base, at.0, at.1)
        && carried.is_none_or(|list| list.contains(&id))
}

/// The `n`-th offered base.
pub(crate) fn nth_usable(
    db: &ContentDb,
    cls: &rb_sim_content::combat::ClassDef,
    slots: &[BaseSlot],
    carried: Option<&[ItemBaseId]>,
    at: (u16, DropSource),
    n: u32,
) -> Option<ItemBaseId> {
    db.item_bases
        .rows()
        .iter()
        .enumerate()
        .filter(|(i, b)| offered(cls, slots, carried, at, *i, b))
        .nth(n as usize)
        .map(|(i, _)| ItemBaseId(i as u16))
}

/// How many bases are offered.
pub(crate) fn usable_count(
    db: &ContentDb,
    cls: &rb_sim_content::combat::ClassDef,
    slots: &[BaseSlot],
    carried: Option<&[ItemBaseId]>,
    at: (u16, DropSource),
) -> u32 {
    db.item_bases
        .rows()
        .iter()
        .enumerate()
        .filter(|(i, b)| offered(cls, slots, carried, at, *i, b))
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
    if w.avatars.life[a].safe && pvp::outlaw(w, a) {
        return Err(OpResult::Outlaw);
    }
    Ok(role)
}

/// What `vendor` stocks; the tinker sells nothing (gamble only).
#[inline]
fn stock_rules(rules: &VendorRules, vendor: Vendor) -> Option<&StockRules> {
    match vendor {
        Vendor::Smith => Some(&rules.smith),
        Vendor::Alchemist => Some(&rules.alchemist),
        Vendor::Tinker => None,
    }
}

/// How many stock items `vendor` offers.
#[inline]
pub fn stock_size(db: &ContentDb, vendor: Vendor) -> u8 {
    stock_rules(&db.vendors, vendor).map_or(0, |s| s.size)
}

/// The mounts on this smith's shelf (§13.3): those whose `vendors.mounts[].zones` lists this zone.
fn mounts_here(w: &ZoneWorld, vendor: Vendor) -> impl Iterator<Item = &MountStock> {
    let zone = w.quests.zone.filter(|_| vendor == Vendor::Smith);
    w.db.vendors
        .mounts
        .iter()
        .filter(move |m| zone.is_some_and(|z| m.zones.contains(&z)))
}

/// The `k`-th mount on this smith's shelf.
fn mount_stock(w: &ZoneWorld, vendor: Vendor, k: u8) -> Option<&MountStock> {
    mounts_here(w, vendor).nth(usize::from(k))
}

/// How many shop slots `vendor` fills here: its rolled stock, then the mounts sold here.
#[inline]
pub fn shop_size(w: &ZoneWorld, vendor: Vendor) -> u8 {
    let mounts = mounts_here(w, vendor).count().min(usize::from(u8::MAX)) as u8;
    stock_size(w.db, vendor).saturating_add(mounts)
}

/// Whether shop slot `i` of `vendor` is a mount (always in stock, bound when bought).
#[inline]
fn is_mount_slot(w: &ZoneWorld, vendor: Vendor, i: u8) -> bool {
    i.checked_sub(stock_size(w.db, vendor))
        .is_some_and(|k| mount_stock(w, vendor, k).is_some())
}

/// The stock tier of this zone's town: its content zone's `vendor_tier`, else the config's.
fn vendor_tier(w: &ZoneWorld) -> Option<&VendorTier> {
    let zone = w.quests.zone.and_then(|z| w.db.zones.get(z.index()));
    let tier = zone.map_or(0, |z| z.vendor_tier);
    w.db.vendors
        .tier(if tier == 0 { w.cfg.vendor_tier } else { tier })
}

fn stock_seed(key: u32, npc: u16, i: u8, day: u32) -> u32 {
    hash_int(
        key as i32,
        i32::from(npc),
        (day as i32) ^ (i32::from(i).wrapping_mul(0x045d_9f3b)),
    )
}

/// The `i`-th stock item of `npc` for avatar `a`: rolled from `hash(character, npc, day, i)`
/// (§13.5), so it is the same on every lookup of the day (at one character level) and changes at
/// 00:00 UTC. It has no uid until it is bought.
pub fn stock_item(
    w: &ZoneWorld,
    a: usize,
    npc: u16,
    vendor: Vendor,
    i: u8,
) -> Option<ItemInstance> {
    let db = w.db;
    let rules = stock_rules(&db.vendors, vendor)?;
    if i >= rules.size {
        // A mount needs `level`: its item level is two above (`required_level`).
        let m = mount_stock(w, vendor, i - rules.size)?;
        return Some(mount_item(
            0,
            m.base,
            Rarity::Common,
            u16::from(m.level).saturating_add(2),
        ));
    }
    let tier = vendor_tier(w)?;
    let sheet = &w.avatars.sheet[a];
    let cls = db.classes.get(sheet.class_id.index())?;
    let seed = stock_seed(w.goods[a].stock_key, npc, i, stock_day(w));
    let mut rng = Pcg32::new(u64::from(seed), stream::LOOT);
    let carried = Some(tier.bases.as_slice());
    let level = u16::from(sheet.level.clamp(1, tier.max_ilvl.max(1)));
    let at = (
        level,
        DropSource {
            zone: w.quests.zone,
            monster: None,
        },
    );
    let count = usable_count(db, cls, &rules.slots, carried, at);
    if count == 0 {
        return None;
    }
    let base = nth_usable(db, cls, &rules.slots, carried, at, rng.below(count))?;
    let weights = tier.rarity;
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
    if let Some(pinned) = pinned_rarity(w, a, rules.size, i) {
        rarity = pinned;
    }
    Some(generate_item(
        db,
        &mut rng,
        0,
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
    // One bit per rolled item (8 at most); the mount past them is never sold out.
    i < 8
        && g.stock_day == stock_day(w)
        && (npc as usize) < MAX_NPCS
        && g.sold[npc as usize] & (1 << (i & 7)) != 0
}

/// Vendor price of `item`: its sell value times `buy_markup` (§13.5).
pub fn stock_price(w: &ZoneWorld, item: &ItemInstance) -> u32 {
    // A mount has a set price (`vendors.mounts[].price`).
    if is_mount(w.db, item.base)
        && let Some(m) = w.db.vendors.mounts.iter().find(|m| m.base == item.base)
    {
        return m.price;
    }
    sell_value(w.db, item).saturating_mul(w.db.vendors.buy_markup)
}

/// The tinker's price at `level`.
pub fn gamble_price(db: &ContentDb, level: u8) -> u32 {
    let g = db.vendors.gamble;
    g.base
        .saturating_add(u32::from(level).saturating_mul(g.per_level))
}

/// Price of a tonic boon lasting `seconds`.
pub fn tonic_price(db: &ContentDb, seconds: u32) -> u32 {
    (seconds / db.vendors.tonic_seconds_per_gold.max(1)).max(1)
}

/// The gear that gives stats: worn items that are not broken.
pub(crate) fn effective_gear(w: &ZoneWorld, a: usize) -> Equipment {
    let mut gear = w.avatars.sheet[a].inventory.equipment;
    for slot in EquipSlot::ALL {
        if gear.get(slot).is_some_and(|it| it.durability == 0) {
            gear.set(slot, None);
        }
    }
    gear
}

// ---------------------------------------------------------------------------------------------
// Commands

/// `PickUp`, `Inventory{op}` and `Vendor{op}` of `apply`: pickups are latched in `loot`, the
/// operations here until the vendor step.
pub(crate) fn latch(w: &mut ZoneWorld, cmds: &[ZoneCommand]) {
    for c in cmds {
        let i = c.avatar as usize;
        if !alive(w, i) || super::zones::leaving(w, i) {
            continue;
        }
        let op = match c.kind {
            ZoneCommandKind::PickUp { drop } => {
                loot::want(w, i, drop);
                continue;
            }
            ZoneCommandKind::Inventory(op) => Op::Inventory(op),
            ZoneCommandKind::Progress(op) => Op::Progress(op),
            ZoneCommandKind::Vendor { npc, op } => Op::Vendor { npc, op },
            ZoneCommandKind::Craft(op) => Op::Craft(op),
            ZoneCommandKind::Market(op) => Op::Market(op),
            ZoneCommandKind::Mail(op) => Op::Mail(op),
            _ => continue,
        };
        if w.ops.queue.len() < MAX_OPS {
            w.ops.queue.push((c.avatar, op));
        } else {
            w.ops.dropped = w.ops.dropped.saturating_add(1);
        }
    }
}

/// Runs the latched operations in order; each gives one outcome and one event.
fn run_ops(w: &mut ZoneWorld) {
    w.ops.results.clear();
    let mut k = 0;
    while k < w.ops.queue.len() {
        let (avatar, op) = w.ops.queue[k];
        k += 1;
        let a = avatar as usize;
        if !alive(w, a) {
            continue;
        }
        let (code, (result, value)) = match op {
            Op::Inventory(op) => (op.code(), run_inventory(w, a, op)),
            Op::Progress(op) => (op.code(), progression::run_op(w, a, op)),
            Op::Vendor { npc, op } => {
                let before = w.goods[a].gold;
                let out = run_vendor(w, a, npc, op);
                if let Some(reason) = gold_reason(&op) {
                    let delta = i64::from(w.goods[a].gold) - i64::from(before);
                    economy::note(w, a, reason, delta);
                }
                (op.code(), out)
            }
            Op::Craft(op) => (op.code(), crafting::run_op(w, a, op)),
            Op::Market(op) => (op.code(), market::run_op(w, a, op)),
            Op::Mail(op) => (op.code(), mail::run_op(w, a, op)),
        };
        w.ops.results.push(Outcome {
            avatar,
            op: code,
            result,
            value,
        });
        // An upgrade spends its cost whether the roll holds or not: `b` tells the level it ended at.
        let detail = match op {
            Op::Craft(crafting::CraftOp::Upgrade { bag, .. }) => w.avatars.sheet[a]
                .inventory
                .bag
                .get(bag as usize)
                .copied()
                .flatten()
                .map_or(0.0, |i| f32::from(i.upgrade)),
            _ => 0.0,
        };
        w.events.push(
            ZoneEvent::new(ZoneEventKind::OpResult, avatar, NONE)
                .value(u32::from(code))
                .ab(value as f32, detail)
                .flags(result as u8),
        );
    }
    w.ops.queue.clear();
}

/// A fresh purse for avatar `a` (it joins). Call before the first build compile.
pub(crate) fn reset(w: &mut ZoneWorld, a: usize) {
    if let Some(g) = w.goods.get_mut(a) {
        *g = Goods {
            stock_key: a as u32,
            ..Goods::new()
        };
    }
}

/// Avatar `a` left: its latched operations must not run on the next avatar in the slot.
pub(crate) fn forget(w: &mut ZoneWorld, a: u16) {
    w.ops.queue.retain(|(owner, _)| *owner != a);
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
        InvOp::CompanionRole { role } => (companion::set_role(w, a, role), 0),
        InvOp::CompanionLearn { node } => (companion::learn(w, a, node), 0),
        InvOp::CompanionReset => (companion::reset_tree(w, a), 0),
        InvOp::CompanionEquip { bag } => (companion::equip(w, a, bag), 0),
        InvOp::CompanionUnequip { slot } => (companion::unequip(w, a, slot), 0),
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
        InvOp::Junk { bag, junk } => match w.avatars.sheet[a].inventory.bag.get_mut(bag as usize) {
            Some(Some(item)) => {
                item.junk = junk;
                (OpResult::Ok, 0)
            }
            _ => (OpResult::NothingThere, 0),
        },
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
                // Unlike the reference it despawns like any item: the pool is shared.
                false,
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

/// Every worn item loses `n` durability; the build is recompiled when one broke.
fn wear_all(w: &mut ZoneWorld, a: usize, n: u8) {
    let gear = &mut w.avatars.sheet[a].inventory.equipment;
    let mut broke = false;
    for slot in EquipSlot::ALL {
        if let Some(mut item) = gear.get(slot).copied()
            && item.durability > 0
        {
            item.durability = item.durability.saturating_sub(n);
            broke |= item.durability == 0;
            gear.set(slot, Some(item));
        }
    }
    if broke {
        w.avatars.dirty[a] = true;
    }
}

/// A death costs 10 % durability (§13.5). Called from `combat::fall`.
pub(crate) fn wear_death(w: &mut ZoneWorld, a: usize) {
    wear_all(w, a, DEATH_LOSS);
}

/// Repairs the item in `slot` to full; the build is recompiled when it was broken.
fn mend(w: &mut ZoneWorld, a: usize, slot: EquipSlot) {
    let gear = &mut w.avatars.sheet[a].inventory.equipment;
    if let Some(mut item) = gear.get(slot).copied() {
        if item.durability == 0 {
            w.avatars.dirty[a] = true;
        }
        item.durability = MAX_DURABILITY;
        gear.set(slot, Some(item));
    }
}

/// The ledger reason of a vendor operation's gold; `None` for the one that moves none here
/// (salvage writes its crafting entry).
const fn gold_reason(op: &VendorOp) -> Option<GoldReason> {
    Some(match op {
        VendorOp::Buy { .. } => GoldReason::VendorBuy,
        VendorOp::Sell { .. } | VendorOp::SellJunk | VendorOp::SellMaterials => {
            GoldReason::VendorSell
        }
        VendorOp::BuyBack { .. } => GoldReason::BuyBack,
        VendorOp::Repair { .. } | VendorOp::RepairAll => GoldReason::Repair,
        VendorOp::Refill | VendorOp::BrewTonic | VendorOp::Tonic { .. } => GoldReason::Potions,
        VendorOp::Gamble { .. } => GoldReason::Gamble,
        VendorOp::Salvage { .. } => return None,
    })
}

/// Whether avatar `a` has any unbound item marked as junk in its bag.
pub(crate) fn has_junk(w: &ZoneWorld, a: usize) -> bool {
    w.avatars.sheet[a]
        .inventory
        .bag
        .iter()
        .flatten()
        .any(|item| item.junk && !item.bound)
}

/// Sells every unbound item marked as junk in avatar `a`'s bag at vendor price.
fn sell_junk(w: &mut ZoneWorld, a: usize) -> (OpResult, u32) {
    let mut total = 0u32;
    for i in 0..BAG_SIZE {
        let Some(item) = w.avatars.sheet[a].inventory.bag[i] else {
            continue;
        };
        if item.junk && !item.bound {
            total = total.saturating_add(sell_value(w.db, &item));
            w.avatars.sheet[a].inventory.bag[i] = None;
        }
    }
    w.goods[a].gold = w.goods[a].gold.saturating_add(total);
    (
        if total > 0 {
            OpResult::Ok
        } else {
            OpResult::NothingThere
        },
        total,
    )
}

/// Sells avatar `a`'s marked junk on behalf of a companion returning from town, recording the
/// same [`GoldReason::VendorSell`] ledger entry as a normal vendor sale.
pub(crate) fn pet_sell_junk(w: &mut ZoneWorld, a: usize) -> (OpResult, u32) {
    let (res, total) = sell_junk(w, a);
    if total > 0 {
        economy::note(w, a, GoldReason::VendorSell, i64::from(total));
    }
    (res, total)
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
            let mount = is_mount_slot(w, vendor, item);
            if mount && w.avatars.sheet[a].level < required_level(&it) {
                return (CannotEquip, 0);
            }
            if w.goods[a].gold < price {
                return (NoGold, 0);
            }
            if first_free(&w.avatars.sheet[a].inventory.bag).is_none() {
                return (BagFull, 0);
            }
            w.goods[a].gold -= price;
            let mut it = it;
            it.uid = loot::take_uid(w);
            it.origin = ItemOrigin::Vendor;
            let day = stock_day(w);
            w.goods[a].sync_day(day);
            if mount {
                // A vendor mount is bound to its buyer (§13.3); it never sells out.
                it.bound = true;
            } else {
                w.goods[a].sold[npc as usize] |= 1 << (item & 7);
            }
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
        VendorOp::SellJunk => sell_junk(w, a),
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
            if item.durability >= MAX_DURABILITY {
                return (NothingToRepair, 0);
            }
            let cost = repair_cost_for(w, a, &item);
            if w.goods[a].gold < cost {
                return (NoGold, 0);
            }
            w.goods[a].gold -= cost;
            mend(w, a, slot);
            (Ok, cost)
        }
        VendorOp::RepairAll => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Smith) {
                return (e, 0);
            }
            let mut total = 0u32;
            let mut damaged = false;
            for slot in EquipSlot::ALL {
                if let Some(item) = worn(w, a, slot)
                    && item.durability < MAX_DURABILITY
                {
                    damaged = true;
                    total = total.saturating_add(repair_cost_for(w, a, &item));
                }
            }
            if !damaged {
                return (NothingToRepair, 0);
            }
            if w.goods[a].gold < total {
                return (NoGold, 0);
            }
            w.goods[a].gold -= total;
            for slot in EquipSlot::ALL {
                mend(w, a, slot);
            }
            (Ok, total)
        }
        VendorOp::Salvage { bag } => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Smith) {
                return (e, 0);
            }
            crafting::salvage_bag(w, a, bag)
        }
        VendorOp::Refill => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Alchemist) {
                return (e, 0);
            }
            let full = charges(w, a);
            let missing = full.saturating_sub(w.potions(a as u16));
            if missing == 0 {
                return (NothingToRefill, 0);
            }
            let tier = tonic_tier(w, a);
            let per_charge = w.db.vendors.refill_per_charge.get(usize::from(tier));
            let cost = u32::from(missing) * per_charge.copied().unwrap_or(0);
            if w.goods[a].gold < cost {
                return (NoGold, 0);
            }
            w.goods[a].gold -= cost;
            w.set_potions(a as u16, full, tier);
            (Ok, cost)
        }
        VendorOp::BrewTonic => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Alchemist) {
                return (e, 0);
            }
            let tier = tonic_tier(w, a);
            let db = w.db;
            let Some(next) = db.vendors.potion_tiers.get(usize::from(tier) + 1) else {
                return (AtMaxTier, 0);
            };
            if w.goods[a].gold < next.gold {
                return (NoGold, 0);
            }
            let materials = &w.avatars.sheet[a].inventory.materials;
            if next
                .needs
                .iter()
                .any(|c| material_count(materials, c.material) < c.count)
            {
                return (MissingMaterials, 0);
            }
            for c in &next.needs {
                spend_material(
                    &mut w.avatars.sheet[a].inventory.materials,
                    c.material,
                    c.count,
                );
            }
            w.goods[a].gold -= next.gold;
            let full = charges(w, a);
            w.set_potions(a as u16, full, tier + 1);
            (Ok, next.gold)
        }
        VendorOp::Gamble { slot } => {
            if let Err(e) = need_vendor(w, a, npc, Vendor::Tinker) {
                return (e, 0);
            }
            let level = w.avatars.sheet[a].level;
            let price = gamble_price(w.db, level);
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
            let slots = core::slice::from_ref(&slot);
            let at = (
                u16::from(level.max(1)),
                DropSource {
                    zone: w.quests.zone,
                    monster: None,
                },
            );
            let count = usable_count(w.db, cls, slots, None, at);
            if count == 0 {
                return (NoStock, 0);
            }
            let pick = w.rng_loot.below(count);
            let Some(base) = nth_usable(w.db, cls, slots, None, at, pick) else {
                return (NoStock, 0);
            };
            let tier = loot::world_tier(w);
            let mut rarity = roll_rarity(
                &mut w.rng_loot,
                &RarityOdds {
                    tier,
                    ..RarityOdds::new(1.4, DropRank::Chest, u16::from(level.max(1)))
                },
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
                    tier,
                    ..RollOptions::default()
                },
            );
            w.goods[a].gold -= price;
            let mut item = item;
            item.origin = ItemOrigin::Vendor;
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
            if discover::has_boon(w, a) {
                return (BoonActive, 0);
            }
            let price = tonic_price(w.db, def.seconds);
            if w.goods[a].gold < price {
                return (NoGold, 0);
            }
            w.goods[a].gold -= price;
            discover::grant_boon(w, a, BoonId(u16::from(boon)));
            (Ok, price)
        }
    }
}

/// The vendor step: runs the latched operations, then wears the gear of avatars that dealt or
/// took a hit this tick (one point per [`HITS_PER_POINT`] hits; damage over time is no hit).
pub fn run(w: &mut ZoneWorld) {
    let n = w.events.as_slice().len();
    for i in 0..n {
        let e = w.events.as_slice()[i];
        if e.kind != ZoneEventKind::Damage || e.flags & event_flags::DOT != 0 {
            continue;
        }
        let who = if e.flags & event_flags::TO_MONSTER != 0 {
            e.actor
        } else {
            e.other
        };
        let a = who as usize;
        if who == NONE || a >= w.goods.len() || !w.avatars.used[a] {
            continue;
        }
        let g = &mut w.goods[a];
        g.wear += 1;
        if g.wear >= HITS_PER_POINT {
            g.wear = 0;
            wear_all(w, a, 1);
        }
    }
    run_ops(w);
}

/// Hashes what the avatars own, the durability of their worn items included.
pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let g = &w.goods[a];
        h.u32(g.gold);
        h.u32(u32::from(g.wear));
        h.u32(g.stock_day);
        for (_, item) in w.avatars.sheet[a].inventory.equipment.iter() {
            h.u64(item.uid);
            h.u32(u32::from(item.durability));
        }
        for b in g.buy_back {
            h.u64(b.map_or(0, |it| it.uid));
        }
        for s in g.sold {
            h.u32(u32::from(s));
        }
    }
    h.u32(w.ops.queue.len() as u32);
    h.u32(w.ops.dropped);
}
