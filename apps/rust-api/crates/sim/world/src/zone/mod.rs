//! MMO-lite zone world modules (`docs/specs/mmo.md` §5, §8).

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod alloc_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod ally_effect_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod blank_page_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod bramble_tests;
#[cfg(test)]
mod branch_mechanic_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod capstone_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod cyborg_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod emberwright_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod footwork_tests;
#[cfg(test)]
mod formation_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod frost_ink_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod glossator_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod great_beast_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod kiln_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod lead_lash_tests;
#[cfg(test)]
mod needle_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod order_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod pack_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod placed_rule_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod red_pen_tests;
#[cfg(test)]
mod resource_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod run_cast_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod sketch_guard_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod skill_rule_tests;
pub mod state;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod storm_nib_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod stride_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod strider_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod switches_tests;
pub mod systems;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tamer_tests;
pub mod terrain;
#[cfg(test)]
mod tether_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod treasure_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod variety_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod warden_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod wind_tests;
pub mod world;

pub use state::{AiState, HazardKind, MonsterRef, NONE};

/// Bump on any change to the zone rules that the client's prediction or the wire depends on
/// (`docs/specs/mmo.md` §9: part of the zone fingerprint).
pub const ZONE_RULES_VERSION: u32 = 3;
pub use systems::behaviors::{Area, Blast, DashMove, Shot, Trap, step_dash};
pub use systems::crafting::{
    CodexBitset, CraftLedgerEntry, CraftOp, CraftProgress, FlagBitset, MAX_CRAFT_LEDGER,
};
pub use systems::economy::{GoldFlows, GoldReason};
pub use systems::movement::{AvatarMove, InputFrame, step_avatar};
pub use systems::progression::{LOADOUTS, Loadout, MeditationView, ProgressOp, ProgressState};
pub use systems::skills::{
    AvatarMotion, CastRequest, EVADE_COOLDOWN, EVADE_DISTANCE, EVADE_SPEED, SKILL_SLOTS, Skills,
    TONIC_COOLDOWN, TONIC_HEAL, TONIC_MEND, TONIC_MEND_SECONDS, TONIC_RESOURCE, TONIC_TIER_STEP,
    Tonic,
};
pub use systems::zones::{TransferOut, Transit, ZoneEntry, ZoneTarget};
pub use world::{
    MAX_AVATARS, MAX_MONSTERS, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneError, ZoneEvent,
    ZoneEventKind, ZoneKind, ZoneWorld, event_flags, miss, pack_sign, telegraph_shape,
};
