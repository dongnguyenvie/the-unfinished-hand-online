use std::any::Any;

use rb_game_room::zone::{AvatarRecord, SaveTicket, ZoneEffect, ZoneJoin, ZoneJoinError, ZoneRoom};
use rb_game_room::{JoinRequest, Room, RoomEffect, RoomJoinError, SessionParts};
use rb_sim_netcode::{MatchId, SessionId};

/// What a shard hands back to the side runtime. Everything that frees memory travels here (D1).
pub enum Effect {
    RoomStarted {
        shard: u16,
        match_id: MatchId,
    },
    Room {
        shard: u16,
        match_id: MatchId,
        effect: RoomEffect,
    },
    RoomClosed {
        shard: u16,
        room: Box<Room>,
    },
    RoomFailed {
        shard: u16,
        match_id: MatchId,
        tick: u32,
        room: Box<Room>,
        panic: Box<dyn Any + Send>,
    },
    DropSession(SessionParts),
    JoinFailed {
        match_id: MatchId,
        session: SessionId,
        why: RoomJoinError,
        req: JoinRequest,
    },
    ZoneStarted {
        shard: u16,
        instance: MatchId,
    },
    /// Every zone effect but a save.
    Zone {
        shard: u16,
        instance: MatchId,
        effect: ZoneEffect,
    },
    /// A save, in a record from the save pool (mmo.md §4.4); the side runtime sends the box back
    /// to the pool once the job is queued.
    ZoneSave {
        shard: u16,
        instance: MatchId,
        ticket: SaveTicket,
        record: Box<AvatarRecord>,
    },
    /// A record a zone room let go of (freed on the side runtime).
    DropRecord(Box<AvatarRecord>),
    ZoneClosed {
        shard: u16,
        room: Box<ZoneRoom>,
    },
    ZoneFailed {
        shard: u16,
        instance: MatchId,
        tick: u32,
        room: Box<ZoneRoom>,
        panic: Box<dyn Any + Send>,
    },
    ZoneJoinFailed {
        instance: MatchId,
        session: SessionId,
        why: ZoneJoinError,
        join: ZoneJoin,
    },
    /// The shard thread left its loop (after Drain or Shutdown).
    Stopped {
        shard: u16,
    },
}
