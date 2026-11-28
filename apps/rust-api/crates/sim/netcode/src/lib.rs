//! Wire messages, input frames, relay blocks, full-state transfer, hash exchange and clock-sync
//! math, the state-sync codec (quantize, delta, interest), plus the client state machine. No I/O, no clock reads, no threads:
//! time is passed in. Compiles for wasm32 (client) and native (room, loadbot).
//! Layout and rules: `docs/specs/server.md` §4, §5.1, §5.10.

mod bits;
mod chat;
mod clock;
mod delta;
mod error;
mod hash;
mod ids;
mod input;
mod interest;
mod msg;
mod quant;
mod relay;
mod state;
mod sync;
#[cfg(feature = "testkit")]
pub mod testkit;
mod timeline;

pub mod client;
pub mod zone;

pub use bits::{BitReader, BitWriter};
pub use chat::{
    CHAT_FROM_MAX, CHAT_MAX, CHAT_SEND_MAX, CHAT_TAG_MAX, CHAT_TEXT_BYTES, CHAT_TEXT_CHARS, Chat,
    ChatChannel, ChatSend,
};
pub use clock::{ClockSync, LeadController};
pub use delta::{
    DELTA_HEADER, DeltaHeader, DeltaReader, DeltaWriter, NO_OWN_ID, REMOVE_BITS, Record,
};
pub use error::{DecodeError, EncodeError};
pub use hash::{HashCheck, HashRing};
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
pub use quant::{
    EntityView, QEntity, QuantConfig, dequantize, fill_qframe, quantize_one, sync_ids,
};
pub use relay::{
    EncodedBlock, MAX_FRAME_TICKS, MAX_TICK_COMMANDS, RELAY_HEADER_MAX, RELAY_MAX, RelayHeader,
    RelayReader, SysCmd, TICK_BLOCK_MAX, TickInputs, encode_tick_block, to_commands, write_relay,
};
pub use state::{STATE_CHUNK_MAX, STATE_LEN_MAX, StateAssembler, chunk_state};
pub use sync::{SyncClientState, SyncConfig, SyncEncoder};
pub use timeline::TickTimeline;

/// Bump on any wire change (layout, tag, enum order).
pub const NET_PROTO_VERSION: u16 = 1;

/// Hand-maintained: changes with every layout change of §4 (checked by golden vectors in T1).
pub const WIRE_FINGERPRINT: u64 = 0x7262_6e65_7401_0002;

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

/// The online world of a game mode as a client builds it (D11: no decor, masks 0; players enter
/// through `Command::join`). The client only builds it to `load` the room's full state, which
/// carries the match's bots (the room spawns them at tick 0 from the match's bot mask), so the
/// masks here never reach a simulated tick. `seed` comes from the match. `None` for an unknown
/// mode.
/// Mode ids: 1 `arena8`, 2 `duel`, 4 `open` (relay, 60 Hz), 3 `arena8-sync` (state sync, 30 Hz).
pub fn online_world(mode: u16) -> Option<rb_sim_world::WorldConfig> {
    let tick_hz = match mode {
        1 | 2 | 4 => 60,
        3 => 30,
        _ => return None,
    };
    Some(rb_sim_world::WorldConfig {
        seed: 0,
        tick_hz,
        deco_count: 0,
        projectile_cap: rb_sim_contract::PROJECTILE_CAP,
        bot_mask: 0,
        connected_mask: 0,
    })
}

/// The zone world of a zone game mode (mmo.md §6.1): every zone mode is state sync at 20 Hz.
/// `seed`, `world_seed` and the world tier (difficulty) come from the instance; `None` for a
/// mode that is not a zone mode (those have an [`online_world`]).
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
