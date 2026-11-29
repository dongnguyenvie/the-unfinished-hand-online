//! The static region image of a zone: the instance slot ranges. The wall and spawn-point blocks of
//! the render contract stay empty (a zone draws its terrain from `ZoneChunks`).

use rb_sim_contract::{
    Layout, RangeDesc, STATIC_RANGE_CAP, STATIC_SPAWN_CAP, STATIC_WALL_CAP, SpawnPoint,
    StaticHeader, Wall,
};

/// Word index of a field of a contract struct.
macro_rules! word {
    ($t:ty, $f:ident) => {
        ::core::mem::offset_of!($t, $f) / 4
    };
}
pub(crate) use word;

const WALL_AT: u32 = StaticHeader::SIZE;
const SPAWN_AT: u32 = WALL_AT + STATIC_WALL_CAP * Wall::SIZE;
const RANGE_AT: u32 = SPAWN_AT + STATIC_SPAWN_CAP * SpawnPoint::SIZE;
/// Bytes of the static region; fixed, so it never needs to grow.
pub const STATIC_BYTES: u32 = RANGE_AT + STATIC_RANGE_CAP * RangeDesc::SIZE;

/// Fills `out` (`STATIC_BYTES / 4` words) with slot ranges `(kind, start, count)` only: no walls
/// or spawns (a zone draws its terrain from `ZoneChunks`).
#[cfg(feature = "zone")]
pub fn write_ranges(out: &mut [u32], version: u32, arena_half: f32, ranges: &[(u32, u32, u32)]) {
    out.fill(0);
    let n = ranges.len().min(STATIC_RANGE_CAP as usize);
    for (i, &(kind, start, count)) in ranges[..n].iter().enumerate() {
        let at = (RANGE_AT / 4) as usize + i * RangeDesc::WORDS as usize;
        out[at + word!(RangeDesc, kind)] = kind;
        out[at + word!(RangeDesc, start)] = start;
        out[at + word!(RangeDesc, count)] = count;
    }
    out[word!(StaticHeader, version)] = version;
    out[word!(StaticHeader, arena_half)] = arena_half.to_bits();
    out[word!(StaticHeader, range_count)] = n as u32;
    out[word!(StaticHeader, wall_offset)] = WALL_AT;
    out[word!(StaticHeader, spawn_offset)] = SPAWN_AT;
    out[word!(StaticHeader, range_offset)] = RANGE_AT;
}
