//! MMO P25 (`docs/specs/mmo.md` §14.3) on the shipped content: opening a rift at the town's
//! obelisk, what it costs, the keystone's step down, and that a rift ticks without allocating.
//! A run to the guardian's death is tested in `zone/systems/rift.rs`, the capstone quests that
//! open tiers II to IV in `zone/capstone_tests.rs`, the tier gates in `p24_endgame.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, ZoneId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::endgame::EndgameOp;
use rb_sim_world::zone::systems::rift::{OPEN_KEYSTONE, OPEN_NORMAL, RiftPhase, status};
use rb_sim_world::zone::systems::zones::{ZoneTarget, entry_point, refused};
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, DungeonTheme, ZoneTerrain};
use rb_sim_world::zone::{
    ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneEntry, ZoneEventKind, ZoneWorld,
};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

static HEARTHMERE: LazyLock<ZoneTerrain> =
    LazyLock::new(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0));

/// A point of Hearthmere's town safe area, and one far outside it.
const TOWN: (f32, f32) = (10.0, -6.0);
const WILDS: (f32, f32) = (90.0, 90.0);
/// What opens tiers II and III.
const FLAGS: [&str; 2] = ["chapter_3", "chapter_5"];

fn db() -> &'static ContentDb {
    &CONTENT.db
}

fn town() -> ZoneWorld {
    let cfg = ZoneConfig {
        spawning: false,
        ..ZoneConfig::overworld(11)
    };
    let mut w = ZoneWorld::new(cfg, db(), HEARTHMERE.clone()).unwrap();
    w.set_zone(ZoneId(db().zones.find("hearthmere").unwrap() as u16));
    w
}

fn join(w: &mut ZoneWorld, at: (f32, f32), level: u8, flags: &[&str], keystone: u8) -> u16 {
    let class = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
    s.level = level;
    let a = w.join_avatar(&s, at.0, at.1).unwrap();
    let mut log = *w.quests(a).unwrap();
    for f in flags {
        log.flags.set(db().flags.find(f).expect(f));
    }
    log.keystone = keystone;
    w.set_quests(a, &log);
    w.tick();
    a
}

/// Asks for a rift and gives the refusals of the tick, `(why, value)`.
fn open(w: &mut ZoneWorld, a: u16, how: u8) -> Vec<(u8, u32)> {
    w.apply(&[ZoneCommand {
        avatar: a,
        kind: ZoneCommandKind::Endgame(EndgameOp::OpenRift(how)),
    }]);
    w.tick();
    w.events()
        .iter()
        .filter(|e| e.kind == ZoneEventKind::TransferRefused && e.actor == a)
        .map(|e| (e.flags, e.value))
        .collect()
}

fn rift_level(w: &ZoneWorld) -> Option<u8> {
    match w.transfers().first()?.target {
        ZoneTarget::Rift { level, .. } => Some(level),
        _ => None,
    }
}

fn keystone(w: &ZoneWorld, a: u16) -> u8 {
    w.quests(a).unwrap().keystone
}

#[test]
fn a_keystone_steps_down_when_it_opens_a_rift() {
    for (had, left) in [(4, 3), (1, 1)] {
        let mut w = town();
        let a = join(&mut w, TOWN, 80, &FLAGS, had);
        assert!(open(&mut w, a, OPEN_KEYSTONE).is_empty());
        assert_eq!(rift_level(&w), Some(had));
        assert_eq!(keystone(&w, a), left);
    }
}

#[test]
fn a_rift_needs_the_town_the_tier_and_something_to_open_it_with() {
    let mut w = town();
    let out_there = join(&mut w, WILDS, 80, &FLAGS, 3);
    assert_eq!(
        open(&mut w, out_there, OPEN_KEYSTONE),
        vec![(refused::NO_STATUE, 0)]
    );
    let young = join(&mut w, TOWN, 69, &FLAGS, 3);
    assert_eq!(
        open(&mut w, young, OPEN_KEYSTONE),
        vec![(refused::TIER_LOCKED, u32::from(db().rifts.unlock_tier))]
    );
    assert_eq!(keystone(&w, young), 3, "a refusal costs nothing");

    let a = join(&mut w, TOWN, 80, &FLAGS, 0);
    assert_eq!(
        open(&mut w, a, OPEN_KEYSTONE),
        vec![(refused::NO_KEYSTONE, 0)]
    );
    assert_eq!(
        open(&mut w, a, OPEN_NORMAL).first().map(|r| r.0),
        Some(refused::NO_MATERIAL)
    );
    assert!(w.transfers().is_empty());

    // A rift key opens a normal rift and is spent.
    let key = db().rifts.key_material.unwrap();
    let mut s = w.avatars().sheet[usize::from(a)];
    s.inventory.materials[key.index()] = 2;
    w.set_sheet(a, &s);
    assert!(open(&mut w, a, OPEN_NORMAL).is_empty());
    assert_eq!(rift_level(&w), Some(0));
    assert_eq!(
        w.avatars().sheet[usize::from(a)].inventory.materials[key.index()],
        1
    );
}

/// The zone tick stays heap-free in a rift: the halls fill, the clock runs and monsters fight.
#[test]
fn a_rift_ticks_without_allocating() {
    let cfg = ZoneConfig {
        rift: Some(20),
        world_tier: db().rifts.tier,
        ..ZoneConfig::dungeon(9)
    };
    let terrain = ZoneTerrain::generate_dungeon(9, DungeonTheme::from_u8(0));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
    let a = join(&mut w, start, 99, &[], 0);
    let hog = rb_sim_content::ids::MonsterId(db().monsters.find("bristlehog").unwrap() as u16);
    w.spawn_monster(hog, MonsterRank::Elite, 99, start.0 + 2.0, start.1)
        .unwrap();
    for _ in 0..20 {
        w.tick();
    }
    assert_eq!(status(&w).unwrap().phase, RiftPhase::Waiting);
    let mut hurt = 0_u32;
    // Through the moment the halls fill.
    let info = allocation_counter::measure(|| {
        for _ in 0..800 {
            w.tick();
            hurt += w
                .events()
                .iter()
                .filter(|e| e.kind == ZoneEventKind::Damage && e.other == a)
                .count() as u32;
        }
    });
    assert_eq!(info.count_total, 0, "the tick allocated: {info:?}");
    assert_eq!(status(&w).unwrap().phase, RiftPhase::Running);
    assert!(hurt > 0, "nothing fought");
}
