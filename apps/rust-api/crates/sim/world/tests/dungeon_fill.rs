//! Door dungeons fill (`docs/specs/mmo.md` §14.2) on the shipped content: an unkeyed crypt or
//! cave gets a pack in each hall and one boss at the band of the zone its door stands in; a
//! rift, the jail, an arena and an event instance are not filled by it; a dungeon whose boss a
//! quest already put in keeps that one boss.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::LazyLock;

use rb_sim_content::common::MonsterRank;
use rb_sim_content::ids::{ClassId, EventId, MonsterId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::systems::zones::entry_point;
use rb_sim_world::zone::terrain::{DungeonRoomKind, DungeonTheme, ZoneTerrain};
use rb_sim_world::zone::{ZoneConfig, ZoneEntry, ZoneWorld};

static CONTENT: LazyLock<Content> = LazyLock::new(|| {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../content/gen/content.bin"
    );
    let bytes =
        std::fs::read(path).expect("content/gen/content.bin missing; run `pnpm generate` first");
    Content::decode(&bytes).expect("valid content.bin")
});

fn db() -> &'static ContentDb {
    &CONTENT.db
}

/// Past the fill delay (3 s at 20 Hz) with some to spare.
const FILL_TICKS: u32 = 70;

/// A dungeon of `theme` with one player of `level` at its entrance.
fn dungeon(cfg: ZoneConfig, theme: u8, level: u8) -> ZoneWorld {
    let terrain = ZoneTerrain::generate_dungeon(cfg.seed as i32, DungeonTheme::from_u8(theme));
    let start = entry_point(&terrain, ZoneEntry::Start, u16::MAX);
    let mut w = ZoneWorld::new(cfg, db(), terrain).unwrap();
    let class = ClassId(db().classes.find("warden").unwrap() as u16);
    let mut uid = 1;
    let mut s = CharacterSheet::new_starter(db(), class, &mut Pcg32::new(5, 1), &mut uid);
    s.level = level;
    w.join_avatar(&s, start.0, start.1).unwrap();
    w
}

fn door(seed: u64, band: [u8; 2]) -> ZoneConfig {
    ZoneConfig {
        delve: true,
        delve_band: band,
        ..ZoneConfig::dungeon(seed)
    }
}

fn run(w: &mut ZoneWorld, ticks: u32) {
    for _ in 0..ticks {
        w.tick();
    }
}

/// Live monsters as `(rank, level, x, z)`.
fn live(w: &ZoneWorld) -> Vec<(MonsterRank, u8, f32, f32)> {
    let m = w.monsters();
    (0..m.used.len())
        .filter(|&i| m.used[i] && !m.life[i].dead)
        .map(|i| (m.info[i].rank, m.info[i].level, m.pos[i].x, m.pos[i].z))
        .collect()
}

fn bosses(w: &ZoneWorld) -> usize {
    live(w).iter().filter(|m| m.0 == MonsterRank::Boss).count()
}

#[test]
fn an_unkeyed_crypt_and_cave_fill_their_halls_and_boss_room_at_the_band() {
    for theme in [0_u8, 1] {
        let mut w = dungeon(door(9 + u64::from(theme), [12, 16]), theme, 14);
        run(&mut w, 10);
        assert!(
            live(&w).is_empty(),
            "theme {theme}: filled before the delay"
        );
        run(&mut w, FILL_TICKS);
        let all = live(&w);
        assert_eq!(bosses(&w), 1, "theme {theme}: {all:?}");
        let roster = db()
            .monster_rules
            .delves
            .iter()
            .find(|d| d.theme == theme)
            .unwrap();
        let boss = {
            let m = w.monsters();
            (0..m.used.len())
                .find(|&i| m.used[i] && m.info[i].rank == MonsterRank::Boss)
                .map(|i| m.info[i].def)
                .unwrap()
        };
        assert_eq!(boss, roster.boss, "theme {theme}: the theme's boss");
        for &(rank, level, _, _) in &all {
            assert!(
                (12..=16).contains(&level),
                "theme {theme}: {rank:?} at level {level}"
            );
            if rank != MonsterRank::Normal {
                assert_eq!(level, 16, "theme {theme}: {rank:?} leads at the band's top");
            }
        }
        let halls: Vec<_> = w
            .terrain()
            .dungeon_rooms()
            .iter()
            .filter(|r| r.kind == DungeonRoomKind::Hall)
            .copied()
            .collect();
        assert!(!halls.is_empty(), "theme {theme}: a layout with halls");
        for h in &halls {
            let n = all
                .iter()
                .filter(|m| {
                    (h.x0 - 4.0..=h.x1 + 4.0).contains(&m.2)
                        && (h.z0 - 4.0..=h.z1 + 4.0).contains(&m.3)
                })
                .count();
            assert!(n > 0, "theme {theme}: an empty hall at ({}, {})", h.x, h.z);
        }
        // Once only.
        let n = all.len();
        run(&mut w, FILL_TICKS * 2);
        assert!(live(&w).len() <= n, "theme {theme}: filled twice");
    }
}

#[test]
fn a_door_without_a_zone_band_takes_its_players_level() {
    let mut w = dungeon(door(21, [0, 0]), 0, 23);
    run(&mut w, FILL_TICKS);
    let all = live(&w);
    assert_eq!(bosses(&w), 1);
    assert!(all.iter().all(|m| m.1 == 23), "{all:?}");
}

#[test]
fn a_story_boss_already_in_keeps_the_boss_room_empty() {
    let mut w = dungeon(door(9, [12, 16]), 0, 14);
    let story = MonsterId(db().monsters.find("inkwell").unwrap() as u16);
    let room = *w
        .terrain()
        .dungeon_rooms()
        .iter()
        .find(|r| r.kind == DungeonRoomKind::Boss)
        .unwrap();
    w.spawn_monster(story, MonsterRank::Boss, 16, room.x, room.z)
        .unwrap();
    run(&mut w, FILL_TICKS);
    assert_eq!(bosses(&w), 1, "{:?}", live(&w));
    assert!(live(&w).len() > 1, "the halls still fill");
}

#[test]
fn rifts_the_jail_arenas_and_event_instances_are_not_filled_by_it() {
    // A keystone rift runs key affixes; it fills its halls itself (`rift::populate`) and has no
    // boss until its bar is full.
    let rift = ZoneConfig {
        rift: Some(3),
        world_tier: db().rifts.tier,
        key_affixes: 1,
        ..ZoneConfig::dungeon(9)
    };
    let mut w = dungeon(rift, 0, 60);
    run(&mut w, FILL_TICKS);
    assert_eq!(bosses(&w), 0, "rift: {:?}", live(&w));
    assert!(!live(&w).is_empty(), "rift: its own fill still runs");

    let jail = ZoneConfig {
        jail: true,
        ..ZoneConfig::dungeon(9)
    };
    let mut w = dungeon(jail, 0, 10);
    run(&mut w, FILL_TICKS);
    assert!(live(&w).is_empty(), "jail: {:?}", live(&w));

    let mut w = dungeon(ZoneConfig::arena(9, 2), 0, 10);
    run(&mut w, FILL_TICKS);
    assert!(live(&w).is_empty(), "arena: {:?}", live(&w));

    let mut w = dungeon(ZoneConfig::dungeon(9), 0, 10);
    run(&mut w, FILL_TICKS);
    assert!(
        live(&w).is_empty(),
        "a dungeon room no door opened: {:?}",
        live(&w)
    );

    let mut w = dungeon(door(9, [12, 16]), 0, 14);
    w.set_event_instance(EventId(0), 0);
    run(&mut w, FILL_TICKS);
    assert_eq!(bosses(&w), 0, "event: {:?}", live(&w));
}
