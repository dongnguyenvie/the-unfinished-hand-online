// Ported from Brushwild (MIT) src/game/rules/loot.ts — see THIRD_PARTY_NOTICES.md
//! Personal loot rolls (`mmo.md` M9, §13.4): gold, items, materials, and potion charges.

use core::ops::Deref;

use rb_sim_content::ContentDb;
use rb_sim_content::common::{Difficulty, Rarity};
use rb_sim_content::ids::{ClassId, MaterialId, MonsterId, ZoneId};
use rb_sim_rng::Pcg32;

pub use crate::rpg::items::DropRank;
use crate::rpg::items::{
    DropSource, ItemInstance, RarityOdds, RollOptions, WorldTier, generate_item, roll_rarity,
};
use crate::rpg::{rng_chance, rng_int_u32};

/// Nighttime gold bonus multiplier (`+60%` at full night, `loot.ts` `NIGHT_BONUS.gold`).
pub const NIGHT_GOLD_BONUS: f32 = 0.6;

/// Nighttime XP bonus multiplier (`+30%` at full night, `loot.ts` `NIGHT_BONUS.xp`).
pub const NIGHT_XP_BONUS: f32 = 0.3;

/// Probability that a dropped item passes the killer's class (`loot.ts`: `0.85`).
pub const SMART_LOOT_CHANCE: f32 = 0.85;

/// Maximum entries produced by a single [`roll_drops`] call.
pub const MAX_DROPS: usize = 16;

/// Context for [`roll_drops`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DropContext {
    pub rank: DropRank,
    pub level: u16,
    pub class_id: ClassId,
    pub magic_find: f32,
    pub gold_find: f32,
    pub difficulty: Difficulty,
    pub tier: WorldTier,
    pub night: f32,
    pub monster: Option<MonsterId>,
    /// The content zone, for regional items.
    pub zone: Option<ZoneId>,
}

/// One dropped reward (`loot.ts` `LootPayload`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LootPayload {
    Gold(u32),
    Item(ItemInstance),
    Material { id: MaterialId, count: u16 },
    Potion(u8),
}

/// Fixed-capacity list of [`LootPayload`]s returned by [`roll_drops`] (zero heap allocation).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DropList {
    items: [LootPayload; MAX_DROPS],
    len: u8,
}

impl DropList {
    #[inline]
    const fn new() -> Self {
        Self {
            items: [LootPayload::Potion(0); MAX_DROPS],
            len: 0,
        }
    }

    #[inline]
    fn push(&mut self, payload: LootPayload) {
        let idx = self.len as usize;
        if idx < MAX_DROPS {
            self.items[idx] = payload;
            self.len += 1;
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[LootPayload] {
        &self.items[..self.len as usize]
    }
}

impl Deref for DropList {
    type Target = [LootPayload];

    #[inline]
    fn deref(&self) -> &[LootPayload] {
        self.as_slice()
    }
}

#[inline]
const fn gold_mul(rank: DropRank) -> f32 {
    match rank {
        DropRank::Normal => 1.0,
        DropRank::Elite => 4.0,
        DropRank::Boss => 12.0,
        DropRank::Chest => 6.0,
    }
}

/// Chance that a boss's first item is Unique; otherwise it is Legendary.
pub const BOSS_UNIQUE_CHANCE: f32 = 0.15;

/// Items one kill or chest drops: `(sure, chance of one more)` at magic find `mf`.
#[inline]
pub fn item_drops(rank: DropRank, mf: f32) -> (u8, f32) {
    match rank {
        DropRank::Normal => (0, 0.1 * (0.7 + 0.3 * mf)),
        DropRank::Elite => (1, 0.5),
        DropRank::Boss => (3, 0.5),
        DropRank::Chest => (2, 0.35),
    }
}

/// Chests and bosses never drop a Common item: it becomes Magic.
#[inline]
pub fn rarity_floor(rank: DropRank, rarity: Rarity) -> Rarity {
    if matches!(rank, DropRank::Chest | DropRank::Boss) && rarity == Rarity::Common {
        Rarity::Magic
    } else {
        rarity
    }
}

/// Rolls gold, items, materials, and potion drops for one eligible player (`rollDrops` in `loot.ts`).
pub fn roll_drops(
    db: &ContentDb,
    rng: &mut Pcg32,
    next_uid: &mut u64,
    ctx: &DropContext,
) -> DropList {
    let mut out = DropList::new();
    let diff_find = db
        .monster_rules
        .difficulties
        .iter()
        .find(|d| d.difficulty == ctx.difficulty)
        .map_or(1.0, |d| d.find);
    let mf = ctx.magic_find * diff_find;
    let monster_def = ctx.monster.and_then(|m| db.monsters.get(m.index()));

    let range = monster_def.map_or([6, 12], |m| m.gold);
    let gold = (rng_int_u32(rng, range[0], range[1]) as f32)
        * (1.0 + f32::from(ctx.level.saturating_sub(1)) * 0.3)
        * gold_mul(ctx.rank)
        * ctx.gold_find
        * (1.0 + NIGHT_GOLD_BONUS * ctx.night);
    if gold >= 1.0 {
        out.push(LootPayload::Gold(gold.round() as u32));
    }

    let (sure, extra) = item_drops(ctx.rank, mf);
    let items = sure + u8::from(rng_chance(rng, extra));

    for i in 0..items {
        let mut rarity = roll_rarity(
            rng,
            &RarityOdds {
                magic_find: mf,
                rank: ctx.rank,
                ilvl: ctx.level,
                tier: ctx.tier,
            },
        );
        if ctx.rank == DropRank::Boss && i == 0 {
            rarity = if rng_chance(rng, BOSS_UNIQUE_CHANCE) {
                Rarity::Unique
            } else {
                Rarity::Legendary
            };
        }
        rarity = rarity_floor(ctx.rank, rarity);
        let item_class = if rng_chance(rng, SMART_LOOT_CHANCE) {
            Some(ctx.class_id)
        } else {
            None
        };
        let uid = *next_uid;
        *next_uid = next_uid.wrapping_add(1);
        let item = generate_item(
            db,
            rng,
            uid,
            &RollOptions {
                ilvl: ctx.level,
                rarity: Some(rarity),
                base: None,
                class_id: item_class,
                unique: None,
                tier: ctx.tier,
                quality: None,
                source: DropSource {
                    zone: ctx.zone,
                    monster: ctx.monster,
                },
            },
        );
        out.push(LootPayload::Item(item));
    }

    if let Some(m_def) = monster_def {
        for mat in &m_def.mats {
            let mul = if ctx.rank == DropRank::Normal {
                1.0
            } else {
                2.5
            };
            if rng_chance(rng, (mat.chance * mul).min(1.0)) {
                let count =
                    rng_int_u32(rng, u32::from(mat.count[0]), u32::from(mat.count[1])) as u16;
                out.push(LootPayload::Material {
                    id: mat.material,
                    count,
                });
            }
        }
    }

    let tonic = match ctx.rank {
        DropRank::Boss => 1.0,
        DropRank::Elite | DropRank::Chest => 0.5,
        DropRank::Normal => monster_def.map_or(0.05, |m| m.potion),
    };
    if rng_chance(rng, tonic) {
        out.push(LootPayload::Potion(1));
    }

    out
}
