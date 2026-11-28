use rb_game_room::zone::{SocialCtl, ZoneJoin, ZoneRoom};
use rb_game_room::{JoinRequest, Room};
use rb_sim_netcode::{MatchId, SessionId};

// `Social` carries a chat line inline (see `SocialCtl`).
#[allow(clippy::large_enum_variant)]
pub enum ShardCtl {
    Adopt(Box<Room>),
    Join {
        match_id: MatchId,
        req: JoinRequest,
    },
    Leave {
        match_id: MatchId,
        slot: u8,
        session: SessionId,
    },
    /// A zone instance built on the side runtime (mmo.md M1).
    AdoptZone(Box<ZoneRoom>),
    JoinZone {
        instance: MatchId,
        join: ZoneJoin,
    },
    LeaveZone {
        instance: MatchId,
        session: SessionId,
    },
    /// Party, guild and mute changes from the social bus (M11).
    Social {
        instance: MatchId,
        msg: SocialCtl,
    },
    /// Stop accepting `Adopt`; rooms run to the end, then the thread exits.
    Drain,
    /// Rooms get `MatchEnded{aborted}`, then the thread exits.
    Shutdown,
}
