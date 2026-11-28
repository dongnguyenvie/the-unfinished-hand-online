//! Dungeon keys (`docs/specs/mmo.md` §14.2): from world tier III elites and bosses give keys to
//! each avatar that earns the kill, and a keyed dungeon runs its key's affixes (`keys.json`).
//! The lair summoning material drops by the same rolls.

use rb_sim_content::ContentDb;
use rb_sim_content::common::{Element, MonsterRank};
use rb_sim_content::endgame::{KEY_AFFIX_MAX, KEY_AFFIX_ROWS, KeyAffixDef, KeyEffect, PatchOn};
use rb_sim_math::{TAU, cos, len2, sin};

use crate::rpg::rng_chance;
use crate::zone::state::NONE;
use crate::zone::systems::loot::{self, DropPayload};
use crate::zone::systems::quests::{self, quest_code};
use crate::zone::systems::{avatar_fair, specials, zones};
use crate::zone::world::ZoneWorld;

use super::{NO_KEY, arm_key};

/// Dungeon themes a key can open (0 crypt, 1 cave).
const THEMES: u32 = 2;
/// A burst spot opens at most this far from its avatar.
const BURST_SCATTER: f32 = 3.5;

/// The running timers of the instance's floor bursts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct AffixState {
    /// Seconds since the last burst of each affix row.
    burst_t: [f32; KEY_AFFIX_ROWS],
}

impl AffixState {
    pub(super) const fn new() -> Self {
        Self {
            burst_t: [0.0; KEY_AFFIX_ROWS],
        }
    }
}

/// The affix rows of `mask`.
pub(crate) fn rows(
    db: &'static ContentDb,
    mask: u16,
) -> impl Iterator<Item = (usize, &'static KeyAffixDef)> {
    db.key_affixes
        .rows()
        .iter()
        .enumerate()
        .take(KEY_AFFIX_ROWS)
        .filter(move |(i, _)| mask & (1 << i) != 0)
}

/// The extra magic find of a keyed dungeon, as a factor.
pub(crate) fn loot_mul(w: &ZoneWorld) -> f32 {
    1.0 + rows(w.db, w.cfg.key_affixes)
        .map(|(_, a)| a.loot_bonus)
        .sum::<f32>()
}

pub(super) fn heal_mul(db: &'static ContentDb, mask: u16) -> f32 {
    rows(db, mask).fold(1.0, |m, (_, a)| match a.effect {
        KeyEffect::Erasure { heal_cut } => m * (1.0 - heal_cut),
        _ => m,
    })
}

/// What the key does to a spawned monster: its HP factor and the extra elite affixes.
pub(crate) fn spawn_mods(w: &ZoneWorld, rank: MonsterRank) -> (f32, u8) {
    rows(w.db, w.cfg.key_affixes).fold((1.0, 0), |(hp, n), (_, a)| match a.effect {
        KeyEffect::Overdraw { hp_mul, affixes } => (
            hp * hp_mul,
            n + if rank == MonsterRank::Normal {
                0
            } else {
                affixes
            },
        ),
        _ => (hp, n),
    })
}

/// The key affixes that act on a death: patches, and the grudge elites hold.
pub(crate) fn on_slay(w: &mut ZoneWorld, m: usize) {
    if w.cfg.key_affixes == 0 {
        return;
    }
    let db = w.db;
    let elite = w.monsters.info[m].elite();
    for (_, affix) in rows(db, w.cfg.key_affixes) {
        match affix.effect {
            KeyEffect::DeathPatch {
                on,
                r,
                life_s,
                mult,
                element,
            } if on == PatchOn::Any || elite => {
                specials::patch(w, m, r, life_s, mult, element);
            }
            KeyEffect::Grudge {
                r,
                atk_mul,
                speed_mul,
            } if elite => grudge(w, m, r, atk_mul, speed_mul),
            _ => {}
        }
    }
}

/// Elites near the dead one grow angry, each once.
fn grudge(w: &mut ZoneWorld, dead: usize, r: f32, atk_mul: f32, speed_mul: f32) {
    let p = w.monsters.pos[dead];
    for m in 0..w.monsters.used.len() {
        if m == dead
            || !w.monsters.used[m]
            || w.monsters.life[m].dead
            || !w.monsters.info[m].elite()
            || w.monsters.ai[m].grudge
        {
            continue;
        }
        let q = w.monsters.pos[m];
        if len2(q.x - p.x, q.z - p.z) > r * r {
            continue;
        }
        w.monsters.ai[m].grudge = true;
        w.monsters.info[m].atk *= atk_mul;
        w.monsters.info[m].speed_mul *= speed_mul;
    }
}

/// Floor bursts: spots open around every avatar and burst after their warning.
pub(super) fn run(w: &mut ZoneWorld) {
    if w.cfg.key_affixes == 0 || w.avatars.count == 0 {
        return;
    }
    let db = w.db;
    for (i, affix) in rows(db, w.cfg.key_affixes) {
        let KeyEffect::FloorBursts {
            every_s,
            warn_s,
            count,
            r,
            mult,
            element,
        } = affix.effect
        else {
            continue;
        };
        w.endgame.affix.burst_t[i] += w.dt;
        if w.endgame.affix.burst_t[i] < every_s {
            continue;
        }
        w.endgame.affix.burst_t[i] -= every_s;
        burst(w, count, r, warn_s, mult, element);
    }
}

fn burst(w: &mut ZoneWorld, count: u8, r: f32, warn_s: f32, mult: f32, element: Element) {
    // The floor hits like a trash monster of the dungeon at the tier's level.
    let Some((atk, level)) = super::bosses::floor_striker(w) else {
        return;
    };
    for a in 0..w.avatars.used.len() {
        if !avatar_fair(w, a) {
            continue;
        }
        let (x, z) = (w.avatars.mv[a].x, w.avatars.mv[a].z);
        for _ in 0..count {
            let ang = w.rng_spawn.next_f32() * TAU;
            let d = w.rng_spawn.next_f32() * BURST_SCATTER;
            let (bx, bz) = (x + cos(ang) * d, z + sin(ang) * d);
            specials::floor_burst(w, bx, bz, r, warn_s, mult, element, atk, level);
        }
    }
}

/// Holds the key of ring slot `slot` ready for the next door ([`NO_KEY`] puts it away).
pub(super) fn arm(w: &mut ZoneWorld, a: usize, slot: u8) {
    if slot == NO_KEY {
        arm_key(w, a, NO_KEY);
        return;
    }
    let tier = w.cfg.world_tier;
    if tier < 3 || w.quests.logs[a].keys.get(usize::from(slot)).is_none() {
        zones::refuse(w, a, zones::refused::BAD_KEY, u32::from(slot));
        return;
    }
    arm_key(w, a, slot);
}

/// At a door of dungeon `theme`: spends the armed key when it opens that theme, and gives its
/// affixes (0: the door opens without a key).
pub(crate) fn take_for_door(w: &mut ZoneWorld, a: usize, theme: u8) -> u16 {
    let slot = usize::from(super::armed_key(w, a));
    if w.cfg.world_tier < 3 {
        return 0;
    }
    let fits = w.quests.logs[a]
        .keys
        .get(slot)
        .is_some_and(|k| k.theme == theme);
    if !fits {
        return 0;
    }
    let log = &mut w.quests.logs[a];
    let Some(key) = log.keys.spend(slot) else {
        return 0;
    };
    log.version = log.version.wrapping_add(1);
    arm_key(w, a, NO_KEY);
    key.affixes
}

/// One to three distinct affixes of the table, as a mask.
fn roll_mask(w: &mut ZoneWorld) -> u16 {
    let rows = w.db.key_affixes.len().min(KEY_AFFIX_ROWS) as u32;
    if rows == 0 {
        return 0;
    }
    let n = (1 + w.rng_loot.below(KEY_AFFIX_MAX as u32)).min(rows);
    let mut mask = 0_u16;
    while mask.count_ones() < n {
        mask |= 1 << w.rng_loot.below(rows);
    }
    mask
}

/// The tier's own drops of a kill by avatar `b` (§14.2): a key, and a scrap on the ground.
pub(crate) fn tier_drops(w: &mut ZoneWorld, b: usize, rank: MonsterRank, x: f32, z: f32) {
    let Some(tier) = w.endgame.tier else {
        return;
    };
    let (key, scrap) = match rank {
        MonsterRank::Elite => (tier.drops.key_elite, tier.drops.scrap_elite),
        MonsterRank::Boss => (tier.drops.key_boss, tier.drops.scrap_boss),
        MonsterRank::Normal => return,
    };
    if key > 0.0 && rng_chance(&mut w.rng_loot, key) {
        let theme = w.rng_loot.below(THEMES) as u8;
        let mask = roll_mask(w);
        if mask != 0 && w.quests.logs[b].keys.add(theme, mask).is_some() {
            let log = &mut w.quests.logs[b];
            log.version = log.version.wrapping_add(1);
            quests::note(
                w,
                b as u16,
                quest_code::KEY,
                NONE,
                u16::from(theme),
                u32::from(mask),
            );
        }
    }
    if scrap > 0.0
        && rng_chance(&mut w.rng_loot, scrap)
        && let Some(id) = w.endgame.scrap
    {
        loot::scatter_one(w, DropPayload::Material { id, count: 1 }, b as u16, x, z);
    }
}

pub(super) fn hash_state(h: &mut crate::StateHasher, w: &ZoneWorld) {
    if w.cfg.key_affixes == 0 {
        return;
    }
    h.u32(u32::from(w.cfg.key_affixes));
    for t in w.endgame.affix.burst_t {
        h.f32(t);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use rb_sim_content::Content;
    use rb_sim_content::common::MonsterRank;
    use rb_sim_content::ids::ClassId;
    use rb_sim_rng::Pcg32;

    use super::tier_drops;
    use crate::rpg::build::CharacterSheet;
    use crate::zone::terrain::{DungeonTheme, ZoneTerrain};
    use crate::zone::world::{ZoneConfig, ZoneWorld};

    /// Kills of each rank rolled per tier.
    const KILLS: u32 = 4000;

    /// §14.1, §14.2: `(keys, scraps)` an avatar gets from [`KILLS`] kills of `rank`.
    fn drops(content: &'static Content, tier: u8, rank: MonsterRank) -> (u32, u32) {
        let cfg = ZoneConfig {
            world_tier: tier,
            ..ZoneConfig::dungeon(9)
        };
        let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
        let mut w = ZoneWorld::new(cfg, &content.db, terrain).unwrap();
        let class = ClassId(0);
        let mut uid = 1;
        let s = CharacterSheet::new_starter(&content.db, class, &mut Pcg32::new(1, 1), &mut uid);
        let a = usize::from(w.join_avatar(&s, 0.0, 0.0).unwrap());
        let (mut keys, mut scraps) = (0, 0);
        for _ in 0..KILLS {
            tier_drops(&mut w, a, rank, 0.0, 0.0);
            let ring = &mut w.quests.logs[a].keys;
            keys += ring.slots.iter().map(|k| u32::from(k.count)).sum::<u32>();
            *ring = crate::zone::systems::quests::KeyRing::EMPTY;
            scraps += w.drops.list.len() as u32;
            w.drops.list.clear();
        }
        (keys, scraps)
    }

    /// `got` of [`KILLS`] is within a quarter of the chance `p`.
    fn about(got: u32, p: f32) -> bool {
        let want = p * KILLS as f32;
        (got as f32 - want).abs() <= want * 0.25
    }

    #[test]
    fn keys_and_scraps_drop_from_tier_three_and_more_on_four() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path).unwrap();
        let content: &'static Content = Box::leak(Box::new(Content::decode(&bytes).unwrap()));
        for tier in [1, 2] {
            assert_eq!(drops(content, tier, MonsterRank::Elite), (0, 0));
            assert_eq!(drops(content, tier, MonsterRank::Boss), (0, 0));
        }
        for tier in [3, 4] {
            assert_eq!(drops(content, tier, MonsterRank::Normal), (0, 0));
            let row = &content.db.world_tiers.rows()[usize::from(tier) - 1].drops;
            for (rank, key, scrap) in [
                (MonsterRank::Elite, row.key_elite, row.scrap_elite),
                (MonsterRank::Boss, row.key_boss, row.scrap_boss),
            ] {
                let got = drops(content, tier, rank);
                assert!(about(got.0, key), "tier {tier} keys {} for {key}", got.0);
                assert!(
                    about(got.1, scrap),
                    "tier {tier} scraps {} for {scrap}",
                    got.1
                );
            }
        }
        let rows = content.db.world_tiers.rows();
        assert!(rows[3].drops.key_elite > rows[2].drops.key_elite);
        assert!(rows[3].drops.scrap_boss > rows[2].drops.scrap_boss);
    }
}
