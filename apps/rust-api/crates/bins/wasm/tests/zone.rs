//! `rb_bin_wasm` zone chunk export tests: matches `rb_sim_world` golden chunk hashes and updates
//! chest palettes when sites, finds or dungeon hoards are opened.

use rb_bin_wasm::ZoneChunks;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, DungeonTheme};

#[test]
fn wasm_zone_chunks_match_native_fixture() {
    let fixture = include_str!("../../../sim/world/tests/fixtures/terrain-chunks.txt");
    let mut rows = 0_usize;
    for line in fixture.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(parts.len(), 5, "bad fixture line: {line}");
        let kind = parts[0];
        let seed: i32 = parts[1].parse().unwrap();
        let cx: i32 = parts[2].parse().unwrap();
        let cz: i32 = parts[3].parse().unwrap();
        let want = u64::from_str_radix(parts[4], 16).unwrap();

        let mut zc = match kind {
            "overworld" => ZoneChunks::new(seed),
            "crypt" => ZoneChunks::new_dungeon(seed, DungeonTheme::Crypt as u8),
            "cave" => ZoneChunks::new_dungeon(seed, DungeonTheme::Cave as u8),
            other => panic!("unknown terrain kind: {other}"),
        };
        zc.zone_chunk(cx, cz);
        let got = u64::from(zc.chunk_hash_lo()) | (u64::from(zc.chunk_hash_hi()) << 32);
        assert_eq!(got, want, "{kind} seed={seed} ({cx}, {cz})");
        assert!(zc.max_h() >= zc.min_h());
        rows += 1;
    }
    assert_eq!(rows, 36);
}

#[test]
fn opening_hearthmere_chest_updates_chunk_hash() {
    // Hearthmere chest sits at (0, -12.5), which is inside chunk (0, -1) (`[-32, 0)` in z).
    let mut zc = ZoneChunks::new(DEFAULT_WORLD_SEED);
    zc.zone_chunk(0, -1);
    let closed_hash = zc.chunk_hash();
    zc.zone_open_site(0, 0);
    zc.zone_chunk(0, -1);
    assert_ne!(zc.chunk_hash(), closed_hash);
}
