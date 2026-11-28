//! `ZoneRoom` (`docs/specs/mmo.md` §6.2): one zone instance on a `ZoneWorld`. Same rules as
//! [`crate::Room`]: synchronous, clockless, alloc-free after `new`, built and freed on the side
//! runtime. It runs the world, the sessions, the saves and the lifecycle (P9) and the zone wire
//! protocol: tick inputs, actions, interest and `ZEntity` records (P10).

mod config;
mod net;
mod record;
mod room;

pub use config::{ZoneRoomConfig, ZoneStateRecord};
pub use record::{
    AvatarRecord, EntryPoint, Retired, SaveReason, SaveTicket, SocialCtl, ZoneEffect, ZoneJoin,
    ZoneJoinError,
};
pub use room::{ZoneRoom, ZoneStatus};
