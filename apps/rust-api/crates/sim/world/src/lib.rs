//! The zone world of the MMO (`zone`), its RPG rules (`rpg`) and the state hash. Deterministic,
//! and allocation-free after construction.

// SoA systems index several parallel arrays with one entity index.
#![allow(clippy::needless_range_loop)]

mod hash;
pub mod rpg;
pub mod zone;

pub use hash::StateHasher;

/// Part of the network fingerprint (`rb_sim_netcode::zone::zone_fingerprint`). It was the arena's
/// rules version; kept at 1 so the zone fingerprint did not change when the arena was removed. Bump
/// `zone::ZONE_RULES_VERSION` for a zone rule change.
pub const RULES_VERSION: u32 = 1;
