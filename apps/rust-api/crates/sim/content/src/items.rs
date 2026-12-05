// Shapes from Brushwild (MIT) src/game/content/{items,monsters,looks}.ts, src/game/rules/{items,loot}.ts — see THIRD_PARTY_NOTICES.md
//! Items, materials, monsters and looks: the data form of the reference's `content/items.ts`,
//! `monsters.ts` and `looks.ts`. Prose is text: `item_base.<id>.name`, `affix.<id>.text` and
//! `.adj`, `aspect.<id>.name` / `.desc`, `unique.<id>.name` / `.flavor`, `material.<id>.name` /
//! `.desc`, `monster.<id>.name`, `elite_affix.<id>.name` / `.desc`, `look.<id>.name`,
//! `item_set.<id>.name` / `.bonus.<n>`.

use serde::{Deserialize, Serialize};

use crate::combat::Effect;
use crate::common::{
    BaseSlot, Difficulty, Element, ItemKind, MonsterRank, Range, Rarity, Rgb, SkillCategory,
    SlotGroup, closed,
};
use crate::ids::{
    AffixId, ChapterId, ClassId, CounterId, GemId, HouseId, ItemBaseId, ItemSetId, MaterialId,
    MonsterId, SpawnGroupId, StatId, TagId, UniqueId, ZoneId,
};
use crate::num::Params;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Implicit {
    pub stat: StatId,
    pub value: f32,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemBaseDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: ItemKind,
    pub slot: BaseSlot,
    #[serde(default, rename = "type")]
    pub weapon_type: Option<String>,
    #[serde(default)]
    pub hands: Option<u8>,
    #[serde(default)]
    pub dmg: Option<Range>,
    #[serde(default)]
    pub speed: Option<f32>,
    #[serde(default)]
    pub armor: Option<f32>,
    #[serde(default)]
    pub implicit: Vec<Implicit>,
    /// The silhouette family the client draws (mesh and icon), per item tier.
    pub form: ItemForm,
    /// The pencil colour of its cloth, leather or wood.
    pub tint: Rgb,
    /// A mount's second pencil: saddle cloth, mane and tail (`mount-archetypes.js`). None: the
    /// client's default trim.
    #[serde(default)]
    pub trim: Option<Rgb>,
    /// The item levels it drops at, `[min, max]` (the monster's level, before quality).
    #[serde(default = "all_levels")]
    pub levels: [u8; 2],
    /// The zones it drops in; empty: anywhere.
    #[serde(default)]
    pub zones: Vec<ZoneId>,
    #[serde(default)]
    pub special: bool,
}

const fn all_levels() -> [u8; 2] {
    [1, 99]
}

closed!(
    /// A silhouette family (`packages/renderer-three/src/pencil/gear`): each has its own mesh
    /// and icon, and changes with the item tier.
    ItemForm {
        Sword,
        Sabre,
        Leafblade,
        Nib,
        Axe,
        Hatchet,
        Crescent,
        Mace,
        Stamp,
        Greatsword,
        Ruler,
        Greataxe,
        Scraper,
        Staff,
        Brush,
        Lantern,
        Branch,
        Wand,
        Quill,
        Chalkstick,
        Pinion,
        Shortbow,
        Longbow,
        Recurve,
        Dagger,
        Burin,
        Cannon,
        Round,
        Kite,
        Tower,
        Palette,
        Orb,
        Inkpot,
        Inkwell,
        Sketchbook,
        Quiver,
        Tube,
        Hood,
        Cap,
        Helm,
        Hat,
        Circlet,
        Jerkin,
        Robe,
        Smock,
        Mail,
        Plate,
        Plating,
        Gloves,
        Wraps,
        Gauntlets,
        Breeches,
        Greaves,
        Kilt,
        Boots,
        Sandals,
        Sabatons,
        Pendant,
        Locket,
        Charm,
        Band,
        Signet,
        Lash,
        Whistle,
        Steed,
        Stag,
        Quillbird
    }
);

closed!(
    /// The ornament a unique or set piece adds to its base's silhouette.
    ItemMark {
        Crest,
        Fang,
        Drip,
        Wings,
        Ribbon,
        Thorns,
        Bell,
        Flame,
        Leaf,
        Star,
        Loop,
        Horns,
        Tassel,
        Halo,
        Eye,
        Road,
        Oath,
        Layers,
        Slate
    }
);

closed!(AffixScale {
    Flat,
    Attr,
    Pct,
    None
});
closed!(ValueFormat { Pct, Int, Sec, Num });

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AffixDef {
    #[serde(rename = "id")]
    pub key: String,
    /// A stat, or the pseudo-stat `ranks` (with `category`).
    pub stat: StatId,
    pub range: Range,
    pub scale: AffixScale,
    pub slots: Vec<SlotGroup>,
    pub weight: u16,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub min_ilvl: Option<u8>,
    #[serde(default)]
    pub whole: bool,
    #[serde(default)]
    pub classes: Vec<ClassId>,
    #[serde(default)]
    pub category: Option<SkillCategory>,
}

/// A legendary aspect, or a unique's power. Every `x` in its effects is the rolled value `v`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AspectDef {
    #[serde(rename = "id")]
    pub key: String,
    pub range: Range,
    pub format: ValueFormat,
    #[serde(default)]
    pub classes: Vec<ClassId>,
    pub slots: Vec<SlotGroup>,
    pub effects: Vec<Effect>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UniqueDef {
    #[serde(rename = "id")]
    pub key: String,
    pub base: ItemBaseId,
    #[serde(default)]
    pub classes: Vec<ClassId>,
    pub affixes: Vec<AffixId>,
    /// Text `unique.<id>.power`.
    pub power: UniquePower,
    pub min_ilvl: u8,
    /// The highest item level it drops at; 99 when left out.
    #[serde(default = "level_cap")]
    pub max_ilvl: u8,
    /// Where it drops: in these zones or from these monsters. Both empty: anywhere.
    #[serde(default)]
    pub zones: Vec<ZoneId>,
    #[serde(default)]
    pub monsters: Vec<MonsterId>,
    /// The set this piece belongs to (`item_sets.json`).
    #[serde(default)]
    pub set: Option<ItemSetId>,
    pub mark: ItemMark,
    pub tint: Rgb,
}

const fn level_cap() -> u8 {
    99
}

/// One bonus of a set: active with `pieces` or more of its pieces worn
/// (text `item_set.<id>.bonus.<n>`, `n` from 0).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetBonus {
    pub pieces: u8,
    /// A number `x` in these effects is 1.
    pub effects: Vec<Effect>,
}

/// A small item set: its pieces are the uniques that name it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSetDef {
    #[serde(rename = "id")]
    pub key: String,
    /// The Studio whose colours it wears.
    #[serde(default)]
    pub house: Option<HouseId>,
    pub color: Rgb,
    pub bonuses: Vec<SetBonus>,
}

/// Sets the sim can count (a build holds one counter each).
pub const MAX_ITEM_SETS: usize = 16;

/// Item base and unique rows an avatar's appearance word can name (9 bits).
pub const MAX_APPEARANCE_ROWS: usize = 512;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UniquePower {
    pub range: Range,
    pub format: ValueFormat,
    pub effects: Vec<Effect>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RarityDef {
    pub rarity: Rarity,
    pub affixes: [u8; 2],
    /// Sockets a fresh item of this rarity rolls, `[min, max]`, capped by its base (mmo.md §13.4).
    pub sockets: [u8; 2],
    pub sell: f32,
}

/// An item tier by item level (text `tier.<n>.name`, n from 0).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemTierDef {
    pub min_ilvl: u8,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialDef {
    #[serde(rename = "id")]
    pub key: String,
    pub value: u32,
    pub color: Rgb,
}

/// Stat modifier granted by a socketed gem for a slot group (`gems.json`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GemMod {
    pub stat: StatId,
    pub value: f32,
    #[serde(default)]
    pub more: bool,
}

/// A gem of one kind and grade (`gems.json`, 5 kinds × 5 grades, `mmo.md` §13.6).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GemDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: String,
    pub grade: u8,
    #[serde(default)]
    pub next: Option<GemId>,
    #[serde(default)]
    pub combine_gold: u32,
    pub color: Rgb,
    pub weapon: GemMod,
    pub armor: GemMod,
    pub jewelry: GemMod,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialCost {
    pub material: MaterialId,
    pub count: u32,
}

/// A smithing recipe (`recipes.json`, `mmo.md` §13.6).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecipeDef {
    #[serde(rename = "id")]
    pub key: String,
    pub base: ItemBaseId,
    pub rarity: Rarity,
    pub ilvl: [u16; 2],
    pub gold: u32,
    pub materials: Vec<MaterialCost>,
    #[serde(default)]
    pub chapter: Option<ChapterId>,
    #[serde(default)]
    pub house: Option<HouseId>,
    #[serde(default)]
    pub min_rep: u32,
    #[serde(default)]
    pub uses_aspect: bool,
}

/// The item rules that are not rows: rarities, tiers and rare-name parts (`items.json`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ItemRules {
    pub rarities: Vec<RarityDef>,
    pub tiers: Vec<ItemTierDef>,
    /// Text keys of the first and second halves of rare names: `rare.first.<n>`,
    /// `rare.<slot>.<n>`; these are counts.
    pub rare_first: u16,
    pub rare_second: Vec<(BaseSlot, u16)>,
    /// Mounts (`mmo.md` §13.3): the speed they give and how they drop.
    pub mount: MountRules,
    /// The forge's odds, gates and materials (`mmo.md` §13.6).
    pub crafting: CraftingRules,
}

/// What the smith and the jeweller work by (`item_rules.json` `crafting`, `mmo.md` §13.6). The
/// web forge reads the same numbers from `@repo/contract`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraftingRules {
    /// Success percentage per target level, from `+1`; the length is the maximum upgrade level.
    pub upgrade_chance: Vec<u8>,
    /// Upgrade level where failures begin dropping 1 level unless protected by a ward.
    pub upgrade_drop_at: u8,
    /// The first level a smith only re-inks to once the chapter before `upgrade_gate_chapter` is
    /// done.
    pub upgrade_gate_at: u8,
    /// The chapter that opens re-inking to `upgrade_gate_at` and above (mmo.md §13.9: chapter 3
    /// opens "upgrading to +7"); like a dungeon, it opens with the flag of the chapter before it.
    pub upgrade_gate_chapter: u8,
    /// The share of its base numbers an item gains per upgrade level (`0.05`: +5 %).
    pub upgrade_stat_pct: f32,
    /// The material that keeps a failed upgrade at `upgrade_drop_at` or more from dropping a
    /// level; spent only by a failure it saves.
    pub ward_material: MaterialId,
    /// The rare material a Jeweller spends on each new socket.
    pub socket_material: MaterialId,
    /// Gems of one grade the jeweller combines into one of the next grade.
    pub gem_combine_count: u8,
}

impl Default for CraftingRules {
    /// The stand-in of a file that failed to load; a loaded one has every field.
    fn default() -> Self {
        Self {
            upgrade_chance: Vec::new(),
            upgrade_drop_at: 0,
            upgrade_gate_at: 0,
            upgrade_gate_chapter: 0,
            upgrade_stat_pct: 0.0,
            ward_material: MaterialId(0),
            socket_material: MaterialId(0),
            gem_combine_count: 0,
        }
    }
}

impl CraftingRules {
    /// Maximum upgrade level (`mmo.md` §13.6).
    #[inline]
    pub fn max_upgrade(&self) -> u8 {
        u8::try_from(self.upgrade_chance.len()).unwrap_or(u8::MAX)
    }
}

/// How mounts ride and drop (`item_rules.json` `mount`, `mmo.md` §13.3). A mount has no affixes:
/// its rarity is its only roll, and sets the speed.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct MountRules {
    /// The move speed bonus out of combat, by rarity (common to unique): a multiplier of
    /// `1 + speed` on the derived move speed.
    pub speed: [f32; 5],
    /// Chance that an elite drops a mount, per avatar that earns its loot.
    pub elite_chance: f32,
    /// Chance that a world boss drops a mount, per avatar that earns its loot.
    pub boss_chance: f32,
    /// Chance that a boss with its own mount (`bosses.json` `mount`) drops it, per avatar that
    /// earns its loot. Rolled apart from `boss_chance`.
    #[serde(default)]
    pub own_chance: f32,
    /// The rarity of a dropped mount, by weight. Unique is not here: it is a season reward.
    pub drop_rarity: Vec<(Rarity, u16)>,
    /// A world boss's bad-luck protection: each kill without a mount adds `step` to the next
    /// kill's chance, counted per character on `counter` and cleared by a mount.
    #[serde(default)]
    pub boss_pity: Option<MountPity>,
}

/// The world boss mount pity (`item_rules.json` `mount.boss_pity`).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MountPity {
    /// A character counter (`reset: never`) holding the kills without a mount.
    pub counter: CounterId,
    /// The chance each miss adds.
    pub step: f32,
}

impl MountRules {
    /// The bonus of a mount of `rarity`.
    #[inline]
    pub fn bonus(&self, rarity: Rarity) -> f32 {
        let i = match rarity {
            Rarity::Common => 0,
            Rarity::Magic => 1,
            Rarity::Rare => 2,
            Rarity::Legendary => 3,
            Rarity::Unique => 4,
        };
        self.speed[i]
    }
}

closed!(
    /// Monster specials (mmo.md M4): code, with data parameters. `Flee` is a whole behaviour, not
    /// a move: the monster never attacks and runs from the nearest avatar (a treasure creature).
    SpecialKind { Leap, Charge, Cloud, Shot, Slam, Guard, Volley, Summon, Burrow, Frenzy, Bulwark, Flee }
);

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpecialDef {
    pub kind: SpecialKind,
    pub every: f32,
    pub min: f32,
    pub max: f32,
    pub windup: f32,
    pub mult: f32,
    #[serde(default)]
    pub element: Option<Element>,
    /// The rest of the reference's open fields (`air`, `r`, `life`, `tick`, …).
    #[serde(default)]
    pub params: Params,
    /// The spawn group a `summon` special calls (variety.md).
    #[serde(default)]
    pub group: Option<SpawnGroupId>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatDrop {
    pub material: MaterialId,
    pub chance: f32,
    pub count: [u8; 2],
}

const fn one_f32() -> f32 {
    1.0
}

/// A boss phase triggered once health drops to or below `hp_pct` of max health (mmo.md §8.4,
/// §14.4).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossPhaseDef {
    pub hp_pct: f32,
    #[serde(default)]
    pub special: Option<SpecialDef>,
    #[serde(default = "one_f32")]
    pub speed_mul: f32,
    #[serde(default = "one_f32")]
    pub atk_mul: f32,
    #[serde(default)]
    pub summon: Option<SpawnGroupId>,
    #[serde(default)]
    pub summon_count: u8,
    #[serde(default)]
    pub hazard_r: f32,
    #[serde(default)]
    pub hazard_s: f32,
    #[serde(default)]
    pub hazard_element: Option<Element>,
    #[serde(default)]
    pub enrage_s: f32,
    /// Barrier the phase puts on the boss, as a share of its max HP.
    #[serde(default)]
    pub barrier_pct: f32,
    /// Arena floor bursts (variety.md): `bursts` circles of radius `burst_r` land around the
    /// boss on entering the phase, then every `burst_every` seconds (0: once), each showing
    /// `burst_warn` seconds before it hits for `burst_mult` of the boss's attack.
    #[serde(default)]
    pub bursts: u8,
    #[serde(default)]
    pub burst_every: f32,
    #[serde(default)]
    pub burst_r: f32,
    #[serde(default)]
    pub burst_warn: f32,
    #[serde(default)]
    pub burst_mult: f32,
    #[serde(default)]
    pub burst_element: Option<Element>,
}

/// What a treasure creature spills (issue 191): drips of gold or materials as avatars hit it,
/// and a big roll for each avatar that earns the kill. All of it is personal loot (M9).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpillDef {
    /// Chance that a hit from an avatar spills one drop for that avatar.
    pub chance: f32,
    /// Drops it spills at most while it lives, over every hitter.
    pub drips: u8,
    /// Gold of one drip before the level, find and night factors of a kill's gold.
    pub gold: [u32; 2],
    /// Chance that a drip is one of the row's `mats` (picked evenly) instead of gold.
    pub mat: f32,
    /// On the kill, each avatar that earns it gets this many chest rolls on top of its drops…
    pub chests: u8,
    /// …and this many first-grade gems (`[lo, hi]`), straight into its gem pouch.
    pub gems: [u8; 2],
}

/// A boss's own unique (variety.md): each eligible player's roll on the kill.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropUnique {
    pub unique: UniqueId,
    pub chance: f32,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterDef {
    #[serde(rename = "id")]
    pub key: String,
    pub archetype: String,
    pub scale: f32,
    pub radius: f32,
    pub height: f32,
    pub hp: f32,
    pub atk: f32,
    pub speed: f32,
    pub range: f32,
    pub attack_time: f32,
    pub cooldown: f32,
    pub aggro: f32,
    pub xp: u32,
    pub stride: f32,
    #[serde(default)]
    pub glow: bool,
    /// It stands where it spawned until it notices someone (a Lock-Box passes for a chest).
    #[serde(default)]
    pub still: bool,
    #[serde(default)]
    pub keep: Option<[f32; 2]>,
    pub special: SpecialDef,
    /// A second move, for a target `special` is too near or too far for: taken when `special`
    /// cannot be and the target is within this one's own `min..max`. They share one cooldown,
    /// which the move just made sets with its own `every`. Never a `flee` or a `bulwark`.
    #[serde(default)]
    pub near_special: Option<SpecialDef>,
    /// Optional multi-phase boss transitions sorted descending by `hp_pct` (§8.4, §14.4).
    #[serde(default)]
    pub phases: Vec<BossPhaseDef>,
    pub colors: [Rgb; 3],
    pub gold: [u32; 2],
    #[serde(default)]
    pub mats: Vec<MatDrop>,
    pub potion: f32,
    #[serde(default)]
    pub resist: Vec<(Element, f32)>,
    /// Families and roles quests can target: `kill: { tag }`.
    #[serde(default)]
    pub tags: Vec<TagId>,
    /// The boss's signature unique, rolled once for each player who earns the kill. Needs the
    /// text `monster.<id>.lore`.
    #[serde(default)]
    pub drop_unique: Option<DropUnique>,
    /// A treasure creature's loot (a `flee` monster): drips on hits and a big roll on the kill.
    #[serde(default)]
    pub spill: Option<SpillDef>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EliteAffixDef {
    #[serde(rename = "id")]
    pub key: String,
    #[serde(default)]
    pub speed_mul: Option<f32>,
    #[serde(default)]
    pub cd_mul: Option<f32>,
    #[serde(default)]
    pub taken: Option<f32>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankScale {
    pub rank: MonsterRank,
    pub hp: f32,
    pub atk: f32,
    pub xp: f32,
    pub size: f32,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifficultyScale {
    pub difficulty: Difficulty,
    pub hp: f32,
    pub atk: f32,
    pub xp: f32,
    pub find: f32,
    pub telegraph: f32,
}

/// Monster scaling that is not a row (`monster_rules.json`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct MonsterRules {
    pub ranks: Vec<RankScale>,
    pub difficulties: Vec<DifficultyScale>,
    /// Per level above 1: `hp × (1 + hp_per_level·k)`, likewise atk and xp.
    pub hp_per_level: f32,
    pub atk_per_level: f32,
    pub xp_per_level: f32,
    /// Who lives in a keyed dungeon of each theme (§14.2).
    #[serde(default)]
    pub delves: Vec<DelveRoster>,
}

/// The monsters of a keyed dungeon: packs in its halls and one boss in its boss room.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DelveRoster {
    /// 0 crypt, 1 cave.
    pub theme: u8,
    pub trash: Vec<MonsterId>,
    pub boss: MonsterId,
}

/// A monster tag of `content/tags.json`.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TagDef {
    #[serde(rename = "id")]
    pub key: String,
}

closed!(LookKind {
    Tunic,
    Hair,
    Face,
    HairStyle,
    Cloak
});

/// A character-creator choice: a tunic or hair pencil (the reference's `TUNICS` and `HAIRS`),
/// a face, a hair style or a cloak.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LookDef {
    #[serde(rename = "id")]
    pub key: String,
    pub kind: LookKind,
    /// The pencil of a tunic, hair or cloak; unused by faces and hair styles.
    #[serde(default)]
    pub rgb: Rgb,
    /// The renderer's variant: the face (`0..=FACE_SHAPE_MAX`), the hair style
    /// (`0..=HAIR_STYLE_MAX`) or the cloak cut (`1..=CLOAK_SHAPE_MAX`).
    #[serde(default)]
    pub shape: u8,
    /// A house cosmetic: the house's members wear it, and creation does not offer it.
    #[serde(default)]
    pub house: Option<HouseId>,
}

/// Rows of `looks.json`: a look id is one byte of the packed look word, and a cloak travels as
/// `id + 1` (0 = none), so the last byte value stays free.
pub const MAX_LOOKS: usize = 255;
pub const FACE_SHAPE_MAX: u8 = 5;
pub const HAIR_STYLE_MAX: u8 = 7;
pub const CLOAK_SHAPE_MAX: u8 = 4;

/// An avatar's look word: tunic `LookId` (bits 0..8), hair `LookId` (8..16), cloak `LookId + 1`
/// (16..24, 0 = none), face shape (24..27) and hair style shape (27..30). On the wire the low half
/// is the low half of `EntityInfo.look`, bits 16..24 are `rank` and the rest is `affix_mask`
/// (`rb_sim_netcode` `zone/info.rs`); the web client unpacks them (`mmo-looks.ts`).
pub const fn pack_look(tunic: u16, hair: u16, cloak: Option<u16>, face: u8, hair_style: u8) -> u32 {
    let cloak = match cloak {
        Some(id) => (id as u32 + 1) & 0xFF,
        None => 0,
    };
    (tunic as u32 & 0xFF)
        | (hair as u32 & 0xFF) << 8
        | cloak << 16
        | (face as u32 & 0x7) << 24
        | (hair_style as u32 & 0x7) << 27
}
