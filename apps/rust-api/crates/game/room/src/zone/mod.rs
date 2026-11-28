//! `ZoneRoom` (`docs/specs/mmo.md` §6.2): one zone instance on a `ZoneWorld`. Same rules as
//! [`crate::Room`]: synchronous, clockless, alloc-free after `new`, built and freed on the side
//! runtime. It runs the world, the sessions, the saves and the lifecycle (P9), the zone wire
//! protocol: tick inputs, actions, interest and `ZEntity` records (P10), and kicks and local chat
//! (say, yell) from P14.

mod config;
mod gear;
mod net;
mod record;
mod room;

pub use config::{ARENA_PLAYERS, ArenaRoster, ZoneRoomConfig, ZoneStateRecord};
pub use rb_sim_world::zone::systems::quests::WarReport;
pub use record::{
    ArenaOutcome, AvatarRecord, EntryPoint, InlineStr, LocalChat, PK_KILLS_KEPT, PkKillRow,
    PkRecord, Retired, SatchelSpot, SaveReason, SaveTicket, SocialCtl, TradeTicket, TransferCtl,
    TransferTicket, TransferTo, ZoneEffect, ZoneJoin, ZoneJoinError,
};
pub use room::{DRAIN_PER_TICK, SAY_RANGE, TRANSFER_WAIT_S, WAR_REPORT_S, ZoneRoom, ZoneStatus};
