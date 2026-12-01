//! What the use cases need from the outside; `infra` and `rb_app` implement them.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_game_ticket::directory::{MatchSpecDto, ZoneInstanceDto};
use rb_game_ticket::mmo::{
    CharacterDto, CharacterSaveDto, RosterDto, TerritoryDto, TransferDto, WarScoreDto, ZoneStateDto,
};
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, DbError, Tx};
use uuid::Uuid;

/// The lease of `rb_mod_characters` (§4.3 steps 1, 3, 4), adapted in `rb_app`
/// (`adapters/zones_characters.rs`).
#[derive(Debug, Clone)]
pub struct Lease {
    /// With the new epoch.
    pub character: CharacterDto,
    /// The handoff save was applied in the lease transaction (M18).
    pub handoff_applied: bool,
}

#[async_trait]
pub trait CharacterLeases: Send + Sync {
    /// Tops up the spare item uid blocks of the game nodes (§8.6). Called early, before
    /// anything of a zone entry is spent, outside any transaction.
    async fn supply_uid_spares(&self) -> Result<(), AppError>;

    /// Makes sure the room of `instance` has an item uid block of its own waiting for the game
    /// node that builds it (§8.6). Called before every ticket into the instance, outside any
    /// transaction.
    async fn supply_room_uids(&self, instance: Uuid) -> Result<(), AppError>;

    /// Locks the member's character, applies `handoff` when it is newer than the last applied
    /// save, bumps the epoch. A character that is not the member's is a not-found error.
    async fn lease(
        &self,
        tx: &mut Tx<'_>,
        user: Uuid,
        id: Uuid,
        handoff: Option<&CharacterSaveDto>,
    ) -> Result<Lease, AppError>;
}

/// A live `zone_instances` row.
#[derive(Debug, Clone)]
pub struct InstanceRow {
    pub id: Uuid,
    pub channel: u16,
    pub kind: u8,
    pub server_id: String,
    pub server_url: String,
    pub seed: u64,
    pub created_at: DateTime<Utc>,
    /// The dungeon key it was opened with (§14.2); empty without one.
    pub key_affixes: Vec<String>,
}

/// The row of a new instance.
#[derive(Debug, Clone)]
pub struct NewInstance<'a> {
    pub id: Uuid,
    pub zone_key: &'a str,
    pub realm: u16,
    pub tier: u8,
    pub channel: u16,
    pub kind: u8,
    pub server_id: &'a str,
    pub server_url: &'a str,
    pub seed: u64,
    /// The party (or solo character) a dungeon or raid instance belongs to.
    pub owner: Option<Uuid>,
    pub key_affixes: &'a [String],
}

#[async_trait]
pub trait InstanceStore: Send + Sync {
    /// Live instances of `(zone_key, realm, tier, owner)`, lowest channel first (`owner` is
    /// `None` for overworld zones, the party for dungeons and raids).
    async fn live(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
        tier: u8,
        owner: Option<Uuid>,
    ) -> Result<Vec<InstanceRow>, DbError>;
    async fn insert(&self, conn: Conn<'_>, i: &NewInstance<'_>) -> Result<(), DbError>;
    /// Live → closed (its room is gone).
    async fn close(&self, conn: Conn<'_>, id: Uuid) -> Result<(), DbError>;
    /// Increments the persistent `zone_state` epoch for `(zone_key, realm)` and returns the
    /// stored state at the new epoch (§5.4, P23).
    async fn bump_zone_state_epoch(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
    ) -> Result<ZoneStateDto, DbError>;
    /// Reads the stored `zone_state` for `(zone_key, realm)` without changing its epoch.
    async fn load_zone_state(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
    ) -> Result<Option<ZoneStateDto>, DbError>;
    /// Writes `state` to `zone_state` when `(epoch, seq)` is newer than the stored row (M7).
    async fn save_zone_state(&self, conn: Conn<'_>, state: &ZoneStateDto) -> Result<bool, DbError>;
}

/// A war whose end is past and that is not settled yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueWar {
    pub zone_key: String,
    pub realm: u16,
    /// Its start minute.
    pub war: u32,
}

/// A due war this transaction holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockedWar {
    pub cup_points: u32,
    /// Summed over the channels, per house.
    pub score: [u64; 3],
}

/// `territory_wars`, `territory_war_scores` and the territory rows of `zone_state` (§15.7).
#[async_trait]
pub trait TerritoryStore: Send + Sync {
    /// Upserts one room's totals under its war; false when not newer, or the war is settled.
    async fn record_score(
        &self,
        tx: &mut Tx<'_>,
        score: &WarScoreDto,
        instance: Uuid,
        ends: DateTime<Utc>,
    ) -> Result<bool, DbError>;
    /// Unsettled wars that ended before `before`, oldest first.
    async fn due(
        &self,
        conn: Conn<'_>,
        before: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<DueWar>, DbError>;
    /// Locks the war for settlement and sums its scores; `None` when settled or locked.
    async fn lock_due(&self, tx: &mut Tx<'_>, war: &DueWar) -> Result<Option<LockedWar>, DbError>;
    async fn territory(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
    ) -> Result<Option<TerritoryDto>, DbError>;
    /// Writes the holder, unless a later war already decided it.
    async fn put_territory(&self, tx: &mut Tx<'_>, t: &TerritoryDto) -> Result<(), DbError>;
    async fn mark_settled(
        &self,
        tx: &mut Tx<'_>,
        war: &DueWar,
        winner: Option<u8>,
        now: DateTime<Utc>,
    ) -> Result<(), DbError>;
    async fn territories(&self, conn: Conn<'_>, realm: u16) -> Result<Vec<TerritoryDto>, DbError>;
}

/// The house cup of `rb_mod_social` (§11.4), adapted in `rb_app`.
#[async_trait]
pub trait HouseCup: Send + Sync {
    /// `points` for `house`, once per `source`, in the caller's transaction.
    async fn award(
        &self,
        tx: &mut Tx<'_>,
        house: u8,
        points: i64,
        source: &str,
        now: DateTime<Utc>,
    ) -> Result<(), AppError>;
}

/// The MMO keys of the shared cache (mmo.md §4.3, §6.4).
#[async_trait]
pub trait ZoneDirectory: Send + Sync {
    /// `mmo:hand:<id>`: the last save of a node that let the character go.
    async fn handoff(&self, character_id: &str) -> Result<Option<CharacterSaveDto>, AppError>;
    /// `mmo:char:<id>:<epoch>` (TTL 120 s): what the node loads at admission.
    async fn put_character(&self, c: &CharacterDto) -> Result<(), AppError>;
    /// `mmo:online:acct:<user>`: the account's live character, if any.
    async fn online_character(&self, user_id: &str) -> Result<Option<String>, AppError>;
    /// Publishes `mmo:kick:<character>` (`Kick{Replaced}`).
    async fn kick(&self, character_id: &str) -> Result<(), AppError>;
    /// `game:zone:<id>`: the node's load of the instance.
    async fn load(&self, instance: Uuid) -> Result<Option<ZoneInstanceDto>, AppError>;
    /// `incr game:zone:<id>:pending` (TTL 10 s): the count with this claim.
    async fn claim(&self, instance: Uuid) -> Result<u32, AppError>;
    /// `game:zone:<id>:skip:<character>`: the instance rejected the character as full.
    async fn skipped(&self, instance: Uuid, character_id: &str) -> Result<bool, AppError>;
    async fn skip(&self, instance: Uuid, character_id: &str) -> Result<(), AppError>;
    /// `incr game:zone:new:<key>:<realm>:<tier>`: true for one caller at a time.
    async fn create_lock(&self, zone_key: &str, realm: u16, tier: u8) -> Result<bool, AppError>;
    async fn release_create_lock(
        &self,
        zone_key: &str,
        realm: u16,
        tier: u8,
    ) -> Result<(), AppError>;
    /// `game:match:<instance>` (TTL 15 min): what the node builds the room from.
    async fn put_spec(&self, spec: &MatchSpecDto) -> Result<(), AppError>;
    /// `GETDEL mmo:transfer:<token>` (§7.2): of two requests with one token, one gets it.
    async fn take_transfer(&self, token: &str) -> Result<Option<TransferDto>, AppError>;
    /// Writes the transfer back (TTL [`rb_game_ticket::mmo::TRANSFER_TTL_S`]) after a lease
    /// that can be retried failed.
    async fn restore_transfer(&self, token: &str, t: &TransferDto) -> Result<(), AppError>;
    /// `game:match:<id>`: the spec of an arena match matchmaking formed.
    async fn spec(&self, match_id: &str) -> Result<Option<MatchSpecDto>, AppError>;
    /// `mmo:territory:<realm>:<zone_key>`: what a node reads at each join (§15.7).
    async fn put_territory(&self, t: &TerritoryDto) -> Result<(), AppError>;
    /// `mmo:world`: the nodes' rooms take the new owner at once.
    async fn publish_territory(&self, t: &TerritoryDto) -> Result<(), AppError>;
    /// `mmo:zone:<realm>:<zone_key>:state`: what the game node loads when building the zone room.
    async fn put_zone_state(&self, state: &ZoneStateDto) -> Result<(), AppError>;
}

/// A game server that can take one more room.
#[derive(Debug, Clone)]
pub struct PickedServer {
    pub server_id: String,
    pub public_url: String,
}

/// What a game node's zone admission compares a client's `Hello` with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerVersions {
    pub content_hash: u64,
    pub zone_fingerprint: u64,
}

#[async_trait]
pub trait ServerPicker: Send + Sync {
    /// Same region, same proto, not draining, the lowest load; `None` when none fits.
    async fn pick(&self, region: &str) -> Result<Option<PickedServer>, AppError>;
    /// The zone content hash and `Hello` fingerprint the game nodes accept: a node that is not
    /// draining first; `None` when no node with zone rooms is up (a release in progress).
    async fn versions(&self) -> Result<Option<ServerVersions>, AppError> {
        Ok(None)
    }
    /// The public URL of a server that is up.
    async fn url_of(&self, server_id: &str) -> Result<Option<String>, AppError>;
    /// The `mmo:roster:*` of every game server that wrote one lately (the online list, §11.6).
    async fn rosters(&self) -> Result<Vec<RosterDto>, AppError> {
        Ok(Vec::new())
    }
}

/// Mints a v2 (zone) join ticket.
pub trait ZoneTicketMinter: Send + Sync {
    /// The ticket, base64url without padding.
    fn mint(
        &self,
        instance: Uuid,
        user: Uuid,
        character: Uuid,
        epoch: u64,
        server_id: &str,
        exp_unix_ms: u64,
    ) -> String;
}
