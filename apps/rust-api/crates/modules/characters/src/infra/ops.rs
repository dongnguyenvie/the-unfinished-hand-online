//! sqlx for anti-cheat and ops (§16.4, P31): `character_hourly`, the review of
//! `character_flags` and the kill-trading read of `pk_kills`.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_db::{Conn, DbError, Tx};
use serde_json::Value;
use sqlx::types::Json;
use uuid::Uuid;

use super::PgStore;
use crate::app::ports::{FlagRow, FlaggedRow, HourRow, KillRow, OpsStore};
use crate::domain::HourGain;

fn i64_of(v: u64) -> i64 {
    i64::try_from(v).unwrap_or(i64::MAX)
}

fn u64_of(v: i64) -> u64 {
    u64::try_from(v).unwrap_or(0)
}

#[derive(sqlx::FromRow)]
struct HourDbRow {
    character_id: Uuid,
    hour: DateTime<Utc>,
    level: i16,
    xp: i64,
    levels: i64,
    gold: i64,
    items: i64,
    kills: i64,
    pvp_kills: i64,
    trade_gold: i64,
}

#[async_trait]
impl OpsStore for PgStore {
    async fn count_items(&self, tx: &mut Tx<'_>, uids: &[u64]) -> Result<u64, DbError> {
        let uids: Vec<i64> = uids.iter().map(|u| i64_of(*u)).collect();
        let n: i64 = sqlx::query_scalar("SELECT count(*) FROM items WHERE uid = ANY($1)")
            .bind(uids)
            .fetch_one(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(u64_of(n))
    }

    async fn add_hourly(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        hour: DateTime<Utc>,
        level: u16,
        g: &HourGain,
    ) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO character_hourly AS h \
             (character_id, hour, level, xp, levels, gold, items, kills, pvp_kills, trade_gold) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
             ON CONFLICT (character_id, hour) DO UPDATE SET \
             level = greatest(h.level, excluded.level), xp = h.xp + excluded.xp, \
             levels = h.levels + excluded.levels, gold = h.gold + excluded.gold, \
             items = h.items + excluded.items, kills = h.kills + excluded.kills, \
             pvp_kills = h.pvp_kills + excluded.pvp_kills, \
             trade_gold = h.trade_gold + excluded.trade_gold",
        )
        .bind(character)
        .bind(hour)
        .bind(i16::try_from(level).unwrap_or(i16::MAX))
        .bind(i64_of(g.xp))
        .bind(i64_of(g.levels))
        .bind(i64_of(g.gold))
        .bind(i64_of(g.items))
        .bind(i64_of(g.kills))
        .bind(i64_of(g.pvp_kills))
        .bind(i64_of(g.trade_gold))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn check_hours(
        &self,
        tx: &mut Tx<'_>,
        before: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<HourRow>, DbError> {
        let rows: Vec<HourDbRow> = sqlx::query_as(
            "UPDATE character_hourly SET checked = true WHERE (character_id, hour) IN \
             (SELECT character_id, hour FROM character_hourly WHERE NOT checked AND hour < $1 \
              ORDER BY hour LIMIT $2 FOR UPDATE SKIP LOCKED) \
             RETURNING character_id, hour, level, xp, levels, gold, items, kills, pvp_kills, \
             trade_gold",
        )
        .bind(before)
        .bind(limit)
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|r| HourRow {
                character: r.character_id,
                hour: r.hour,
                level: u16::try_from(r.level).unwrap_or(0),
                gain: HourGain {
                    xp: u64_of(r.xp),
                    levels: u64_of(r.levels),
                    gold: u64_of(r.gold),
                    items: u64_of(r.items),
                    kills: u64_of(r.kills),
                    pvp_kills: u64_of(r.pvp_kills),
                    trade_gold: u64_of(r.trade_gold),
                },
            })
            .collect())
    }

    async fn prune_hours(&self, tx: &mut Tx<'_>, before: DateTime<Utc>) -> Result<(), DbError> {
        sqlx::query("DELETE FROM character_hourly WHERE hour < $1")
            .bind(before)
            .execute(tx.executor())
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn busy_pairs(
        &self,
        tx: &mut Tx<'_>,
        since: DateTime<Utc>,
        min: usize,
    ) -> Result<Vec<KillRow>, DbError> {
        let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(
            "WITH recent AS (SELECT id, killer, victim, at, least(killer, victim) AS a, \
             greatest(killer, victim) AS b FROM pk_kills WHERE at >= $1), \
             busy AS (SELECT a, b FROM recent GROUP BY a, b HAVING count(*) >= $2) \
             SELECT killer, victim FROM recent JOIN busy USING (a, b) ORDER BY a, b, at, id",
        )
        .bind(since)
        .bind(i64_of(min as u64))
        .fetch_all(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(killer, victim)| KillRow { killer, victim })
            .collect())
    }

    async fn flagged_with_since(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        reason: &str,
        other: Uuid,
        since: DateTime<Utc>,
    ) -> Result<bool, DbError> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM character_flags WHERE character_id = $1 \
             AND reason = $2 AND detail->>'other' = $3 AND at >= $4)",
        )
        .bind(character)
        .bind(reason)
        .bind(other.hyphenated().to_string())
        .bind(since)
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)
    }

    async fn flagged(
        &self,
        conn: Conn<'_>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<FlaggedRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(Uuid, Uuid, String, i64, Vec<String>, DateTime<Utc>)> = sqlx::query_as(
            "SELECT c.id, c.user_id, c.name, count(*), \
             array_agg(DISTINCT f.reason ORDER BY f.reason), max(f.at) \
             FROM character_flags f JOIN characters c ON c.id = f.character_id \
             WHERE f.reviewed_at IS NULL AND c.deleted_at IS NULL \
             GROUP BY c.id ORDER BY max(f.at) DESC, c.id LIMIT $1 OFFSET $2",
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(
                |(character, user_id, name, open, reasons, last_at)| FlaggedRow {
                    character,
                    user_id,
                    name,
                    open,
                    reasons,
                    last_at,
                },
            )
            .collect())
    }

    async fn flags_of(
        &self,
        conn: Conn<'_>,
        character: Uuid,
        limit: i64,
    ) -> Result<Vec<FlagRow>, DbError> {
        let mut g = conn.acquire().await?;
        #[allow(clippy::type_complexity)]
        let rows: Vec<(
            i64,
            i64,
            i64,
            String,
            Json<Value>,
            Option<DateTime<Utc>>,
            DateTime<Utc>,
        )> = sqlx::query_as(
            "SELECT id, epoch, seq, reason, detail, reviewed_at, at FROM character_flags \
             WHERE character_id = $1 ORDER BY id DESC LIMIT $2",
        )
        .bind(character)
        .bind(limit)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(
                |(id, epoch, seq, reason, detail, reviewed_at, at)| FlagRow {
                    id,
                    epoch: u64_of(epoch),
                    seq: u64_of(seq),
                    reason,
                    detail: detail.0,
                    reviewed_at,
                    at,
                },
            )
            .collect())
    }

    async fn review_flags(
        &self,
        tx: &mut Tx<'_>,
        character: Uuid,
        up_to: i64,
        now: DateTime<Utc>,
    ) -> Result<u64, DbError> {
        let r = sqlx::query(
            "UPDATE character_flags SET reviewed_at = $3 \
             WHERE character_id = $1 AND id <= $2 AND reviewed_at IS NULL",
        )
        .bind(character)
        .bind(up_to)
        .bind(now)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(r.rows_affected())
    }
}
