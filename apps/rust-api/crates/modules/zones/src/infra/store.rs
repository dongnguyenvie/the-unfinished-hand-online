//! sqlx: `zone_instances` (migration `20261128100200_zones_instances.sql`).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_game_ticket::mmo::ZoneStateDto;
use rb_kernel_db::{Conn, DbError};
use uuid::Uuid;

use crate::app::{InstanceRow, InstanceStore, NewInstance};
use crate::domain::rift_level_of;

fn state_scope(zone_key: &str, realm: u16) -> String {
    format!("{zone_key}@r{realm}")
}

/// Stateless: the connection comes in as a [`Conn`].
pub struct PgInstances;

type Row = (
    Uuid,
    i16,
    i16,
    String,
    String,
    i64,
    DateTime<Utc>,
    Option<Vec<String>>,
);

#[async_trait]
impl InstanceStore for PgInstances {
    async fn live(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
        tier: u8,
        owner: Option<Uuid>,
    ) -> Result<Vec<InstanceRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT id, channel, kind, server_id, server_url, seed, created_at, key_affixes \
             FROM zone_instances WHERE status = 0 AND zone_key = $1 AND realm = $2 AND tier = $3 \
             AND owner_party IS NOT DISTINCT FROM $4 ORDER BY channel LIMIT 64",
        )
        .bind(zone_key)
        .bind(realm as i16)
        .bind(i16::from(tier))
        .bind(owner)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(
                |(id, channel, kind, server_id, server_url, seed, created_at, keys)| InstanceRow {
                    id,
                    channel: channel.max(0) as u16,
                    kind: kind.clamp(0, 255) as u8,
                    server_id,
                    server_url,
                    seed: seed.max(0) as u64,
                    created_at,
                    key_affixes: keys.unwrap_or_default(),
                },
            )
            .collect())
    }

    async fn insert(&self, conn: Conn<'_>, i: &NewInstance<'_>) -> Result<(), DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query(
            "INSERT INTO zone_instances (id, zone_key, realm, tier, channel, kind, server_id, \
             server_url, seed, owner_party, key_affixes, rift_level, status) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 0)",
        )
        .bind(i.id)
        .bind(i.zone_key)
        .bind(i.realm as i16)
        .bind(i16::from(i.tier))
        .bind(i.channel as i16)
        .bind(i16::from(i.kind))
        .bind(i.server_id)
        .bind(i.server_url)
        .bind(i.seed as i64)
        .bind(i.owner)
        .bind((!i.key_affixes.is_empty()).then(|| i.key_affixes.to_vec()))
        .bind(rift_level_of(i.zone_key).map(i16::from))
        .execute(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn close(&self, conn: Conn<'_>, id: Uuid) -> Result<(), DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query(
            "UPDATE zone_instances SET status = 1, closed_at = now() WHERE id = $1 AND status = 0",
        )
        .bind(id)
        .execute(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn bump_zone_state_epoch(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
    ) -> Result<ZoneStateDto, DbError> {
        let mut g = conn.acquire().await?;
        let scope = state_scope(zone_key, realm);
        let empty = serde_json::json!({});
        let (val, epoch): (serde_json::Value, i64) = sqlx::query_as(
            "INSERT INTO zone_state (zone_key, key, value, epoch, seq, updated_at) \
             VALUES ($1, 'world', $2, 1, 0, now()) \
             ON CONFLICT (zone_key, key) DO UPDATE \
             SET epoch = zone_state.epoch + 1, seq = 0, updated_at = now() \
             RETURNING value, epoch",
        )
        .bind(&scope)
        .bind(empty)
        .fetch_one(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        let mut dto: ZoneStateDto = serde_json::from_value(val).unwrap_or_default();
        dto.zone_key = zone_key.to_owned();
        dto.realm = realm;
        dto.epoch = epoch.max(0) as u64;
        dto.seq = 0;
        Ok(dto)
    }

    async fn load_zone_state(
        &self,
        conn: Conn<'_>,
        zone_key: &str,
        realm: u16,
    ) -> Result<Option<ZoneStateDto>, DbError> {
        let mut g = conn.acquire().await?;
        let scope = state_scope(zone_key, realm);
        let row: Option<(serde_json::Value, i64, i64)> = sqlx::query_as(
            "SELECT value, epoch, seq FROM zone_state WHERE zone_key = $1 AND key = 'world'",
        )
        .bind(&scope)
        .fetch_optional(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(row.map(|(val, epoch, seq)| {
            let mut dto: ZoneStateDto = serde_json::from_value(val).unwrap_or_default();
            dto.zone_key = zone_key.to_owned();
            dto.realm = realm;
            dto.epoch = epoch.max(0) as u64;
            dto.seq = seq.max(0) as u64;
            dto
        }))
    }

    async fn save_zone_state(&self, conn: Conn<'_>, state: &ZoneStateDto) -> Result<bool, DbError> {
        let mut g = conn.acquire().await?;
        let scope = state_scope(&state.zone_key, state.realm);
        let value = serde_json::to_value(state).unwrap_or_else(|_| serde_json::json!({}));
        let res = sqlx::query(
            "INSERT INTO zone_state (zone_key, key, value, epoch, seq, updated_at) \
             VALUES ($1, 'world', $2, $3, $4, now()) \
             ON CONFLICT (zone_key, key) DO UPDATE \
             SET value = EXCLUDED.value, epoch = EXCLUDED.epoch, seq = EXCLUDED.seq, updated_at = now() \
             WHERE zone_state.epoch < EXCLUDED.epoch \
                OR (zone_state.epoch = EXCLUDED.epoch AND zone_state.seq < EXCLUDED.seq)",
        )
        .bind(&scope)
        .bind(value)
        .bind(state.epoch as i64)
        .bind(state.seq as i64)
        .execute(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }
}
