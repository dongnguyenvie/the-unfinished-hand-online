// Ported from Brushwild (MIT) src/game/rules/*.ts — see THIRD_PARTY_NOTICES.md
//! Action-RPG rules for the MMO-lite zone simulation (`docs/specs/mmo.md` §8.1, §13, §19 P3):
//! stats, damage resolution, item generation and quality, loot tables, bag/equipment/stash
//! inventory operations, class skill trees, and build compilation.
//!
//! Every hot-path function is deterministic (`rb_sim_math`, `Pcg32`) and allocation-free.

pub mod branch;
pub mod build;
pub mod damage;
pub mod inventory;
pub mod items;
pub mod loot;
pub mod mastery;
pub mod sketch;
pub mod stats;
pub mod tree;

use rb_sim_rng::Pcg32;

/// Probability check matching Brushwild's `Rng.chance(p)` (`this.next() < p`).
#[inline]
pub(crate) fn rng_chance(rng: &mut Pcg32, p: f32) -> bool {
    rng.next_f32() < p
}

/// Inclusive integer draw in `[lo, hi]` matching Brushwild's `Rng.int(lo, hi)`.
#[inline]
pub(crate) fn rng_int_u32(rng: &mut Pcg32, lo: u32, hi: u32) -> u32 {
    if hi <= lo {
        return lo;
    }
    lo + rng.below(hi - lo + 1)
}
