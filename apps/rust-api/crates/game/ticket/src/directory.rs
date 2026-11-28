//! Directory values in Redis (§4.8), JSON written by the API and the game node (D9). Ids are
//! strings: uuids in hyphenated form.

use serde::{Deserialize, Serialize};

/// `game:match:<match_id>`, TTL 15 min.
pub const MATCH_KEY_PREFIX: &str = "game:match:";
pub const MATCH_TTL_S: u64 = 15 * 60;
/// `game:srv:<server_id>`, TTL 6 s, heartbeat every 2 s.
pub const SERVER_KEY_PREFIX: &str = "game:srv:";
pub const SERVER_TTL_S: u64 = 6;
pub const HEARTBEAT_S: u64 = 2;
/// Open rooms (`docs/specs/open-room.md`): `game:open:<match_id>` holds an [`OpenRoomDto`],
/// written by the node (TTL [`SERVER_TTL_S`], rewritten every [`HEARTBEAT_S`], deleted at close).
pub const OPEN_KEY_PREFIX: &str = "game:open:";
/// `game:open:<match_id>:slot:<n>`: the API's `incr` claim of a slot whose ticket may still
/// connect (ticket 30 s + 5 s).
pub const OPEN_CLAIM_TTL_S: u64 = 35;
/// `game:open:new:<mode>:<region>`: the API's `incr` right to make a new open room.
pub const OPEN_NEW_TTL_S: u64 = 5;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RosterSlotDto {
    pub slot: u8,
    pub user_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchSpecDto {
    pub match_id: String,
    /// Game mode id (1 arena8, 2 duel, 3 arena8-sync, 4 open).
    pub mode: u16,
    pub seed: u64,
    pub server_id: String,
    pub roster: Vec<RosterSlotDto>,
    /// Bit i: slot i is a bot for the whole match (D11): the mode's slots the roster leaves
    /// empty, when the mode fills them. Absent (older API) = no bots.
    #[serde(default)]
    pub bots: u8,
    pub created_unix_ms: u64,
    /// A zone instance (mmo.md §6.4): the zone the room runs. Absent for a match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<ZoneSpecDto>,
}

/// What a node needs to build a zone room, beside the mode and seed of [`MatchSpecDto`]
/// (`zone_instances` row, mmo.md §5.2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneSpecDto {
    /// `ow:<zx>:<zz>`, `dg:<site>:<n>`, … (§5.1).
    pub zone_key: String,
    pub realm: u16,
    /// World tier 1..=4 (§14.1).
    pub tier: u8,
    /// 1.. per `(zone_key, realm, tier)`.
    pub channel: u16,
    /// `zone_instances.kind`: 0 overworld, 1 dungeon, 2 raid, 3 arena, 4 jail, 5 rift, 6 boss, 7 event.
    pub kind: u8,
    /// The terrain seed (`MMO_WORLD_SEED`, §5.1); the same for every zone.
    pub world_seed: i32,
    /// The instance's dungeon key affixes (`zone_instances.key_affixes`, §14.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key_affixes: Vec<String>,
}

/// `game:zone:<instance_id>`: a zone room's load, written by the node every [`HEARTBEAT_S`]
/// (TTL [`SERVER_TTL_S`]) and read by placement (mmo.md §6.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZoneInstanceDto {
    pub players: u32,
    /// The node's hard cap.
    pub capacity: u32,
    /// Placement fills up to this.
    pub soft_cap: u32,
    /// False while closing or draining.
    pub accepting: bool,
    pub step_p99_us: u32,
    pub updated_unix_ms: u64,
}

/// The terrain seed every zone of the world shares ([`ZoneSpecDto::world_seed`]): the API writes
/// it, the node builds the terrain from it. Equals `rb_sim_world`'s `DEFAULT_WORLD_SEED` (a host
/// test checks it).
pub const WORLD_SEED: i32 = 20_261_123;

/// `game:zone:<id>`.
pub const ZONE_KEY_PREFIX: &str = "game:zone:";
/// `game:zone:<id>:pending`: the API's `incr` count of tickets not yet connected.
pub const ZONE_PENDING_TTL_S: u64 = 10;
/// `game:zone:new:<zone_key>:<realm>:<tier>`: the API's `incr` right to create an instance.
pub const ZONE_NEW_TTL_S: u64 = 5;
/// `game:zone:<id>:skip:<character>`: placement skips an instance that rejected the character
/// as full (§6.4 point 3).
pub const ZONE_SKIP_TTL_S: u64 = 10;

pub fn zone_key(instance_id: &str) -> String {
    format!("{ZONE_KEY_PREFIX}{instance_id}")
}

pub fn zone_pending_key(instance_id: &str) -> String {
    format!("{ZONE_KEY_PREFIX}{instance_id}:pending")
}

pub fn zone_skip_key(instance_id: &str, character_id: &str) -> String {
    format!("{ZONE_KEY_PREFIX}{instance_id}:skip:{character_id}")
}

pub fn zone_new_key(zone_key: &str, realm: u16, tier: u8) -> String {
    format!("{ZONE_KEY_PREFIX}new:{zone_key}:{realm}:{tier}")
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerStatusDto {
    pub server_id: String,
    pub region: String,
    pub public_url: String,
    pub proto: u16,
    pub rooms: u32,
    pub capacity: u32,
    pub players: u32,
    pub draining: bool,
    pub updated_unix_ms: u64,
}

/// The node's view of an open room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenRoomDto {
    /// Bit i: a human holds slot i (connected, inside the reconnect grace, or joining).
    pub seats: u8,
    /// The match ended: no new player.
    pub ended: bool,
    pub updated_unix_ms: u64,
}

pub fn open_room_key(match_id: &str) -> String {
    format!("{OPEN_KEY_PREFIX}{match_id}")
}

pub fn open_slot_key(match_id: &str, slot: u8) -> String {
    format!("{OPEN_KEY_PREFIX}{match_id}:slot:{slot}")
}

pub fn open_new_key(mode: &str, region: &str) -> String {
    format!("{OPEN_KEY_PREFIX}new:{mode}:{region}")
}

pub fn match_key(match_id: &str) -> String {
    format!("{MATCH_KEY_PREFIX}{match_id}")
}

pub fn server_key(server_id: &str) -> String {
    format!("{SERVER_KEY_PREFIX}{server_id}")
}
