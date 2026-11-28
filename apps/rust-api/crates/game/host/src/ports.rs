//! What the game node needs from the outside (§16.3). Adapters live in `rb_game_app`.

use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use rb_game_room::MatchResult;
use rb_game_ticket::JoinClaims;
use rb_game_ticket::directory::{ZoneInstanceDto, ZoneSpecDto};
use rb_game_ticket::mmo::{CharacterDto, CharacterSaveDto, CharacterSavePairDto};
use rb_sim_content::ContentDb;
use rb_sim_netcode::{MatchId, RejectCode};

#[derive(Debug, thiserror::Error)]
pub enum PortError {
    #[error("unavailable: {0}")]
    Unavailable(String),
    #[error("bad data: {0}")]
    BadData(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchSpec {
    pub match_id: MatchId,
    pub mode: u16,
    pub seed: u64,
    pub server_id: String,
    pub roster: Vec<(u8, [u8; 16])>,
    /// Bit i: slot i is a bot for the whole match (D11).
    pub bots: u8,
    pub created_unix_ms: u64,
    /// A zone instance (mmo.md §6.4); `None` for a match.
    pub zone: Option<ZoneSpecDto>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerStatus {
    pub server_id: String,
    pub region: String,
    pub public_url: String,
    pub proto: u16,
    pub rooms: u32,
    pub capacity: u32,
    pub players: u32,
    pub draining: bool,
    pub unix_ms: u64,
}

pub trait JoinVerifier: Send + Sync {
    fn verify(&self, ticket: &[u8], now_unix_ms: u64) -> Result<JoinClaims, RejectCode>;
}

/// An open room as the API sees it (`docs/specs/open-room.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpenRoom {
    /// Bit i: a human holds slot i (`RoomEffect::Seats`).
    pub seats: u8,
    pub ended: bool,
    pub unix_ms: u64,
}

#[async_trait::async_trait]
pub trait RoomDirectory: Send + Sync {
    async fn match_spec(&self, id: &MatchId) -> Result<Option<MatchSpec>, PortError>;
    async fn heartbeat(&self, s: &ServerStatus, ttl: Duration) -> Result<(), PortError>;
    /// Writes the seats of open room `id` with `ttl`; `None` removes them (the room closed).
    async fn open_room(
        &self,
        id: &MatchId,
        room: Option<&OpenRoom>,
        ttl: Duration,
    ) -> Result<(), PortError>;
    /// Writes `game:zone:<id>` (mmo.md §6.4) with `ttl`; `None` removes it (the room closed).
    /// A node without zone rooms never calls it.
    async fn zone_instance(
        &self,
        _id: &MatchId,
        _load: Option<&ZoneInstanceDto>,
        _ttl: Duration,
    ) -> Result<(), PortError> {
        Ok(())
    }
}

/// At-least-once, idempotent by `match_id`.
#[async_trait::async_trait]
pub trait MatchResultSink: Send + Sync {
    async fn record(&self, r: &MatchResult) -> Result<(), PortError>;
}

/// Declared now, used in M7.
#[async_trait::async_trait]
pub trait ReplayStore: Send + Sync {
    async fn append(&self, match_id: &MatchId, chunk: Bytes) -> Result<(), PortError>;
    async fn finish(&self, match_id: &MatchId) -> Result<(), PortError>;
}

/// `mmo:char:<id>:<epoch>`, written by the API at `/enter` (mmo.md §4.3).
#[async_trait::async_trait]
pub trait CharacterSource: Send + Sync {
    async fn load(
        &self,
        character_id: &[u8; 16],
        epoch: u64,
    ) -> Result<Option<CharacterDto>, PortError>;
}

/// The `characters.save` and `characters.save-pair` jobs (§4.4): at-least-once, fenced by
/// epoch and seq in the worker.
#[async_trait::async_trait]
pub trait SaveSink: Send + Sync {
    async fn save(&self, save: &CharacterSaveDto) -> Result<(), PortError>;
    /// A trade commit (§16.2): both saves in one job, applied in one transaction.
    async fn save_pair(&self, pair: &CharacterSavePairDto) -> Result<(), PortError>;
}

/// `mmo:hand:<id>` (§4.4, M18): the last save of a character that left, read by the next
/// `/enter` before its job may have run.
#[async_trait::async_trait]
pub trait HandoffStore: Send + Sync {
    async fn put(&self, save: &CharacterSaveDto, ttl: Duration) -> Result<(), PortError>;
}

/// `mmo:online:<character>` and `mmo:online:acct:<user>` (§4.5), ids as hyphenated uuids.
#[async_trait::async_trait]
pub trait Presence: Send + Sync {
    /// Sets (or refreshes) both keys with `ttl`.
    async fn online(
        &self,
        character_id: &str,
        user_id: &str,
        ttl: Duration,
    ) -> Result<(), PortError>;
    /// Removes both keys; the account key only while it still names this character.
    async fn offline(&self, character_id: &str, user_id: &str) -> Result<(), PortError>;
}

/// `incr mmo:uidblock` (§8.6): one item-uid block per zone room.
#[async_trait::async_trait]
pub trait UidBlocks: Send + Sync {
    async fn take(&self) -> Result<u64, PortError>;
}

/// What zone rooms need (mmo.md P9). A node without them rejects zone tickets.
#[derive(Clone)]
pub struct ZoneProviders {
    pub characters: Arc<dyn CharacterSource>,
    pub saves: Arc<dyn SaveSink>,
    pub handoff: Arc<dyn HandoffStore>,
    pub presence: Arc<dyn Presence>,
    pub uids: Arc<dyn UidBlocks>,
    /// Loaded once at start (`GAME_CONTENT_PATH`, §6.3).
    pub content: &'static ContentDb,
    /// `MMO_AFK_XP` (§13.2): rooms allow AFK meditation. Off by default.
    pub afk_xp: bool,
}

#[derive(Clone)]
pub struct Providers {
    pub verifier: Arc<dyn JoinVerifier>,
    pub directory: Arc<dyn RoomDirectory>,
    pub results: Arc<dyn MatchResultSink>,
    pub replays: Arc<dyn ReplayStore>,
    pub unix_ms: Arc<dyn Fn() -> u64 + Send + Sync>,
    pub zones: Option<ZoneProviders>,
}
