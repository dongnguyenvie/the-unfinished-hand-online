//! sqlx: `territory_wars`, `territory_war_scores` (migration `20261129000000_zones_territory.sql`)
//! and the territory row of `zone_state`.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_game_ticket::mmo::{TerritoryDto, WarScoreDto};
use rb_kernel_db::{Conn, DbError, Tx};
use uuid::Uuid;

use crate::app::{DueWar, LockedWar, TerritoryStore};

/// The `zone_state` key of the holder of a territory.
const KEY: &str = "territory";

fn scope(zone_key: &str, realm: u16) -> String {
    format!("{zone_key}@r{realm}")
}

/// Stateless: the connection comes in as a [`Conn`] or a [`Tx`].
pub struct PgTerritories;

#[async_trait]
impl TerritoryStore for PgTerritories {
    async fn record_score(
        &self,
        tx: &mut Tx<'_>,
        s: &WarScoreDto,
        instance: Uuid,
        ends: DateTime<Utc>,
    ) -> Result<bool, DbError> {
        sqlx::query(
            "INSERT INTO territory_wars (zone_key, realm, war, event, cup_points, ends_at) \
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (zone_key, realm, war) DO NOTHING",
        )
        .bind(&s.zone_key)
        .bind(s.realm as i16)
        .bind(i64::from(s.war))
        .bind(&s.event)
        .bind(i64::from(s.cup_points))
        .bind(ends)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        // Locked so a settlement cannot sum the scores between this check and the write.
        let (open,): (bool,) = sqlx::query_as(
            "SELECT settled_at IS NULL FROM territory_wars \
             WHERE zone_key = $1 AND realm = $2 AND war = $3 FOR UPDATE",
        )
        .bind(&s.zone_key)
        .bind(s.realm as i16)
        .bind(i64::from(s.war))
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        if !open {
            return Ok(false);
        }
        let res = sqlx::query(
            "INSERT INTO territory_war_scores \
             (zone_key, realm, war, instance, seq, sepia, graphite, chalk) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (zone_key, realm, war, instance) DO UPDATE \
             SET seq = EXCLUDED.seq, sepia = EXCLUDED.sepia, graphite = EXCLUDED.graphite, \
                 chalk = EXCLUDED.chalk, updated_at = now() \
             WHERE territory_war_scores.seq < EXCLUDED.seq",
        )
        .bind(&s.zone_key)
        .bind(s.realm as i16)
        .bind(i64::from(s.war))
        .bind(instance)
        .bind(i64::from(s.seq))
        .bind(i64::from(s.score[0]))
        .bind(i64::from(s.score[1]))
        .bind(i64::from(s.score[2]))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn due(
        &self,
        conn: Conn<'_>,
        before: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<DueWar>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(String, i16, i64)> = sqlx::query_as(
            "SELECT zone_key, realm, war FROM territory_wars \
             WHERE settled_at IS NULL AND ends_at <= $1 ORDER BY ends_at, war LIMIT $2",
        )
        .bind(before)
        .bind(limit)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(zone_key, realm, war)| DueWar {
                zone_key,
                realm: realm.max(0) as u16,
                war: u32::try_from(war).unwrap_or(0),
            })
            .collect())
    }

    async fn lock_due(&self, tx: &mut Tx<'_>, war: &DueWar) -> Result<Option<LockedWar>, DbError> {
        let row: Option<(i64,)> = sqlx::query_as(
            "SELECT cup_points FROM territory_wars \
             WHERE zone_key = $1 AND realm = $2 AND war = $3 AND settled_at IS NULL \
             FOR UPDATE SKIP LOCKED",
        )
        .bind(&war.zone_key)
        .bind(war.realm as i16)
        .bind(i64::from(war.war))
        .fetch_optional(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        let Some((cup_points,)) = row else {
            return Ok(None);
        };
        // The channels' totals, summed.
        let (a, b, c): (i64, i64, i64) = sqlx::query_as(
            "SELECT COALESCE(SUM(sepia), 0)::bigint, COALESCE(SUM(graphite), 0)::bigint, \
             COALESCE(SUM(chalk), 0)::bigint FROM territory_war_scores \
             WHERE zone_key = $1 AND realm = $2 AND war = $3",
        )
        .bind(&war.zone_key)
        .bind(war.realm as i16)
        .bind(i64::from(war.war))
        .fetch_one(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(Some(LockedWar {
            cup_points: u32::try_from(cup_points).unwrap_or(0),
            score: [a, b, c].map(|v| v.max(0) as u64),
        }))
    }

    async fn territory(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
    ) -> Result<Option<TerritoryDto>, DbError> {
        let mut g = conn.acquire().await?;
        let row: Option<(serde_json::Value,)> =
            sqlx::query_as("SELECT value FROM zone_state WHERE zone_key = $1 AND key = $2")
                .bind(scope(zone_key, realm))
                .bind(KEY)
                .fetch_optional(&mut *g)
                .await
                .map_err(DbError::from_sqlx)?;
        Ok(row.and_then(|(v,)| serde_json::from_value(v).ok()))
    }

    async fn put_territory(&self, tx: &mut Tx<'_>, t: &TerritoryDto) -> Result<(), DbError> {
        let value = serde_json::to_value(t).unwrap_or_else(|_| serde_json::json!({}));
        // `seq` is the war that decided it: an older war settled late changes nothing.
        sqlx::query(
            "INSERT INTO zone_state (zone_key, key, value, epoch, seq, updated_at) \
             VALUES ($1, $2, $3, 0, $4, now()) \
             ON CONFLICT (zone_key, key) DO UPDATE \
             SET value = EXCLUDED.value, seq = EXCLUDED.seq, updated_at = now() \
             WHERE zone_state.seq < EXCLUDED.seq",
        )
        .bind(scope(&t.zone_key, t.realm))
        .bind(KEY)
        .bind(value)
        .bind(i64::from(t.war))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn mark_settled(
        &self,
        tx: &mut Tx<'_>,
        war: &DueWar,
        winner: Option<u8>,
        now: DateTime<Utc>,
    ) -> Result<(), DbError> {
        sqlx::query(
            "UPDATE territory_wars SET settled_at = $4, winner = $5 \
             WHERE zone_key = $1 AND realm = $2 AND war = $3",
        )
        .bind(&war.zone_key)
        .bind(war.realm as i16)
        .bind(i64::from(war.war))
        .bind(now)
        .bind(winner.map(i16::from))
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn territories(&self, conn: Conn<'_>, realm: u16) -> Result<Vec<TerritoryDto>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(serde_json::Value,)> = sqlx::query_as(
            "SELECT value FROM zone_state WHERE key = $1 AND zone_key LIKE $2 ORDER BY zone_key \
             LIMIT 256",
        )
        .bind(KEY)
        .bind(format!("%@r{realm}"))
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .filter_map(|(v,)| serde_json::from_value(v).ok())
            .collect())
    }
}
