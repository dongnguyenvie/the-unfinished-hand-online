use rb_sim_netcode::MatchId;
use rb_sim_world::zone::ZoneConfig;
use rb_sim_world::zone::terrain::ZoneTerrain;

use crate::config::ModeSpec;

/// The persistent state of a zone (§5.4): territory owner, war score and world-event progress
/// that spans restarts, GM flags. Loaded from `mmo:zone:<zone_key>:state`, saved through the
/// `zone.save` job with the instance epoch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoneStateRecord {
    /// Fences the saves of this instance like a character lease (M7).
    pub epoch: u64,
    /// The house that holds the zone (§15.7); `None` = unclaimed.
    pub owner_house: Option<u8>,
    pub war_score: i32,
    /// GM flags and world-event bits.
    pub flags: u64,
}

pub struct ZoneRoomConfig {
    pub instance_id: MatchId,
    pub mode: &'static ModeSpec,
    /// Seed, kind, world tier and pool sizes; `max_avatars` is capped at `mode.slots`.
    pub zone: ZoneConfig,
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
        }
    }
}
