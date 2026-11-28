//! Endgame content (mmo.md §14): the four world tiers (`content/tiers.json`), the affixes of
//! dungeon keys (`content/keys.json`) and the world and lair bosses (`content/bosses.json`).
//! A boss's phases are data of its monster row ([`crate::items::BossPhaseDef`]).
//!
//! Text: `world_tier.<id>.name` / `.desc`, `key_affix.<id>.name` / `.desc`, `boss.<id>.name`,
//! and `boss.<id>.warn` for a world boss. (`tier.<n>.name` names the item tiers.)
//!
//! A tier's loot and XP rules are not here: item quality, rarity weights, greater affixes and
//! the XP multiplier come with the tier number (`rb_sim_world::rpg::items::WorldTier`).

use serde::{Deserialize, Serialize};

use crate::common::{Element, closed};
use crate::ids::{EventId, FlagId, MaterialId, MonsterId};
use crate::items::BossPhaseDef;

/// The material the tiers' scrap drops give.
pub const SCRAP_MATERIAL: &str = "study_scrap";

/// World bosses at once in one zone (the sim's damage trackers).
pub const MAX_WORLD_BOSSES: usize = 8;

/// World tiers are numbered 1..=[`TIERS`] and the table has exactly that many rows, in order.
pub const TIERS: u8 = 4;

/// The most affixes one dungeon key carries (§14.2).
pub const KEY_AFFIX_MAX: usize = 3;

/// A key's affixes are bits of a `u16`: the row index of `keys.json` is the bit.
pub const KEY_AFFIX_ROWS: usize = 16;

const fn one() -> f32 {
    1.0
}

/// What elites and bosses of a tier drop besides their own table. Chances per kill.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TierDrops {
    /// A dungeon key (mmo.md §14.2).
    pub key_elite: f32,
    pub key_boss: f32,
    /// One of the lair summoning material.
    pub scrap_elite: f32,
    pub scrap_boss: f32,
}

/// One world tier (§14.1).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldTierDef {
    #[serde(rename = "id")]
    pub key: String,
    /// 1..=[`TIERS`]: the row's position plus one.
    pub tier: u8,
    /// The character level that unlocks it (0: any).
    #[serde(default)]
    pub level: u8,
    /// Character flags that unlock it, all of them.
    #[serde(default)]
    pub flags: Vec<FlagId>,
    /// Monster HP and attack multipliers, on top of rank and level scaling.
    #[serde(default = "one")]
    pub monster_hp: f32,
    #[serde(default = "one")]
    pub monster_atk: f32,
    /// No monster is below this level on the tier (0: the zone's band).
    #[serde(default)]
    pub level_floor: u8,
    /// Added to the chance that a spawned monster is an elite.
    #[serde(default)]
    pub elite_chance: f32,
    /// Multiplies the number of elite affixes (capped by the sim's affix slots).
    #[serde(default = "one")]
    pub elite_affix_mul: f32,
    /// A phase every boss gets on this tier, besides its own.
    #[serde(default)]
    pub boss_phase: Option<BossPhaseDef>,
    #[serde(default)]
    pub drops: TierDrops,
}

closed!(
    /// Which dead monster leaves a key affix's patch.
    PatchOn { Elite, Any }
);

/// What a key affix does inside the keyed dungeon.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum KeyEffect {
    /// Monsters have `hp_mul` times the HP, and elites `affixes` more elite affixes.
    Overdraw { hp_mul: f32, affixes: u8 },
    /// A dead monster leaves a hurting patch.
    DeathPatch {
        on: PatchOn,
        r: f32,
        life_s: f32,
        mult: f32,
        element: Element,
    },
    /// When an elite dies, elites within `r` gain attack and speed.
    Grudge {
        r: f32,
        atk_mul: f32,
        speed_mul: f32,
    },
    /// Every `every_s`, `count` spots open around each player and burst `warn_s` later.
    FloorBursts {
        every_s: f32,
        warn_s: f32,
        count: u8,
        r: f32,
        mult: f32,
        element: Element,
    },
    /// Players are healed this much less (0.4: 40 % less).
    Erasure { heal_cut: f32 },
}

/// One dungeon key affix (§14.2).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyAffixDef {
    #[serde(rename = "id")]
    pub key: String,
    /// Extra magic find in the keyed dungeon; the affixes of a key add up.
    pub loot_bonus: f32,
    pub effect: KeyEffect,
}

/// How a boss is met (§14.4).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum BossRule {
    /// A scheduled event's boss: contribution loot once a day, HP that grows with the players
    /// around it.
    World {
        event: EventId,
        /// The share of its max HP a player must deal to get loot (0.01: 1 %).
        contribution: f32,
        /// Extra HP per qualifying player after the first, as a share of its own HP.
        hp_per_player: f32,
        /// Players beyond this add no HP.
        max_players: u8,
        /// The warning goes out this many minutes before a scheduled start.
        warn_min: u16,
        /// Players count from `level − level_below` to `level + level_above` of the boss;
        /// from tier III there is no upper bound.
        level_below: u8,
        level_above: u8,
    },
    /// A boss summoned with materials into its own instance (§5.2).
    Lair {
        /// The lowest world tier it can be summoned from.
        tier_min: u8,
        material: MaterialId,
        count: u16,
        /// The chance that a kill drops one extra unique item per eligible player.
        unique_chance: f32,
        /// The dungeon theme of the lair (0 crypt, 1 cave).
        theme: u8,
    },
}

/// One world or lair boss (`content/bosses.json`).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossDef {
    #[serde(rename = "id")]
    pub key: String,
    pub monster: MonsterId,
    /// The level it is met at (before a tier's level floor). A lair needs this character level.
    pub level: u8,
    pub rule: BossRule,
}
