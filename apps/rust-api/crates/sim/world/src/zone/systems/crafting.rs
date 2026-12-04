//! Crafting, upgrading, imprinting, rerolling, and socketing (`docs/specs/mmo.md` §13.6, P19).
//!
//! All operations run at town NPCs (`NpcRole::Smith` or `NpcRole::Jeweller`), validated by range
//! ([`VENDOR_RANGE`]), and use `w.rng_loot`. Every operation checks all preconditions (NPC, item,
//! rarity, unlock, gold, materials, gems, bag space) before mutating any state, so no material or
//! gem can be duped or lost on a rejected op. Heap-free after [`CraftState::new`].

use rb_sim_content::ContentDb;
use rb_sim_content::common::{NpcRole, Rarity};
use rb_sim_content::ids::{AspectId, GemId, MaterialId, RecipeId};
use rb_sim_math::len2;

use crate::rpg::inventory::{
    BAG_SIZE, add_gem, add_material, add_to_bag, first_free, gem_count, material_count, spend_gem,
    spend_material,
};
use crate::rpg::items::{
    ItemOrigin, MAX_SOCKETS, MAX_UPGRADE, RollOptions, RolledAspect, generate_item,
    max_sockets_for, roll_replacement_affix, salvage_yield, slot_in_groups,
};
use crate::zone::systems::vendors::{OP_CRAFTING, OpResult, VENDOR_RANGE};
use crate::zone::terrain::sites::SiteNpcRole;
use crate::zone::world::ZoneWorld;

/// Upgrade level where failures begin dropping 1 level unless protected by a ward scroll (§13.6).
pub const UPGRADE_DROP_AT: u8 = 7;

/// Success percentage per target level `+1..=+10` (§13.6: 100% to +4, then 80/65/50/40/30/20%).
pub const UPGRADE_CHANCE: [u8; MAX_UPGRADE as usize] = [100, 100, 100, 100, 80, 65, 50, 40, 30, 20];

/// The rare material a Jeweller spends on each new socket.
pub const ADD_SOCKET_MATERIAL: &str = "burin_point";

/// The first level a smith only re-inks to once the chapter before [`UPGRADE_GATE_CHAPTER`] is done.
pub const UPGRADE_GATE_AT: u8 = 7;

/// The chapter that opens re-inking to [`UPGRADE_GATE_AT`] and above (mmo.md §13.9: chapter 3
/// opens "upgrading to +7"); like a dungeon, it opens with the flag of the chapter before it.
pub const UPGRADE_GATE_CHAPTER: u8 = 3;

/// The material that keeps a failed upgrade at `+7` or more from dropping a level; spent only by a
/// failure it saves.
pub const WARD_MATERIAL: &str = "fixative";

/// Gems of one grade the jeweller combines into one of the next grade.
pub const GEM_COMBINE_COUNT: u32 = 3;

/// Priority save threshold in gold (§13.6: > 1 000 gold).
pub const PRIORITY_GOLD: u32 = 1_000;

/// Maximum crafting ledger entries buffered per avatar between saves.
pub const MAX_CRAFT_LEDGER: usize = 32;

/// `ActionOp::Craft(op)`: op codes `0x0400..=0x04FF`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CraftOp {
    /// Smith: salvage bag item into materials (+ legendary aspect into codex).
    Salvage { npc: u16, bag: u16 },
    /// Smith: craft an item from `recipes.json` (+ optional codex aspect).
    Craft {
        npc: u16,
        recipe: RecipeId,
        aspect: Option<AspectId>,
    },
    /// Smith: imprint a codex aspect onto a Rare (becomes Legendary) or Legendary item.
    Imprint {
        npc: u16,
        bag: u16,
        aspect: AspectId,
    },
    /// Smith: reroll (enchant) one affix slot; locks that slot for future rerolls on the item.
    Reroll { npc: u16, bag: u16, affix: u8 },
    /// Smith: upgrade item `+0..=+10` (+5% base stats/level; ward scroll prevents drop at >= +7).
    Upgrade { npc: u16, bag: u16, use_ward: bool },
    /// Jeweller: carve a new socket using a rare material (`burin_point`) + gold.
    AddSocket { npc: u16, bag: u16 },
    /// Jeweller: insert a gem into an empty socket (free).
    SocketGem {
        npc: u16,
        bag: u16,
        socket: u8,
        gem: GemId,
    },
    /// Jeweller: remove a gem from a socket for gold, returning the gem.
    UnsocketGem { npc: u16, bag: u16, socket: u8 },
    /// Jeweller: combine 3 gems of a grade + gold into 1 of the next grade.
    CombineGem { npc: u16, gem: GemId },
}

impl CraftOp {
    /// Code of the operation in `Outcome::op` (`0x0400..=0x04FF`).
    pub const fn code(&self) -> u16 {
        OP_CRAFTING
            | match self {
                Self::Salvage { .. } => 0,
                Self::Craft { .. } => 1,
                Self::Imprint { .. } => 2,
                Self::Reroll { .. } => 3,
                Self::Upgrade { .. } => 4,
                Self::AddSocket { .. } => 5,
                Self::SocketGem { .. } => 6,
                Self::UnsocketGem { .. } => 7,
                Self::CombineGem { .. } => 8,
            }
    }

    /// Short reference name for `character_ledger.ref`.
    pub const fn ledger_ref(code: u16) -> &'static str {
        match code & 0x00FF {
            0 => "salvage",
            1 => "craft",
            2 => "imprint",
            3 => "reroll",
            4 => "upgrade",
            5 => "add_socket",
            6 => "socket_gem",
            7 => "unsocket_gem",
            8 => "combine_gem",
            _ => "craft",
        }
    }
}

/// Bitset of unlocked codex aspects (up to 512 aspects).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CodexBitset {
    pub words: [u64; 8],
}

impl CodexBitset {
    #[inline]
    pub const fn new() -> Self {
        Self { words: [0; 8] }
    }

    #[inline]
    pub fn has(&self, id: AspectId) -> bool {
        let i = id.index();
        self.words
            .get(i / 64)
            .is_some_and(|w| (w & (1 << (i % 64))) != 0)
    }

    #[inline]
    pub fn set(&mut self, id: AspectId) {
        let i = id.index();
        if let Some(w) = self.words.get_mut(i / 64) {
            *w |= 1 << (i % 64);
        }
    }
}

/// Bitset of story/chapter flags (4096 bits, `mmo.md` §8.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FlagBitset {
    pub words: [u64; 64],
}

impl Default for FlagBitset {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl FlagBitset {
    #[inline]
    pub const fn new() -> Self {
        Self { words: [0; 64] }
    }

    #[inline]
    pub fn has(&self, i: usize) -> bool {
        self.words
            .get(i / 64)
            .is_some_and(|w| (w & (1 << (i % 64))) != 0)
    }

    #[inline]
    pub fn set(&mut self, i: usize) {
        if let Some(w) = self.words.get_mut(i / 64) {
            *w |= 1 << (i % 64);
        }
    }
}

/// One crafting ledger entry buffered for `SavePipe` (`mmo.md` §13.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CraftLedgerEntry {
    pub op: u16,
    pub gold_spent: u32,
    pub item_uid: u64,
}

/// Per-avatar crafting unlocks and codex state.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CraftProgress {
    pub codex: CodexBitset,
    pub flags: FlagBitset,
    pub house: Option<u8>,
    pub house_rep: u32,
}

/// Per-avatar crafting state and pending ledger entries in `ZoneWorld`.
#[derive(Clone, Debug)]
pub struct CraftState {
    avatars: Vec<CraftProgress>,
    ledger: Vec<[CraftLedgerEntry; MAX_CRAFT_LEDGER]>,
    ledger_len: Vec<u8>,
}

impl CraftState {
    pub(crate) fn new(avatars: usize) -> Self {
        Self {
            avatars: vec![CraftProgress::default(); avatars],
            ledger: vec![[CraftLedgerEntry::default(); MAX_CRAFT_LEDGER]; avatars],
            ledger_len: vec![0; avatars],
        }
    }

    pub(crate) fn reset(&mut self, a: usize) {
        if let Some(p) = self.avatars.get_mut(a) {
            *p = CraftProgress::default();
        }
        if let Some(n) = self.ledger_len.get_mut(a) {
            *n = 0;
        }
    }

    /// Keeps the house-recipe gate in step with reputation earned during the session.
    pub(crate) fn set_house_rep(&mut self, a: usize, rep: i32) {
        if let Some(p) = self.avatars.get_mut(a) {
            p.house_rep = u32::try_from(rep).unwrap_or(0);
        }
    }

    /// Whether avatar `a`'s ledger takes one more entry before the save drains it. An op is
    /// refused ([`OpResult::Busy`]) rather than done without its row (mmo.md §13.6).
    #[inline]
    pub(crate) fn ledger_room(&self, a: usize) -> bool {
        self.ledger_len
            .get(a)
            .is_some_and(|&n| usize::from(n) < MAX_CRAFT_LEDGER)
    }

    fn push_ledger(&mut self, a: usize, entry: CraftLedgerEntry) {
        let Some(len) = self.ledger_len.get_mut(a) else {
            return;
        };
        let idx = usize::from(*len);
        if idx < MAX_CRAFT_LEDGER {
            self.ledger[a][idx] = entry;
            *len += 1;
        }
    }

    /// Drains buffered crafting ledger entries for avatar `slot` into `out` (returns count written).
    pub fn drain_ledger(&mut self, slot: u16, out: &mut [CraftLedgerEntry]) -> usize {
        let a = slot as usize;
        let Some(len) = self.ledger_len.get_mut(a) else {
            return 0;
        };
        let n = usize::from(*len).min(out.len());
        out[..n].copy_from_slice(&self.ledger[a][..n]);
        let rem = usize::from(*len) - n;
        if rem > 0 {
            self.ledger[a].copy_within(n..usize::from(*len), 0);
        }
        *len = rem as u8;
        n
    }
}

pub(crate) fn set_progress(w: &mut ZoneWorld, slot: u16, p: &CraftProgress) {
    if let Some(dst) = w.crafting.avatars.get_mut(slot as usize) {
        *dst = *p;
    }
}

pub(crate) fn progress(w: &ZoneWorld, slot: u16) -> Option<&CraftProgress> {
    w.crafting.avatars.get(slot as usize)
}

// ---------------------------------------------------------------------------------------------
// Balanced gold & material sink formulas (§13.6)

/// Gold cost for upgrading to `next` (`1..=10`) on `ilvl`.
#[inline]
pub fn upgrade_gold_cost(next: u8, ilvl: u16) -> u32 {
    let n = u32::from(next);
    25 * n * n + u32::from(ilvl.max(1)) * 4 * n
}

/// Material `(key, count)` requirements for upgrading to `next` (`1..=10`).
pub fn upgrade_materials(next: u8) -> [(&'static str, u32); 2] {
    let n = u32::from(next);
    if next <= 4 {
        [("soot", n), ("scrap", 2 * n)]
    } else if next <= 7 {
        [("oak_gall", n - 3), ("thread", n - 2)]
    } else {
        [("lampblack", n - 6), ("inkstone", n - 7)]
    }
}

/// Gold cost to imprint a codex aspect onto `rarity` at `ilvl`.
#[inline]
pub fn imprint_gold_cost(rarity: Rarity, ilvl: u16) -> u32 {
    let base = 150 + u32::from(ilvl.max(1)) * 12;
    if rarity == Rarity::Rare {
        base * 2
    } else {
        base
    }
}

/// Material `(key, count)` requirements to imprint an aspect onto `rarity` at `ilvl`.
#[inline]
pub fn imprint_materials(rarity: Rarity, ilvl: u16) -> [(&'static str, u32); 2] {
    let ink_n = if rarity == Rarity::Rare { 2 } else { 1 };
    [("thread", 3 + u32::from(ilvl / 15)), ("inkstone", ink_n)]
}

/// Material `(key, count)` requirements to reroll an affix on `rarity` after `reroll_count` rerolls.
#[inline]
pub fn reroll_materials(rarity: Rarity, reroll_count: u8) -> [(&'static str, u32); 2] {
    [
        ("thread", 1 + u32::from(reroll_count.min(10))),
        ("inkstone", u32::from(rarity == Rarity::Legendary)),
    ]
}

/// Gold cost to reroll an affix on `rarity` at `ilvl` after `reroll_count` prior rerolls.
#[inline]
pub fn reroll_gold_cost(rarity: Rarity, ilvl: u16, reroll_count: u8) -> u32 {
    let mult = match rarity {
        Rarity::Magic => 1,
        Rarity::Rare => 2,
        Rarity::Legendary => 3,
        _ => 1,
    };
    let base = (40 + u32::from(ilvl.max(1)) * 6) * mult;
    let factor = 1u32
        .checked_shl(u32::from(reroll_count.min(16)))
        .unwrap_or(u32::MAX);
    base.saturating_mul(factor)
}

/// Gold cost to carve a new socket at `ilvl`.
#[inline]
pub fn add_socket_gold_cost(ilvl: u16) -> u32 {
    200 + u32::from(ilvl.max(1)) * 10
}

/// Gold cost to remove a gem of `grade` (`1..=5`).
#[inline]
pub fn unsocket_gold_cost(grade: u8) -> u32 {
    let g = u32::from(grade.max(1));
    50 * g * g
}

// ---------------------------------------------------------------------------------------------
// Helpers

/// The smith of a generated town (`zone::terrain::sites`).
const SITE_SMITH: u8 = SiteNpcRole::Smith as u8;

fn need_npc_role(w: &ZoneWorld, a: usize, npc: u16, role: NpcRole) -> Result<(), OpResult> {
    let Some(entry) = w.npcs.list.get(npc as usize) else {
        return Err(OpResult::UnknownVendor);
    };
    // A content NPC has its role in `npcs.json`; a generated town's NPC carries its site role,
    // and its smith works the forge like any other (it has no jeweller).
    let have = match entry.npc {
        Some(id) => match w.db.npcs.get(id.index()) {
            Some(def) => def.role,
            None => return Err(OpResult::UnknownVendor),
        },
        None if entry.role == SITE_SMITH => NpcRole::Smith,
        None => return Err(OpResult::UnknownVendor),
    };
    let av = w.avatars.mv[a];
    if len2(av.x - entry.x, av.z - entry.z) > VENDOR_RANGE * VENDOR_RANGE {
        return Err(OpResult::NotNearVendor);
    }
    if have != role {
        return Err(OpResult::WrongVendor);
    }
    Ok(())
}

/// Whether flag `f` is set for avatar `a`: the quest log is live (a chapter finished in this
/// session counts at once), the join-time copy in [`CraftProgress`] covers a log not loaded yet.
fn flag_set(w: &ZoneWorld, a: usize, f: usize) -> bool {
    w.crafting.avatars[a].flags.has(f)
        || w.quests.logs[a].flags.has(f)
        || w.quests.world_flags.has(f)
}

/// Whether avatar `a` belongs to house `h` (the quest log, or the join-time copy).
fn in_house(w: &ZoneWorld, a: usize, h: u16) -> bool {
    w.crafting.avatars[a].house.map(u16::from) == Some(h) || w.quests.logs[a].house == h
}

/// Whether avatar `a` may re-ink an item to `next` (`+7` and above wait for chapter 3, §13.9).
fn upgrade_open(w: &ZoneWorld, a: usize, next: u8) -> bool {
    if next < UPGRADE_GATE_AT {
        return true;
    }
    w.db.chapters
        .rows()
        .iter()
        .find(|c| c.number + 1 == UPGRADE_GATE_CHAPTER)
        .is_none_or(|c| flag_set(w, a, c.done_flag.index()))
}

fn mat_id(db: &ContentDb, key: &str) -> Option<MaterialId> {
    db.materials.find(key).map(|i| MaterialId(i as u16))
}

fn check_mats(w: &ZoneWorld, a: usize, reqs: &[(&str, u32)]) -> Result<(), OpResult> {
    let mats = &w.avatars.sheet[a].inventory.materials;
    for &(key, count) in reqs {
        if count == 0 {
            continue;
        }
        let Some(id) = mat_id(w.db, key) else {
            return Err(OpResult::MissingMaterials);
        };
        if material_count(mats, id) < count {
            return Err(OpResult::MissingMaterials);
        }
    }
    Ok(())
}

fn take_mats(w: &mut ZoneWorld, a: usize, reqs: &[(&str, u32)]) {
    let mats = &mut w.avatars.sheet[a].inventory.materials;
    for &(key, count) in reqs {
        if count > 0
            && let Some(id) = mat_id(w.db, key)
        {
            let _ = spend_material(mats, id, count);
        }
    }
}

/// Salvages bag slot `bag` into materials and unlocks any legendary aspect in the codex.
pub(crate) fn salvage_bag(w: &mut ZoneWorld, a: usize, bag: u16) -> (OpResult, u32) {
    let Some(item) = w.avatars.sheet[a]
        .inventory
        .bag
        .get(bag as usize)
        .copied()
        .flatten()
    else {
        return (OpResult::NothingThere, 0);
    };
    if !w.crafting.ledger_room(a) {
        return (OpResult::Busy, 0);
    }
    w.avatars.sheet[a].inventory.bag[bag as usize] = None;
    let yield_ = salvage_yield(w.db, &item);
    let inv = &mut w.avatars.sheet[a].inventory;
    for &(id, n) in yield_.iter() {
        add_material(&mut inv.materials, id, u32::from(n));
    }
    // Inlays survive the salvage: they go back to the gem pouch.
    for gem in item
        .sockets
        .iter()
        .take(usize::from(item.socket_count))
        .flatten()
    {
        add_gem(&mut inv.gems, *gem, 1);
    }
    if item.rarity == Rarity::Legendary
        && let Some(asp) = item.aspect
    {
        w.crafting.avatars[a].codex.set(asp.id);
    }
    w.crafting.push_ledger(
        a,
        CraftLedgerEntry {
            op: OP_CRAFTING,
            gold_spent: 0,
            item_uid: item.uid,
        },
    );
    (OpResult::Ok, 0)
}

pub(crate) fn run_op(w: &mut ZoneWorld, a: usize, op: CraftOp) -> (OpResult, u32) {
    let code = op.code();
    if !w.crafting.ledger_room(a) {
        return (OpResult::Busy, 0);
    }
    let res = match op {
        CraftOp::Salvage { npc, bag } => {
            if let Err(e) = need_npc_role(w, a, npc, NpcRole::Smith) {
                return (e, 0);
            }
            return salvage_bag(w, a, bag);
        }
        CraftOp::Craft {
            npc,
            recipe,
            aspect,
        } => run_craft(w, a, npc, recipe, aspect),
        CraftOp::Imprint { npc, bag, aspect } => run_imprint(w, a, npc, bag, aspect),
        CraftOp::Reroll { npc, bag, affix } => run_reroll(w, a, npc, bag, affix),
        CraftOp::Upgrade { npc, bag, use_ward } => run_upgrade(w, a, npc, bag, use_ward),
        CraftOp::AddSocket { npc, bag } => run_add_socket(w, a, npc, bag),
        CraftOp::SocketGem {
            npc,
            bag,
            socket,
            gem,
        } => run_socket_gem(w, a, npc, bag, socket, gem),
        CraftOp::UnsocketGem { npc, bag, socket } => run_unsocket_gem(w, a, npc, bag, socket),
        CraftOp::CombineGem { npc, gem } => run_combine_gem(w, a, npc, gem),
    };
    match res {
        Ok((gold, uid)) => {
            w.crafting.push_ledger(
                a,
                CraftLedgerEntry {
                    op: code,
                    gold_spent: gold,
                    item_uid: uid,
                },
            );
            (OpResult::Ok, gold)
        }
        Err(e) => (e, 0),
    }
}

fn run_craft(
    w: &mut ZoneWorld,
    a: usize,
    npc: u16,
    recipe_id: RecipeId,
    aspect: Option<AspectId>,
) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Smith)?;
    let Some(recipe) = w.db.recipes.get(recipe_id.index()) else {
        return Err(OpResult::NothingThere);
    };
    let prog = w.crafting.avatars[a];
    if let Some(ch_id) = recipe.chapter {
        let Some(ch) = w.db.chapters.get(ch_id.index()) else {
            return Err(OpResult::Locked);
        };
        if !flag_set(w, a, ch.done_flag.index()) {
            return Err(OpResult::Locked);
        }
    }
    if let Some(house_id) = recipe.house
        && (!in_house(w, a, house_id.index() as u16) || prog.house_rep < recipe.min_rep)
    {
        return Err(OpResult::Locked);
    }
    let Some(base_def) = w.db.item_bases.get(recipe.base.index()) else {
        return Err(OpResult::NothingThere);
    };
    let class_id = w.avatars.sheet[a].class_id;
    if recipe.uses_aspect {
        let Some(asp_id) = aspect else {
            return Err(OpResult::Locked);
        };
        if !prog.codex.has(asp_id) {
            return Err(OpResult::Locked);
        }
        let Some(asp_def) = w.db.aspects.get(asp_id.index()) else {
            return Err(OpResult::NothingThere);
        };
        if !slot_in_groups(base_def.slot, &asp_def.slots) {
            return Err(OpResult::WrongSlot);
        }
        if !asp_def.classes.is_empty() && !asp_def.classes.contains(&class_id) {
            return Err(OpResult::CannotEquip);
        }
    }
    if w.goods[a].gold < recipe.gold {
        return Err(OpResult::NoGold);
    }
    {
        let mats = &w.avatars.sheet[a].inventory.materials;
        for mc in &recipe.materials {
            if material_count(mats, mc.material) < mc.count {
                return Err(OpResult::MissingMaterials);
            }
        }
    }
    if first_free(&w.avatars.sheet[a].inventory.bag).is_none() {
        return Err(OpResult::BagFull);
    }

    // All preconditions passed: mutate atomically.
    w.goods[a].gold -= recipe.gold;
    {
        let mats = &mut w.avatars.sheet[a].inventory.materials;
        for mc in &recipe.materials {
            let _ = spend_material(mats, mc.material, mc.count);
        }
    }
    let span = u32::from(recipe.ilvl[1].saturating_sub(recipe.ilvl[0])) + 1;
    let ilvl = recipe.ilvl[0].saturating_add(w.rng_loot.below(span) as u16);
    let uid = crate::zone::systems::loot::take_uid(w);
    let tier = crate::zone::systems::loot::world_tier(w);
    let mut item = generate_item(
        w.db,
        &mut w.rng_loot,
        uid,
        &RollOptions {
            ilvl,
            rarity: Some(recipe.rarity),
            base: Some(recipe.base),
            class_id: Some(class_id),
            tier,
            ..RollOptions::default()
        },
    );
    item.origin = ItemOrigin::Craft;
    if recipe.uses_aspect
        && let Some(asp_id) = aspect
    {
        item.aspect = Some(RolledAspect {
            id: asp_id,
            roll: w.rng_loot.below(65_536) as u16,
        });
    }
    let _ = add_to_bag(&mut w.avatars.sheet[a].inventory.bag, item);
    Ok((recipe.gold, uid))
}

fn run_imprint(
    w: &mut ZoneWorld,
    a: usize,
    npc: u16,
    bag: u16,
    aspect: AspectId,
) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Smith)?;
    let b_idx = bag as usize;
    if b_idx >= BAG_SIZE {
        return Err(OpResult::NothingThere);
    }
    let Some(mut item) = w.avatars.sheet[a].inventory.bag[b_idx] else {
        return Err(OpResult::NothingThere);
    };
    if item.unique.is_some() || !matches!(item.rarity, Rarity::Rare | Rarity::Legendary) {
        return Err(OpResult::WrongRarity);
    }
    if !w.crafting.avatars[a].codex.has(aspect) {
        return Err(OpResult::Locked);
    }
    let Some(asp_def) = w.db.aspects.get(aspect.index()) else {
        return Err(OpResult::NothingThere);
    };
    let Some(base_def) = w.db.item_bases.get(item.base.index()) else {
        return Err(OpResult::NothingThere);
    };
    if !slot_in_groups(base_def.slot, &asp_def.slots) {
        return Err(OpResult::WrongSlot);
    }
    let class_id = w.avatars.sheet[a].class_id;
    if !asp_def.classes.is_empty() && !asp_def.classes.contains(&class_id) {
        return Err(OpResult::CannotEquip);
    }
    let gold = imprint_gold_cost(item.rarity, item.ilvl);
    if w.goods[a].gold < gold {
        return Err(OpResult::NoGold);
    }
    let reqs = imprint_materials(item.rarity, item.ilvl);
    check_mats(w, a, &reqs)?;

    w.goods[a].gold -= gold;
    take_mats(w, a, &reqs);
    item.rarity = Rarity::Legendary;
    item.aspect = Some(RolledAspect {
        id: aspect,
        roll: w.rng_loot.below(65_536) as u16,
    });
    w.avatars.sheet[a].inventory.bag[b_idx] = Some(item);
    Ok((gold, item.uid))
}

fn run_reroll(
    w: &mut ZoneWorld,
    a: usize,
    npc: u16,
    bag: u16,
    affix: u8,
) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Smith)?;
    let b_idx = bag as usize;
    if b_idx >= BAG_SIZE {
        return Err(OpResult::NothingThere);
    }
    let Some(mut item) = w.avatars.sheet[a].inventory.bag[b_idx] else {
        return Err(OpResult::NothingThere);
    };
    if item.unique.is_some()
        || !matches!(
            item.rarity,
            Rarity::Magic | Rarity::Rare | Rarity::Legendary
        )
    {
        return Err(OpResult::WrongRarity);
    }
    if usize::from(affix) >= item.affixes().len() {
        return Err(OpResult::WrongSlot);
    }
    if let Some(locked) = item.reroll_slot
        && locked != affix
    {
        return Err(OpResult::Locked);
    }
    let gold = reroll_gold_cost(item.rarity, item.ilvl, item.reroll_count);
    if w.goods[a].gold < gold {
        return Err(OpResult::NoGold);
    }
    let reqs = reroll_materials(item.rarity, item.reroll_count);
    check_mats(w, a, &reqs)?;

    // The new affix keeps to the class the item was rolled for, like its other affixes; an item
    // rolled for no class takes the smith's customer's.
    let class_id = item.class_id.unwrap_or(w.avatars.sheet[a].class_id);
    let Some(rolled) = roll_replacement_affix(
        w.db,
        &mut w.rng_loot,
        &item,
        usize::from(affix),
        Some(class_id),
    ) else {
        return Err(OpResult::NothingThere);
    };

    w.goods[a].gold -= gold;
    take_mats(w, a, &reqs);
    let _ = item.set_affix(usize::from(affix), rolled);
    item.reroll_slot = Some(affix);
    item.reroll_count = item.reroll_count.saturating_add(1);
    w.avatars.sheet[a].inventory.bag[b_idx] = Some(item);
    Ok((gold, item.uid))
}

fn run_upgrade(
    w: &mut ZoneWorld,
    a: usize,
    npc: u16,
    bag: u16,
    use_ward: bool,
) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Smith)?;
    let b_idx = bag as usize;
    if b_idx >= BAG_SIZE {
        return Err(OpResult::NothingThere);
    }
    let Some(mut item) = w.avatars.sheet[a].inventory.bag[b_idx] else {
        return Err(OpResult::NothingThere);
    };
    if item.upgrade >= MAX_UPGRADE {
        return Err(OpResult::AtMaxTier);
    }
    let next = item.upgrade + 1;
    if !upgrade_open(w, a, next) {
        return Err(OpResult::Locked);
    }
    let gold = upgrade_gold_cost(next, item.ilvl);
    if w.goods[a].gold < gold {
        return Err(OpResult::NoGold);
    }
    let mats = upgrade_materials(next);
    // The ward must be in the bag to be chosen, but only a failure it saves uses it up.
    let ward = use_ward && item.upgrade >= UPGRADE_DROP_AT;
    let reqs = [mats[0], mats[1], (WARD_MATERIAL, u32::from(ward))];
    check_mats(w, a, &reqs)?;

    w.goods[a].gold -= gold;
    take_mats(w, a, &reqs[..2]);

    let chance = u32::from(UPGRADE_CHANCE[usize::from(item.upgrade)]);
    let roll = w.rng_loot.below(100);
    if roll < chance {
        item.upgrade = next;
        crate::zone::systems::book::on_upgrade(w, a, next);
    } else if ward {
        take_mats(w, a, &reqs[2..]);
    } else if item.upgrade >= UPGRADE_DROP_AT {
        item.upgrade -= 1;
    }
    w.avatars.sheet[a].inventory.bag[b_idx] = Some(item);
    Ok((gold, item.uid))
}

fn run_add_socket(w: &mut ZoneWorld, a: usize, npc: u16, bag: u16) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Jeweller)?;
    let b_idx = bag as usize;
    if b_idx >= BAG_SIZE {
        return Err(OpResult::NothingThere);
    }
    let Some(mut item) = w.avatars.sheet[a].inventory.bag[b_idx] else {
        return Err(OpResult::NothingThere);
    };
    let cap = max_sockets_for(w.db, item.base).min(MAX_SOCKETS as u8);
    if item.socket_count >= cap {
        return Err(OpResult::MaxSockets);
    }
    let gold = add_socket_gold_cost(item.ilvl);
    if w.goods[a].gold < gold {
        return Err(OpResult::NoGold);
    }
    let reqs = [(ADD_SOCKET_MATERIAL, 1)];
    check_mats(w, a, &reqs)?;

    w.goods[a].gold -= gold;
    take_mats(w, a, &reqs);
    item.socket_count += 1;
    w.avatars.sheet[a].inventory.bag[b_idx] = Some(item);
    Ok((gold, item.uid))
}

fn run_socket_gem(
    w: &mut ZoneWorld,
    a: usize,
    npc: u16,
    bag: u16,
    socket: u8,
    gem: GemId,
) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Jeweller)?;
    let b_idx = bag as usize;
    if b_idx >= BAG_SIZE {
        return Err(OpResult::NothingThere);
    }
    let Some(mut item) = w.avatars.sheet[a].inventory.bag[b_idx] else {
        return Err(OpResult::NothingThere);
    };
    let s_idx = usize::from(socket);
    if socket >= item.socket_count || s_idx >= MAX_SOCKETS {
        return Err(OpResult::NoSockets);
    }
    if item.sockets[s_idx].is_some() {
        return Err(OpResult::WrongSlot);
    }
    if w.db.gems.get(gem.index()).is_none() {
        return Err(OpResult::NothingThere);
    }
    if gem_count(&w.avatars.sheet[a].inventory.gems, gem) < 1 {
        return Err(OpResult::MissingMaterials);
    }

    let _ = spend_gem(&mut w.avatars.sheet[a].inventory.gems, gem, 1);
    item.sockets[s_idx] = Some(gem);
    w.avatars.sheet[a].inventory.bag[b_idx] = Some(item);
    Ok((0, item.uid))
}

fn run_unsocket_gem(
    w: &mut ZoneWorld,
    a: usize,
    npc: u16,
    bag: u16,
    socket: u8,
) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Jeweller)?;
    let b_idx = bag as usize;
    if b_idx >= BAG_SIZE {
        return Err(OpResult::NothingThere);
    }
    let Some(mut item) = w.avatars.sheet[a].inventory.bag[b_idx] else {
        return Err(OpResult::NothingThere);
    };
    let s_idx = usize::from(socket);
    if socket >= item.socket_count || s_idx >= MAX_SOCKETS {
        return Err(OpResult::NoSockets);
    }
    let Some(gem_id) = item.sockets[s_idx] else {
        return Err(OpResult::NothingThere);
    };
    let grade = w.db.gems.get(gem_id.index()).map_or(1, |g| g.grade);
    let gold = unsocket_gold_cost(grade);
    if w.goods[a].gold < gold {
        return Err(OpResult::NoGold);
    }

    w.goods[a].gold -= gold;
    item.sockets[s_idx] = None;
    add_gem(&mut w.avatars.sheet[a].inventory.gems, gem_id, 1);
    w.avatars.sheet[a].inventory.bag[b_idx] = Some(item);
    Ok((gold, item.uid))
}

fn run_combine_gem(
    w: &mut ZoneWorld,
    a: usize,
    npc: u16,
    gem: GemId,
) -> Result<(u32, u64), OpResult> {
    need_npc_role(w, a, npc, NpcRole::Jeweller)?;
    let Some(def) = w.db.gems.get(gem.index()) else {
        return Err(OpResult::NothingThere);
    };
    let Some(next) = def.next else {
        return Err(OpResult::AtMaxTier);
    };
    if gem_count(&w.avatars.sheet[a].inventory.gems, gem) < GEM_COMBINE_COUNT {
        return Err(OpResult::MissingMaterials);
    }
    if w.goods[a].gold < def.combine_gold {
        return Err(OpResult::NoGold);
    }

    w.goods[a].gold -= def.combine_gold;
    let _ = spend_gem(
        &mut w.avatars.sheet[a].inventory.gems,
        gem,
        GEM_COMBINE_COUNT,
    );
    add_gem(&mut w.avatars.sheet[a].inventory.gems, next, 1);
    Ok((def.combine_gold, 0))
}

pub(crate) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    for a in 0..w.avatars.used.len() {
        if !w.avatars.used[a] {
            continue;
        }
        let p = &w.crafting.avatars[a];
        for word in p.codex.words {
            h.u64(word);
        }
        h.u32(p.house.map_or(u32::MAX, u32::from));
        h.u32(p.house_rep);
        for &g in &w.avatars.sheet[a].inventory.gems {
            if g > 0 {
                h.u32(g);
            }
        }
    }
}
