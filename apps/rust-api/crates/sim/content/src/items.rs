// Shapes from Brushwild (MIT) src/game/content/{items,monsters,looks}.ts, src/game/rules/{items,loot}.ts — see THIRD_PARTY_NOTICES.md
//! Items, materials, monsters and looks: the data form of the reference's `content/items.ts`,
//! `monsters.ts` and `looks.ts`. Prose is text: `item_base.<id>.name`, `affix.<id>.text` and
//! `.adj`, `aspect.<id>.name` / `.desc`, `unique.<id>.name` / `.flavor`, `material.<id>.name` /
//! `.desc`, `monster.<id>.name`, `elite_affix.<id>.name` / `.desc`, `look.<id>.name`.

use serde::{Deserialize, Serialize};

use crate::combat::Effect;
use crate::common::{
    BaseSlot, Difficulty, Element, ItemKind, MonsterRank, Range, Rarity, Rgb, SkillCategory,
    SlotGroup, closed,
};
use crate::ids::{
    AffixId, ChapterId, ClassId, GemId, HouseId, ItemBaseId, MaterialId, MonsterId, SpawnGroupId,
    StatId, TagId,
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
    pub shape: u8,
    #[serde(default)]
    pub special: bool,
}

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
}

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
}

closed!(
    /// Monster specials (mmo.md M4): code, with data parameters.
    SpecialKind { Leap, Charge, Cloud, Shot, Slam, Guard }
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
    #[serde(default)]
    pub keep: Option<[f32; 2]>,
    pub special: SpecialDef,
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

/// Look ids fit 7 bits of the packed look word, with 0 spare for "no cloak" (`id + 1`).
pub const MAX_LOOKS: usize = 127;
pub const FACE_SHAPE_MAX: u8 = 5;
pub const HAIR_STYLE_MAX: u8 = 7;
pub const CLOAK_SHAPE_MAX: u8 = 4;

/// An avatar's look word (`EntityInfo.look`): tunic `LookId` (bits 0..7), hair `LookId` (7..14),
/// cloak `LookId + 1` (14..21, 0 = none), face shape (21..25) and hair style shape (25..29).
/// The web client unpacks it (`apps/web/src/features/mmo/mmo-looks.ts`).
pub const fn pack_look(tunic: u16, hair: u16, cloak: Option<u16>, face: u8, hair_style: u8) -> u32 {
    let cloak = match cloak {
        Some(id) => (id as u32 + 1) & 0x7F,
        None => 0,
    };
    (tunic as u32 & 0x7F)
        | (hair as u32 & 0x7F) << 7
        | cloak << 14
        | (face as u32 & 0xF) << 21
        | (hair_style as u32 & 0xF) << 25
}
