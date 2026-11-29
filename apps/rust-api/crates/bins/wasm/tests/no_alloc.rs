//! T4 for the wasm layer, built natively: the terrain export. (`ZoneSim`'s no-alloc test is in
//! zone_sim.rs.)

use allocation_counter::measure;
use rb_bin_wasm::ZoneChunks;

#[test]
fn the_counter_sees_allocations() {
    assert!(measure(|| drop(std::hint::black_box(vec![1u8; 64]))).count_total > 0);
}

#[test]
fn zone_chunks_wasm_export_does_not_allocate() {
    let mut zc = ZoneChunks::new(20_261_123);
    zc.zone_chunk(0, 0);
    let info = measure(|| {
        for cz in -2..=1 {
            for cx in -2..=1 {
                let n = zc.zone_chunk(cx, cz);
                std::hint::black_box((n, zc.chunk_hash_lo(), zc.chunk_hash_hi()));
            }
        }
    });
    assert_eq!(info.count_total, 0, "{info:?}");
}
