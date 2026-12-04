//! The small PvP table (`docs/content/balance.md`): each branch of a class against itself and
//! against two other classes, in the standard gear and the bars of `class_dps`.
//!
//! Both fight, each in its best reach, on open ground where players may hurt each other. One of them
//! has its life topped up, so a run is the time it takes to kill the other through everything the
//! other does about it; the next run is the other way. The mean over [`GEAR_ROLLS`] gear rolls is
//! printed (`--nocapture`), with what a table of times does not say: the biggest share of a life
//! one blow took, and the longest time a player could not act.
//!
//! The assertions are the two promises of `docs/specs/mmo.md` §15.13 for the classes with branches:
//! they kill nobody with one blow and hold nobody for good. The other classes' skills have not opted
//! in, so their blows have no such cap: their columns and the last row are there to compare with.
//!
//! Run: `cargo test -p rb_sim_world --test class_pvp -- --nocapture` (after `pnpm generate`).
//!
//! A second, ignored test plays every branch against every branch and holds the balance between
//! them: every fight ends, no mean kill is under [`QUICKEST`] seconds, and no branch beats all the
//! others or none of them.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fmt::Write as _;
use std::sync::OnceLock;

mod class_plans;

use class_plans::{Foe, Mind, PLANS, Plan, check_bar, circle, db, join, pick};
use rb_sim_math::{len2, sqrt};
use rb_sim_world::zone::systems::pvp::{PkMode, PvpRestore};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZONE_SIZE, ZoneTerrain};
use rb_sim_world::zone::{
    CastRequest, InputFrame, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEventKind, ZoneWorld,
    event_flags,
};

/// Seconds a fight lasts at most.
const WINDOW: f32 = 60.0;
const GEAR_ROLLS: u64 = 8;
const LEVELS: [u8; 2] = [60, 99];
/// Paces between the two when it starts.
const APART: f32 = 8.0;
/// The other classes the branches are measured against: one that casts and one that shoots.
const OTHERS: [&str; 2] = ["emberwright: storm_nib", "strider: bramble"];
/// No blow of a branch takes more of a full life than this (`riders::BLOW_MAX`).
const ONE_BLOW: f64 = 0.401;
/// No branch kills another sooner than this, in seconds, as the mean over the gear rolls.
const QUICKEST: f64 = 1.5;
/// Two kill times this near each other are a draw.
const DRAW: f64 = 0.05;
/// Nobody is unable to act for longer than this, in seconds, nor for this share of a fight.
const HELD: (f64, f64) = (2.5, 0.5);

/// Open country, where the zone's policy lets players fight.
fn country() -> &'static (ZoneTerrain, f32, f32) {
    static T: OnceLock<(ZoneTerrain, f32, f32)> = OnceLock::new();
    T.get_or_init(|| {
        let t = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 1, 0);
        for i in -50..=50 {
            for j in -50..=50 {
                let (x, z) = (ZONE_SIZE as f32 + i as f32 * 8.0, j as f32 * 8.0);
                let clear = (-7..=7).all(|dx| {
                    (-7..=7).all(|dz| t.is_walkable(x + dx as f32 * 2.0, z + dz as f32 * 2.0))
                });
                let far = t
                    .sites()
                    .iter()
                    .all(|s| len2(s.x - x, s.z - z) > 60.0 * 60.0);
                if clear && far {
                    return (t, x, z);
                }
            }
        }
        panic!("no open ground");
    })
}

/// What one fight measured.
#[derive(Clone, Copy, Default)]
struct Bout {
    /// Seconds until the other fell, or the window.
    seconds: f64,
    /// The shortest of the rolls of a mean.
    quickest: f64,
    fell: bool,
    /// The biggest share of the other's life one tick's blow took.
    blow: f64,
    /// The longest time the other could not act, and the sum of all.
    held: f64,
    held_all: f64,
}

/// How near the plan's class stands: the reach of its basic, or a shooter's distance.
fn stand_off(plan: &Plan) -> f32 {
    let def = db()
        .skills
        .get(class_plans::skill_id(plan.bar[0]).index())
        .unwrap();
    if def.range > 4.0 { 6.0 } else { 1.5 }
}

/// `one` kills `two`; both fight and `one` cannot die.
fn bout(one: &Plan, two: &Plan, level: u8, roll: u64) -> Bout {
    let (terrain, x, z) = country();
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(7 + roll)
    };
    let mut w = ZoneWorld::new(cfg, db(), terrain.clone()).unwrap();
    let seed = 1000 + u64::from(level) + roll * 7919;
    let plans = [one, two];
    let slots = [
        join(&mut w, one, level, seed, *x, *z),
        join(&mut w, two, level, seed + 1, x + APART, *z),
    ];
    check_bar(&w, slots[0], one);
    check_bar(&w, slots[1], two);
    for (slot, key) in [(slots[0], 100), (slots[1], 101)] {
        w.set_pvp(
            slot,
            &PvpRestore {
                mode: PkMode::Party as u8,
                key,
                ..PvpRestore::default()
            },
        );
    }
    w.tick();
    let dead = usize::from(slots[1]);
    let full = f64::from(w.avatars().life[dead].max_hp);
    let stopped: Vec<_> = ["stun", "freeze"]
        .iter()
        .map(|k| rb_sim_content::ids::StatusId(db().statuses.find(k).unwrap() as u16))
        .collect();
    let mut minds = [Mind::default(); 2];
    let mut run = Bout::default();
    let mut held = 0.0;
    let ticks = (WINDOW / w.dt()) as u32;
    for _ in 0..ticks {
        let l = w.avatars().life[usize::from(slots[0])];
        w.set_vitals(slots[0], l.max_hp, l.resource);
        for i in 0..2 {
            let (me, foe) = (slots[i], slots[1 - i]);
            let (a, b) = (
                w.avatars().mv[usize::from(me)],
                w.avatars().mv[usize::from(foe)],
            );
            let (dx, dz) = (b.x - a.x, b.z - a.z);
            let far = sqrt(len2(dx, dz)).max(0.01);
            let step = if far > stand_off(plans[i]) {
                1.0 / far
            } else {
                0.0
            };
            let (move_x, move_z) = if plans[i].runs {
                circle(&w, me, Foe::Avatar(foe))
            } else {
                (dx * step, dz * step)
            };
            w.apply(&[ZoneCommand {
                avatar: me,
                kind: ZoneCommandKind::Input(InputFrame {
                    move_x,
                    move_z,
                    flags: 0,
                }),
            }]);
            let near = usize::from(far < 4.0);
            // Nobody swings at the air.
            if step > 0.0 && near == 0 && stand_off(plans[i]) < 4.0 && far > 8.0 {
                continue;
            }
            if let Some(slot) = pick(&w, plans[i], me, Foe::Avatar(foe), near, &mut minds[i]) {
                let reach = db()
                    .skills
                    .get(class_plans::skill_id(plans[i].bar[slot]).index())
                    .unwrap()
                    .range;
                if slot == 0 && far > reach + 0.5 {
                    continue;
                }
                w.apply(&[ZoneCommand {
                    avatar: me,
                    kind: ZoneCommandKind::Cast(CastRequest {
                        slot: slot as u8,
                        target: None,
                        point: Some((b.x, b.z)),
                    }),
                }]);
            }
        }
        w.tick();
        run.seconds += f64::from(w.dt());
        for e in w.events() {
            if e.kind == ZoneEventKind::Damage
                && e.other == slots[1]
                && e.flags & event_flags::TO_MONSTER == 0
            {
                run.blow = run.blow.max(f64::from(e.value) / full);
            }
        }
        if w.avatars().life[dead].dead {
            run.fell = true;
            break;
        }
        let st = &w.avatars().statuses[dead];
        if stopped.iter().any(|s| st.has(*s)) {
            held += f64::from(w.dt());
            run.held_all += f64::from(w.dt());
            run.held = run.held.max(held);
        } else {
            held = 0.0;
        }
    }
    run
}

/// The mean of the rolls, the worst of `blow` and `held`.
fn bouts(one: &Plan, two: &Plan, level: u8) -> Bout {
    let mut sum = Bout {
        fell: true,
        quickest: f64::from(WINDOW),
        ..Bout::default()
    };
    for roll in 0..GEAR_ROLLS {
        let b = bout(one, two, level, roll);
        sum.quickest = sum.quickest.min(b.seconds);
        sum.seconds += b.seconds / GEAR_ROLLS as f64;
        sum.held_all += b.held_all / b.seconds / GEAR_ROLLS as f64;
        sum.fell &= b.fell;
        sum.blow = sum.blow.max(b.blow);
        sum.held = sum.held.max(b.held);
    }
    sum
}

#[test]
fn class_pvp_table_no_one_blow_and_no_lock() {
    let mut table = String::from(
        "| level | A | B | A kills B in | B kills A in | biggest blow on (A / B) | longest held (A / B) |\n\
         | ---: | --- | --- | ---: | ---: | ---: | ---: |\n",
    );
    let mut misses = String::new();
    let other = |name: &str| PLANS.iter().find(|p| p.name == name).unwrap();
    for level in LEVELS {
        let mut pairs: Vec<(&Plan, &Plan)> = Vec::new();
        for p in PLANS.iter().filter(|p| !p.branch.is_empty()) {
            pairs.push((p, p));
            pairs.extend(
                OTHERS
                    .iter()
                    .filter(|o| **o != p.name)
                    .map(|o| (p, other(o))),
            );
        }
        for (a, b) in pairs {
            let there = bouts(a, b, level);
            let back = bouts(b, a, level);
            let time = |b: &Bout| {
                let sign = if b.fell { "" } else { "> " };
                format!("{sign}{:.1} s", b.seconds)
            };
            writeln!(
                table,
                "| {level} | {} | {} | {} | {} | {:.0} % / {:.0} % | {:.1} s / {:.1} s |",
                a.name,
                b.name,
                time(&there),
                time(&back),
                back.blow * 100.0,
                there.blow * 100.0,
                back.held,
                there.held,
            )
            .unwrap();
            for (who, to, run) in [(a, b, there), (b, a, back)] {
                if who.branch.is_empty() {
                    continue;
                }
                if run.blow > ONE_BLOW {
                    writeln!(
                        misses,
                        "{} L{level}: one blow takes {:.0} % of the life of {}",
                        who.name,
                        run.blow * 100.0,
                        to.name
                    )
                    .unwrap();
                }
                if run.held > HELD.0 || run.held_all > HELD.1 {
                    writeln!(
                        misses,
                        "{} L{level} holds {} for {:.1} s, {:.0} % of the fight",
                        who.name,
                        to.name,
                        run.held,
                        run.held_all * 100.0
                    )
                    .unwrap();
                }
            }
        }
    }
    println!("\nPvP, mean of {GEAR_ROLLS} gear rolls (standard rare gear, no aspects):\n\n{table}");
    assert!(misses.is_empty(), "{misses}");
}

/// Every branch against every other, both ways: the seconds the row needs to kill the column, and
/// who wins (kills sooner than it is killed) how often. Slow, so it is run after a balance change:
/// `cargo test --release -p rb_sim_world --test class_pvp -- --ignored --nocapture`.
#[test]
#[ignore = "every pair of branches (docs/content/balance.md); run after a balance change"]
fn class_pvp_every_branch_against_every_branch() {
    let plans: Vec<&Plan> = PLANS.iter().filter(|p| !p.branch.is_empty()).collect();
    let n = plans.len();
    let mut misses = String::new();
    for level in LEVELS {
        let kills: Vec<Vec<Bout>> = plans
            .iter()
            .map(|a| plans.iter().map(|b| bouts(a, b, level)).collect())
            .collect();
        let mut table = String::from("| kills in (s) |");
        for p in &plans {
            write!(table, " {} |", p.branch).unwrap();
        }
        writeln!(table, "\n| --- |{}", " ---: |".repeat(n)).unwrap();
        for (i, p) in plans.iter().enumerate() {
            write!(table, "| {} |", p.branch).unwrap();
            for b in &kills[i] {
                let sign = if b.fell { "" } else { ">" };
                write!(table, " {sign}{:.1} |", b.seconds).unwrap();
            }
            writeln!(table).unwrap();
        }
        println!("\nLevel {level}: the row kills the column\n\n{table}");
        let mut wins = String::from(
            "| branch | wins | draws | losses | kills in (median) | is killed in (median) | fastest kill: mean | one roll |\n\
             | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
        );
        for (i, p) in plans.iter().enumerate() {
            let (mut w, mut d, mut l) = (0, 0, 0);
            let mut out = Vec::with_capacity(n);
            let mut taken = Vec::with_capacity(n);
            let (mut fastest, mut single) = (f64::from(WINDOW), f64::from(WINDOW));
            for j in 0..n {
                let (mine, theirs) = (&kills[i][j], &kills[j][i]);
                fastest = fastest.min(mine.seconds);
                single = single.min(mine.quickest);
                // The bots' Wardens have no dash: now and then one never catches the runner.
                let chase = p.class == "warden" && plans[j].runs;
                if !mine.fell && !chase {
                    let foe = plans[j].name;
                    writeln!(misses, "{} L{level} does not always kill {foe}", p.name).unwrap();
                }
                // The mean is a sum of ticks: a millisecond under is not a faster kill.
                if mine.seconds < QUICKEST - 0.001 {
                    let (foe, s) = (plans[j].name, mine.seconds);
                    writeln!(misses, "{} L{level} kills {foe} in {s:.2} s", p.name).unwrap();
                }
                if i == j {
                    continue;
                }
                out.push(mine.seconds);
                taken.push(theirs.seconds);
                match mine.seconds / theirs.seconds {
                    r if r < 1.0 - DRAW => w += 1,
                    r if r > 1.0 + DRAW => l += 1,
                    _ => d += 1,
                }
            }
            if w == 0 || w == n - 1 {
                writeln!(misses, "{} L{level} wins {w} of {}", p.name, n - 1).unwrap();
            }
            writeln!(
                wins,
                "| {} | {w} | {d} | {l} | {:.1} s | {:.1} s | {fastest:.2} s | {single:.2} s |",
                p.name,
                median(&mut out),
                median(&mut taken),
            )
            .unwrap();
        }
        println!(
            "\nLevel {level}: wins against the {} others\n\n{wins}",
            n - 1
        );
    }
    assert!(misses.is_empty(), "{misses}");
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    (v[(n - 1) / 2] + v[n / 2]) / 2.0
}
