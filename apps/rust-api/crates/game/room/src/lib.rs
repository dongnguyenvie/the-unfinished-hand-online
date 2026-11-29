//! A zone instance (`zone::ZoneRoom`, mmo.md §6): the authoritative zone world, the input jitter
//! buffers and the state-sync publish (`docs/specs/server.md` §5.3). Synchronous and clockless:
//! the shard passes `now_us` in. No allocation after `ZoneRoom::new` in steady state.

mod arena;
mod config;
#[cfg(feature = "fault-injection")]
mod fault;
mod jitter;
mod outbox;
mod player;
mod room;
pub mod zone;

pub use arena::FrameArena;
pub use config::ModeSpec;
#[cfg(feature = "fault-injection")]
pub use fault::Fault;
pub use jitter::{InputBuffer, LeadWindow};
pub use outbox::{Outbox, OutboxError};
pub use player::SessionParts;
pub use rb_sim_netcode::{MatchId, SessionId};
pub use room::{PublishReport, StepReport};
