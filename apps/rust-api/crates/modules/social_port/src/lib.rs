//! `rb_mod_social_port`: what other modules and game nodes may use of the social module:
//! pubsub topics, pubsub payloads, cache keys, and the `chat.log` archive job contract
//! (`docs/specs/mmo.md` §11, P13/P14).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Job name for the chat archive batch writer (§11.1).
pub const CHAT_LOG_JOB: &str = "chat.log";

/// World/system announcement pubsub topic (§11.1).
pub const WORLD_TOPIC: &str = "mmo:world";

/// Pubsub topic for party updates (`mmo:party:<id>`).
pub fn party_topic(party_id: &str) -> String {
    format!("mmo:party:{party_id}")
}

/// Pubsub topic for guild updates (`mmo:guild:<id>`).
pub fn guild_topic(guild_id: &str) -> String {
    format!("mmo:guild:{guild_id}")
}

/// Pubsub topic for academy house (faction) chat (`mmo:faction:<id>`).
pub fn faction_topic(house_id: u8) -> String {
    format!("mmo:faction:{house_id}")
}

/// Pubsub topic for whispers and invite notices (`mmo:whisper:<character_id>`).
pub fn whisper_topic(character_id: &str) -> String {
    format!("mmo:whisper:{character_id}")
}

/// Pubsub topic for zone-wide chat (`mmo:chat:zone:<zone_key>`).
pub fn zone_chat_topic(zone_key: &str) -> String {
    format!("mmo:chat:zone:{zone_key}")
}

/// Pubsub topic for kicking an online character (`mmo:kick:<character_id>`).
pub fn kick_topic(character_id: &str) -> String {
    format!("mmo:kick:{character_id}")
}

/// Cache key for a user's active chat mute (`mmo:mute:<user_id>`).
pub fn mute_cache_key(user_id: &str) -> String {
    format!("mmo:mute:{user_id}")
}

/// The newest public chat lines a scope keeps (§11.1); the game node writes them
/// (`rb_game_ticket::mmo::CHAT_HISTORY_KEEP`, the same number and keys).
pub const CHAT_HISTORY_KEEP: usize = 50;

/// Cache list of kept chat lines (`mmo:chat:hist:<scope>`), oldest first, each a
/// [`ChatHistoryLine`] in JSON.
pub fn chat_history_key(scope: &str) -> String {
    format!("mmo:chat:hist:{scope}")
}

/// The kept World lines (login lines).
pub const WORLD_HISTORY_SCOPE: &str = "world";

/// The kept zone-wide lines of `zone_key` (the client's World tab).
pub fn zone_history_scope(zone_key: &str) -> String {
    format!("zone:{zone_key}")
}

/// The kept lines of a party.
pub fn party_history_scope(party_id: &str) -> String {
    format!("party:{party_id}")
}

/// The kept lines of a guild.
pub fn guild_history_scope(guild_id: &str) -> String {
    format!("guild:{guild_id}")
}

/// One kept chat line as the node wrote it (`rb_game_ticket::mmo::ChatHistoryDto`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatHistoryLine {
    pub channel: String,
    #[serde(default)]
    pub from_character: String,
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub guild_tag: String,
    pub text: String,
    /// The sender's account, for the moderation filter; never sent to clients.
    #[serde(default)]
    pub from_user: String,
    pub unix_ms: u64,
}

/// One member in [`PartyChanged`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyMemberRef {
    pub character_id: String,
    pub slot: u8,
}

/// Published on `mmo:party:<id>` whenever party membership, leader, kind, or loot rule changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyChanged {
    pub id: String,
    pub version: i32,
    pub kind: u8,
    pub loot_rule: u8,
    pub leader: String,
    pub members: Vec<PartyMemberRef>,
}

/// One member in [`GuildChanged`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuildMemberRef {
    pub character_id: String,
    pub rank: u8,
}

/// Published on `mmo:guild:<id>` whenever guild membership, leader, house, or ranks change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuildChanged {
    pub id: String,
    pub version: i32,
    pub name: String,
    pub tag: String,
    pub faction: Option<u8>,
    pub leader: String,
    pub members: Vec<GuildMemberRef>,
}

/// Published on `mmo:whisper:<target_character_id>` when a character is invited to a party.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyInviteNotice {
    pub invite_id: String,
    pub party_id: String,
    pub inviter_id: String,
    pub inviter_name: String,
}

/// Published on `mmo:whisper:<target_character_id>` when a friend request reaches the character
/// (`kind` `request`) or the other side accepts theirs (`accepted`, §11.8). It carries an
/// `inviteId` (the request), so a game node takes it for an invite and tells the session to read
/// the social overview again: friends need no change on the node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FriendNotice {
    pub invite_id: String,
    pub from_id: String,
    pub from_name: String,
    pub kind: String,
}

/// Published on `mmo:whisper:<target_character_id>` when a character is invited to a guild.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GuildInviteNotice {
    pub invite_id: String,
    pub guild_id: String,
    pub guild_name: String,
    pub inviter_id: String,
    pub inviter_name: String,
}

/// Published on `mmo:kick:<character_id>` when a sanction bans an account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KickNotice {
    pub character_id: String,
    pub reason: String,
}

/// One chat message archived by [`CHAT_LOG_JOB`] (§11.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatLogEntry {
    pub channel: u8,
    pub scope: String,
    pub from_character: String,
    pub text: String,
    pub at: DateTime<Utc>,
}

/// Batch payload for [`CHAT_LOG_JOB`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatLogBatch {
    pub entries: Vec<ChatLogEntry>,
}

/// A character's social membership summary for zone lease (`rb_mod_characters`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterSocial {
    pub party_id: Option<String>,
    pub guild_id: Option<String>,
    /// The character's academy house (§11.4), if sorted. `rb_mod_social` owns it.
    #[serde(default)]
    pub house: Option<u8>,
    #[serde(default)]
    pub reputation: i32,
    #[serde(default)]
    pub guild_rank: u8,
    /// The house the guild declared (§11.3), if any.
    #[serde(default)]
    pub guild_house: Option<u8>,
}
