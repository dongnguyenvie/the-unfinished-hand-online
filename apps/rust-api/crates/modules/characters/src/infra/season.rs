//! sqlx: `seasons`, `season_rewards` and the season merge (mmo.md §14.5, P26).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_db::{Conn, DbError, Tx};
use uuid::Uuid;

use super::store::{PgStore, u16_of, uid_of, uids};
use crate::app::{NewSeasonReward, RealmCharacter, SeasonRow, SeasonStore};

/// `ladder_entries.board` of the rift ladders.
const RIFT_BOARDS: [i16; 2] = [1, 2];

#[derive(sqlx::FromRow)]
struct SeasonDbRow {
    id: i16,
    name: String,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    frozen_at: Option<DateTime<Utc>>,
    merged_at: Option<DateTime<Utc>>,
}

impl From<SeasonDbRow> for SeasonRow {
    fn from(r: SeasonDbRow) -> Self {
        Self {
            id: u16_of(r.id),
            key: r.name,
            starts_at: r.starts_at,
            ends_at: r.ends_at,
            frozen_at: r.frozen_at,
            merged_at: r.merged_at,
        }
    }
}

const SEASON_COLUMNS: &str = "id, name, starts_at, ends_at, frozen_at, merged_at";

/// The season running at `$1`, the lowest id first.
fn live_season_sql() -> String {
    format!(
        "SELECT {SEASON_COLUMNS} FROM seasons \
         WHERE id > 0 AND starts_at <= $1 AND ends_at > $1 AND merged_at IS NULL \
         ORDER BY id LIMIT 1"
    )
}

fn realm_db(realm: u16) -> i16 {
    i16::try_from(realm).unwrap_or(i16::MAX)
}

#[async_trait]
impl SeasonStore for PgStore {
    async fn sync_season(
        &self,
        tx: &mut Tx<'_>,
        id: u16,
        key: &str,
        starts_at: DateTime<Utc>,
        ends_at: DateTime<Utc>,
    ) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO seasons (id, name, theme, starts_at, ends_at) VALUES ($1, $2, $2, $3, $4) \
             ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name, theme = EXCLUDED.theme, \
             starts_at = EXCLUDED.starts_at, ends_at = EXCLUDED.ends_at \
             WHERE seasons.frozen_at IS NULL AND seasons.merged_at IS NULL \
             AND (seasons.name, seasons.starts_at, seasons.ends_at) \
                 IS DISTINCT FROM (EXCLUDED.name, EXCLUDED.starts_at, EXCLUDED.ends_at)",
        )
        .bind(realm_db(id))
        .bind(key)
        .bind(starts_at)
        .bind(ends_at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn season(&self, conn: Conn<'_>, id: u16) -> Result<Option<SeasonRow>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<SeasonDbRow> = sqlx::query_as(&format!(
            "SELECT {SEASON_COLUMNS} FROM seasons WHERE id = $1"
        ))
        .bind(realm_db(id))
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn live_season(
        &self,
        conn: Conn<'_>,
        now: DateTime<Utc>,
    ) -> Result<Option<SeasonRow>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<SeasonDbRow> = sqlx::query_as(&live_season_sql())
            .bind(now)
            .fetch_optional(&mut *g)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn lock_live_season(
        &self,
        tx: &mut Tx<'_>,
        now: DateTime<Utc>,
    ) -> Result<Option<SeasonRow>, DbError> {
        let sql = format!("{} FOR SHARE", live_season_sql());
        let row: Option<SeasonDbRow> = sqlx::query_as(&sql)
            .bind(now)
            .fetch_optional(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn ended_seasons(
        &self,
        conn: Conn<'_>,
        now: DateTime<Utc>,
    ) -> Result<Vec<SeasonRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<SeasonDbRow> = sqlx::query_as(&format!(
            "SELECT {SEASON_COLUMNS} FROM seasons \
             WHERE id > 0 AND ends_at <= $1 AND merged_at IS NULL ORDER BY id"
        ))
        .bind(now)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn lock_season(&self, tx: &mut Tx<'_>, id: u16) -> Result<Option<SeasonRow>, DbError> {
        let row: Option<SeasonDbRow> = sqlx::query_as(&format!(
            "SELECT {SEASON_COLUMNS} FROM seasons WHERE id = $1 FOR UPDATE"
        ))
        .bind(realm_db(id))
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(Into::into))
    }

    async fn set_frozen(&self, tx: &mut Tx<'_>, id: u16, at: DateTime<Utc>) -> Result<(), DbError> {
        sqlx::query("UPDATE seasons SET frozen_at = $2 WHERE id = $1 AND frozen_at IS NULL")
            .bind(realm_db(id))
            .bind(at)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn set_merged(&self, tx: &mut Tx<'_>, id: u16, at: DateTime<Utc>) -> Result<(), DbError> {
        sqlx::query("UPDATE seasons SET merged_at = $2 WHERE id = $1 AND merged_at IS NULL")
            .bind(realm_db(id))
            .bind(at)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn realm_accounts(
        &self,
        conn: Conn<'_>,
        realm: u16,
        limit: i64,
    ) -> Result<Vec<Uuid>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(Uuid,)> = sqlx::query_as(
            "SELECT user_id FROM characters WHERE realm = $1 \
             UNION \
             SELECT i.owner_id FROM items i WHERE i.realm = $1 AND i.owner_kind = 1 \
             AND EXISTS (SELECT 1 FROM characters c WHERE c.user_id = i.owner_id) \
             LIMIT $2",
        )
        .bind(realm_db(realm))
        .bind(limit)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    async fn lock_realm_characters(
        &self,
        tx: &mut Tx<'_>,
        user: Uuid,
        realm: u16,
    ) -> Result<Vec<RealmCharacter>, DbError> {
        let rows: Vec<(Uuid, bool)> = sqlx::query_as(
            "SELECT id, deleted_at IS NOT NULL FROM characters \
             WHERE user_id = $1 AND realm = $2 ORDER BY created_at, id FOR UPDATE",
        )
        .bind(user)
        .bind(realm_db(realm))
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(id, deleted)| RealmCharacter { id, deleted })
            .collect())
    }

    async fn oldest_eternal(&self, conn: Conn<'_>, user: Uuid) -> Result<Option<Uuid>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<(Uuid,)> = sqlx::query_as(
            "SELECT id FROM characters WHERE user_id = $1 AND realm = 0 AND deleted_at IS NULL \
             ORDER BY created_at, id LIMIT 1",
        )
        .bind(user)
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(|r| r.0))
    }

    async fn cancel_realm_listings(
        &self,
        tx: &mut Tx<'_>,
        sellers: &[Uuid],
        realm: u16,
    ) -> Result<Vec<(Uuid, Uuid, u64)>, DbError> {
        let rows: Vec<(Uuid, Uuid, i64)> = sqlx::query_as(
            "UPDATE market_listings SET status = 2 \
             WHERE seller = ANY($1) AND realm = $2 AND status = 0 \
             RETURNING id, seller, item_uid",
        )
        .bind(sellers)
        .bind(realm_db(realm))
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(id, seller, uid)| (id, seller, uid_of(uid)))
            .collect())
    }

    async fn move_to_eternal(
        &self,
        tx: &mut Tx<'_>,
        characters: &[Uuid],
        realm: u16,
    ) -> Result<u64, DbError> {
        // Items first: those of the mail are found by the mail's recipient, whatever its realm.
        sqlx::query(
            "UPDATE items SET realm = 0 WHERE realm = $2 AND \
             ((owner_kind = 0 AND owner_id = ANY($1)) OR \
              (owner_kind = 3 AND owner_id IN (SELECT id FROM mail WHERE character_id = ANY($1))))",
        )
        .bind(characters)
        .bind(realm_db(realm))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        sqlx::query("UPDATE mail SET realm = 0 WHERE character_id = ANY($1) AND realm = $2")
            .bind(characters)
            .bind(realm_db(realm))
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        // A new epoch: a save of a lease taken before the merge is stale (M7).
        let r = sqlx::query(
            "UPDATE characters SET realm = 0, lease_epoch = lease_epoch + 1, save_seq = 0, \
             updated_at = now() WHERE id = ANY($1) AND realm = $2",
        )
        .bind(characters)
        .bind(realm_db(realm))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected())
    }

    async fn stash_uids(
        &self,
        conn: Conn<'_>,
        user: Uuid,
        realm: u16,
    ) -> Result<Vec<u64>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(i64,)> = sqlx::query_as(
            "SELECT uid FROM items WHERE owner_kind = 1 AND owner_id = $1 AND realm = $2 \
             ORDER BY slot, uid FOR UPDATE",
        )
        .bind(user)
        .bind(realm_db(realm))
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|r| uid_of(r.0)).collect())
    }

    async fn set_items_realm(
        &self,
        tx: &mut Tx<'_>,
        list: &[u64],
        realm: u16,
    ) -> Result<(), DbError> {
        sqlx::query("UPDATE items SET realm = $2 WHERE uid = ANY($1)")
            .bind(uids(list))
            .bind(realm_db(realm))
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn insert_season_reward(
        &self,
        tx: &mut Tx<'_>,
        r: &NewSeasonReward<'_>,
    ) -> Result<bool, DbError> {
        let res = sqlx::query(
            "INSERT INTO season_rewards (season, reward, character_id, rank, mail_id, at) \
             SELECT $1, $2, $3, $4, $5, $6 WHERE EXISTS (SELECT 1 FROM characters WHERE id = $3) \
             ON CONFLICT DO NOTHING",
        )
        .bind(realm_db(r.season))
        .bind(r.reward)
        .bind(r.character)
        .bind(r.rank.map(|n| i32::try_from(n).unwrap_or(i32::MAX)))
        .bind(r.mail)
        .bind(r.at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn season_reward_granted(
        &self,
        conn: Conn<'_>,
        season: u16,
        reward: &str,
    ) -> Result<bool, DbError> {
        let mut g = conn.acquire().await?;
        let (granted,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM season_rewards WHERE season = $1 AND reward = $2)",
        )
        .bind(realm_db(season))
        .bind(reward)
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(granted)
    }

    async fn season_rewards_of(
        &self,
        conn: Conn<'_>,
        season: u16,
        character: Uuid,
    ) -> Result<Vec<String>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT reward FROM season_rewards WHERE season = $1 AND character_id = $2 \
             ORDER BY reward",
        )
        .bind(realm_db(season))
        .bind(character)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    async fn keystone_best(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        realm: u16,
    ) -> Result<u16, DbError> {
        let mut g = conn.acquire().await?;
        let (best,): (Option<i64>,) = sqlx::query_as(
            "SELECT max(score) FROM ladder_entries \
             WHERE character_id = $1 AND realm = $2 AND board = ANY($3)",
        )
        .bind(character)
        .bind(realm_db(realm))
        .bind(&RIFT_BOARDS[..])
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(best.map_or(0, |b| u16::try_from(b.max(0)).unwrap_or(u16::MAX)))
    }

    async fn left_in_realm(&self, conn: Conn<'_>, realm: u16) -> Result<bool, DbError> {
        let mut g = conn.acquire().await?;
        let (left,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM characters WHERE realm = $1) \
             OR EXISTS (SELECT 1 FROM items i WHERE i.realm = $1 AND i.owner_kind = 1 \
                        AND EXISTS (SELECT 1 FROM characters c WHERE c.user_id = i.owner_id))",
        )
        .bind(realm_db(realm))
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(left)
    }
}
