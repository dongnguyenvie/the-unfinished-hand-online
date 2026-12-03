//! The class balance gate (issue #206, `docs/content/balance.md`): a headless DPS sim per class.
//!
//! Each class at levels 30, 60 and 99 wears one rare of its level per slot (no aspects), has
//! every class skill learned at rank 1 (no passives, no mastery, all stat points on its primary
//! attribute) and runs a fixed rotation of its starting and core skills against
//!
//! - **single**: a boss-rank monster of the hero's level, for [`WINDOW`] seconds (a new boss
//!   steps up when it dies, so the DPS is sustained, not a burst);
//! - **pack**: eight normal monsters of the hero's level around it, for the same time.
//!
//! The hero's hp is topped up every tick, so the run never ends in a death; the damage the
//! monsters did is counted instead. The table is printed (`--nocapture`). The only assertions
//! are loose: every class deals damage and no class is outside
//! [`LOW`]x to [`HIGH`]x the median of its level. A balance change that moves a class on
//! purpose updates the table in `docs/content/balance.md` and, if it must, the bounds here.
//!
//! Run: `cargo test -p rb_sim_world --test class_dps -- --nocapture` (after `pnpm generate`).
//!
//! The **target band** of the number pass (#266) is tighter and one gear roll is too noisy for it,
//! so it is a second, ignored test over [`GEAR_ROLLS`] rolls. Run it after a balance change:
//! `cargo test -p rb_sim_world --test class_dps -- --ignored --nocapture`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Write as _;

mod class_plans;

use class_plans::{
    Foe, Mind, PLANS, Plan, check_bar, circle, class_id, db, hero, open_ground, pick, room_for,
    skill_id, terrain,
};
use rb_sim_content::combat::PetPool;
use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{MonsterId, PetId};
use rb_sim_math::{len2, sin_cos};
use rb_sim_world::zone::{
    CastRequest, InputFrame, MonsterRef, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind,
    ZoneWorld, event_flags,
};

/// Seconds a run lasts at most (it ends early when everything is dead).
const WINDOW: f32 = 30.0;
/// Ticks a second (`ZoneConfig::dungeon`).
const HZ: f32 = 20.0;
/// Foes this near the hero count as a pack to swing at.
const NEAR: f32 = 4.0;
/// Monsters in the pack.
const PACK: usize = 8;
/// A class's DPS may be this fraction of its level's median, at least.
const LOW: f64 = 0.25;
/// A class's DPS may be this multiple of its level's median, at most.
const HIGH: f64 = 4.0;
/// Gear rolls the target band is measured over (roll 0 is the table's).
const GEAR_ROLLS: u64 = 32;
/// Target band for a creatable class, as the mean over the rolls of its multiple of the
/// creatable classes' median on the same roll: single-target DPS, pack DPS and the time to the
/// first boss kill (0.8 and 1.25 are the same factor either way).
const BAND: (f64, f64) = (0.8, 1.25);
/// No creatable class kills the first boss sooner than this many seconds, on any roll.
const FIRST_KILL_FLOOR: f64 = 0.7;
const LEVELS: [u8; 3] = [30, 60, 99];

/// What one run measured.
#[derive(Clone, Copy, Default, Debug)]
struct Run {
    /// Damage dealt (the hero's, its companions', damage over time), overkill left out.
    dealt: f64,
    /// Seconds the run lasted: until everything was dead, or the window.
    seconds: f64,
    /// Seconds until the last monster (the boss) first died, if it did.
    killed_at: Option<f64>,
    /// Damage the monsters did to the hero.
    taken: f64,
    /// Monsters dead at the end of a pack run.
    dead: usize,
    /// Bosses killed in a single-target run.
    bosses: u32,
}

impl Run {
    fn dps(&self) -> f64 {
        self.dealt / self.seconds.max(0.05)
    }
}

/// A companion of the roster, which stays out between fights: a sketch soldier is drawn in them.
fn roster(pet: PetId) -> bool {
    db().pets
        .get(pet.index())
        .is_some_and(|d| d.pool != PetPool::Sketch)
}

/// The plan's companions sketched before the clock starts (a Tamer comes to a fight with them
/// out): each tick the first summon of the rotation with room is cast, the resource refilled.
fn sketch_companions(w: &mut ZoneWorld, plan: &Plan, a: u16) {
    let ai = usize::from(a);
    for _ in 0..(10.0 * HZ) as u32 {
        let next = plan.rotation.iter().copied().find(|&s| {
            let id = skill_id(plan.bar[s]);
            let def = db().skills.get(id.index()).unwrap();
            def.pet
                .is_some_and(|pet| roster(pet) && room_for(w, ai, pet))
                && w.cooldown_left(a, id) <= 0.0
        });
        let pending = plan.rotation.iter().any(|&s| {
            let def = db().skills.get(skill_id(plan.bar[s]).index()).unwrap();
            def.pet
                .is_some_and(|pet| roster(pet) && room_for(w, ai, pet))
        });
        if !pending {
            return;
        }
        let life = w.avatars().life[ai];
        w.set_vitals(a, life.max_hp, f32::MAX);
        if let Some(slot) = next {
            w.apply(&[ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: slot as u8,
                    target: None,
                    point: None,
                }),
            }]);
        }
        w.tick();
    }
    panic!(
        "{}: the companions were not all sketched in 10 s",
        plan.name
    );
}

/// Runs `plan` at `level` against a boss that is replaced when it dies (`pack` false), or a
/// pack of eight normals (`pack` true). `roll` picks the gear roll.
fn fight(plan: &Plan, level: u8, pack: bool, roll: u64) -> Run {
    let sheet = hero(plan, level, 1000 + u64::from(level) + roll * 7919);
    let (x, z) = open_ground();
    let mut w = ZoneWorld::new(ZoneConfig::dungeon(11), db(), terrain().clone()).unwrap();
    let a = w.join_avatar(&sheet, x, z).unwrap();
    let ai = usize::from(a);
    check_bar(&w, a, plan);
    sketch_companions(&mut w, plan, a);
    let cragling = MonsterId(db().monsters.find("cragling").unwrap() as u16);

    let mut foes: Vec<MonsterRef> = Vec::with_capacity(PACK);
    if pack {
        for k in 0..PACK {
            let ang = k as f32 / PACK as f32 * std::f32::consts::TAU;
            let (s, c) = sin_cos(ang);
            let m = w
                .spawn_monster(
                    cragling,
                    MonsterRank::Normal,
                    level,
                    x + c * 5.0,
                    z + s * 5.0,
                )
                .unwrap();
            foes.push(m);
        }
    } else {
        let m = w
            .spawn_monster(cragling, MonsterRank::Boss, level, x + 5.0, z)
            .unwrap();
        foes.push(m);
    }
    // What each foe has left (overkill is cut off) and its starting hp.
    let mut left: Vec<f64> = foes
        .iter()
        .map(|m| f64::from(w.monsters().life[usize::from(m.slot)].max_hp))
        .collect();
    let mut total: f64 = left.iter().sum();
    let mut mind = Mind {
        pack,
        ..Mind::default()
    };
    let mut run = Run::default();
    let mut current: Option<usize> = None;
    let ticks = (WINDOW * HZ) as u32;
    for tick in 0..ticks {
        // The hero's hp is topped up; the resource is left as it is.
        let life = w.avatars().life[ai];
        w.set_vitals(a, life.max_hp, life.resource);

        // The nearest foe still standing is the target.
        if current.is_none_or(|c| left[c] <= 0.0) {
            let (hx, hz) = {
                let mv = w.avatars().mv[ai];
                (mv.x, mv.z)
            };
            current = (0..foes.len()).filter(|&i| left[i] > 0.0).min_by(|&i, &j| {
                let d = |k: usize| {
                    let p = w.monsters().pos[usize::from(foes[k].slot)];
                    len2(p.x - hx, p.z - hz)
                };
                d(i).total_cmp(&d(j))
            });
            if let Some(c) = current {
                w.apply(&[ZoneCommand {
                    avatar: a,
                    kind: ZoneCommandKind::Target {
                        target: Some(foes[c]),
                        pursue: true,
                    },
                }]);
            }
        }
        let Some(c) = current else { break };
        let target = foes[c];
        let p = w.monsters().pos[usize::from(target.slot)];

        // Those still standing in reach of a wide swing.
        let mv = w.avatars().mv[ai];
        let near = (0..foes.len())
            .filter(|&i| {
                let p = w.monsters().pos[usize::from(foes[i].slot)];
                left[i] > 0.0 && len2(p.x - mv.x, p.z - mv.z) < NEAR * NEAR
            })
            .count();
        if plan.runs {
            let (move_x, move_z) = circle(&w, a, Foe::Monster(target));
            w.apply(&[ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Input(InputFrame {
                    move_x,
                    move_z,
                    flags: 0,
                }),
            }]);
        }
        if let Some(slot) = pick(&w, plan, a, Foe::Monster(target), near, &mut mind) {
            w.apply(&[ZoneCommand {
                avatar: a,
                kind: ZoneCommandKind::Cast(CastRequest {
                    slot: slot as u8,
                    target: Some(target),
                    point: Some((p.x, p.z)),
                }),
            }]);
        }

        w.tick();
        for e in w.events() {
            if e.kind != ZoneEventKind::Damage {
                continue;
            }
            if e.flags & event_flags::TO_MONSTER != 0 {
                if e.actor != a {
                    continue;
                }
                if let Some(i) = foes.iter().position(|m| m.slot == e.other) {
                    let d = f64::from(e.value).min(left[i].max(0.0));
                    left[i] -= d;
                    run.dealt += d;
                }
            } else if e.flags & event_flags::FROM_MONSTER != 0 && e.other == a {
                run.taken += f64::from(e.value);
            }
        }
        run.seconds = f64::from(tick + 1) / f64::from(HZ);
        if left.iter().all(|&l| l <= 0.0) {
            run.killed_at.get_or_insert(run.seconds);
            if pack {
                break;
            }
            // A boss never lasts a window: the next one steps up, so the DPS is the sustained one.
            run.bosses += 1;
            let m = w
                .spawn_monster(cragling, MonsterRank::Boss, level, x + 5.0, z)
                .unwrap();
            left[0] = f64::from(w.monsters().life[usize::from(m.slot)].max_hp);
            total += left[0];
            foes[0] = m;
            current = None;
        }
    }
    run.dead = left.iter().filter(|&&l| l <= 0.0).count();
    assert!(
        run.dealt <= total + 1.0,
        "{} L{level}: dealt more than the monsters had",
        plan.name
    );
    run
}

fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len();
    if n % 2 == 1 {
        s[n / 2]
    } else {
        (s[n / 2 - 1] + s[n / 2]) / 2.0
    }
}

/// The median over the classes: one with branches counts once, as the mean of its plans.
fn class_median(plans: &[&Plan], v: &[f64]) -> f64 {
    let mut classes: Vec<(&str, f64, f64)> = Vec::new();
    for (plan, v) in plans.iter().zip(v) {
        match classes.iter_mut().find(|(c, ..)| *c == plan.class) {
            Some((_, sum, n)) => (*sum, *n) = (*sum + v, *n + 1.0),
            None => classes.push((plan.class, *v, 1.0)),
        }
    }
    median(
        &classes
            .iter()
            .map(|(_, sum, n)| sum / n)
            .collect::<Vec<_>>(),
    )
}

#[test]
fn class_dps_table_and_sanity_bounds() {
    let mut table = String::new();
    let mut misses = String::new();
    writeln!(
        table,
        "| level | class, branch | DPS single | boss dead in | DPS pack | time to kill the pack | damage taken (single / pack) |"
    )
    .unwrap();
    writeln!(table, "| ---: | --- | ---: | ---: | ---: | ---: | ---: |").unwrap();

    for level in LEVELS {
        let mut singles = Vec::new();
        let mut packs = Vec::new();
        let mut names = Vec::new();
        for plan in &PLANS {
            let single = fight(plan, level, false, 0);
            let pack = fight(plan, level, true, 0);
            let ttk = pack
                .killed_at
                .map_or(format!("> {WINDOW:.0} s"), |t| format!("{t:.1} s"));
            let boss = single
                .killed_at
                .map_or(format!("> {WINDOW:.0} s"), |t| format!("{t:.1} s"));
            writeln!(
                table,
                "| {level} | {} | {:.0} | {boss} | {:.0} | {ttk} | {:.0} / {:.0} |",
                plan.name,
                single.dps(),
                pack.dps(),
                single.taken,
                pack.taken,
            )
            .unwrap();
            singles.push(single.dps());
            packs.push(pack.dps());
            names.push(plan.name);
        }
        // Loose sanity bounds, per level and per scenario.
        for (what, dps) in [("single", &singles), ("pack", &packs)] {
            let med = class_median(&PLANS.iter().collect::<Vec<_>>(), dps);
            for (i, &d) in dps.iter().enumerate() {
                if d <= 0.0 || d < med * LOW || d > med * HIGH {
                    writeln!(
                        misses,
                        "{} L{level} {what}: {d:.0} DPS is outside {LOW}x-{HIGH}x the median {med:.0}",
                        names[i]
                    )
                    .unwrap();
                }
            }
        }
    }
    println!("\nClass DPS (window {WINDOW} s, standard rare gear, no aspects):\n\n{table}");
    assert!(misses.is_empty(), "{misses}");
}

#[test]
fn class_dps_is_deterministic() {
    let plan = &PLANS[0];
    let a = fight(plan, 30, true, 0);
    let b = fight(plan, 30, true, 0);
    assert_eq!(a.dealt.to_bits(), b.dealt.to_bits());
    assert_eq!(a.taken.to_bits(), b.taken.to_bits());
}

#[test]
#[ignore = "the target band over many gear rolls (docs/content/balance.md); run after a balance change"]
fn class_dps_target_band_over_gear_rolls() {
    // The Cyborg is locked and stays overpowered on purpose: it is not in the band.
    let creatable: Vec<&Plan> = PLANS
        .iter()
        .filter(|p| {
            let def = db().classes.get(class_id(p.class).index()).unwrap();
            def.unlock.is_none()
        })
        .collect();
    assert_eq!(creatable.len(), PLANS.len() - 1);

    let mut table = String::from(
        "| level | class, branch | DPS single | DPS pack | boss dead in | fastest first kill |\n\
         | ---: | --- | ---: | ---: | ---: | ---: |\n",
    );
    let mut misses = String::new();
    for level in LEVELS {
        // Per class: the sums of its three ratios and its fastest first kill.
        let mut sums = vec![[0.0f64; 3]; creatable.len()];
        let mut fastest = vec![f64::from(WINDOW); creatable.len()];
        for roll in 0..GEAR_ROLLS {
            let runs: Vec<[f64; 3]> = creatable
                .iter()
                .map(|plan| {
                    let single = fight(plan, level, false, roll);
                    let pack = fight(plan, level, true, roll);
                    let kill = single.killed_at.unwrap_or(f64::from(WINDOW));
                    [single.dps(), pack.dps(), kill]
                })
                .collect();
            for k in 0..3 {
                let med = class_median(&creatable, &runs.iter().map(|r| r[k]).collect::<Vec<_>>());
                for (i, r) in runs.iter().enumerate() {
                    sums[i][k] += r[k] / med;
                }
            }
            for (i, r) in runs.iter().enumerate() {
                fastest[i] = fastest[i].min(r[2]);
            }
        }
        for (i, plan) in creatable.iter().enumerate() {
            let [single, pack, kill] = sums[i].map(|v| v / GEAR_ROLLS as f64);
            let class = plan.name;
            writeln!(
                table,
                "| {level} | {class} | {single:.2}x | {pack:.2}x | {kill:.2}x | {:.2} s |",
                fastest[i]
            )
            .unwrap();
            let (lo, hi) = BAND;
            for (what, v) in [
                ("single DPS", single),
                ("pack DPS", pack),
                ("first kill time", kill),
            ] {
                if v < lo || v > hi {
                    writeln!(
                        misses,
                        "{class} L{level} {what}: {v:.2}x is outside {lo}x-{hi}x"
                    )
                    .unwrap();
                }
            }
            if fastest[i] < FIRST_KILL_FLOOR {
                writeln!(
                    misses,
                    "{class} L{level}: a first boss died in {:.2} s",
                    fastest[i]
                )
                .unwrap();
            }
        }
    }
    println!("\nMean over {GEAR_ROLLS} gear rolls, against the creatable median:\n\n{table}");
    assert!(misses.is_empty(), "outside the target band:\n{misses}");
}
