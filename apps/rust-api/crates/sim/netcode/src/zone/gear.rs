//! `OwnerGear` (S→C, `docs/specs/mmo.md` §9.1, P29): the private goods of the client's own avatar
//! that do not fit `OwnerState`: bag, worn gear, buy-back, the open vendor's stock, material and
//! gem counts, attributes and mastery ranks. It is sent only when something changed (the room
//! compares against what the session was last sent), a few items per message.
//!
//! `tag · tick u32 · sections u8 · sections…`. An item is a fixed [`ITEM_BYTES`] block (byte 0 bit 0
//! is "present"; an empty slot is sent as its index and one zero byte) so the client keeps the
//! bytes as they come and the web reads them with a `DataView`: no decoding allocates.

use rb_sim_content::ContentDb;
use rb_sim_content::world::MAX_MASTERY_NODES;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::{
    BAG_SIZE, COMPANION_SLOTS, EQUIP_SLOT_COUNT, EquipSlot, GEM_CAP, Inventory, MATERIAL_CAP,
};
use rb_sim_world::rpg::items::{
    ItemInstance, MAX_DURABILITY, MAX_SOCKETS, affix_value, aspect_value,
};
use rb_sim_world::rpg::stats::{Derived, xp_to_next};
use rb_sim_world::rpg::tree::{BAR_SIZE, MAX_TREE_NODES};
use rb_sim_world::zone::systems::pets::PET_SLOTS;
use rb_sim_world::zone::systems::pets::orders::Squad;
use rb_sim_world::zone::systems::trade::TRADE_ITEMS;
use rb_sim_world::zone::{CodexBitset, LOADOUTS, MeditationView, ProgressState};

use crate::error::{DecodeError, EncodeError};
use crate::msg::MsgTag;
use crate::zone::msg::NO_KIND;

/// Bytes of one item block.
pub const ITEM_BYTES: usize = 96;
/// Slot numbers of the item table: the bag, then worn gear, buy-back, the open stock and the open
/// trade table (own offer, then the partner's).
pub const SLOT_BAG: usize = 0;
pub const SLOT_EQUIP: usize = BAG_SIZE;
pub const SLOT_BUYBACK: usize = SLOT_EQUIP + EQUIP_SLOT_COUNT;
pub const BUYBACK_SLOTS: usize = 12;
/// The story companion's two gear slots (weapon, relic).
pub const SLOT_COMPANION: usize = SLOT_BUYBACK + BUYBACK_SLOTS;
pub const SLOT_SHOP: usize = 64;
pub const SHOP_SLOTS: usize = 16;
/// The items this avatar put on its open trade table, in offer order (P20).
pub const SLOT_TRADE_MINE: usize = SLOT_SHOP + SHOP_SLOTS;
/// Items one side of a trade table holds (`trade::TRADE_ITEMS`).
pub const TRADE_SLOTS: usize = TRADE_ITEMS;
/// The items the trade partner put on the table, in offer order.
pub const SLOT_TRADE_THEIRS: usize = SLOT_TRADE_MINE + TRADE_SLOTS;
pub const GEAR_SLOTS: usize = SLOT_TRADE_THEIRS + TRADE_SLOTS;
const _: () = assert!(SLOT_COMPANION + COMPANION_SLOTS <= SLOT_SHOP);
const _: () = assert!(GEAR_SLOTS <= 128);
/// Items in one message.
pub const GEAR_ITEMS_PER_MSG: usize = 8;
/// Count entries (`kind u8 · index u8 · count u32`) in one message.
pub const GEAR_COUNTS_PER_MSG: usize = 24;
/// Material counts, then gem counts.
pub const COUNT_SLOTS: usize = MATERIAL_CAP + GEM_CAP;
const COUNT_BYTES: usize = 6;
/// Numbers of the character sheet ([`GearProgress::sheet`]).
pub const GEAR_SHEET: usize = 25;
/// Skill tree nodes a progress block carries.
pub const GEAR_TREE: usize = MAX_TREE_NODES;
/// Bytes of one saved loadout: saved, the bar's skills, the number of items it holds.
const LOADOUT_BYTES: usize = 1 + BAR_SIZE * 2 + 1;
/// Meditation: flags, then the seconds meditated today and the day's cap.
const MEDITATION_BYTES: usize = 1 + 2 * 4;
/// Words of the aspect codex (the Commonplace Book, mmo.md §13.6): bit `i` is aspect `i`.
pub const GEAR_CODEX_WORDS: usize = 8;
/// The step `meditation_s` is sent in, so sitting does not resend the block every second.
const MEDITATION_STEP_S: u32 = 15;
/// Attributes, stat points left, mastery level, bonus skill points (u16 each), one rank per
/// mastery node, one per skill tree node, the sheet's `f32`s, the saved loadouts, meditation, the
/// codex, the two branches and the Sketch button's roster.
const PROGRESS_BYTES: usize = 4 * 2
    + 3 * 2
    + MAX_MASTERY_NODES
    + GEAR_TREE
    + GEAR_SHEET * 4
    + LOADOUTS * LOADOUT_BYTES
    + MEDITATION_BYTES
    + GEAR_CODEX_WORDS * 8
    + 2
    + PET_SLOTS;

/// `GearProgress::meditation` bits.
pub mod meditation_flags {
    /// The room allows meditation.
    pub const ALLOWED: u8 = 1 << 0;
    pub const SITTING: u8 = 1 << 1;
    /// Not of meditation: the skills changed and the points came back for free
    /// (`ProgressState::tree_refunded`). A spare bit of this byte, so the layout is unchanged.
    pub const TREE_REFUNDED: u8 = 1 << 2;
    /// Not of meditation either: the avatar dealt or took damage in the last few seconds
    /// (`progression::in_combat`), so what needs peace (a branch choice, a loadout) is refused.
    /// Another spare bit; the layout is unchanged.
    pub const IN_COMBAT: u8 = 1 << 3;
}

/// A saved loadout as the client shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SavedLoadout {
    pub saved: bool,
    /// Skill id per bar slot, `0xFFFF`: empty.
    pub bar: [u16; BAR_SIZE],
    /// Worn items it remembers.
    pub items: u8,
}

impl Default for SavedLoadout {
    fn default() -> Self {
        Self {
            saved: false,
            bar: [u16::MAX; BAR_SIZE],
            items: 0,
        }
    }
}
pub const GEAR_MAX: usize = 6
    + 1
    + GEAR_ITEMS_PER_MSG * (1 + ITEM_BYTES)
    + 1
    + GEAR_COUNTS_PER_MSG * COUNT_BYTES
    + PROGRESS_BYTES
    + 16;

pub mod gear_sections {
    pub const ITEMS: u8 = 1 << 0;
    pub const COUNTS: u8 = 1 << 1;
    pub const PROGRESS: u8 = 1 << 2;
    pub const ALL: u8 = ITEMS | COUNTS | PROGRESS;
}

/// Byte offsets inside an item block (the web reads the same, `packages/sim-wasm/src/api.ts`).
pub mod item_at {
    pub const FLAGS: usize = 0;
    pub const RARITY: usize = 1;
    pub const QUALITY: usize = 2;
    pub const UPGRADE: usize = 3;
    pub const UID: usize = 4;
    pub const BASE: usize = 12;
    pub const ILVL: usize = 14;
    pub const DURABILITY: usize = 16;
    pub const SOCKET_COUNT: usize = 17;
    pub const AFFIX_LEN: usize = 18;
    pub const REROLL_SLOT: usize = 19;
    pub const ASPECT: usize = 20;
    pub const ASPECT_ROLL: usize = 22;
    pub const ASPECT_VALUE: usize = 24;
    pub const UNIQUE: usize = 28;
    pub const CLASS: usize = 30;
    /// Four affixes of 10 bytes: `id u16 · roll u16 · flags u8 · pad u8 · value f32`.
    pub const AFFIXES: usize = 32;
    pub const AFFIX_BYTES: usize = 10;
    /// Three gems, `u16` each, [`super::NONE16`] for an empty socket.
    pub const GEMS: usize = 72;
    pub const RARE_NAME: usize = 78;
    pub const REROLL_COUNT: usize = 82;
    pub const ASPECT_FORMAT: usize = 83;
    /// The vendor's price (stock) or what it pays (own items); the repair price.
    pub const PRICE: usize = 84;
    pub const REPAIR: usize = 88;
    pub const POWER_ROLL: usize = 92;
}

/// `ITEM flags`.
pub mod item_flags {
    pub const PRESENT: u8 = 1 << 0;
    pub const JUNK: u8 = 1 << 1;
    pub const BOUND: u8 = 1 << 2;
    pub const FRESH: u8 = 1 << 3;
    /// A stock item already bought today.
    pub const BOUGHT: u8 = 1 << 4;
    pub const ASPECT: u8 = 1 << 5;
    pub const UNIQUE: u8 = 1 << 6;
    pub const CLASS: u8 = 1 << 7;
}

pub const NONE16: u16 = 0xFFFF;
/// No branch; the content holds fewer rows than this.
pub const NO_BRANCH: u8 = 0xFF;

/// One item block; all zero is an empty slot.
/// Mastery nodes a progress block carries.
pub const GEAR_RANKS: usize = MAX_MASTERY_NODES;
pub type ItemBlock = [u8; ITEM_BYTES];
pub const EMPTY_ITEM: ItemBlock = [0; ITEM_BYTES];

#[inline]
fn put16(b: &mut ItemBlock, at: usize, v: u16) {
    b[at..at + 2].copy_from_slice(&v.to_le_bytes());
}
#[inline]
fn put32(b: &mut ItemBlock, at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// The block of `it`, with the prices the caller computed.
pub fn item_block(
    db: &ContentDb,
    it: &ItemInstance,
    price: u32,
    repair: u32,
    bought: bool,
) -> ItemBlock {
    use item_at as at;
    let mut b = EMPTY_ITEM;
    let mut f = item_flags::PRESENT;
    if it.junk {
        f |= item_flags::JUNK;
    }
    if it.bound {
        f |= item_flags::BOUND;
    }
    if it.fresh {
        f |= item_flags::FRESH;
    }
    if bought {
        f |= item_flags::BOUGHT;
    }
    b[at::RARITY] = it.rarity as u8;
    b[at::QUALITY] = it.quality as u8;
    b[at::UPGRADE] = it.upgrade;
    b[at::UID..at::UID + 8].copy_from_slice(&it.uid.to_le_bytes());
    put16(&mut b, at::BASE, it.base.0);
    put16(&mut b, at::ILVL, it.ilvl);
    b[at::DURABILITY] = it.durability.min(MAX_DURABILITY);
    b[at::SOCKET_COUNT] = it.socket_count.min(MAX_SOCKETS as u8);
    let affixes = it.affixes();
    b[at::AFFIX_LEN] = affixes.len().min(4) as u8;
    b[at::REROLL_SLOT] = it.reroll_slot.unwrap_or(0xFF);
    put16(&mut b, at::ASPECT, NONE16);
    if let Some(a) = it.aspect {
        f |= item_flags::ASPECT;
        put16(&mut b, at::ASPECT, a.id.0);
        put16(&mut b, at::ASPECT_ROLL, a.roll);
        if let Some(def) = db.aspects.get(a.id.index()) {
            put32(
                &mut b,
                at::ASPECT_VALUE,
                aspect_value(def.range, def.format, a.roll, it.ilvl).to_bits(),
            );
            b[at::ASPECT_FORMAT] = def.format as u8;
        }
    }
    put16(&mut b, at::UNIQUE, NONE16);
    if let Some(u) = it.unique {
        f |= item_flags::UNIQUE;
        put16(&mut b, at::UNIQUE, u.0);
        // A unique has no aspect: its power's value and format travel in the aspect's place.
        if let Some(def) = db.uniques.get(u.index()) {
            let p = &def.power;
            put32(
                &mut b,
                at::ASPECT_VALUE,
                aspect_value(p.range, p.format, it.power_roll, it.ilvl).to_bits(),
            );
            b[at::ASPECT_FORMAT] = p.format as u8;
        }
    }
    put16(&mut b, at::CLASS, NONE16);
    if let Some(c) = it.class_id {
        f |= item_flags::CLASS;
        put16(&mut b, at::CLASS, c.0);
    }
    for (i, a) in affixes.iter().take(4).enumerate() {
        let o = at::AFFIXES + i * at::AFFIX_BYTES;
        put16(&mut b, o, a.id.0);
        put16(&mut b, o + 2, a.roll);
        let (value, whole) = match db.affixes.get(a.id.index()) {
            Some(def) => (affix_value(def, a.roll, it.ilvl, a.greater), def.whole),
            None => (0.0, false),
        };
        b[o + 4] = u8::from(a.greater) | (u8::from(whole) << 1);
        b[o + 6..o + 10].copy_from_slice(&value.to_bits().to_le_bytes());
    }
    for i in 0..MAX_SOCKETS {
        let g = it.sockets[i].map_or(NONE16, |g| g.0);
        put16(&mut b, at::GEMS + i * 2, g);
    }
    let (r0, r1) = it.rare_name.map_or((NONE16, NONE16), |[a, c]| (a, c));
    put16(&mut b, at::RARE_NAME, r0);
    put16(&mut b, at::RARE_NAME + 2, r1);
    b[at::REROLL_COUNT] = it.reroll_count;
    put32(&mut b, at::PRICE, price);
    put32(&mut b, at::REPAIR, repair);
    put16(&mut b, at::POWER_ROLL, it.power_roll);
    b[at::FLAGS] = f;
    b
}

/// Attributes, mastery and the counts of one avatar, as the client shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GearProgress {
    /// Might, grace, vigor, mind: the points spent.
    pub attrs: [u16; 4],
    pub stat_points: u16,
    pub mastery_level: u16,
    /// Skill points beyond what the level earns.
    pub bonus_points: u16,
    pub ranks: [u8; MAX_MASTERY_NODES],
    /// Rank per skill tree node (`rb_sim_content::tree` order).
    pub tree: [u8; GEAR_TREE],
    /// The derived numbers the character sheet shows, as `f32` bits: weapon min and max, main
    /// attribute multiplier, crit chance, crit multiplier, attack speed, cooldown reduction,
    /// armor, dodge, block, damage taken, average resistance, thorns, life a second, move speed,
    /// gold find, magic find, xp multiplier, max life, max resource, xp to the next level, then
    /// might, grace, vigor, mind with level and gear.
    pub sheet: [u32; GEAR_SHEET],
    pub loadouts: [SavedLoadout; LOADOUTS],
    /// [`meditation_flags`].
    pub meditation: u8,
    /// Seconds meditated today (in 15 s steps) and the day's cap.
    pub meditation_s: u32,
    pub meditation_cap_s: u32,
    /// The aspect codex: bit `i` of the bitset is aspect `i` learned.
    pub codex: [u64; GEAR_CODEX_WORDS],
    /// The main and the second branch (`content/branches.json` rows), [`NO_BRANCH`] for none.
    pub branches: [u8; 2],
    /// The companions the Sketch button draws (`content/pets.json` rows), [`NO_KIND`] none.
    pub roster: [u8; PET_SLOTS],
}

impl Default for GearProgress {
    fn default() -> Self {
        Self {
            attrs: [0; 4],
            stat_points: 0,
            mastery_level: 0,
            bonus_points: 0,
            ranks: [0; MAX_MASTERY_NODES],
            tree: [0; GEAR_TREE],
            sheet: [0; GEAR_SHEET],
            loadouts: [SavedLoadout::default(); LOADOUTS],
            meditation: 0,
            meditation_s: 0,
            meditation_cap_s: 0,
            codex: [0; GEAR_CODEX_WORDS],
            branches: [NO_BRANCH; 2],
            roster: [NO_KIND; PET_SLOTS],
        }
    }
}

fn sheet_numbers(level: u8, d: &Derived) -> [u32; GEAR_SHEET] {
    let r = &d.resist;
    let resist = (r.fire + r.frost + r.storm + r.poison + r.shadow) / 5.0;
    [
        d.weapon.min,
        d.weapon.max,
        d.main_mult,
        d.crit_chance,
        d.crit_mult,
        d.attack_speed,
        d.cdr,
        d.armor,
        d.dodge,
        d.block,
        d.taken,
        resist,
        d.thorns,
        d.life_regen,
        d.move_speed,
        d.gold_find,
        d.magic_find,
        d.xp_mul,
        d.max_life as f32,
        d.max_resource as f32,
        xp_to_next(level) as f32,
        d.attrs.might as f32,
        d.attrs.grace as f32,
        d.attrs.vigor as f32,
        d.attrs.mind as f32,
    ]
    .map(f32::to_bits)
}

impl GearProgress {
    pub fn of(sheet: &CharacterSheet, derived: &Derived) -> Self {
        let a = sheet.attributes;
        Self {
            attrs: [a.might, a.grace, a.vigor, a.mind],
            stat_points: sheet.stat_points,
            mastery_level: sheet.mastery_level,
            bonus_points: sheet.bonus_points,
            ranks: sheet.mastery.ranks,
            tree: sheet.tree.ranks,
            sheet: sheet_numbers(sheet.level, derived),
            branches: [sheet.branches.main, sheet.branches.second]
                .map(|b| b.map_or(NO_BRANCH, |b| b.0 as u8)),
            ..Self::default()
        }
    }

    /// Adds what the room keeps beside the sheet: the saved loadouts and meditation.
    pub fn with(mut self, state: Option<&ProgressState>, m: MeditationView) -> Self {
        if let Some(state) = state {
            for (out, lo) in self.loadouts.iter_mut().zip(&state.loadouts) {
                *out = lo.map_or_else(SavedLoadout::default, |lo| SavedLoadout {
                    saved: true,
                    bar: lo.bar.map(|s| s.map_or(u16::MAX, |s| s.0)),
                    items: lo.gear.iter().filter(|&&uid| uid != 0).count() as u8,
                });
            }
        }
        if state.is_some_and(|s| s.tree_refunded) {
            self.meditation |= meditation_flags::TREE_REFUNDED;
        }
        if m.in_combat {
            self.meditation |= meditation_flags::IN_COMBAT;
        }
        if m.allowed {
            self.meditation |= meditation_flags::ALLOWED
                | if m.sitting {
                    meditation_flags::SITTING
                } else {
                    0
                };
            self.meditation_s = m.today_s / MEDITATION_STEP_S * MEDITATION_STEP_S;
            self.meditation_cap_s = m.cap_s;
        }
        self
    }

    /// Adds the roster of the Sketch button.
    pub fn with_roster(mut self, squad: Option<&Squad>) -> Self {
        if let Some(s) = squad {
            self.roster = s.roster.map(|k| k.map_or(NO_KIND, |k| k.0 as u8));
        }
        self
    }

    /// Adds the aspect codex.
    pub fn with_codex(mut self, codex: Option<&CodexBitset>) -> Self {
        if let Some(c) = codex {
            self.codex = c.words;
        }
        self
    }
}

/// The material and gem counts of `inv` in [`COUNT_SLOTS`] order.
pub fn counts_of(inv: &Inventory, out: &mut [u32; COUNT_SLOTS]) {
    out[..MATERIAL_CAP].copy_from_slice(&inv.materials);
    out[MATERIAL_CAP..].copy_from_slice(&inv.gems);
}

/// The block of item table slot `slot` for `sheet`'s bag and worn gear, or `None` past them.
pub fn own_slot(
    db: &ContentDb,
    sheet: &CharacterSheet,
    slot: usize,
    sell: impl Fn(&ItemInstance) -> u32,
    repair: impl Fn(&ItemInstance) -> u32,
) -> Option<ItemBlock> {
    let it = if (SLOT_COMPANION..SLOT_COMPANION + COMPANION_SLOTS).contains(&slot) {
        sheet.inventory.companion[slot - SLOT_COMPANION].as_ref()
    } else if slot < SLOT_EQUIP {
        sheet.inventory.bag[slot].as_ref()
    } else {
        sheet
            .inventory
            .equipment
            .get(*EquipSlot::ALL.get(slot - SLOT_EQUIP)?)
    };
    Some(it.map_or(EMPTY_ITEM, |i| item_block(db, i, sell(i), repair(i), false)))
}

/// What a gear message sets; built by the room, applied by the client.
pub struct GearWriter<'a> {
    out: &'a mut [u8],
    at: usize,
    sections: u8,
}

impl<'a> GearWriter<'a> {
    pub fn new(out: &'a mut [u8], tick: u32) -> Result<Self, EncodeError> {
        if out.len() < 6 {
            return Err(EncodeError::Overflow);
        }
        out[0] = MsgTag::OwnerGear as u8;
        out[1..5].copy_from_slice(&tick.to_le_bytes());
        out[5] = 0;
        Ok(Self {
            out,
            at: 6,
            sections: 0,
        })
    }

    fn room(&self, n: usize) -> Result<(), EncodeError> {
        if self.at + n > self.out.len() {
            Err(EncodeError::Overflow)
        } else {
            Ok(())
        }
    }

    /// The items section: `(slot, block)` pairs (at most [`GEAR_ITEMS_PER_MSG`]).
    pub fn items(&mut self, items: &[(u8, &ItemBlock)]) -> Result<(), EncodeError> {
        if items.is_empty() {
            return Ok(());
        }
        let n = items.len().min(GEAR_ITEMS_PER_MSG);
        self.room(1 + n * (1 + ITEM_BYTES))?;
        self.sections |= gear_sections::ITEMS;
        self.out[self.at] = n as u8;
        self.at += 1;
        for (slot, b) in &items[..n] {
            self.out[self.at] = *slot;
            self.at += 1;
            if b[item_at::FLAGS] & item_flags::PRESENT == 0 {
                self.out[self.at] = 0;
                self.at += 1;
            } else {
                self.out[self.at..self.at + ITEM_BYTES].copy_from_slice(&b[..]);
                self.at += ITEM_BYTES;
            }
        }
        Ok(())
    }

    /// The counts section: `(index in COUNT_SLOTS, count)`.
    pub fn counts(&mut self, counts: &[(u8, u32)]) -> Result<(), EncodeError> {
        if counts.is_empty() {
            return Ok(());
        }
        let n = counts.len().min(GEAR_COUNTS_PER_MSG);
        self.room(1 + n * 5)?;
        self.sections |= gear_sections::COUNTS;
        self.out[self.at] = n as u8;
        self.at += 1;
        for (i, c) in &counts[..n] {
            self.out[self.at] = *i;
            self.out[self.at + 1..self.at + 5].copy_from_slice(&c.to_le_bytes());
            self.at += 5;
        }
        Ok(())
    }

    pub fn progress(&mut self, p: &GearProgress) -> Result<(), EncodeError> {
        self.room(PROGRESS_BYTES)?;
        self.sections |= gear_sections::PROGRESS;
        for a in p.attrs {
            self.out[self.at..self.at + 2].copy_from_slice(&a.to_le_bytes());
            self.at += 2;
        }
        self.out[self.at..self.at + 2].copy_from_slice(&p.stat_points.to_le_bytes());
        self.out[self.at + 2..self.at + 4].copy_from_slice(&p.mastery_level.to_le_bytes());
        self.out[self.at + 4..self.at + 6].copy_from_slice(&p.bonus_points.to_le_bytes());
        self.at += 6;
        self.out[self.at..self.at + MAX_MASTERY_NODES].copy_from_slice(&p.ranks);
        self.at += MAX_MASTERY_NODES;
        self.out[self.at..self.at + GEAR_TREE].copy_from_slice(&p.tree);
        self.at += GEAR_TREE;
        for v in p.sheet {
            self.out[self.at..self.at + 4].copy_from_slice(&v.to_le_bytes());
            self.at += 4;
        }
        for lo in &p.loadouts {
            self.out[self.at] = u8::from(lo.saved);
            self.at += 1;
            for skill in lo.bar {
                self.out[self.at..self.at + 2].copy_from_slice(&skill.to_le_bytes());
                self.at += 2;
            }
            self.out[self.at] = lo.items;
            self.at += 1;
        }
        self.out[self.at] = p.meditation;
        self.out[self.at + 1..self.at + 5].copy_from_slice(&p.meditation_s.to_le_bytes());
        self.out[self.at + 5..self.at + 9].copy_from_slice(&p.meditation_cap_s.to_le_bytes());
        self.at += MEDITATION_BYTES;
        for word in p.codex {
            self.out[self.at..self.at + 8].copy_from_slice(&word.to_le_bytes());
            self.at += 8;
        }
        self.out[self.at..self.at + 2].copy_from_slice(&p.branches);
        self.at += 2;
        self.out[self.at..self.at + PET_SLOTS].copy_from_slice(&p.roster);
        self.at += PET_SLOTS;
        Ok(())
    }

    /// The length of the message, or 0 when no section was written.
    pub fn finish(self) -> usize {
        if self.sections == 0 {
            return 0;
        }
        self.out[5] = self.sections;
        self.at
    }
}

/// The client's copy of [`GearWriter`]'s messages. Fixed-size; `seq` counts applied messages.
#[derive(Clone)]
pub struct GearView {
    pub items: [ItemBlock; GEAR_SLOTS],
    pub counts: [u32; COUNT_SLOTS],
    pub progress: GearProgress,
    /// Applied messages (wraps).
    pub seq: u32,
    /// Bit `n` of `touched`: item slot `n` changed since the web last cleared it (`GEAR_SLOTS ≤ 128`).
    pub touched: u128,
}

impl Default for GearView {
    fn default() -> Self {
        Self {
            items: [EMPTY_ITEM; GEAR_SLOTS],
            counts: [0; COUNT_SLOTS],
            progress: GearProgress::default(),
            seq: 0,
            touched: 0,
        }
    }
}

impl GearView {
    /// Applies a gear message; a bad message leaves the view as it was.
    pub fn apply(&mut self, msg: &[u8]) -> Result<u8, DecodeError> {
        if msg.len() > GEAR_MAX {
            return Err(DecodeError::BadLength);
        }
        if msg.len() < 6 {
            return Err(DecodeError::Truncated);
        }
        if msg[0] != MsgTag::OwnerGear as u8 {
            return Err(DecodeError::BadTag);
        }
        let sections = msg[5];
        if sections & !gear_sections::ALL != 0 {
            return Err(DecodeError::BadValue);
        }
        let mut at = 6;
        let take = |at: &mut usize, n: usize| -> Result<&[u8], DecodeError> {
            let s = msg.get(*at..*at + n).ok_or(DecodeError::Truncated)?;
            *at += n;
            Ok(s)
        };
        // Validate first (and remember where each part is), then write.
        let mut item_at_pos = [(0usize, 0u8, false); GEAR_ITEMS_PER_MSG];
        let mut item_n = 0;
        if sections & gear_sections::ITEMS != 0 {
            let n = take(&mut at, 1)?[0] as usize;
            if n > GEAR_ITEMS_PER_MSG {
                return Err(DecodeError::BadValue);
            }
            for e in item_at_pos.iter_mut().take(n) {
                let slot = take(&mut at, 1)?[0];
                if slot as usize >= GEAR_SLOTS {
                    return Err(DecodeError::BadValue);
                }
                let present = take(&mut at, 1)?[0] & item_flags::PRESENT != 0;
                let start = at - 1;
                if present {
                    take(&mut at, ITEM_BYTES - 1)?;
                }
                *e = (start, slot, present);
            }
            item_n = n;
        }
        let mut count_pos = 0;
        let mut count_n = 0;
        if sections & gear_sections::COUNTS != 0 {
            count_n = take(&mut at, 1)?[0] as usize;
            if count_n > GEAR_COUNTS_PER_MSG {
                return Err(DecodeError::BadValue);
            }
            count_pos = at;
            for _ in 0..count_n {
                let e = take(&mut at, 5)?;
                if e[0] as usize >= COUNT_SLOTS {
                    return Err(DecodeError::BadValue);
                }
            }
        }
        let mut prog_pos = 0;
        if sections & gear_sections::PROGRESS != 0 {
            prog_pos = at;
            take(&mut at, PROGRESS_BYTES)?;
        }
        if at != msg.len() {
            return Err(DecodeError::BadLength);
        }
        for &(start, slot, present) in &item_at_pos[..item_n] {
            let b = &mut self.items[slot as usize];
            if present {
                b.copy_from_slice(&msg[start..start + ITEM_BYTES]);
            } else {
                *b = EMPTY_ITEM;
            }
            self.touched |= 1u128 << slot;
        }
        for i in 0..count_n {
            let p = count_pos + i * 5;
            self.counts[msg[p] as usize] =
                u32::from_le_bytes([msg[p + 1], msg[p + 2], msg[p + 3], msg[p + 4]]);
        }
        if sections & gear_sections::PROGRESS != 0 {
            let mut p = prog_pos;
            let w = |p: &mut usize| {
                let v = u16::from_le_bytes([msg[*p], msg[*p + 1]]);
                *p += 2;
                v
            };
            for a in &mut self.progress.attrs {
                *a = w(&mut p);
            }
            self.progress.stat_points = w(&mut p);
            self.progress.mastery_level = w(&mut p);
            self.progress.bonus_points = w(&mut p);
            self.progress
                .ranks
                .copy_from_slice(&msg[p..p + MAX_MASTERY_NODES]);
            p += MAX_MASTERY_NODES;
            self.progress.tree.copy_from_slice(&msg[p..p + GEAR_TREE]);
            p += GEAR_TREE;
            for (v, b) in self
                .progress
                .sheet
                .iter_mut()
                .zip(msg[p..].as_chunks::<4>().0)
            {
                *v = u32::from_le_bytes(*b);
            }
            p += GEAR_SHEET * 4;
            for lo in &mut self.progress.loadouts {
                lo.saved = msg[p] != 0;
                p += 1;
                for skill in &mut lo.bar {
                    *skill = w(&mut p);
                }
                lo.items = msg[p];
                p += 1;
            }
            self.progress.meditation = msg[p];
            let u =
                |at: usize| u32::from_le_bytes([msg[at], msg[at + 1], msg[at + 2], msg[at + 3]]);
            self.progress.meditation_s = u(p + 1);
            self.progress.meditation_cap_s = u(p + 5);
            p += MEDITATION_BYTES;
            for (word, b) in self
                .progress
                .codex
                .iter_mut()
                .zip(msg[p..].as_chunks::<8>().0)
            {
                *word = u64::from_le_bytes(*b);
            }
            p += GEAR_CODEX_WORDS * 8;
            self.progress.branches = [msg[p], msg[p + 1]];
            self.progress
                .roster
                .copy_from_slice(&msg[p + 2..p + 2 + PET_SLOTS]);
        }
        self.seq = self.seq.wrapping_add(1);
        Ok(sections)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the room writes, the client reads: every section, at the size `GEAR_MAX` allows.
    #[test]
    fn writer_and_view_agree() {
        let mut item = EMPTY_ITEM;
        item[item_at::FLAGS] = item_flags::PRESENT;
        let mut progress = GearProgress {
            attrs: [1, 2, 3, 4],
            stat_points: 5,
            mastery_level: 6,
            ..GearProgress::default()
        };
        progress.ranks[63] = 7;
        progress.loadouts[1] = SavedLoadout {
            saved: true,
            bar: [3, u16::MAX, 5, u16::MAX, u16::MAX, 300],
            items: 4,
        };
        progress.meditation = meditation_flags::ALLOWED | meditation_flags::SITTING;
        progress.meditation_s = 615;
        progress.meditation_cap_s = 14_400;
        progress.sheet[GEAR_SHEET - 1] = 0x4120_0000;
        progress.codex[0] = 1 << 5;
        progress.branches = [7, NO_BRANCH];
        progress.roster = [1, NO_KIND, 3];
        progress.codex[GEAR_CODEX_WORDS - 1] = 1 << 63;
        let mut buf = [0u8; GEAR_MAX];
        let mut w = GearWriter::new(&mut buf, 9).expect("header");
        w.items(&[(34, &item)]).expect("items");
        w.counts(&[(9, 3)]).expect("counts");
        w.progress(&progress).expect("progress");
        let n = w.finish();
        assert!(n > 0 && n <= GEAR_MAX);
        let mut view = GearView::default();
        view.apply(&buf[..n]).expect("apply");
        assert_eq!(view.seq, 1);
        assert_eq!(view.touched, 1u128 << 34);
        assert_eq!(view.counts[9], 3);
        assert_eq!(view.progress.attrs, [1, 2, 3, 4]);
        assert_eq!(view.progress.mastery_level, 6);
        assert_eq!(view.progress.ranks[63], 7);
        assert_eq!(view.progress, progress);
    }

    /// Combat is a flag of its own: shown with or without meditation, never as a meditation bit.
    #[test]
    fn combat_rides_on_a_spare_bit() {
        let fight = |allowed| {
            let m = MeditationView {
                allowed,
                in_combat: true,
                ..MeditationView::default()
            };
            GearProgress::default().with(None, m).meditation
        };
        assert_eq!(fight(false), meditation_flags::IN_COMBAT);
        assert_eq!(
            fight(true),
            meditation_flags::IN_COMBAT | meditation_flags::ALLOWED
        );
        let calm = GearProgress::default().with(None, MeditationView::default());
        assert_eq!(calm.meditation, 0);
    }
}
