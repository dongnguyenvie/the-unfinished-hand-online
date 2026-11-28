//! A whole house war on the Withy Fens (mmo.md §15.7): who joins, the policy it puts them
//! under, captures, holds, kills, the end, the cup points and the holder's status.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::{Element, PvpPolicy};
use rb_sim_content::ids::{ClassId, ZoneId};
use rb_sim_content::quests::ObjectKind;
use rb_sim_content::{Content, ContentDb};
use rb_sim_math::len2;
use rb_sim_rng::Pcg32;

use crate::rpg::build::CharacterSheet;
use crate::zone::systems::pvp::{self, hit_avatar};
use crate::zone::systems::quests::{QuestLog, QuestOp};
use crate::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use crate::zone::{ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneWorld};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

/// The Withy Fens, the first territory.
static FENS: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, -1, 1));

const DAY_MS: u64 = 86_400_000;
/// A Sunday, 13:00 UTC: the war's scheduled start (day 20 000 was a Friday).
const START_MS: u64 = 20_002 * DAY_MS + 13 * 3_600_000;

fn db() -> &'static ContentDb {
    &CONTENT.db
}

fn world(at_ms: u64) -> ZoneWorld {
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(7)
    };
    let mut w = ZoneWorld::new(cfg, db(), FENS.clone()).unwrap();
    let zone = ZoneId(db().zones.find("withy_fens").unwrap() as u16);
    w.set_zone(zone);
    w.set_clock(at_ms);
    w
}

/// A character of `house` (or none) standing at `(x, z)`.
fn join(w: &mut ZoneWorld, level: u8, house: Option<u8>, (x, z): (f32, f32)) -> usize {
    let mut rng = Pcg32::new(3, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), ClassId(0), &mut rng, &mut uid);
    sheet.level = level;
    let a = w.join_avatar(&sheet, x, z).unwrap();
    let mut log = QuestLog::new();
    if let Some(h) = house {
        log.house = u16::from(h);
    }
    w.set_quests(a, &log);
    usize::from(a)
}

fn ticks(w: &mut ZoneWorld, n: u32) {
    for _ in 0..n {
        w.tick();
    }
}

fn point(w: &ZoneWorld, i: usize) -> (f32, f32) {
    let h = w.war_points()[i];
    (h.x, h.z)
}

fn stand(w: &mut ZoneWorld, a: usize, (x, z): (f32, f32)) {
    w.avatars.mv[a].x = x;
    w.avatars.mv[a].z = z;
}

fn interact(w: &mut ZoneWorld, a: usize) {
    w.apply(&[ZoneCommand {
        avatar: a as u16,
        kind: ZoneCommandKind::Quest(QuestOp::Use {
            object: ObjectKind::Banner,
            element: 0xFF,
        }),
    }]);
    w.tick();
}

/// Interacts and waits out the 5 s capture.
fn capture(w: &mut ZoneWorld, a: usize, i: usize) {
    let at = point(w, i);
    stand(w, a, at);
    interact(w, a);
    ticks(w, 5 * 20 + 2);
}

fn score(w: &ZoneWorld) -> [u32; 3] {
    w.war_report().unwrap().score
}

/// Hits until one lands (a dodge is a roll).
fn land_hit(w: &mut ZoneWorld, a: usize, b: usize, base: f32) {
    let before = w.avatars.life[b].hp;
    for _ in 0..50 {
        w.pvp.clear_protection(b);
        hit_avatar(w, a, b, base, Element::Physical, &[], 1.0, 0.0);
        if w.avatars.life[b].hp < before {
            return;
        }
    }
    panic!("no hit landed");
}

#[test]
fn a_war_run_scores_by_house_and_ends_with_a_final_report() {
    let mut w = world(START_MS + 2_000);
    // The join spot of the visitors: away from every point.
    let home = (point_of_zone().0, point_of_zone().1);
    let sepia = join(&mut w, 25, Some(0), home);
    let graphite = join(&mut w, 25, Some(1), home);
    let too_high = join(&mut w, 40, Some(0), home);
    let unsorted = join(&mut w, 25, None, home);
    ticks(&mut w, 45);

    // The run is on from its scheduled minute, the same key on every channel.
    let report = w.war_report().expect("the war started");
    assert_eq!(report.key, (START_MS / 60_000) as u32);
    assert_eq!(report.ends_ms, START_MS + 3_600_000);
    assert!(!report.over);
    assert_eq!(report.score, [0; 3]);
    assert_eq!(w.war_points().len(), 3);

    // A house and a level in the territory's window (20..=35) make a member.
    assert_eq!(pvp::policy(&w, sepia), PvpPolicy::War);
    assert_eq!(pvp::policy(&w, graphite), PvpPolicy::War);
    assert_ne!(pvp::policy(&w, too_high), PvpPolicy::War);
    assert_ne!(pvp::policy(&w, unsorted), PvpPolicy::War);
    // Two houses are hostile whatever their mode (both are in Peace); a visitor is not drawn in.
    assert!(pvp::can_damage(&w, sepia, graphite));
    assert!(!pvp::can_damage(&w, sepia, too_high));
    assert!(!pvp::can_damage(&w, sepia, unsorted));

    // A capture takes five seconds and scores for the house.
    capture(&mut w, sepia, 0);
    assert_eq!(w.war_points()[0].owner, 0);
    assert_eq!(score(&w), [20, 0, 0]);

    // A hit breaks a capture.
    let at = point(&w, 1);
    stand(&mut w, graphite, at);
    interact(&mut w, graphite);
    assert_eq!(w.war_points()[1].capturer, graphite as u16);
    land_hit(&mut w, sepia, graphite, 1.0);
    ticks(&mut w, 5 * 20 + 2);
    assert_eq!(w.war_points()[1].owner, super::NO_HOUSE);
    assert_eq!(score(&w), [20, 0, 0]);
    capture(&mut w, graphite, 1);
    assert_eq!(score(&w), [20, 20, 0]);
    // Taking it straight back changes the colour and scores nothing (no trading it).
    stand(&mut w, graphite, home);
    capture(&mut w, sepia, 1);
    assert_eq!(w.war_points()[1].owner, 0);
    assert_eq!(score(&w), [20, 20, 0]);

    // A full minute held is 5 a point.
    stand(&mut w, sepia, home);
    ticks(&mut w, 61 * 20);
    assert_eq!(score(&w), [30, 20, 0]);

    // A kill scores once; the same victim again inside two minutes does not.
    land_hit(&mut w, sepia, graphite, 1.0e6);
    ticks(&mut w, 2);
    assert!(w.avatars.life[graphite].dead);
    assert_eq!(score(&w), [32, 20, 0]);
    assert_eq!(w.quests(sepia as u16).unwrap().pk_points, 0);
    ticks(&mut w, 20 * 20);
    assert!(!w.avatars.life[graphite].dead);
    stand(&mut w, graphite, home);
    land_hit(&mut w, sepia, graphite, 1.0e6);
    ticks(&mut w, 2);
    assert_eq!(score(&w)[0], 32);

    // Holding every point at the end is the full wall.
    capture(&mut w, sepia, 2);
    let before = score(&w)[0];
    let rep = w.quests(sepia as u16).unwrap().rep;
    w.set_clock(START_MS + 3_600_000 + 1_000);
    ticks(&mut w, 40);
    let report = w.war_report().unwrap();
    assert!(report.over);
    assert!(report.score[0] >= before + 100, "{:?}", report.score);
    assert_eq!(w.war_points()[0].owner, super::NO_HOUSE);
    assert_ne!(pvp::policy(&w, sepia), PvpPolicy::War);
    // The member's own tier paid reputation, and the cup got its points.
    assert!(w.quests(sepia as u16).unwrap().rep > rep);
    let cup = w.take_cup_points(sepia as u16);
    assert!(cup > 0, "{cup}");
    assert_eq!(w.take_cup_points(sepia as u16), 0);
    // It does not start again.
    ticks(&mut w, 200);
    assert!(w.war_report().unwrap().over);
}

/// A spot of the zone far from its points.
fn point_of_zone() -> (f32, f32) {
    let (ox, oz) = FENS.origin();
    crate::zone::systems::zones::walkable_near(&FENS, ox as f32 + 600.0, oz as f32 + 300.0)
}

#[test]
fn a_channel_made_during_a_war_joins_it_and_one_made_after_does_not() {
    let mut late = world(START_MS + 30 * 60_000);
    ticks(&mut late, 40);
    let r = late.war_report().expect("joined");
    assert_eq!(r.key, (START_MS / 60_000) as u32);
    assert_eq!(r.ends_ms, START_MS + 3_600_000);
    let mut after = world(START_MS + 61 * 60_000);
    ticks(&mut after, 40);
    assert!(after.war_report().is_none());
}

#[test]
fn the_holding_house_carries_its_status_in_the_territory() {
    let mut w = world(START_MS - 3_600_000);
    let home = point_of_zone();
    let sepia = join(&mut w, 25, Some(0), home);
    let chalk = join(&mut w, 25, Some(2), home);
    let status = |k: &str| rb_sim_content::ids::StatusId(db().statuses.find(k).unwrap() as u16);
    w.set_territory_owner(Some(2));
    ticks(&mut w, 40);
    assert!(w.avatars.statuses[chalk].has(status("holding_chalk")));
    assert!(!w.avatars.statuses[sepia].has(status("holding_sepia")));
    assert!(!w.avatars.statuses[sepia].has(status("holding_chalk")));
    // It leaves with the territory.
    w.set_territory_owner(Some(0));
    ticks(&mut w, 100);
    assert!(!w.avatars.statuses[chalk].has(status("holding_chalk")));
    assert!(w.avatars.statuses[sepia].has(status("holding_sepia")));
}

/// Every territory's points are where content put them: on walkable ground near the authored
/// spot, apart from one another, and not inside a safe ring (nobody could contest them there).
#[test]
#[ignore = "generates 15 terrains; run with --release -- --ignored after moving a territory's hooks"]
fn every_territory_has_points_that_can_be_fought_over() {
    let mut territories = 0;
    for (i, def) in db().zones.rows().iter().enumerate() {
        let (Some(t), Some([zx, zz])) = (&def.territory, def.at) else {
            continue;
        };
        territories += 1;
        let terrain = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, zx.into(), zz.into());
        let (ox, oz) = terrain.origin();
        let half = crate::zone::terrain::ZONE_HALF;
        let (cx, cz) = ((ox + half) as f32, (oz + half) as f32);
        let cfg = ZoneConfig {
            spawning: false,
            ..ZoneConfig::overworld(7)
        };
        let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
        w.set_zone(ZoneId(i as u16));
        let points: Vec<(f32, f32)> = (0..w.war_points().len()).map(|k| point(&w, k)).collect();
        assert_eq!(points.len(), t.hooks.len(), "{}", def.key);
        for (k, (&(x, z), at)) in points.iter().zip(&t.hooks).enumerate() {
            assert!(w.terrain().is_walkable(x, z), "{} point {k}", def.key);
            let off = len2(x - (cx + at[0]), z - (cz + at[1]));
            assert!(off < 24.0 * 24.0, "{} point {k} moved", def.key);
            let a = join(&mut w, 99, None, (x, z));
            w.tick();
            assert!(!w.avatars.life[a].safe, "{} point {k} is safe", def.key);
            w.leave(a as u16);
        }
        for (a, p) in points.iter().enumerate() {
            for q in &points[a + 1..] {
                assert!(len2(p.0 - q.0, p.1 - q.1) > 50.0 * 50.0, "{}", def.key);
            }
        }
    }
    assert_eq!(territories, 15, "the story's territories");
}

/// The war step allocates nothing (`docs/specs/server.md` §7): joined members, a capture, held
/// points past a minute, a kill, the holder's status and the end of the war.
#[test]
fn a_war_ticks_without_allocating() {
    let mut w = world(START_MS + 2_000);
    let home = point_of_zone();
    let sepia = join(&mut w, 25, Some(0), home);
    let graphite = join(&mut w, 25, Some(1), home);
    w.set_territory_owner(Some(1));
    ticks(&mut w, 45);
    let at = point(&w, 0);
    let info = allocation_counter::measure(|| {
        stand(&mut w, sepia, at);
        interact(&mut w, sepia);
        ticks(&mut w, 5 * 20 + 2);
        ticks(&mut w, 61 * 20);
        hit_avatar(
            &mut w,
            sepia,
            graphite,
            1.0e6,
            Element::Physical,
            &[],
            1.0,
            0.0,
        );
        ticks(&mut w, 100);
        w.set_clock(START_MS + 3_600_000 + 1_000);
        ticks(&mut w, 60);
    });
    assert!(w.war_report().unwrap().over);
    assert!(score(&w)[0] >= 25, "{:?}", score(&w));
    assert_eq!(info.count_total, 0, "{info:?}");
}
