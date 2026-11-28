//! MMO-lite zone world modules (`docs/specs/mmo.md` §5, §8).

pub mod state;
pub mod systems;
pub mod terrain;
pub mod world;

pub use state::{AiState, MonsterRef, NONE};
pub use systems::behaviors::{Area, Blast, DashMove, Shot, Trap, step_dash};
pub use systems::movement::{AvatarMove, InputFrame, step_avatar};
pub use systems::progression::{Loadout, ProgressOp, ProgressState};
pub use systems::skills::{CastRequest, SKILL_SLOTS, Skills, Tonic};
pub use world::{
    MAX_AVATARS, MAX_MONSTERS, ZoneCommand, ZoneCommandKind, ZoneConfig, ZoneError, ZoneEvent,
    ZoneEventKind, ZoneKind, ZoneWorld, event_flags, miss, telegraph_shape,
};
