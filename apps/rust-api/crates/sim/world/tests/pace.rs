//! The grind's pace (`docs/specs/mmo.md` §13.1, `docs/story/quests/grind.md` §1): how long a level
//! takes at the training spots of `content/spots.json`, per level band.
//!
//! The kill xp is the sim's: the spawner's reward (`xp_scale.json` applied) and `xp_factor`. How
//! fast a hero kills is a model, not a simulated fight: a solo hero of the monster's level, with
//! gear that keeps up, gets through [`BASE_HP_PER_MIN`] of the monsters' unscaled `hp` a minute,
//! walking between packs included. No rested xp, party, night or xp gear. A change to the xp
//! curve, a monster's `xp` or `hp`, a spot's pack, the day-time elite and champion chances of
//! `spot_rules.json` or `xp_scale.json` moves the numbers here.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::OnceLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::MonsterId;
use rb_sim_content::world::SpotDef;
use rb_sim_content::{Content, ContentDb};
use rb_sim_world::rpg::stats::xp_factor;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneConfig, ZoneWorld};

/// About 12 kills a minute of an average (45 hp) monster.
const BASE_HP_PER_MIN: f64 = 540.0;

/// `(first level, last level, minutes a level)`: `grind.md` §1, "kills in an hour at a spot" of
/// 6, 1.5, 0.6, 0.6 and 0.5 levels. Levels 1–4 ramp up to the first band.
const BANDS: [(u8, u8, f64); 5] = [
    (5, 19, 10.0),
    (20, 44, 40.0),
    (45, 69, 100.0),
    (70, 84, 100.0),
    (85, 98, 120.0),
];

/// A band's median spot may miss the target by this much.
const BAND_TOLERANCE: f64 = 0.15;
/// One spot may miss it by this much: packs differ in xp for their hp.
const SPOT_TOLERANCE: f64 = 0.30;

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path)
                .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
            Content::decode(&bytes).expect("valid content.bin")
        })
        .db
}

/// The kill xp the spawner gives each `(monster, rank, level)`, read from spawned monsters.
struct Rewards {
    terrain: ZoneTerrain,
    world: ZoneWorld,
    seen: BTreeMap<(u16, bool, u8), u32>,
}

impl Rewards {
    fn new() -> Self {
        let terrain =
            ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -32, -32, 64, 64);
        let world = ZoneWorld::new(ZoneConfig::dungeon(1), db(), terrain.clone()).unwrap();
        Self {
            terrain,
            world,
            seen: BTreeMap::new(),
        }
    }

    fn xp(&mut self, monster: MonsterId, rank: MonsterRank, level: u8) -> u32 {
        let key = (monster.0, rank == MonsterRank::Elite, level);
        if let Some(&xp) = self.seen.get(&key) {
            return xp;
        }
        let spawned = self.world.spawn_monster(monster, rank, level, 0.0, 0.0);
        let r = spawned.unwrap_or_else(|| {
            // The pool is full: start over in an empty zone.
            self.world =
                ZoneWorld::new(ZoneConfig::dungeon(1), db(), self.terrain.clone()).unwrap();
            self.world
                .spawn_monster(monster, rank, level, 0.0, 0.0)
                .unwrap()
        });
        let xp = self.world.monsters().info[usize::from(r.slot)].xp;
        self.seen.insert(key, xp);
        xp
    }
}

/// `(kills a minute, minutes a level)` of a hero of `level` killing the packs of `spot`.
fn pace(rewards: &mut Rewards, spot: &SpotDef, level: u8) -> (f64, f64) {
    let (mut weight, mut hp, mut xp) = (0.0, 0.0, 0.0);
    // The share of a spot's monsters that `spot_rules.json` promotes to elites by day. A
    // champion's followers also take the leader's kind, which keeps the expected mix.
    let rules = db().spot_rules;
    let size = f64::from(spot.pack_size[0] + spot.pack_size[1]) / 2.0;
    let promoted = if level >= rules.elite_min_level {
        (f64::from(rules.elite_chance)
            + f64::from(rules.champion_chance) * f64::from(rules.champion_size))
            / size
    } else {
        0.0
    };
    for m in &spot.pack {
        let def = db().monsters.get(m.monster.index()).unwrap();
        let shares = if m.rank == MonsterRank::Normal {
            [(m.rank, 1.0 - promoted), (MonsterRank::Elite, promoted)]
        } else {
            [(m.rank, 1.0), (m.rank, 0.0)]
        };
        for (rank, share) in shares {
            let rank_hp = db()
                .monster_rules
                .ranks
                .iter()
                .find(|r| r.rank == rank)
                .map_or(1.0, |r| f64::from(r.hp));
            let reward = rewards.xp(m.monster, rank, level);
            // As `grant_kill` rounds it.
            let gained = (reward as f32 * xp_factor(level, level)).round().max(1.0);
            let w = f64::from(m.weight) * share;
            weight += w;
            hp += w * f64::from(def.hp) * rank_hp;
            xp += w * f64::from(gained);
        }
    }
    let kills = BASE_HP_PER_MIN / (hp / weight);
    let need = f64::from(db().progression.xp_to_next(level));
    (kills, need / (kills * xp / weight))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Every day-time spot paces its levels near the band's target, and refills fast enough that one
/// hero never waits for it.
#[test]
fn a_level_takes_its_bands_time_at_a_spot() {
    let mut rewards = Rewards::new();
    for (first, last, target) in BANDS {
        let mut all = Vec::new();
        for level in first..=last {
            let mut here = 0;
            for spot in db().spots.rows() {
                if spot.night || !(spot.level[0]..=spot.level[1]).contains(&level) {
                    continue;
                }
                let (kills, minutes) = pace(&mut rewards, spot, level);
                assert!(
                    (minutes / target - 1.0).abs() <= SPOT_TOLERANCE,
                    "{} at level {level}: {minutes:.1} min a level, the target is {target}",
                    spot.key
                );
                let size = f64::from(spot.pack_size[0] + spot.pack_size[1]) / 2.0;
                let supply = f64::from(spot.packs) * size * 60.0 / f64::from(spot.respawn_s);
                assert!(
                    supply >= kills,
                    "{}: refills {supply:.1} monsters a minute, a hero kills {kills:.1}",
                    spot.key
                );
                all.push(minutes);
                here += 1;
            }
            assert!(here > 0, "no day-time spot for level {level}");
        }
        let mid = median(all.clone());
        let (lo, hi) = all
            .iter()
            .fold((f64::MAX, 0.0_f64), |(lo, hi), &m| (lo.min(m), hi.max(m)));
        println!(
            "levels {first}-{last}: target {target} min a level; spots {lo:.1}..{hi:.1}, median {mid:.1}"
        );
        assert!(
            (mid / target - 1.0).abs() <= BAND_TOLERANCE,
            "levels {first}-{last}: median {mid:.1} min a level, the target is {target}"
        );
    }
}

/// The first levels are quicker than the first band.
#[test]
fn the_first_levels_fly() {
    let mut rewards = Rewards::new();
    for level in 1..5 {
        let times: Vec<f64> = db()
            .spots
            .rows()
            .iter()
            .filter(|s| !s.night && (s.level[0]..=s.level[1]).contains(&level))
            .map(|s| pace(&mut rewards, s, level).1)
            .collect();
        let mid = median(times);
        println!("level {level}: median {mid:.1} min");
        assert!(mid <= 10.0, "level {level} takes {mid:.1} min");
    }
}
