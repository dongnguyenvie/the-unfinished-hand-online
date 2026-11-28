use rb_sim_netcode::{Inbound, SessionId};
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::ProgressState;
use rb_sim_world::zone::systems::discover::Journey;
use rb_sim_world::zone::systems::trade::TradeSide;
use rb_sim_world::zone::systems::vendors::Goods;

use crate::config::ModeSpec;
use crate::outbox::Outbox;
use crate::player::SessionParts;
use crate::zone::config::ZoneStateRecord;

/// What a zone room knows of a character (§8.2): the sheet the rules run on (with the bag,
/// the gear and the materials) and the saved values the zone changes. Built from a
/// `CharacterDto` on the side runtime; everything the zone does not simulate yet (stash,
/// quests, mail) stays on the side runtime and is merged back into each save there. Boxed: it travels as `Box<AvatarRecord>` and through the
/// save pool, never allocated or freed on a shard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvatarRecord {
    pub character_id: [u8; 16],
    pub user_id: [u8; 16],
    /// The lease epoch of the record (M7); every save carries it.
    pub epoch: u64,
    pub sheet: CharacterSheet,
    /// Xp into the current level.
    pub xp: u32,
    pub x: f32,
    pub z: f32,
    /// ≤ 0 or not finite: full at load.
    pub hp: f32,
    /// < 0 or not finite: the class's start value.
    pub resource: f32,
    /// Seconds played before this room; a save adds the time in the room.
    pub played_s: u64,
    /// Kills and deaths in this room (the side runtime adds them to the saved tally).
    pub kills: u32,
    pub deaths: u32,
    /// Party id in the zone sim (0 = none).
    pub party: u16,
    /// Tonics carried and their tier (`ZoneWorld::set_potions`).
    pub potions: u16,
    pub potion_tier: u8,
    /// Purse (`gold`, the sim counts in `u32`), vendor `stock_key` (stable per character),
    /// today's stock purchases and the buy-back list.
    pub goods: Goods,
    /// What the avatar found in this zone (site and find indices of this zone's terrain).
    pub journey: Journey,
    /// The satchel on the ground in this zone, if any.
    pub satchel: Option<SatchelSpot>,
    /// Mastery xp, the rested pool, loadouts and meditation counters (`ZoneWorld::progression`).
    pub progress: ProgressState,
}

/// Gold a death dropped (`stakes::Satchel` without its drop id).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SatchelSpot {
    pub x: f32,
    pub z: f32,
    pub n: u32,
}

/// The trade half of a save (P20): the side runtime joins the two halves with the same `id`
/// into one `characters.save-pair` job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeTicket {
    /// The commit id (unique: from the zone's uid counter).
    pub id: u64,
    /// The other character.
    pub partner: [u8; 16],
    /// What this side gave and what it got (`avatar` is the world slot at the commit).
    pub gave: TradeSide,
    pub got: TradeSide,
}

/// Why a save was taken (`rb_game_ticket::mmo::SaveReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveReason {
    /// Every `save_every_ticks`.
    Periodic,
    /// Level up (and later rare loot): taken at once.
    Priority,
    /// The avatar left the world (after the reconnect grace, or the room closed).
    Leave,
    /// The node shuts down.
    Drain,
}

/// One save to take: the shard fills a pooled `AvatarRecord` from the room
/// ([`crate::zone::ZoneRoom::write_save`]) when it forwards this, so the record leaves the shard
/// without an allocation (§4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveTicket {
    /// The room's avatar slot (valid until the effect is sent).
    pub slot: u16,
    pub character_id: [u8; 16],
    pub epoch: u64,
    /// 1, 2, … within the epoch.
    pub seq: u64,
    pub reason: SaveReason,
    /// The seq of this character's last trade save (0 = none this lease): the worker applies
    /// this save only once that one is applied, so a later save can never land without the
    /// trade it builds on (`docs/decisions.md`, P20).
    pub requires_seq: u64,
    /// Set on the two saves of a trade commit.
    pub trade: Option<TradeTicket>,
}

/// What a zone room hands the side runtime (besides retired boxes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ZoneEffect {
    /// A character entered the world (presence: `mmo:online:*`).
    Entered {
        character_id: [u8; 16],
        user_id: [u8; 16],
        epoch: u64,
    },
    Save(SaveTicket),
    /// The avatar is out of the world; its `Leave` save was queued before this.
    Left {
        character_id: [u8; 16],
        epoch: u64,
    },
    /// The zone state (§5.4), with its seq within the instance epoch.
    ZoneStateSave {
        state: ZoneStateRecord,
        seq: u64,
    },
    /// The room closed (empty, or aborted); the last effect of a room.
    Closed,
}

/// Where a joining avatar appears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EntryPoint {
    /// The saved position of the record.
    Saved,
    /// A gate or a door (zone transfer, §7).
    At { x: f32, z: f32 },
}

/// A session joining a zone room. On an error it comes back whole (D1).
pub struct ZoneJoin {
    pub session: SessionId,
    pub character: Box<AvatarRecord>,
    /// The lease epoch of the ticket (equals `character.epoch`).
    pub epoch: u64,
    pub entry: EntryPoint,
    pub input: rtrb::Consumer<Inbound>,
    pub outbox: Box<dyn Outbox>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ZoneJoinError {
    /// Every avatar slot (the mode's hard cap) is taken.
    #[error("the zone is full")]
    Full,
    /// The character is here with a newer lease: this ticket is stale.
    #[error("the character is already here with a newer lease")]
    Duplicate,
    #[error("the zone room is closed")]
    Closed,
}

/// Memory a zone room gives back, freed on the side runtime (D1).
pub enum Retired {
    Session(SessionParts),
    Record(Box<AvatarRecord>),
}

/// Party, guild, faction and mute changes from the social bus (M11). P9 applies parties; the
/// rest comes with chat (phase P13 wires the bus).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialCtl {
    /// 0 = no party.
    Party { character_id: [u8; 16], party: u16 },
}

/// Is `mode` a zone mode (`RoomKind::Zone`)?
pub(crate) fn is_zone(mode: &ModeSpec) -> bool {
    mode.kind == crate::config::RoomKind::Zone
}
