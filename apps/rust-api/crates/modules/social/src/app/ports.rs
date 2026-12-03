//! What the social use cases need from the outside; `infra` and `rb_app` adapters implement them.

use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, DbError, Tx};
pub use rb_mod_admin_port::StaffAction;
use rb_mod_social_port::{
    ChatHistoryLine, ChatLogEntry, FriendNotice, GuildChanged, GuildInviteNotice, KickNotice,
    PartyChanged, PartyInviteNotice,
};
use uuid::Uuid;

/// Character summary needed by social use cases (supplied via `rb_app` adapter).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterSummary {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub level: i16,
    pub gold: i64,
    pub realm: i16,
    pub faction: Option<i16>,
}

/// What a friend list shows of a character (§11.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterCard {
    pub id: Uuid,
    pub name: String,
    pub level: i16,
    /// The class key; empty when the directory does not know it.
    pub class: String,
    /// The zone of the character's last save; empty when unknown.
    pub zone_key: String,
}

/// Port to `rb_mod_characters` (adapted in `rb_app`).
#[async_trait]
pub trait CharacterDirectory: Send + Sync {
    async fn find_owned(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<CharacterSummary>, AppError>;

    async fn find_by_id(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<CharacterSummary>, AppError>;

    async fn find_by_name(
        &self,
        conn: Conn<'_>,
        name: &str,
    ) -> Result<Option<CharacterSummary>, AppError>;

    async fn list_user_character_ids(
        &self,
        conn: Conn<'_>,
        user_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError>;

    async fn is_online(&self, character_id: Uuid) -> Result<bool, AppError>;

    /// The live characters of `ids`, in no order (one read); deleted ones are left out.
    async fn cards(&self, conn: Conn<'_>, ids: &[Uuid]) -> Result<Vec<CharacterCard>, AppError>;

    /// [`CharacterDirectory::is_online`] of each of `ids`, in their order.
    async fn online_many(&self, ids: &[Uuid]) -> Result<Vec<bool>, AppError> {
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            out.push(self.is_online(*id).await?);
        }
        Ok(out)
    }

    /// Unclaimed, unexpired mails of a character.
    async fn unclaimed_mail(&self, conn: Conn<'_>, character_id: Uuid) -> Result<i64, AppError>;

    async fn set_faction(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        faction: Option<i16>,
    ) -> Result<(), AppError>;

    async fn deduct_gold_offline(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        amount: i64,
    ) -> Result<bool, AppError>;
}

/// Port to `rb_mod_auth` for revoking sessions on ban (adapted in `rb_app`).
#[async_trait]
pub trait SessionRevoker: Send + Sync {
    async fn revoke_all_sessions(&self, user_id: &str) -> Result<(), AppError>;
}

/// Cache for active chat mutes (`mmo:mute:<user_id>`).
#[async_trait]
pub trait MuteCache: Send + Sync {
    async fn set_mute(&self, user_id: &str, ttl: Duration) -> Result<(), AppError>;
    async fn clear_mute(&self, user_id: &str) -> Result<(), AppError>;
}

/// The kept public chat lines (`mmo:chat:hist:<scope>`, §11.1), written by the game nodes.
#[async_trait]
pub trait ChatHistoryReader: Send + Sync {
    /// The lines of every scope, each scope oldest first; a scope with none is empty. A line
    /// that does not parse is skipped.
    async fn read(&self, scopes: &[String]) -> Result<Vec<Vec<ChatHistoryLine>>, AppError>;
}

/// Realtime social bus (`rb_infra_pubsub`).
#[async_trait]
pub trait SocialBus: Send + Sync {
    async fn publish_party(&self, msg: &PartyChanged) -> Result<(), AppError>;
    async fn publish_guild(&self, msg: &GuildChanged) -> Result<(), AppError>;
    async fn publish_party_invite(
        &self,
        target_id: &str,
        msg: &PartyInviteNotice,
    ) -> Result<(), AppError>;
    async fn publish_guild_invite(
        &self,
        target_id: &str,
        msg: &GuildInviteNotice,
    ) -> Result<(), AppError>;
    async fn publish_kick(&self, character_id: &str, msg: &KickNotice) -> Result<(), AppError>;
    /// A friend request or acceptance on the target's whisper channel (§11.8).
    async fn publish_friend(&self, _target_id: &str, _msg: &FriendNotice) -> Result<(), AppError> {
        Ok(())
    }
    /// `GuildChanged` on the whisper channel of a character that just joined (or created) the
    /// guild: its node is not subscribed to the guild yet (P14).
    async fn publish_guild_to(
        &self,
        _target_id: &str,
        _msg: &GuildChanged,
    ) -> Result<(), AppError> {
        Ok(())
    }
}

/// A waiting friend request (§11.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendRequestRow {
    pub id: Uuid,
    pub from_character: Uuid,
    pub to_character: Uuid,
    pub created_at: DateTime<Utc>,
}

/// One side of a friendship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendRow {
    pub friend_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyRow {
    pub id: Uuid,
    pub leader: Uuid,
    pub kind: i16,
    pub loot_rule: i16,
    pub version: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyMemberRow {
    pub party_id: Uuid,
    pub character_id: Uuid,
    pub slot: i16,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartyInviteRow {
    pub id: Uuid,
    pub party_id: Uuid,
    pub inviter: Uuid,
    pub target_character: Uuid,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildRow {
    pub id: Uuid,
    pub name: String,
    pub name_key: String,
    pub tag: String,
    pub faction: Option<i16>,
    pub leader: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildMemberRow {
    pub guild_id: Uuid,
    pub character_id: Uuid,
    pub rank: i16,
    pub joined_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildInviteRow {
    pub id: Uuid,
    pub guild_id: Uuid,
    pub inviter: Uuid,
    pub target_character: Uuid,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterHouseRow {
    pub character_id: Uuid,
    pub house: i16,
    pub reputation: i32,
    pub points: i64,
    pub changed_season: Option<i16>,
    pub sorted_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HouseCupRow {
    pub house: i16,
    pub points: i64,
    pub members: i64,
}

/// A closed house cup (P26): its winner (`None` when nobody scored) and the winner's characters
/// that earned points that season.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CupClose {
    pub winner: Option<i16>,
    pub members: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportRow {
    pub id: Uuid,
    pub reporter: Uuid,
    pub target_character: Uuid,
    pub reason: i16,
    pub chat_ids: Vec<i64>,
    pub status: i16,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SanctionRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: i16,
    pub until: Option<DateTime<Utc>>,
    pub reason: String,
    pub by_admin: Uuid,
    pub created_at: DateTime<Utc>,
}

#[async_trait]
pub trait SocialStore: Send + Sync {
    // ---- Parties
    async fn character_party(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<Uuid>, DbError>;
    async fn insert_party(&self, tx: &mut Tx<'_>, p: &PartyRow) -> Result<(), DbError>;
    async fn lock_party(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
    ) -> Result<Option<PartyRow>, DbError>;
    async fn get_party(&self, conn: Conn<'_>, party_id: Uuid) -> Result<Option<PartyRow>, DbError>;
    async fn list_party_members(
        &self,
        conn: Conn<'_>,
        party_id: Uuid,
    ) -> Result<Vec<PartyMemberRow>, DbError>;
    async fn insert_party_member(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
        character_id: Uuid,
        slot: i16,
    ) -> Result<(), DbError>;
    async fn delete_party_member(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
        character_id: Uuid,
    ) -> Result<bool, DbError>;
    async fn update_party(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
        leader: Uuid,
        kind: i16,
        loot_rule: i16,
    ) -> Result<i32, DbError>;
    async fn delete_party(&self, tx: &mut Tx<'_>, party_id: Uuid) -> Result<(), DbError>;
    async fn insert_party_invite(
        &self,
        tx: &mut Tx<'_>,
        inv: &PartyInviteRow,
    ) -> Result<(), DbError>;
    async fn take_party_invite(
        &self,
        tx: &mut Tx<'_>,
        invite_id: Uuid,
    ) -> Result<Option<PartyInviteRow>, DbError>;

    /// Unexpired party invites waiting for `target`, oldest first.
    async fn pending_party_invites(
        &self,
        conn: Conn<'_>,
        target: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<PartyInviteRow>, DbError>;

    // ---- Friends (§11.8)
    /// Serialises the friend list changes of `a` and `b` until the transaction ends (both
    /// locked in one order, so two of them never wait on each other).
    async fn lock_friend_lists(&self, tx: &mut Tx<'_>, a: Uuid, b: Uuid) -> Result<(), DbError>;
    /// The friends of `character`, oldest friendship first.
    async fn list_friends(
        &self,
        conn: Conn<'_>,
        character: Uuid,
    ) -> Result<Vec<FriendRow>, DbError>;
    async fn count_friends(&self, conn: Conn<'_>, character: Uuid) -> Result<i64, DbError>;
    async fn are_friends(&self, conn: Conn<'_>, a: Uuid, b: Uuid) -> Result<bool, DbError>;
    /// Both rows of a friendship; an existing one is kept.
    async fn insert_friendship(&self, tx: &mut Tx<'_>, a: Uuid, b: Uuid) -> Result<(), DbError>;
    /// Deletes both rows; `false` when they were not friends.
    async fn delete_friendship(&self, tx: &mut Tx<'_>, a: Uuid, b: Uuid) -> Result<bool, DbError>;
    async fn insert_friend_request(
        &self,
        tx: &mut Tx<'_>,
        r: &FriendRequestRow,
    ) -> Result<(), DbError>;
    /// The request from `from` to `to`, if one waits.
    async fn friend_request_between(
        &self,
        conn: Conn<'_>,
        from: Uuid,
        to: Uuid,
    ) -> Result<Option<FriendRequestRow>, DbError>;
    /// Deletes and returns a request.
    async fn take_friend_request(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
    ) -> Result<Option<FriendRequestRow>, DbError>;
    /// Deletes the requests both ways between `a` and `b`.
    async fn delete_friend_requests_between(
        &self,
        tx: &mut Tx<'_>,
        a: Uuid,
        b: Uuid,
    ) -> Result<(), DbError>;
    /// Requests waiting on `to`, oldest first, at most `limit`.
    async fn friend_requests_to(
        &self,
        conn: Conn<'_>,
        to: Uuid,
        limit: i64,
    ) -> Result<Vec<FriendRequestRow>, DbError>;
    /// Requests `from` sent that still wait, oldest first, at most `limit`.
    async fn friend_requests_from(
        &self,
        conn: Conn<'_>,
        from: Uuid,
        limit: i64,
    ) -> Result<Vec<FriendRequestRow>, DbError>;
    async fn count_friend_requests_to(&self, conn: Conn<'_>, to: Uuid) -> Result<i64, DbError>;
    async fn count_friend_requests_from(&self, conn: Conn<'_>, from: Uuid) -> Result<i64, DbError>;

    // ---- Guilds
    async fn character_guild(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<Uuid>, DbError>;
    async fn character_guild_member(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<(Uuid, i16)>, DbError>;
    async fn insert_guild(&self, tx: &mut Tx<'_>, g: &GuildRow) -> Result<(), DbError>;
    async fn lock_guild(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
    ) -> Result<Option<GuildRow>, DbError>;
    async fn get_guild(&self, conn: Conn<'_>, guild_id: Uuid) -> Result<Option<GuildRow>, DbError>;
    async fn list_guild_members(
        &self,
        conn: Conn<'_>,
        guild_id: Uuid,
    ) -> Result<Vec<GuildMemberRow>, DbError>;
    async fn insert_guild_member(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        character_id: Uuid,
        rank: i16,
    ) -> Result<(), DbError>;
    async fn delete_guild_member(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        character_id: Uuid,
    ) -> Result<bool, DbError>;
    async fn update_guild_member_rank(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        character_id: Uuid,
        rank: i16,
    ) -> Result<bool, DbError>;
    async fn update_guild(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        leader: Uuid,
        faction: Option<i16>,
    ) -> Result<i32, DbError>;
    async fn delete_guild(&self, tx: &mut Tx<'_>, guild_id: Uuid) -> Result<(), DbError>;
    async fn insert_guild_invite(
        &self,
        tx: &mut Tx<'_>,
        inv: &GuildInviteRow,
    ) -> Result<(), DbError>;
    async fn take_guild_invite(
        &self,
        tx: &mut Tx<'_>,
        invite_id: Uuid,
    ) -> Result<Option<GuildInviteRow>, DbError>;

    /// Unexpired guild invites waiting for `target`, oldest first.
    async fn pending_guild_invites(
        &self,
        conn: Conn<'_>,
        target: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<GuildInviteRow>, DbError>;

    // ---- Academy Houses
    async fn current_season(&self, conn: Conn<'_>, now: DateTime<Utc>) -> Result<i16, DbError>;
    async fn get_house(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<CharacterHouseRow>, DbError>;
    async fn lock_house(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
    ) -> Result<Option<CharacterHouseRow>, DbError>;
    async fn insert_house(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        house: i16,
        now: DateTime<Utc>,
    ) -> Result<CharacterHouseRow, DbError>;
    async fn change_house(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        house: i16,
        season: i16,
        now: DateTime<Utc>,
    ) -> Result<CharacterHouseRow, DbError>;
    async fn add_house_reputation(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        rep_delta: i32,
        points_delta: i64,
        now: DateTime<Utc>,
    ) -> Result<Option<CharacterHouseRow>, DbError>;
    /// The zone's reputation of `house`: nothing when the character is in another one (a late
    /// save of a session from before `change_house`) or in none.
    async fn set_house_reputation(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        house: i16,
        reputation: i32,
        now: DateTime<Utc>,
    ) -> Result<(), DbError>;
    async fn house_cup_standings(&self, conn: Conn<'_>) -> Result<Vec<HouseCupRow>, DbError>;
    /// Closes the cup of `season` (§14.5, P26) in the caller's transaction: the final standings
    /// go to `house_cup_seasons`, every character's points go back to 0 and the counted awards
    /// are tagged with the season. `None` when the season's cup was closed before.
    async fn close_cup(
        &self,
        tx: &mut Tx<'_>,
        season: i16,
        now: DateTime<Utc>,
    ) -> Result<Option<CupClose>, DbError>;
    /// A cup award of a house; a repeated `source` changes nothing.
    async fn insert_cup_award(
        &self,
        tx: &mut Tx<'_>,
        house: i16,
        points: i64,
        source: &str,
        now: DateTime<Utc>,
    ) -> Result<(), DbError>;

    // ---- Reports & Sanctions & Chat Log
    async fn insert_report(&self, tx: &mut Tx<'_>, r: &ReportRow) -> Result<(), DbError>;
    async fn list_reports(
        &self,
        conn: Conn<'_>,
        status: Option<i16>,
        limit: i64,
    ) -> Result<Vec<ReportRow>, DbError>;
    async fn resolve_report(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        status: i16,
    ) -> Result<Option<ReportRow>, DbError>;
    async fn insert_sanction(&self, tx: &mut Tx<'_>, s: &SanctionRow) -> Result<(), DbError>;
    async fn list_sanctions(
        &self,
        conn: Conn<'_>,
        user_id: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<SanctionRow>, DbError>;
    /// Which of `users` have a mute or ban in force at `now`.
    async fn sanctioned_users(
        &self,
        conn: Conn<'_>,
        users: &[Uuid],
        now: DateTime<Utc>,
    ) -> Result<Vec<Uuid>, DbError>;
    async fn delete_sanction(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
    ) -> Result<Option<SanctionRow>, DbError>;
    async fn insert_chat_batch(
        &self,
        tx: &mut Tx<'_>,
        entries: &[ChatLogEntry],
    ) -> Result<u64, DbError>;
    async fn prune_chat_log(&self, tx: &mut Tx<'_>, cutoff: DateTime<Utc>) -> Result<u64, DbError>;
    async fn purge_character_social(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
    ) -> Result<(), DbError>;
    async fn purge_user_social(&self, tx: &mut Tx<'_>, user_id: Uuid) -> Result<u64, DbError>;
}

/// The audit log (`admin_audit_events`), in the caller's transaction; `rb_app` adapts the
/// admin module's recorder to it.
#[async_trait]
pub trait Audit: Send + Sync {
    async fn record(&self, tx: &mut Tx<'_>, action: StaffAction) -> Result<(), AppError>;
}
