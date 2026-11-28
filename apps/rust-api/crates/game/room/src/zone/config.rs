use rb_sim_netcode::MatchId;
use rb_sim_world::zone::ZoneConfig;
use rb_sim_world::zone::systems::quests::WorldState;
use rb_sim_world::zone::terrain::ZoneTerrain;

use crate::config::ModeSpec;

/// The persistent state of a zone (§5.4): territory owner, war score and world-event progress
/// that spans restarts, GM flags. Loaded from `mmo:zone:<realm>:<zone_key>:state`, saved through
/// the `zones.save` job with the instance epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoneStateRecord {
    /// Fences the saves of this instance like a character lease (M7).
    pub epoch: u64,
    /// Owning house of a territory zone (§15.2), if any.
    pub owner_house: Option<u8>,
    pub war_score: i32,
    /// GM flags and world-event bits.
    pub flags: u64,
    /// Content world flags and counters set by events and quests (P23).
    pub world: WorldState,
}

/// The most players an arena match has (3v3, §15.8).
pub const ARENA_PLAYERS: usize = 6;

/// Who plays an arena match: the accounts of the matchmaking roster in slot order. Slot `i`
/// plays on side `i % 2`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArenaRoster {
    pub users: [[u8; 16]; ARENA_PLAYERS],
    pub len: u8,
}

impl ArenaRoster {
    /// The roster slot of `user`.
    pub fn slot_of(&self, user: [u8; 16]) -> Option<usize> {
        self.users[..usize::from(self.len).min(ARENA_PLAYERS)]
            .iter()
            .position(|u| *u == user)
    }
}

pub struct ZoneRoomConfig {
    pub instance_id: MatchId,
    pub mode: &'static ModeSpec,
    /// Seed, kind, world tier and pool sizes; `max_avatars` is capped at `mode.slots`.
    pub zone: ZoneConfig,
    /// The zone's collision grid, heights, sites and gates (built on the side runtime).
    /// The zone's collision grid, heights, sites and gates (built on the side runtime).
    pub terrain: ZoneTerrain,
    /// High 24 bits of every item uid this room issues (§8.6).
    pub uid_block: u64,
    pub state: ZoneStateRecord,
    /// 600 (30 s at 20 Hz).
    pub save_every_ticks: u32,
    /// 200 (10 s): the avatar stays in the world, standing still, then is saved and removed.
    pub reconnect_grace_ticks: u32,
    /// 12 000 (10 min); 0 = never (jail).
    pub empty_close_ticks: u32,
    /// `Content::hash` of the bundle the room runs (`ZoneWelcome.content_hash`).
    pub content_hash: u64,
    /// The content zone this instance is (its areas, NPCs and events, P15); none: no quest
    /// content runs here.
    pub content_zone: Option<rb_sim_content::ids::ZoneId>,
    /// Dedicated event instance (`ev:<zx>:<zz>:…`, P23): the event and the minute
    /// (unix ms / 60 000) its one run starts.
    pub event_instance: Option<(rb_sim_content::ids::EventId, u32)>,
    /// An arena match (§15.8, P28; `zone.arena` is set): only these accounts join, nothing is
    /// saved and the room ends with the result.
    pub arena: Option<ArenaRoster>,
}

impl ZoneRoomConfig {
    /// The §6.2 defaults.
    pub fn new(
        instance_id: MatchId,
        mode: &'static ModeSpec,
        zone: ZoneConfig,
        terrain: ZoneTerrain,
    ) -> Self {
        Self {
            instance_id,
            mode,
            zone,
            terrain,
            uid_block: 0,
            state: ZoneStateRecord::default(),
            save_every_ticks: 600,
            reconnect_grace_ticks: 200,
            empty_close_ticks: 12_000,
            content_hash: 0,
            content_zone: None,
            event_instance: None,
            arena: None,
        }
    }
}
