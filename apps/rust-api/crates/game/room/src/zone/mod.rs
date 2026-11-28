//! `ZoneRoom` (`docs/specs/mmo.md` §6.2): one zone instance on a `ZoneWorld`. Same rules as
//! [`crate::Room`]: synchronous, clockless, alloc-free after `new`, built and freed on the side
//! runtime. Phase P9 runs the world, the sessions, the saves and the lifecycle; the zone wire
//! protocol (interest, `ZEntity` records) is phase P10; `publish` sends kicks and local chat
//! (say, yell) from P14.

mod config;
mod record;
mod room;

pub use config::{ZoneRoomConfig, ZoneStateRecord};
pub use record::{
    AvatarRecord, EntryPoint, InlineStr, LocalChat, Retired, SatchelSpot, SaveReason, SaveTicket,
    SocialCtl, TradeTicket, ZoneEffect, ZoneJoin, ZoneJoinError,
};
pub use room::{SAY_RANGE, ZoneRoom, ZoneStatus};
