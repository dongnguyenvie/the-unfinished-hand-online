//! What the game node needs from the outside (§16.3). Adapters live in `rb_game_app`.

use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use rb_game_room::MatchResult;
use rb_game_ticket::JoinClaims;
use rb_game_ticket::directory::{ZoneInstanceDto, ZoneSpecDto};
use rb_game_ticket::mmo::{
    ArenaResultDto, CharacterDto, CharacterFlagDto, CharacterSaveDto, CharacterSavePairDto,
    RiftResultDto, TerritoryDto, TransferDto, WarScoreDto, ZoneStateDto,
};
use rb_sim_content::ContentDb;
use rb_sim_netcode::{ChatChannel, KickReason, MatchId, RejectCode};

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
    /// Persistent zone state (`zones.save`, §5.4, P23).
    async fn save_zone_state(&self, _state: &ZoneStateDto) -> Result<(), PortError> {
        Ok(())
    }
    /// One room's war score (`zones.war-score`, §15.7, P28).
    async fn save_war_score(&self, _score: &WarScoreDto) -> Result<(), PortError> {
        Ok(())
    }
    /// A rated arena match (`arena.result`, §15.8, P28).
    async fn save_arena_result(&self, _result: &ArenaResultDto) -> Result<(), PortError> {
        Ok(())
    }
    /// A finished rift run (`rift.result`, §14.3, P25).
    async fn save_rift_result(&self, _result: &RiftResultDto) -> Result<(), PortError> {
        Ok(())
    }
    /// An anti-cheat flag (`characters.flag`, §16.3, P31).
    async fn flag(&self, _flag: &CharacterFlagDto) -> Result<(), PortError> {
        Ok(())
    }
}

/// `mmo:hand:<id>` (§4.4, M18): the last save of a character that left, read by the next
/// `/enter` before its job may have run.
#[async_trait::async_trait]
pub trait HandoffStore: Send + Sync {
    async fn put(&self, save: &CharacterSaveDto, ttl: Duration) -> Result<(), PortError>;
    /// `mmo:transfer:<token>` (§7.2): what `/v1/mmo/transfer` reads once.
    async fn put_transfer(
        &self,
        token: &str,
        transfer: &TransferDto,
        ttl: Duration,
    ) -> Result<(), PortError>;
    /// `mmo:zone:<realm>:<zone_key>:state` (§5.4, P23): loaded when a zone room boots.
    async fn load_zone_state(
        &self,
        _realm: u16,
        _zone_key: &str,
    ) -> Result<Option<ZoneStateDto>, PortError> {
        Ok(None)
    }
    /// `mmo:territory:<realm>:<zone_key>` (§15.7, P28): who holds the territory now.
    async fn load_territory(
        &self,
        _realm: u16,
        _zone_key: &str,
    ) -> Result<Option<TerritoryDto>, PortError> {
        Ok(None)
    }
    /// Updates `mmo:zone:<realm>:<zone_key>:state` before the worker job runs.
    async fn put_zone_state(&self, _state: &ZoneStateDto, _ttl: Duration) -> Result<(), PortError> {
        Ok(())
    }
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
    /// `mmo:online:<character>` is set (on any node): a whisper target is online.
    async fn is_online(&self, _character_id: &str) -> Result<bool, PortError> {
        Ok(true)
    }
}

/// One item uid block per zone room (§8.6). A block is given to one caller only, ever.
#[async_trait::async_trait]
pub trait UidBlocks: Send + Sync {
    /// The block for a build of the room of `instance`.
    async fn take(&self, instance: MatchId) -> Result<u64, PortError>;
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
    /// `Content::hash` of the same bundle: zone clients must run it (`zone_fingerprint`).
    pub content_hash: u64,
    /// `MMO_AFK_XP` (§13.2): rooms allow AFK meditation. Off by default.
    pub afk_xp: bool,
    /// The social bus (M11, P14); `None` runs zones without chat, parties or kicks.
    pub social: Option<SocialProviders>,
}

/// A topic of the social bus (mmo.md §11.1, M11). Ids are hyphenated uuids.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SocialTopic {
    /// `mmo:party:<id>`: `PartyChanged` and party chat.
    Party(String),
    /// `mmo:guild:<id>`: `GuildChanged` and guild chat.
    Guild(String),
    /// `mmo:whisper:<character_id>`: whispers and invite notices.
    Whisper(String),
    /// `mmo:kick:<character_id>`.
    Kick(String),
    /// `mmo:mail:<character_id>`.
    Mail(String),
    /// `mmo:gm:<character_id>`: GM commands (P31).
    Gm(String),
    /// `mmo:chat:zone:<zone_key>`.
    ZoneChat(String),
    /// `mmo:faction:<house>`.
    Faction(u8),
    /// `mmo:world`.
    World,
}

/// A chat line on the bus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BusChat {
    pub channel: ChatChannel,
    pub from_character: String,
    pub from: String,
    pub guild_tag: String,
    pub text: String,
    /// The whisper target.
    pub to: Option<String>,
}

/// What a topic carries, decoded by the adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocialEvent {
    Chat(BusChat),
    /// A GM's teleport, in metres (P31).
    Teleport {
        x: i32,
        z: i32,
    },
    /// A debug-kit op for the character (`docs/debug-kit.md`).
    #[cfg(feature = "debug-tools")]
    Debug(Box<rb_game_ticket::mmo::DebugOpDto>),
    /// `PartyChanged`: the whole member list at `version`.
    Party {
        party_id: String,
        version: i64,
        members: Vec<String>,
    },
    /// `GuildChanged`: the whole member list at `version`.
    Guild {
        guild_id: String,
        version: i64,
        tag: String,
        members: Vec<String>,
    },
    Kick {
        reason: KickReason,
    },
    /// A new mail with its gold and items (P21).
    Mail(Box<rb_game_ticket::mmo::MailDto>),
    /// An invite notice (party or guild) for the character of a whisper topic: the client is told to read its
    /// social overview now (mmo.md §11, P29).
    Invite,
    /// `mmo:world`: a war was settled (§15.7).
    Territory(TerritoryDto),
    /// A message the node does not act on.
    Other,
}

/// One topic's messages until dropped; `None` when the subscription ended (the node
/// subscribes again).
#[async_trait::async_trait]
pub trait SocialSubscription: Send {
    async fn recv(&mut self) -> Option<SocialEvent>;
}

/// The social bus (M11): `rb_infra_pubsub` in `rb_game_app`. At most once.
#[async_trait::async_trait]
pub trait SocialBus: Send + Sync {
    async fn subscribe(
        &self,
        topic: &SocialTopic,
    ) -> Result<Box<dyn SocialSubscription>, PortError>;
    async fn publish(&self, topic: &SocialTopic, chat: &BusChat) -> Result<(), PortError>;
}

/// `mmo:mute:<user_id>`, written by `rb_mod_social` with the mute's remaining time (§11.5).
#[async_trait::async_trait]
pub trait Mutes: Send + Sync {
    async fn muted(&self, user_id: &str) -> Result<bool, PortError>;
}

/// One line for the `chat.log` archive job (§11.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatLogLine {
    pub channel: ChatChannel,
    /// The instance (say, yell), zone key, party, guild, house or whisper target.
    pub scope: String,
    pub from_character: String,
    pub text: String,
    pub unix_ms: u64,
}

/// The `chat.log` job: one batch every [`CHAT_LOG_EVERY`](crate::CHAT_LOG_EVERY).
#[async_trait::async_trait]
pub trait ChatLog: Send + Sync {
    async fn append(&self, lines: &[ChatLogLine]) -> Result<(), PortError>;
}

#[derive(Clone)]
pub struct SocialProviders {
    pub bus: Arc<dyn SocialBus>,
    pub mutes: Arc<dyn Mutes>,
    pub log: Arc<dyn ChatLog>,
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
