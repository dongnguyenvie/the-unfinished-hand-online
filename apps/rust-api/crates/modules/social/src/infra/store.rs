//! Postgres implementation of [`SocialStore`].

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_db::{Conn, DbError, Tx};
use rb_mod_social_port::ChatLogEntry;
use sqlx::{FromRow, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::app::{
    CharacterHouseRow, CupClose, FriendRequestRow, FriendRow, GuildInviteRow, GuildMemberRow,
    GuildRow, HouseCupRow, PartyInviteRow, PartyMemberRow, PartyRow, ReportRow, SanctionRow,
    SocialStore,
};

pub struct PgStore;

#[derive(FromRow)]
struct PartyDb {
    id: Uuid,
    leader: Uuid,
    kind: i16,
    loot_rule: i16,
    version: i32,
    created_at: DateTime<Utc>,
}

impl From<PartyDb> for PartyRow {
    fn from(r: PartyDb) -> Self {
        Self {
            id: r.id,
            leader: r.leader,
            kind: r.kind,
            loot_rule: r.loot_rule,
            version: r.version,
            created_at: r.created_at,
        }
    }
}

#[derive(FromRow)]
struct PartyMemberDb {
    party_id: Uuid,
    character_id: Uuid,
    slot: i16,
    joined_at: DateTime<Utc>,
}

impl From<PartyMemberDb> for PartyMemberRow {
    fn from(r: PartyMemberDb) -> Self {
        Self {
            party_id: r.party_id,
            character_id: r.character_id,
            slot: r.slot,
            joined_at: r.joined_at,
        }
    }
}

#[derive(FromRow)]
struct FriendRequestDb {
    id: Uuid,
    from_character: Uuid,
    to_character: Uuid,
    created_at: DateTime<Utc>,
}

impl From<FriendRequestDb> for FriendRequestRow {
    fn from(r: FriendRequestDb) -> Self {
        Self {
            id: r.id,
            from_character: r.from_character,
            to_character: r.to_character,
            created_at: r.created_at,
        }
    }
}

#[derive(FromRow)]
struct FriendDb {
    friend_id: Uuid,
    created_at: DateTime<Utc>,
}

const FRIEND_REQUEST_COLUMNS: &str = "id, from_character, to_character, created_at";

#[derive(FromRow)]
struct PartyInviteDb {
    id: Uuid,
    party_id: Uuid,
    inviter: Uuid,
    target_character: Uuid,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl From<PartyInviteDb> for PartyInviteRow {
    fn from(r: PartyInviteDb) -> Self {
        Self {
            id: r.id,
            party_id: r.party_id,
            inviter: r.inviter,
            target_character: r.target_character,
            expires_at: r.expires_at,
            created_at: r.created_at,
        }
    }
}

#[derive(FromRow)]
struct GuildDb {
    id: Uuid,
    name: String,
    name_key: String,
    tag: String,
    faction: Option<i16>,
    leader: Uuid,
    version: i32,
    created_at: DateTime<Utc>,
}

impl From<GuildDb> for GuildRow {
    fn from(r: GuildDb) -> Self {
        Self {
            id: r.id,
            name: r.name,
            name_key: r.name_key,
            tag: r.tag,
            faction: r.faction,
            leader: r.leader,
            version: r.version,
            created_at: r.created_at,
        }
    }
}

#[derive(FromRow)]
struct GuildMemberDb {
    guild_id: Uuid,
    character_id: Uuid,
    rank: i16,
    joined_at: DateTime<Utc>,
}

impl From<GuildMemberDb> for GuildMemberRow {
    fn from(r: GuildMemberDb) -> Self {
        Self {
            guild_id: r.guild_id,
            character_id: r.character_id,
            rank: r.rank,
            joined_at: r.joined_at,
        }
    }
}

#[derive(FromRow)]
struct GuildInviteDb {
    id: Uuid,
    guild_id: Uuid,
    inviter: Uuid,
    target_character: Uuid,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

impl From<GuildInviteDb> for GuildInviteRow {
    fn from(r: GuildInviteDb) -> Self {
        Self {
            id: r.id,
            guild_id: r.guild_id,
            inviter: r.inviter,
            target_character: r.target_character,
            expires_at: r.expires_at,
            created_at: r.created_at,
        }
    }
}

#[derive(FromRow)]
struct CharacterHouseDb {
    character_id: Uuid,
    house: i16,
    reputation: i32,
    points: i64,
    changed_season: Option<i16>,
    sorted_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<CharacterHouseDb> for CharacterHouseRow {
    fn from(r: CharacterHouseDb) -> Self {
        Self {
            character_id: r.character_id,
            house: r.house,
            reputation: r.reputation,
            points: r.points,
            changed_season: r.changed_season,
            sorted_at: r.sorted_at,
            updated_at: r.updated_at,
        }
    }
}

#[derive(FromRow)]
struct HouseCupDb {
    house: i16,
    points: i64,
    members: i64,
}

#[derive(FromRow)]
struct ReportDb {
    id: Uuid,
    reporter: Uuid,
    target_character: Uuid,
    reason: i16,
    chat_ids: Vec<i64>,
    status: i16,
    created_at: DateTime<Utc>,
}

impl From<ReportDb> for ReportRow {
    fn from(r: ReportDb) -> Self {
        Self {
            id: r.id,
            reporter: r.reporter,
            target_character: r.target_character,
            reason: r.reason,
            chat_ids: r.chat_ids,
            status: r.status,
            created_at: r.created_at,
        }
    }
}

#[derive(FromRow)]
struct SanctionDb {
    id: Uuid,
    user_id: Uuid,
    kind: i16,
    until: Option<DateTime<Utc>>,
    reason: String,
    by_admin: Uuid,
    created_at: DateTime<Utc>,
}

impl From<SanctionDb> for SanctionRow {
    fn from(r: SanctionDb) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            kind: r.kind,
            until: r.until,
            reason: r.reason,
            by_admin: r.by_admin,
            created_at: r.created_at,
        }
    }
}

#[async_trait]
impl SocialStore for PgStore {
    async fn character_party(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<Uuid>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<(Uuid,)> =
            sqlx::query_as("SELECT party_id FROM party_members WHERE character_id = $1")
                .bind(character_id)
                .fetch_optional(&mut *g)
                .await
                .map_err(DbError::from_sqlx)?;
        Ok(row.map(|r| r.0))
    }

    async fn insert_party(&self, tx: &mut Tx<'_>, p: &PartyRow) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO parties (id, leader, kind, loot_rule, version, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(p.id)
        .bind(p.leader)
        .bind(p.kind)
        .bind(p.loot_rule)
        .bind(p.version)
        .bind(p.created_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn lock_party(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
    ) -> Result<Option<PartyRow>, DbError> {
        let row: Option<PartyDb> = sqlx::query_as(
            "SELECT id, leader, kind, loot_rule, version, created_at \
             FROM parties WHERE id = $1 FOR UPDATE",
        )
        .bind(party_id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn get_party(&self, conn: Conn<'_>, party_id: Uuid) -> Result<Option<PartyRow>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<PartyDb> = sqlx::query_as(
            "SELECT id, leader, kind, loot_rule, version, created_at \
             FROM parties WHERE id = $1",
        )
        .bind(party_id)
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn list_party_members(
        &self,
        conn: Conn<'_>,
        party_id: Uuid,
    ) -> Result<Vec<PartyMemberRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<PartyMemberDb> = sqlx::query_as(
            "SELECT party_id, character_id, slot, joined_at \
             FROM party_members WHERE party_id = $1 ORDER BY slot ASC, joined_at ASC",
        )
        .bind(party_id)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn insert_party_member(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
        character_id: Uuid,
        slot: i16,
    ) -> Result<(), DbError> {
        sqlx::query("INSERT INTO party_members (party_id, character_id, slot) VALUES ($1, $2, $3)")
            .bind(party_id)
            .bind(character_id)
            .bind(slot)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn delete_party_member(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
        character_id: Uuid,
    ) -> Result<bool, DbError> {
        let res =
            sqlx::query("DELETE FROM party_members WHERE party_id = $1 AND character_id = $2")
                .bind(party_id)
                .bind(character_id)
                .execute(tx.executor())
                .await
                .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn update_party(
        &self,
        tx: &mut Tx<'_>,
        party_id: Uuid,
        leader: Uuid,
        kind: i16,
        loot_rule: i16,
    ) -> Result<i32, DbError> {
        let row: (i32,) = sqlx::query_as(
            "UPDATE parties SET leader = $2, kind = $3, loot_rule = $4, version = version + 1 \
             WHERE id = $1 RETURNING version",
        )
        .bind(party_id)
        .bind(leader)
        .bind(kind)
        .bind(loot_rule)
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.0)
    }

    async fn delete_party(&self, tx: &mut Tx<'_>, party_id: Uuid) -> Result<(), DbError> {
        sqlx::query("DELETE FROM parties WHERE id = $1")
            .bind(party_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn insert_party_invite(
        &self,
        tx: &mut Tx<'_>,
        inv: &PartyInviteRow,
    ) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO party_invites (id, party_id, inviter, target_character, expires_at, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(inv.id)
        .bind(inv.party_id)
        .bind(inv.inviter)
        .bind(inv.target_character)
        .bind(inv.expires_at)
        .bind(inv.created_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn take_party_invite(
        &self,
        tx: &mut Tx<'_>,
        invite_id: Uuid,
    ) -> Result<Option<PartyInviteRow>, DbError> {
        let row: Option<PartyInviteDb> = sqlx::query_as(
            "DELETE FROM party_invites WHERE id = $1 \
             RETURNING id, party_id, inviter, target_character, expires_at, created_at",
        )
        .bind(invite_id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn pending_party_invites(
        &self,
        conn: Conn<'_>,
        target: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<PartyInviteRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<PartyInviteDb> = sqlx::query_as(
            "SELECT id, party_id, inviter, target_character, expires_at, created_at \
             FROM party_invites WHERE target_character = $1 AND expires_at > $2 \
             ORDER BY created_at, id LIMIT 20",
        )
        .bind(target)
        .bind(now)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn character_guild(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<Uuid>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<(Uuid,)> =
            sqlx::query_as("SELECT guild_id FROM guild_members WHERE character_id = $1")
                .bind(character_id)
                .fetch_optional(&mut *g)
                .await
                .map_err(DbError::from_sqlx)?;
        Ok(row.map(|r| r.0))
    }

    async fn character_guild_member(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<(Uuid, i16)>, DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query_as("SELECT guild_id, rank FROM guild_members WHERE character_id = $1")
            .bind(character_id)
            .fetch_optional(&mut *g)
            .await
            .map_err(DbError::from_sqlx)
    }

    async fn insert_guild(&self, tx: &mut Tx<'_>, g: &GuildRow) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO guilds (id, name, name_key, tag, faction, leader, version, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(g.id)
        .bind(&g.name)
        .bind(&g.name_key)
        .bind(&g.tag)
        .bind(g.faction)
        .bind(g.leader)
        .bind(g.version)
        .bind(g.created_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn lock_guild(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
    ) -> Result<Option<GuildRow>, DbError> {
        let row: Option<GuildDb> = sqlx::query_as(
            "SELECT id, name, name_key, tag, faction, leader, version, created_at \
             FROM guilds WHERE id = $1 FOR UPDATE",
        )
        .bind(guild_id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn get_guild(&self, conn: Conn<'_>, guild_id: Uuid) -> Result<Option<GuildRow>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<GuildDb> = sqlx::query_as(
            "SELECT id, name, name_key, tag, faction, leader, version, created_at \
             FROM guilds WHERE id = $1",
        )
        .bind(guild_id)
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn list_guild_members(
        &self,
        conn: Conn<'_>,
        guild_id: Uuid,
    ) -> Result<Vec<GuildMemberRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<GuildMemberDb> = sqlx::query_as(
            "SELECT guild_id, character_id, rank, joined_at \
             FROM guild_members WHERE guild_id = $1 ORDER BY rank ASC, joined_at ASC",
        )
        .bind(guild_id)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn insert_guild_member(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        character_id: Uuid,
        rank: i16,
    ) -> Result<(), DbError> {
        sqlx::query("INSERT INTO guild_members (guild_id, character_id, rank) VALUES ($1, $2, $3)")
            .bind(guild_id)
            .bind(character_id)
            .bind(rank)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn delete_guild_member(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        character_id: Uuid,
    ) -> Result<bool, DbError> {
        let res =
            sqlx::query("DELETE FROM guild_members WHERE guild_id = $1 AND character_id = $2")
                .bind(guild_id)
                .bind(character_id)
                .execute(tx.executor())
                .await
                .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn update_guild_member_rank(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        character_id: Uuid,
        rank: i16,
    ) -> Result<bool, DbError> {
        let res = sqlx::query(
            "UPDATE guild_members SET rank = $3 WHERE guild_id = $1 AND character_id = $2",
        )
        .bind(guild_id)
        .bind(character_id)
        .bind(rank)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn update_guild(
        &self,
        tx: &mut Tx<'_>,
        guild_id: Uuid,
        leader: Uuid,
        faction: Option<i16>,
    ) -> Result<i32, DbError> {
        let row: (i32,) = sqlx::query_as(
            "UPDATE guilds SET leader = $2, faction = $3, version = version + 1 \
             WHERE id = $1 RETURNING version",
        )
        .bind(guild_id)
        .bind(leader)
        .bind(faction)
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.0)
    }

    async fn delete_guild(&self, tx: &mut Tx<'_>, guild_id: Uuid) -> Result<(), DbError> {
        sqlx::query("DELETE FROM guilds WHERE id = $1")
            .bind(guild_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn insert_guild_invite(
        &self,
        tx: &mut Tx<'_>,
        inv: &GuildInviteRow,
    ) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO guild_invites (id, guild_id, inviter, target_character, expires_at, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(inv.id)
        .bind(inv.guild_id)
        .bind(inv.inviter)
        .bind(inv.target_character)
        .bind(inv.expires_at)
        .bind(inv.created_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn take_guild_invite(
        &self,
        tx: &mut Tx<'_>,
        invite_id: Uuid,
    ) -> Result<Option<GuildInviteRow>, DbError> {
        let row: Option<GuildInviteDb> = sqlx::query_as(
            "DELETE FROM guild_invites WHERE id = $1 \
             RETURNING id, guild_id, inviter, target_character, expires_at, created_at",
        )
        .bind(invite_id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn pending_guild_invites(
        &self,
        conn: Conn<'_>,
        target: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<GuildInviteRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<GuildInviteDb> = sqlx::query_as(
            "SELECT id, guild_id, inviter, target_character, expires_at, created_at \
             FROM guild_invites WHERE target_character = $1 AND expires_at > $2 \
             ORDER BY created_at, id LIMIT 20",
        )
        .bind(target)
        .bind(now)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn current_season(&self, conn: Conn<'_>, now: DateTime<Utc>) -> Result<i16, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<(i16,)> = sqlx::query_as(
            "SELECT id FROM seasons WHERE starts_at <= $1 AND ends_at > $1 ORDER BY id DESC LIMIT 1",
        )
        .bind(now)
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(|r| r.0).unwrap_or(0))
    }

    async fn get_house(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<CharacterHouseRow>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<CharacterHouseDb> = sqlx::query_as(
            "SELECT character_id, house, reputation, points, changed_season, sorted_at, updated_at \
             FROM character_houses WHERE character_id = $1",
        )
        .bind(character_id)
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn lock_house(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
    ) -> Result<Option<CharacterHouseRow>, DbError> {
        let row: Option<CharacterHouseDb> = sqlx::query_as(
            "SELECT character_id, house, reputation, points, changed_season, sorted_at, updated_at \
             FROM character_houses WHERE character_id = $1 FOR UPDATE",
        )
        .bind(character_id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn insert_house(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        house: i16,
        now: DateTime<Utc>,
    ) -> Result<CharacterHouseRow, DbError> {
        let row: CharacterHouseDb = sqlx::query_as(
            "INSERT INTO character_houses (character_id, house, sorted_at, updated_at) \
             VALUES ($1, $2, $3, $3) \
             RETURNING character_id, house, reputation, points, changed_season, sorted_at, updated_at",
        )
        .bind(character_id)
        .bind(house)
        .bind(now)
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.into())
    }

    async fn change_house(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        house: i16,
        season: i16,
        now: DateTime<Utc>,
    ) -> Result<CharacterHouseRow, DbError> {
        let row: CharacterHouseDb = sqlx::query_as(
            "UPDATE character_houses \
             SET house = $2, reputation = 0, changed_season = $3, updated_at = $4 \
             WHERE character_id = $1 \
             RETURNING character_id, house, reputation, points, changed_season, sorted_at, updated_at",
        )
        .bind(character_id)
        .bind(house)
        .bind(season)
        .bind(now)
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.into())
    }

    async fn add_house_reputation(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        rep_delta: i32,
        points_delta: i64,
        now: DateTime<Utc>,
    ) -> Result<Option<CharacterHouseRow>, DbError> {
        let row: Option<CharacterHouseDb> = sqlx::query_as(
            "UPDATE character_houses \
             SET reputation = GREATEST(0, reputation + $2), \
                 points = GREATEST(0, points + $3), \
                 updated_at = $4 \
             WHERE character_id = $1 \
             RETURNING character_id, house, reputation, points, changed_season, sorted_at, updated_at",
        )
        .bind(character_id)
        .bind(rep_delta)
        .bind(points_delta)
        .bind(now)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn set_house_reputation(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        house: i16,
        reputation: i32,
        now: DateTime<Utc>,
    ) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE character_houses \
             SET points = GREATEST(0, points + GREATEST(0, $2 - reputation)::bigint), \
                 reputation = GREATEST(0, $2), \
                 updated_at = $3 \
             WHERE character_id = $1 AND house = $4",
        )
        .bind(character_id)
        .bind(reputation)
        .bind(now)
        .bind(house)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn house_cup_standings(&self, conn: Conn<'_>) -> Result<Vec<HouseCupRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<HouseCupDb> = sqlx::query_as(
            "SELECT house, COALESCE(SUM(points), 0)::bigint AS points, \
             COALESCE(SUM(members), 0)::bigint AS members FROM ( \
               SELECT h.house, h.points, 1 AS members FROM character_houses h \
               WHERE NOT EXISTS (SELECT 1 FROM characters c WHERE c.id = h.character_id AND c.wanderer) \
               UNION ALL SELECT house, points, 0 AS members FROM house_cup_awards WHERE season IS NULL \
             ) AS cup GROUP BY house ORDER BY points DESC, house ASC",
        )
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|r| HouseCupRow {
                house: r.house,
                points: r.points,
                members: r.members,
            })
            .collect())
    }

    async fn close_cup(
        &self,
        tx: &mut Tx<'_>,
        season: i16,
        now: DateTime<Utc>,
    ) -> Result<Option<CupClose>, DbError> {
        // One close per season: the caller holds the season's row lock, and a closed season has
        // its rows here.
        let closed: Option<(i16,)> =
            sqlx::query_as("SELECT house FROM house_cup_seasons WHERE season = $1 LIMIT 1")
                .bind(season)
                .fetch_optional(tx.executor())
                .await
                .map_err(DbError::from_sqlx)?;
        if closed.is_some() {
            return Ok(None);
        }
        // Taking the points and zeroing them in one statement: a save that adds points after
        // this counts toward the next cup.
        let taken: Vec<(Uuid, i16, i64)> = sqlx::query_as(
            "UPDATE character_houses h SET points = 0, updated_at = $1 \
             FROM (SELECT character_id, points FROM character_houses WHERE points > 0 FOR UPDATE) o \
             WHERE h.character_id = o.character_id RETURNING h.character_id, h.house, o.points",
        )
        .bind(now)
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        let awards: Vec<(i16, i64)> = sqlx::query_as(
            "UPDATE house_cup_awards SET season = $1 WHERE season IS NULL RETURNING house, points",
        )
        .bind(season)
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        let members: Vec<(i16, i64)> =
            sqlx::query_as("SELECT house, count(*) FROM character_houses GROUP BY house")
                .fetch_all(tx.executor())
                .await
                .map_err(DbError::from_sqlx)?;
        // (house, points, members), best first; a tie goes to the lower house.
        let mut houses: Vec<(i16, i64, i64)> = members.iter().map(|&(h, n)| (h, 0, n)).collect();
        for (house, points) in taken.iter().map(|t| (t.1, t.2)).chain(awards) {
            match houses.iter_mut().find(|h| h.0 == house) {
                Some(h) => h.1 += points,
                None => houses.push((house, points, 0)),
            }
        }
        houses.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (rank, (house, points, members)) in houses.iter().enumerate() {
            sqlx::query(
                "INSERT INTO house_cup_seasons (season, house, points, members, rank, at) \
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(season)
            .bind(house)
            .bind(points)
            .bind(members)
            .bind(i16::try_from(rank + 1).unwrap_or(i16::MAX))
            .bind(now)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        }
        let winner = houses.first().filter(|h| h.1 > 0).map(|h| h.0);
        let mut members: Vec<Uuid> = taken
            .iter()
            .filter(|t| Some(t.1) == winner)
            .map(|t| t.0)
            .collect();
        members.sort_unstable();
        Ok(Some(CupClose { winner, members }))
    }

    async fn insert_cup_award(
        &self,
        tx: &mut Tx<'_>,
        house: i16,
        points: i64,
        source: &str,
        now: DateTime<Utc>,
    ) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO house_cup_awards (source, house, points, at) VALUES ($1, $2, $3, $4) \
             ON CONFLICT (source) DO NOTHING",
        )
        .bind(source)
        .bind(house)
        .bind(points.max(0))
        .bind(now)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn insert_report(&self, tx: &mut Tx<'_>, r: &ReportRow) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO social_reports (id, reporter, target_character, reason, chat_ids, status, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(r.id)
        .bind(r.reporter)
        .bind(r.target_character)
        .bind(r.reason)
        .bind(&r.chat_ids)
        .bind(r.status)
        .bind(r.created_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn list_reports(
        &self,
        conn: Conn<'_>,
        status: Option<i16>,
        limit: i64,
    ) -> Result<Vec<ReportRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<ReportDb> = match status {
            Some(st) => sqlx::query_as(
                "SELECT id, reporter, target_character, reason, chat_ids, status, created_at \
                     FROM social_reports WHERE status = $1 ORDER BY created_at DESC LIMIT $2",
            )
            .bind(st)
            .bind(limit)
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?,
            None => sqlx::query_as(
                "SELECT id, reporter, target_character, reason, chat_ids, status, created_at \
                     FROM social_reports ORDER BY created_at DESC LIMIT $1",
            )
            .bind(limit)
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?,
        };
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn resolve_report(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
        status: i16,
    ) -> Result<Option<ReportRow>, DbError> {
        let row: Option<ReportDb> = sqlx::query_as(
            "UPDATE social_reports SET status = $2 WHERE id = $1 \
             RETURNING id, reporter, target_character, reason, chat_ids, status, created_at",
        )
        .bind(id)
        .bind(status)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn insert_sanction(&self, tx: &mut Tx<'_>, s: &SanctionRow) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO social_sanctions (id, user_id, kind, until, reason, by_admin, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(s.id)
        .bind(s.user_id)
        .bind(s.kind)
        .bind(s.until)
        .bind(&s.reason)
        .bind(s.by_admin)
        .bind(s.created_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn list_sanctions(
        &self,
        conn: Conn<'_>,
        user_id: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<SanctionRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<SanctionDb> = match user_id {
            Some(uid) => sqlx::query_as(
                "SELECT id, user_id, kind, until, reason, by_admin, created_at \
                     FROM social_sanctions WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2",
            )
            .bind(uid)
            .bind(limit)
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?,
            None => sqlx::query_as(
                "SELECT id, user_id, kind, until, reason, by_admin, created_at \
                     FROM social_sanctions ORDER BY created_at DESC LIMIT $1",
            )
            .bind(limit)
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?,
        };
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn sanctioned_users(
        &self,
        conn: Conn<'_>,
        users: &[Uuid],
        now: DateTime<Utc>,
    ) -> Result<Vec<Uuid>, DbError> {
        if users.is_empty() {
            return Ok(Vec::new());
        }
        let mut g = conn.acquire().await?;
        sqlx::query_scalar(
            "SELECT DISTINCT user_id FROM social_sanctions \
                 WHERE user_id = ANY($1) AND (until IS NULL OR until > $2)",
        )
        .bind(users)
        .bind(now)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)
    }

    async fn delete_sanction(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
    ) -> Result<Option<SanctionRow>, DbError> {
        let row: Option<SanctionDb> = sqlx::query_as(
            "DELETE FROM social_sanctions WHERE id = $1 \
             RETURNING id, user_id, kind, until, reason, by_admin, created_at",
        )
        .bind(id)
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn insert_chat_batch(
        &self,
        tx: &mut Tx<'_>,
        entries: &[ChatLogEntry],
    ) -> Result<u64, DbError> {
        if entries.is_empty() {
            return Ok(0);
        }
        let mut qb: QueryBuilder<Postgres> =
            QueryBuilder::new("INSERT INTO chat_log (channel, scope, from_character, text, at) ");
        let mut count = 0u64;
        qb.push_values(
            entries
                .iter()
                .filter_map(|e| Uuid::parse_str(&e.from_character).ok().map(|cid| (e, cid))),
            |mut b, (e, cid)| {
                count += 1;
                b.push_bind(i16::from(e.channel))
                    .push_bind(&e.scope)
                    .push_bind(cid)
                    .push_bind(&e.text)
                    .push_bind(e.at);
            },
        );
        if count == 0 {
            return Ok(0);
        }
        let res = qb
            .build()
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected())
    }

    async fn prune_chat_log(&self, tx: &mut Tx<'_>, cutoff: DateTime<Utc>) -> Result<u64, DbError> {
        let res = sqlx::query("DELETE FROM chat_log WHERE at < $1")
            .bind(cutoff)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected())
    }

    async fn lock_friend_lists(&self, tx: &mut Tx<'_>, a: Uuid, b: Uuid) -> Result<(), DbError> {
        let (first, second) = if a <= b { (a, b) } else { (b, a) };
        for id in [first, second] {
            sqlx::query(
                "SELECT pg_advisory_xact_lock(hashtextextended('friends:' || $1::text, 0))",
            )
            .bind(id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        }
        Ok(())
    }

    async fn list_friends(
        &self,
        conn: Conn<'_>,
        character: Uuid,
    ) -> Result<Vec<FriendRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<FriendDb> = sqlx::query_as(
            "SELECT friend_id, created_at FROM friends WHERE character_id = $1 \
             ORDER BY created_at, friend_id",
        )
        .bind(character)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|r| FriendRow {
                friend_id: r.friend_id,
                created_at: r.created_at,
            })
            .collect())
    }

    async fn count_friends(&self, conn: Conn<'_>, character: Uuid) -> Result<i64, DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query_scalar("SELECT count(*) FROM friends WHERE character_id = $1")
            .bind(character)
            .fetch_one(&mut *g)
            .await
            .map_err(DbError::from_sqlx)
    }

    async fn are_friends(&self, conn: Conn<'_>, a: Uuid, b: Uuid) -> Result<bool, DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM friends WHERE character_id = $1 AND friend_id = $2)",
        )
        .bind(a)
        .bind(b)
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)
    }

    async fn insert_friendship(&self, tx: &mut Tx<'_>, a: Uuid, b: Uuid) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO friends (character_id, friend_id) VALUES ($1, $2), ($2, $1) \
             ON CONFLICT DO NOTHING",
        )
        .bind(a)
        .bind(b)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn delete_friendship(&self, tx: &mut Tx<'_>, a: Uuid, b: Uuid) -> Result<bool, DbError> {
        let res = sqlx::query(
            "DELETE FROM friends WHERE (character_id = $1 AND friend_id = $2) \
             OR (character_id = $2 AND friend_id = $1)",
        )
        .bind(a)
        .bind(b)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn insert_friend_request(
        &self,
        tx: &mut Tx<'_>,
        r: &FriendRequestRow,
    ) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO friend_requests (id, from_character, to_character, created_at) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(r.id)
        .bind(r.from_character)
        .bind(r.to_character)
        .bind(r.created_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn friend_request_between(
        &self,
        conn: Conn<'_>,
        from: Uuid,
        to: Uuid,
    ) -> Result<Option<FriendRequestRow>, DbError> {
        let mut g = conn.acquire().await?;
        let sql = format!(
            "SELECT {FRIEND_REQUEST_COLUMNS} FROM friend_requests \
             WHERE from_character = $1 AND to_character = $2"
        );
        let row: Option<FriendRequestDb> = sqlx::query_as(&sql)
            .bind(from)
            .bind(to)
            .fetch_optional(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn take_friend_request(
        &self,
        tx: &mut Tx<'_>,
        id: Uuid,
    ) -> Result<Option<FriendRequestRow>, DbError> {
        let sql =
            format!("DELETE FROM friend_requests WHERE id = $1 RETURNING {FRIEND_REQUEST_COLUMNS}");
        let row: Option<FriendRequestDb> = sqlx::query_as(&sql)
            .bind(id)
            .fetch_optional(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn delete_friend_requests_between(
        &self,
        tx: &mut Tx<'_>,
        a: Uuid,
        b: Uuid,
    ) -> Result<(), DbError> {
        sqlx::query(
            "DELETE FROM friend_requests WHERE (from_character = $1 AND to_character = $2) \
             OR (from_character = $2 AND to_character = $1)",
        )
        .bind(a)
        .bind(b)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn friend_requests_to(
        &self,
        conn: Conn<'_>,
        to: Uuid,
        limit: i64,
    ) -> Result<Vec<FriendRequestRow>, DbError> {
        let mut g = conn.acquire().await?;
        let sql = format!(
            "SELECT {FRIEND_REQUEST_COLUMNS} FROM friend_requests WHERE to_character = $1 \
             ORDER BY created_at, id LIMIT $2"
        );
        let rows: Vec<FriendRequestDb> = sqlx::query_as(&sql)
            .bind(to)
            .bind(limit)
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn friend_requests_from(
        &self,
        conn: Conn<'_>,
        from: Uuid,
        limit: i64,
    ) -> Result<Vec<FriendRequestRow>, DbError> {
        let mut g = conn.acquire().await?;
        let sql = format!(
            "SELECT {FRIEND_REQUEST_COLUMNS} FROM friend_requests WHERE from_character = $1 \
             ORDER BY created_at, id LIMIT $2"
        );
        let rows: Vec<FriendRequestDb> = sqlx::query_as(&sql)
            .bind(from)
            .bind(limit)
            .fetch_all(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn count_friend_requests_to(&self, conn: Conn<'_>, to: Uuid) -> Result<i64, DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query_scalar("SELECT count(*) FROM friend_requests WHERE to_character = $1")
            .bind(to)
            .fetch_one(&mut *g)
            .await
            .map_err(DbError::from_sqlx)
    }

    async fn count_friend_requests_from(&self, conn: Conn<'_>, from: Uuid) -> Result<i64, DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query_scalar("SELECT count(*) FROM friend_requests WHERE from_character = $1")
            .bind(from)
            .fetch_one(&mut *g)
            .await
            .map_err(DbError::from_sqlx)
    }

    async fn purge_character_social(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
    ) -> Result<(), DbError> {
        sqlx::query("DELETE FROM friend_requests WHERE from_character = $1 OR to_character = $1")
            .bind(character_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        sqlx::query("DELETE FROM friends WHERE character_id = $1 OR friend_id = $1")
            .bind(character_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        sqlx::query("DELETE FROM party_invites WHERE inviter = $1 OR target_character = $1")
            .bind(character_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        sqlx::query("DELETE FROM guild_invites WHERE inviter = $1 OR target_character = $1")
            .bind(character_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        sqlx::query("DELETE FROM character_houses WHERE character_id = $1")
            .bind(character_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn purge_user_social(&self, tx: &mut Tx<'_>, user_id: Uuid) -> Result<u64, DbError> {
        let res = sqlx::query("DELETE FROM social_sanctions WHERE user_id = $1")
            .bind(user_id)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected())
    }
}
