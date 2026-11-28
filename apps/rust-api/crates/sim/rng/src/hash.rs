// Ported from Brushwild (MIT) src/core/rng.js — see THIRD_PARTY_NOTICES.md

const INV_U32: f32 = 1.0 / 4_294_967_296.0;
const BELOW_ONE: f32 = f32::from_bits(0x3f7f_ffff);

/// Converts a 32-bit unsigned integer into `[0.0, 1.0)` in IEEE-754 `f32`, clamping the top 128
/// `u32` values that would otherwise round to `1.0`.
#[inline]
pub fn u32_to_01(v: u32) -> f32 {
    let f = (v as f32) * INV_U32;
    if f >= 1.0 { BELOW_ONE } else { f }
}

/// Deterministic 2D integer hash (`procedural-rpg` `hashInt`), identical bit-for-bit to the
/// JavaScript `Math.imul` implementation.
#[inline]
pub const fn hash_int(x: i32, y: i32, seed: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d)
        ^ (y as u32).wrapping_mul(0x1656_67b1)
        ^ (seed as u32).wrapping_mul(0x9e37_79b1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

/// Spatial hash in `[0.0, 1.0)` (`procedural-rpg` `hash01`).
#[inline]
pub fn hash01(x: i32, y: i32, seed: i32) -> f32 {
    u32_to_01(hash_int(x, y, seed))
}

/// Deterministic `mulberry32` stream (`procedural-rpg` `mulberry32`), used by dungeon layout
/// generation so room carving matches the reference seed-for-seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mulberry32 {
    state: u32,
}

impl Mulberry32 {
    #[inline]
    pub const fn new(seed: i32) -> Self {
        Self { state: seed as u32 }
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        u32_to_01(self.next_u32())
    }
}
