use rb_game_room::zone::{SocialCtl, TransferCtl, ZoneJoin, ZoneRoom};
use rb_sim_netcode::{MatchId, SessionId};

// `Social` carries a chat line inline (see `SocialCtl`).
#[allow(clippy::large_enum_variant)]
pub enum ShardCtl {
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
    /// The answer to a `Handoff` save (mmo.md §7.2).
    Transfer {
        instance: MatchId,
        msg: TransferCtl,
    },
    /// Stop accepting `AdoptZone`; zone rooms move their avatars to another channel (§7.4) and
    /// close, then the thread exits.
    Drain,
    /// Zone rooms save their avatars and go back, then the thread exits.
    Shutdown,
}
