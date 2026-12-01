//! Endgame content (mmo.md §14): the four world tiers (`content/tiers.json`), the affixes of
//! dungeon keys (`content/keys.json`), the world and lair bosses (`content/bosses.json`) and the
//! rules of rifts (`content/rifts.json`).
//! A boss's phases are data of its monster row ([`crate::items::BossPhaseDef`]).
//!
//! Text: `world_tier.<id>.name` / `.desc`, `key_affix.<id>.name` / `.desc`, `boss.<id>.name`,
//! and `boss.<id>.warn` for a world boss. (`tier.<n>.name` names the item tiers.)
//!
//! A tier's loot and XP rules are not here: item quality, rarity weights, greater affixes and
//! the XP multiplier come with the tier number (`rb_sim_world::rpg::items::WorldTier`).

use serde::{Deserialize, Serialize};

use crate::common::{Element, Rarity, closed};
use crate::ids::{CounterId, EventId, FlagId, ItemBaseId, MaterialId, MonsterId, TitleId};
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
    /// Its own mount (mmo.md §13.3): a `special` mount base, rolled at
    /// `item_rules.mount.own_chance` for each avatar that earns its loot.
    #[serde(default)]
    pub mount: Option<ItemBaseId>,
}

/// The highest keystone level (§14.3).
pub const MAX_RIFT_LEVEL: u8 = 150;

/// The most keystone levels one run in time gives.
pub const MAX_RIFT_GAIN: u8 = 5;

/// One step of the keystone gain: a run that ends with at least `left_s` seconds to spare gives
/// `levels` keystone levels. The best step that fits counts.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiftGain {
    pub left_s: u16,
    pub levels: u8,
}

/// What a finished rift pays each player in it (§14.3). A run over time pays half.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiftRewards {
    /// Gold: `gold + gold_per_level · rift level`.
    pub gold: u32,
    pub gold_per_level: u32,
    /// New gems (of the lowest grade).
    pub gems: u8,
    /// Tries to raise one owned gem by a grade, each with `upgrade_chance`. In time only.
    pub gem_upgrades: u8,
    pub upgrade_chance: f32,
    /// The chance of one legendary item: `legendary_chance + legendary_per_level · level`.
    pub legendary_chance: f32,
    pub legendary_per_level: f32,
}

/// The rules of rifts (`content/rifts.json`, §14.3). One block, not rows.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiftRules {
    /// The world tier a character must have unlocked to open a rift.
    pub unlock_tier: u8,
    /// The world tier every rift runs on, so a ladder compares like with like.
    pub tier: u8,
    pub time_limit_s: u16,
    /// The instance closes this long after the run began, whatever its state.
    pub max_s: u16,
    /// …and this long after the guardian died.
    pub close_s: u16,
    /// A keystone rift's monster HP and attack are multiplied by this once per level.
    pub level_factor: f32,
    /// Monsters in each hall, and the chance that one is an elite.
    pub hall_pack: u8,
    pub elite_chance: f32,
    /// Progress an elite gives; a normal monster gives 1.
    pub elite_points: u8,
    /// The share of the halls' progress that fills the bar (so a few can be left alive).
    pub need_share: f32,
    /// Ascending by `left_s`; the first row has `left_s` 0.
    pub gain: Vec<RiftGain>,
    /// The material that opens a normal rift.
    pub key_material: Option<MaterialId>,
    /// The chance that an elite or a boss slain on `unlock_tier` or above drops one.
    pub key_elite: f32,
    pub key_boss: f32,
    pub rewards: RiftRewards,
    /// Ascending keystone levels: a keystone rift of at least the n-th one runs n key affixes
    /// (`keys.json` rows, at most [`KEY_AFFIX_MAX`]; P26).
    pub affix_levels: Vec<u8>,
    /// The weekly rift (#198): one seed, theme and affix set a week for everyone.
    pub weekly: WeeklyRift,
}

/// The weekly rift (`rifts.json` `weekly`, #198). Its seed, theme and key affixes follow from
/// the week (Monday 00:00 UTC) alone, so every character meets the same rift that week; the
/// level is fixed. Opening it is free; the first clear of a week, in time or not, pays the chest.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeeklyRift {
    /// The fixed rift level everyone runs (monster HP and attack × `level_factor^level`).
    pub level: u8,
    /// Key affixes it runs (at most [`KEY_AFFIX_MAX`]).
    pub affixes: u8,
    /// The chest of the week's first clear: gold and first-grade gems.
    pub gold: u32,
    pub gems: u8,
    /// A character counter with a weekly reset and `max` 1: the chest was paid this week.
    pub counter: Option<CounterId>,
    /// The top `top` of the week's ladder (all classes) get `title` by mail when it ends.
    pub top: u16,
    pub title: Option<TitleId>,
}

impl RiftRules {
    /// How many key affixes a keystone rift of `level` runs (a normal rift, level 0, none).
    pub fn affix_count(&self, level: u8) -> usize {
        if level == 0 {
            return 0;
        }
        self.affix_levels
            .iter()
            .filter(|&&l| level >= l)
            .count()
            .min(KEY_AFFIX_MAX)
    }
}

/// At most this many nemeses per character (`nemesis.json` `max_active` is 1 to this).
pub const NEMESIS_MAX: usize = 3;

/// The rules of nemeses (`content/nemesis.json`, mmo.md §14.10): an elite that kills a player
/// in the open world comes back for them, stronger and named. One block, not rows.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NemesisRules {
    /// Levels a nemesis gains over the elite that made it, and again each time it kills its
    /// owner once more.
    pub levels: u8,
    /// Elite affixes it rolls on top of the ones it had.
    pub extra_affixes: u8,
    /// Nemeses a character can have at once (1..=[`NEMESIS_MAX`]); a new one replaces the oldest.
    pub max_active: u8,
    /// A nemesis gives up after this many days.
    pub days: u16,
    /// Seconds before it hunts its owner again after it was despawned or escaped.
    pub respawn_s: u16,
    /// It appears this far from its owner (world units), out of sight, and walks in.
    pub near: f32,
    pub far: f32,
    /// Name parts: text keys `nemesis.first.<n>` and `nemesis.second.<n>`.
    pub names_first: u16,
    pub names_second: u16,
    /// Counted for each nemesis its owner slays (a character counter), and the title it gives
    /// at `title_at`.
    pub counter: Option<CounterId>,
    pub title: Option<TitleId>,
    pub title_at: u32,
    /// The rarity of the item a slain nemesis drops for its owner, and the chance it is
    /// legendary instead.
    pub reward_rarity: Rarity,
    pub legendary_chance: f32,
    pub gold: u32,
}

impl Default for NemesisRules {
    /// No nemeses (`max_active` 0): what a missing or broken file loads as.
    fn default() -> Self {
        Self {
            levels: 0,
            extra_affixes: 0,
            max_active: 0,
            days: 0,
            respawn_s: 0,
            near: 0.0,
            far: 0.0,
            names_first: 0,
            names_second: 0,
            counter: None,
            title: None,
            title_at: 0,
            reward_rarity: Rarity::Rare,
            legendary_chance: 0.0,
            gold: 0,
        }
    }
}

/// The key affix bits of a keystone rift: `count` distinct rows among the first `rows` (at most
/// [`KEY_AFFIX_ROWS`]), picked by `seed`, so a rebuilt room runs the same ones.
pub fn rift_affix_mask(count: usize, rows: usize, seed: u64) -> u16 {
    let rows = rows.min(KEY_AFFIX_ROWS);
    let mut mask = 0_u16;
    let mut state = seed;
    for left in (rows.saturating_sub(count.min(rows))..rows).rev() {
        // splitmix64: one draw per pick.
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        // The n-th row still free, n below `left + 1`.
        let mut n = (z % (left as u64 + 1)) as usize;
        for i in 0..rows {
            if mask & (1 << i) == 0 {
                if n == 0 {
                    mask |= 1 << i;
                    break;
                }
                n -= 1;
            }
        }
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keystone_rift_runs_affixes_by_its_level() {
        let rules = RiftRules {
            affix_levels: vec![5, 10, 20],
            ..RiftRules::default()
        };
        let counts: Vec<usize> = [0, 1, 4, 5, 9, 10, 19, 20, 150]
            .into_iter()
            .map(|l| rules.affix_count(l))
            .collect();
        assert_eq!(counts, [0, 0, 0, 1, 1, 2, 2, 3, 3]);
    }

    #[test]
    fn the_rift_affixes_are_distinct_rows_fixed_by_the_seed() {
        for seed in 0..500_u64 {
            for (count, rows) in [(0, 6), (1, 6), (2, 6), (3, 6), (3, 3), (3, 2), (2, 40)] {
                let mask = rift_affix_mask(count, rows, seed);
                assert_eq!(
                    mask.count_ones() as usize,
                    count.min(rows).min(KEY_AFFIX_ROWS)
                );
                assert_eq!(
                    u32::from(mask) >> rows.min(KEY_AFFIX_ROWS),
                    0,
                    "only the first rows"
                );
                assert_eq!(mask, rift_affix_mask(count, rows, seed));
            }
        }
        // Different keys pick different affixes.
        let picks: std::collections::BTreeSet<u16> =
            (0..64).map(|s| rift_affix_mask(2, 6, s)).collect();
        assert!(picks.len() > 5);
    }
}
