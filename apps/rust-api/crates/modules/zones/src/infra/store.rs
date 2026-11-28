//! sqlx: `zone_instances` (migration `20261128100200_zones_instances.sql`).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_db::{Conn, DbError};
use uuid::Uuid;

use crate::app::{InstanceRow, InstanceStore, NewInstance};

/// Stateless: the connection comes in as a [`Conn`].
pub struct PgInstances;

type Row = (Uuid, i16, i16, String, String, i64, DateTime<Utc>);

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
            "SELECT id, channel, kind, server_id, server_url, seed, created_at FROM zone_instances \
             WHERE status = 0 AND zone_key = $1 AND realm = $2 AND tier = $3 \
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
                |(id, channel, kind, server_id, server_url, seed, created_at)| InstanceRow {
                    id,
                    channel: channel.max(0) as u16,
                    kind: kind.clamp(0, 255) as u8,
                    server_id,
                    server_url,
                    seed: seed.max(0) as u64,
                    created_at,
                },
            )
            .collect())
    }

    async fn insert(&self, conn: Conn<'_>, i: &NewInstance<'_>) -> Result<(), DbError> {
        let mut g = conn.acquire().await?;
        sqlx::query(
            "INSERT INTO zone_instances (id, zone_key, realm, tier, channel, kind, server_id, \
             server_url, seed, owner_party, status) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 0)",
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
}
