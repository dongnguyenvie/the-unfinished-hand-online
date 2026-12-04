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
use rb_sim_content::quests::{QuestDef, Repeat, Reward};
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

/// The share of a level `rewards` pays at `level`, before the band multiplier. A flat amount
/// counts as its share of the level; `count` is the value of a `per_counter` counter.
fn share(rewards: &[Reward], level: u8, count: u16) -> f64 {
    let need = f64::from(db().progression.xp_to_next(level));
    let one = |r: &Reward| match r {
        Reward::Xp(n) => f64::from(*n) / need,
        Reward::XpPct(p) => f64::from(*p),
        Reward::PerCounter { pct, reward, .. } => {
            share(std::slice::from_ref(reward), level, 0)
                * (1.0 + f64::from(*pct) / 100.0 * f64::from(count))
        }
        _ => 0.0,
    };
    rewards.iter().map(one).sum()
}

fn quest(key: &str) -> &'static QuestDef {
    let i = db().quests.find(key).unwrap_or_else(|| panic!("no {key}"));
    db().quests.get(i).unwrap()
}

/// Repeatable xp a day, in levels, of a character of `level` who does everything a long day
/// offers: the board's paid bounties (one of each template), both daily pools, the house study,
/// the Life Room sitting, all ten errands, three events at their best tier and a seventh of the
/// weeklies. The raids (The Gutter, the Cellar raid) and world bosses are left out.
fn day(level: u8) -> (f64, f64, f64, f64) {
    let d = db();
    let q = |key: &str| {
        let def = quest(key);
        assert_ne!(def.repeat, Repeat::Once, "{key}");
        if def.level > level && level >= 15 {
            return 0.0;
        }
        share(&def.rewards, level, 0)
    };
    let per_day = usize::from(d.progression.repeat_xp.board.unwrap().per_day);
    let bounties = d.bounties.rows();
    let board: f64 = (0..per_day)
        .map(|i| f64::from(bounties[i % bounties.len()].xp_pct))
        .sum();
    let daily = q("reink_near").max(q("reink_lanes"))
        + q("lark_kites")
        + q("lark_blots")
        + q("sepia_study")
        + q("life_room_sitting")
        + q("critique_notice");
    let errands: f64 = (0..10)
        .map(|k| share(&quest("errand_cull").rewards, level, k))
        .sum();
    let weekly = (q("critique_week") + q("mottram_week") + q("errand_week_milestone")) / 7.0;
    let best = |key: &str| {
        let i = d.events.find(key).unwrap_or_else(|| panic!("no {key}"));
        let tiers = &d.events.get(i).unwrap().tiers;
        tiers
            .iter()
            .map(|t| share(&t.rewards, level, 0))
            .fold(0.0, f64::max)
    };
    let events = best("spill_square_i") + best("the_rub_out") + best("the_gilding");
    let mul = f64::from(d.progression.repeat_xp_mul(level));
    (
        board * mul,
        (daily + errands + weekly) * mul,
        events * mul,
        (board + daily + errands + weekly + events) * mul,
    )
}

/// `grind.md` §1: the repeatable xp of a full day falls by level band.
#[test]
fn a_day_of_repeatables_is_worth_its_bands_share() {
    for (first, last, target) in [(21, 44, 1.2), (45, 69, 0.8), (70, 84, 0.5), (85, 99, 0.25)] {
        for level in [first, (first + last) / 2, last] {
            let (board, quests, events, sum) = day(level);
            println!(
                "level {level}: board {board:.2} + quests {quests:.2} + events {events:.2} = {sum:.2} L, target {target}"
            );
            assert!(
                (sum / target - 1.0).abs() <= 0.2,
                "level {level}: a day pays {sum:.2} levels, the target is {target}"
            );
        }
    }
}

/// A character walking the main story, for what its level gates leave to hunt.
struct Hero {
    level: u8,
    xp: f64,
}

impl Hero {
    fn need(&self) -> f64 {
        f64::from(db().progression.xp_to_next(self.level))
    }

    fn gain(&mut self, xp: f64) {
        self.xp += xp;
        while self.xp >= self.need() {
            self.xp -= self.need();
            self.level += 1;
        }
    }

    /// `count` kills a quest asks for, the monsters' level within `range`.
    fn kill(&mut self, rewards: &mut Rewards, key: &str, count: u16, range: [u8; 2]) {
        let id = MonsterId(db().monsters.find(key).unwrap() as u16);
        for _ in 0..count {
            let level = self.level.clamp(range[0], range[1]);
            let xp = rewards.xp(id, MonsterRank::Normal, level) as f32;
            self.gain(f64::from(
                (xp * xp_factor(self.level, level)).round().max(1.0),
            ));
        }
    }

    fn hand_in(&mut self, key: &str) {
        let mul = f64::from(db().progression.once_xp_mul(self.level));
        let pct = share(&quest(key).rewards, self.level, 0) * mul;
        self.gain((self.need() * pct).round());
    }

    /// Hunts at the median day-time spot to the next level: `(kills, minutes)`.
    fn hunt_a_level(&mut self, rewards: &mut Rewards) -> (f64, f64) {
        let (mut rate, mut time) = (Vec::new(), Vec::new());
        for s in db().spots.rows() {
            if !s.night && (s.level[0]..=s.level[1]).contains(&self.level) {
                let (k, m) = pace(rewards, s, self.level);
                rate.push(k);
                time.push(m);
            }
        }
        let minutes = median(time) * (1.0 - self.xp / self.need());
        self.level += 1;
        self.xp = 0.0;
        (minutes * median(rate), minutes)
    }

    /// Does every side quest of [`SIDES`] that is open now.
    fn sides(&mut self, rewards: &mut Rewards, done: &mut Vec<&str>) {
        while let Some((side, _, _, kills)) = SIDES.iter().find(|(side, level, after, _)| {
            self.level >= *level && done.contains(after) && !done.contains(side)
        }) {
            for (m, n, range) in *kills {
                self.kill(rewards, m, *n, *range);
            }
            if *side == "hearthmere_brams_first_board" {
                // It asks for one bounty: a cull.
                let cull = db().bounties.find("cull").unwrap();
                let pct = f64::from(db().bounties.get(cull).unwrap().xp_pct);
                self.kill(rewards, "shellsnap", 6, [2, 4]);
                let mul = f64::from(db().progression.repeat_xp_mul(self.level));
                self.gain(self.need() * pct * mul);
            }
            self.hand_in(side);
            done.push(side);
        }
    }
}

type Kills = &'static [(&'static str, u16, [u8; 2])];

/// The main story to level 10 in order: `(quest, its level gate or 0, the kills it asks for)`. An
/// item a monster drops counts as one kill; duels and escort ambushes as none.
const MAIN: &[(&str, u8, Kills)] = &[
    ("m1_01_wet_ink", 0, &[]),
    ("m1_02_swept_step", 0, &[]),
    ("m1_03_pells_page", 0, &[]),
    ("m1_04_first_line_warden", 0, &[("sproutling", 8, [1, 3])]),
    (
        "m1_05_the_board",
        0,
        &[("shellsnap", 6, [2, 4]), ("puffcap", 4, [3, 5])],
    ),
    ("m1_06_odettes_tonics", 0, &[]),
    ("m1_07_linnets_critique", 4, &[]),
    ("m1_08_the_stone", 0, &[]),
    ("m1_09_lines_in_the_plaza", 5, &[]),
    ("m1_10_the_cellar", 0, &[("inkblot", 5, [5, 8])]),
    ("m2_01_blots", 0, &[("inkblot", 21, [5, 8])]),
    ("m2_02_the_herald", 6, &[]),
    ("m2_03_through_the_keyhole", 0, &[]),
    ("m2_04_what_the_inkbound_are", 7, &[("inkblot", 8, [5, 8])]),
    ("m2_05_heat_writing", 0, &[]),
    ("m2_06_gall_night_watch", 0, &[("inkblot", 10, [4, 5])]),
    ("m2_06_plumb_tracing", 0, &[]),
    ("m2_06_whiting_bench", 0, &[]),
    ("m2_07_into_the_cellar", 9, &[("inkblot", 12, [8, 10])]),
    ("m2_08_heart_of_the_cellar", 0, &[]),
    ("m2_09_the_mending", 10, &[]),
];

/// The one-time side quests on the way: `(quest, its level, the main quest before it, kills)`.
const SIDES: &[(&str, u8, &str, Kills)] = &[
    (
        "hearthmere_marls_cellar",
        3,
        "m1_01_wet_ink",
        &[("inkblot", 8, [3, 3])],
    ),
    ("hearthmere_brams_first_board", 4, "m1_05_the_board", &[]),
    (
        "hearthmere_the_millrace",
        5,
        "m1_05_the_board",
        &[("shellsnap", 6, [2, 4])],
    ),
    (
        "hearthmere_ghost_fountain_1",
        6,
        "m1_09_lines_in_the_plaza",
        &[],
    ),
    ("variety_unread_margins", 6, "m1_01_wet_ink", &[]),
    (
        "hearthmere_ghost_fountain_2",
        7,
        "m1_09_lines_in_the_plaza",
        &[],
    ),
    (
        "corvin_walks_with_you",
        8,
        "m2_04_what_the_inkbound_are",
        &[("inkblot", 6, [5, 8])],
    ),
    ("under_01_the_name", 8, "m1_10_the_cellar", &[]),
    (
        "hearthmere_ghost_fountain_3",
        9,
        "m1_09_lines_in_the_plaza",
        &[],
    ),
];

/// `(gate, level reached, its bar, kills left, minutes left)` at each level gate of [`MAIN`].
fn gates(rewards: &mut Rewards, sides: bool) -> Vec<(u8, u8, f64, f64, f64)> {
    let mut hero = Hero { level: 1, xp: 0.0 };
    let mut done: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for (key, gate, kills) in MAIN {
        if sides {
            hero.sides(rewards, &mut done);
        }
        if *gate > 0 {
            let (level, bar) = (hero.level, hero.xp / hero.need());
            let (mut k, mut m) = (0.0, 0.0);
            while hero.level < *gate {
                let left = hero.hunt_a_level(rewards);
                k += left.0;
                m += left.1;
                if sides {
                    hero.sides(rewards, &mut done);
                }
            }
            out.push((*gate, level, bar, k, m));
        }
        for (m, n, range) in *kills {
            hero.kill(rewards, m, *n, *range);
        }
        hero.hand_in(key);
        done.push(key);
    }
    out
}

/// Nobody is stuck at a level gate of the main story: what is left to hunt is about ten minutes.
#[test]
fn the_main_storys_level_gates() {
    let mut rewards = Rewards::new();
    for sides in [true, false] {
        for (gate, level, bar, kills, minutes) in gates(&mut rewards, sides) {
            println!(
                "sides {sides}: gate {gate}: arrives at {level} + {:.0} %, {kills:.0} kills, {minutes:.1} min left",
                bar * 100.0
            );
            // The story alone may ask for a little more; its side quests are the way through.
            let most = if sides { 10.0 } else { 13.0 };
            assert!(minutes <= most, "gate {gate}: {minutes:.1} min of hunting");
        }
    }
}

/// Term 4 of the main story from `m4_01`: `(quest, its level gate or 0, the kills it asks for)`.
const TERM_FOUR: &[(&str, u8, Kills)] = &[
    ("m4_01_field_trial", 0, &[]),
    ("m4_02_sallow_ferry", 0, &[("shellsnap", 10, [18, 19])]),
    ("m4_03_grandmother_blot", 0, &[]),
    ("m4_04_the_withy_fens", 20, &[("inkblot", 12, [21, 22])]),
    ("m4_05_ghost_roads", 0, &[]),
    ("m4_06_brinewick", 0, &[("inkblot", 10, [19, 22])]),
    ("m4_07_linnets_lines", 0, &[]),
    ("m4_08_hold_a_stone", 0, &[("inkblot", 15, [19, 22])]),
    ("m4_09_tamsins_lessons", 0, &[]),
    ("m4_10_sir_brannoc", 0, &[]),
    // The capstone, behind its own gate (`p25_capstones.json`).
    ("m4_11_odette_on_the_step", 24, &[]),
];

/// Term 4 never asks for more than half an hour of hunting between two quests, even for a hero
/// who leaves Act II's third term at the bottom of level 17 and does nothing but the story.
#[test]
fn term_fours_level_gates() {
    let mut rewards = Rewards::new();
    let mut hero = Hero { level: 17, xp: 0.0 };
    for (key, gate, kills) in TERM_FOUR {
        if *gate > 0 {
            let (level, bar) = (hero.level, hero.xp / hero.need());
            let mut minutes = 0.0;
            while hero.level < *gate {
                minutes += hero.hunt_a_level(&mut rewards).1;
            }
            println!(
                "{key}: gate {gate}: arrives at {level} + {:.0} %, {minutes:.1} min left",
                bar * 100.0
            );
            assert!(minutes <= 30.0, "{key}: {minutes:.1} min of hunting");
        }
        for (m, n, range) in *kills {
            hero.kill(&mut rewards, m, *n, *range);
        }
        hero.hand_in(key);
    }
    println!(
        "after Term 4: level {} + {:.0} %",
        hero.level,
        100.0 * hero.xp / hero.need()
    );
}
