//! Wire messages, input frames, clock-sync math, interest and the zone protocol (`zone`: codec,
//! encoder, the client's replica and prediction). No I/O, no clock reads, no threads: time is
//! passed in. Compiles for wasm32 (client) and native (room, loadbot).
//! Layout and rules: `docs/specs/server.md` §4, §5.1, §5.10.

mod bits;
mod chat;
mod clock;
mod delta;
mod error;
mod ids;
mod input;
mod interest;
mod msg;
mod timeline;

pub mod zone;

pub use bits::{BitReader, BitWriter};
pub use chat::{
    CHAT_FROM_MAX, CHAT_MAX, CHAT_SEND_MAX, CHAT_SHARE_BYTES, CHAT_SHARE_CLOSE, CHAT_SHARE_OPEN,
    CHAT_TAG_MAX, CHAT_TEXT_BYTES, CHAT_TEXT_CHARS, Chat, ChatChannel, ChatLoc, ChatSend,
};
pub use clock::{ClockSync, LeadController};
pub use delta::{DELTA_HEADER, DeltaHeader, NO_OWN_ID};
pub use error::{DecodeError, EncodeError};
pub use ids::{MatchId, SessionId};
pub use input::{
    BUTTONS_DEFINED, INPUT_HEADER, Inbound, InputFrame, InputPacket, MAX_REDUNDANCY, decode_input,
    encode_input, sanitize,
};
pub use interest::{Grid, select_top};
pub use msg::{
    Control, Hello, Kick, KickReason, Leave, MatchEvent, MsgTag, NetMode, Ping, Pong, Reject,
    RejectCode, ResyncReason, ResyncRequest, RosterEntry, StateChunk, Welcome, decode_control,
    encode_control, peek_tag,
};
pub use timeline::TickTimeline;

/// Bump on any wire change (layout, tag, enum order).
pub const NET_PROTO_VERSION: u16 = 1;

/// Hand-maintained: changes with every layout change of §4 (checked by golden vectors in T1).
pub const WIRE_FINGERPRINT: u64 = 0x7262_6e65_7401_0004;

/// The `Hello.fingerprint`: render contract, wire layout and gameplay rules. Two builds that
/// differ in any of them never share a room.
pub const fn net_fingerprint() -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    h = mix(h, rb_sim_contract::CONTRACT_FINGERPRINT);
    h = mix(h, WIRE_FINGERPRINT);
    h = mix(h, rb_sim_world::RULES_VERSION as u64);
    h
}

pub(crate) const fn mix(mut h: u64, v: u64) -> u64 {
    let mut i = 0;
    while i < 8 {
        h ^= (v >> (i * 8)) & 0xFF;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    h
}

/// The zone world of a zone game mode (mmo.md §6.1): every zone mode is state sync at 20 Hz.
/// `seed`, `world_seed` and the world tier come from the instance; `None` for a
/// mode that is not a zone mode.
/// Mode ids: 5 `zone` (overworld channel, 120 players), 6 `dungeon` (5), 7 `raid` (20, also boss
/// lairs), 8–10 `arena1`..`arena3` (1v1 to 3v3, §15.8), 11 `rift` (5).
pub fn online_zone(mode: u16) -> Option<rb_sim_world::zone::ZoneConfig> {
    use rb_sim_world::zone::ZoneConfig;
    let (base, avatars) = match mode {
        5 => (ZoneConfig::overworld(0), 120),
        6 | 11 => (ZoneConfig::dungeon(0), 5),
        7 => (ZoneConfig::dungeon(0), 20),
        8 => (ZoneConfig::arena(0, 2), 2),
        9 => (ZoneConfig::arena(0, 4), 4),
        10 => (ZoneConfig::arena(0, 6), 6),
        _ => return None,
    };
    Some(ZoneConfig {
        max_avatars: avatars,
        ..base
    })
}

/// The tick rate of every zone mode (mmo.md §0).
pub const ZONE_TICK_HZ: u16 = 20;
