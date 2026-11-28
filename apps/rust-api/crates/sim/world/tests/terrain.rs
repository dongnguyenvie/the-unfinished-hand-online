//! MMO P4 terrain tests: Hearthmere layout, overworld and dungeon generation, 128 KiB collision
//! bitgrid, circle sliding, line of sight, and the golden chunk hashes shared with the wasm parity
//! check (`scripts/check-terrain-parity.mjs`).

use std::path::PathBuf;

use rb_sim_world::zone::terrain::{
    BiomeId, ChunkData, DEFAULT_WORLD_SEED, DungeonGen, DungeonRoomKind, DungeonTheme, PropId,
    SiteKind, TerrainWorld, WorldGen, ZoneAreaKind, ZoneTerrain,
};

const OVERWORLD_COORDS: [(i32, i32); 26] = [
    (-2, -2),
    (-1, -2),
    (0, -2),
    (1, -2),
    (-2, -1),
    (-1, -1),
    (0, -1),
    (1, -1),
    (-2, 0),
    (-1, 0),
    (0, 0),
    (1, 0),
    (-2, 1),
    (-1, 1),
    (0, 1),
    (1, 1),
    (-8, -8),
    (8, -6),
    (-12, 5),
    (14, 11),
    (-5, 10),
    (6, 6),
    (0, -10),
    (-10, 0),
    (16, -16),
    (-16, 15),
];

const DUNGEON_COORDS: [(i32, i32); 5] = [(0, 0), (1, 0), (0, 1), (1, 1), (2, 2)];

fn compute_expected_rows() -> Vec<String> {
    let mut rows = Vec::with_capacity(OVERWORLD_COORDS.len() + DUNGEON_COORDS.len() * 2);
    let mut wgen = WorldGen::new(DEFAULT_WORLD_SEED);
    let mut chunk = ChunkData::new();
    for &(cx, cz) in &OVERWORLD_COORDS {
        wgen.generate_chunk(cx, cz, &mut chunk);
        rows.push(format!(
            "overworld {DEFAULT_WORLD_SEED} {cx} {cz} {:016x}",
            chunk.content_hash()
        ));
    }
    let crypt = DungeonGen::new(DEFAULT_WORLD_SEED, DungeonTheme::Crypt);
    for &(cx, cz) in &DUNGEON_COORDS {
        crypt.generate_chunk(cx, cz, &mut chunk);
        rows.push(format!(
            "crypt {DEFAULT_WORLD_SEED} {cx} {cz} {:016x}",
            chunk.content_hash()
        ));
    }
    let cave_seed = DEFAULT_WORLD_SEED + 77;
    let cave = DungeonGen::new(cave_seed, DungeonTheme::Cave);
    for &(cx, cz) in &DUNGEON_COORDS {
        cave.generate_chunk(cx, cz, &mut chunk);
        rows.push(format!(
            "cave {cave_seed} {cx} {cz} {:016x}",
            chunk.content_hash()
        ));
    }
    rows
}

#[test]
fn golden_chunk_hashes_hold_and_are_deterministic() {
    let rows_a = compute_expected_rows();
    let rows_b = compute_expected_rows();
    assert_eq!(rows_a, rows_b);
    assert_eq!(rows_a.len(), 36);

    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/terrain-chunks.txt");
    if std::env::var_os("UPDATE_TERRAIN_FIXTURE").is_some() {
        let mut out = String::from(
            "# Native <-> WASM terrain chunk hashes (mmo.md §5.3).\n\
             # Format: <kind> <seed> <cx> <cz> <fnv1a64_hex>\n\
             # Held natively by `cargo test -p rb_sim_world --test terrain` and in wasm by `scripts/check-terrain-parity.mjs`.\n",
        );
        for row in &rows_a {
            out.push_str(row);
            out.push('\n');
        }
        std::fs::write(&fixture, out).unwrap();
    }

    let text = std::fs::read_to_string(&fixture).unwrap();
    let committed: Vec<&str> = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    assert_eq!(
        committed.len(),
        rows_a.len(),
        "fixture row count mismatch; run with UPDATE_TERRAIN_FIXTURE=1 to refresh"
    );
    for (got, &want) in rows_a.iter().zip(&committed) {
        assert_eq!(got, want);
    }
}

#[test]
fn hearthmere_matches_the_pencil_demo_start() {
    let mut world = TerrainWorld::new(DEFAULT_WORLD_SEED);
    let site = world
        .generator_mut()
        .site_at(0, 0)
        .expect("Hearthmere at (0, 0)");
    assert_eq!(site.kind, SiteKind::Town);
    assert_eq!(site.display_name(), "Hearthmere");
    assert_eq!((site.x, site.z, site.h, site.safe), (0.0, 0.0, 3.0, 30.0));
    assert!(site.town && site.waystone);
    assert_eq!(site.structures().len(), 19);
    assert_eq!(site.structures()[17].prop, PropId::TierStatue);
    assert_eq!(site.structures()[18].prop, PropId::RiftObelisk);
    assert_eq!(site.structures()[0].prop, PropId::Waystone);
    assert_eq!(site.npcs().len(), 4);
    assert_eq!(site.npc_name(&site.npcs()[0]), "Odette");
    assert_eq!(site.npc_name(&site.npcs()[1]), "Bram");
    assert_eq!(site.npc_name(&site.npcs()[2]), "Tamsin");
    assert_eq!(site.npc_name(&site.npcs()[3]), "Pell");

    // `DemoGame` starts at (3.5, 6.5) in Hearthmere plaza (`apps/web/src/features/world/demo-game.ts`).
    let start_h = world.surface(3.5, 6.5);
    assert!(
        (start_h - 3.0).abs() < 0.05,
        "Hearthmere plaza height: {start_h}"
    );
    assert!(world.walkable(3.5, 6.5));
    assert_eq!(world.biome(3.5, 6.5), BiomeId::Meadow);
}

#[test]
fn zone_collision_grid_is_128_kib_and_blocks_structures_and_water() {
    // Full 1024x1024 zone (0, 0) centred on Hearthmere.
    let zone = ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0);
    assert_eq!(zone.collision().origin(), (-512, -512));
    assert_eq!(zone.collision().dimensions(), (1024, 1024));
    assert_eq!(zone.collision().words().len(), 16_384);
    assert_eq!(zone.collision().byte_len(), 128 * 1024);
    assert_eq!(zone.heights().samples().len(), 257 * 257);

    // Plaza around DemoGame start (3.5, 6.5) is walkable; central waystone (0, 0) and chest (0, -12.5) are blocked.
    assert!(zone.is_circle_walkable(3.5, 6.5, 0.36));
    assert!(
        !zone.is_walkable(0.0, 0.0),
        "central waystone must block its cell"
    );
    assert!(
        !zone.is_walkable(0.0, -12.5),
        "town chest must block its cell"
    );

    // Pushing from (0.0, 2.2) into the central waystone at (0, 0) stops outside the blocked cells.
    let (mut x, mut z) = (0.0_f32, 2.2_f32);
    for _ in 0..20 {
        (x, z) = zone.move_circle(x, z, 0.0, -0.2, 0.36);
    }
    assert!(zone.is_walkable(x, z));
    assert!(
        z > 0.8,
        "avatar stopped outside waystone collider: ({x}, {z})"
    );

    // Hearthmere SafeTown, Waystone and border road gates exist.
    assert!(zone.sites().iter().any(|s| s.kind == SiteKind::Town));
    assert!(
        zone.areas()
            .iter()
            .any(|a| a.kind == ZoneAreaKind::SafeTown)
    );
    assert!(
        !zone.gates().is_empty(),
        "zone (0, 0) must expose road border gates"
    );

    // Line of sight holds across Hearthmere plaza and fails when underground.
    assert!(zone.has_line_of_sight(-8.0, 4.5, 0.0, 8.0, 4.5, 0.0));
    assert!(!zone.has_line_of_sight(-8.0, 1.0, 0.0, 8.0, 1.0, 0.0));
}

#[test]
fn dungeon_generator_and_collision_connect_entrance_to_boss() {
    for (seed, theme) in [
        (DEFAULT_WORLD_SEED, DungeonTheme::Crypt),
        (DEFAULT_WORLD_SEED + 77, DungeonTheme::Cave),
    ] {
        let dgen = DungeonGen::new(seed, theme);
        assert!(dgen.rooms().len() >= 3);
        let entrance = dgen.entrance().expect("entrance room");
        let boss = dgen.boss().expect("boss room");
        assert_eq!(entrance.kind, DungeonRoomKind::Entrance);
        assert_eq!(boss.kind, DungeonRoomKind::Boss);
        assert_ne!(entrance.index, boss.index);

        let dzone = ZoneTerrain::generate_dungeon(seed, theme);
        // Outer rim `(0.5, 0.5)` is solid rock; entrance room near its centre (offset from the waystone) is walkable.
        assert!(!dzone.is_walkable(0.5, 0.5));
        assert!(dzone.is_walkable(entrance.x + 2.0, entrance.z));
        assert!(dzone.is_walkable(boss.x, boss.z));
    }
}
