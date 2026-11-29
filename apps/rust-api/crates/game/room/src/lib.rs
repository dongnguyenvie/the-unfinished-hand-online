//! One match: the authoritative world, the input jitter buffers and the relay or
//! state-sync publish
//! (`docs/specs/server.md` §5.3). Synchronous and clockless: the shard passes `now_us` in.
//! No allocation after `Room::new` in steady state.

mod applied;
mod arena;
mod config;
mod effect;
#[cfg(feature = "fault-injection")]
mod fault;
mod jitter;
mod outbox;
mod player;
mod relay_mode;
mod room;
mod sync_mode;
pub mod zone;

pub use applied::AppliedRing;
pub use arena::FrameArena;
pub use config::{ModeSpec, RoomConfig, RoomDefaults, RoomKind};
pub use effect::{MatchResult, RoomEffect};
#[cfg(feature = "fault-injection")]
pub use fault::Fault;
pub use jitter::{InputBuffer, LeadWindow};
pub use outbox::{Outbox, OutboxError};
pub use player::{JoinRequest, SessionParts};
pub use rb_sim_netcode::{MatchId, SessionId};
pub use room::{PublishReport, Room, RoomJoinError, RoomStatus, StepReport};
