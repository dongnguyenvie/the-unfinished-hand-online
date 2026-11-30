//! sqlx: `ladder_entries` and `rift_runs` (§4.2, §14.6, P25).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_db::{Conn, DbError, Tx};
use sqlx::types::Json;
use uuid::Uuid;

use super::store::{PgStore, u16_of};
use crate::app::{LadderRow, LadderStore, LadderWrite};
use crate::domain::RiftRun;

#[derive(sqlx::FromRow)]
struct LadderDbRow {
    character_id: Uuid,
    name: String,
    class: String,
    level: i16,
    score: i64,
    time_ms: Option<i32>,
    detail: Json<serde_json::Value>,
    at: DateTime<Utc>,
}

fn ms(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

#[async_trait]
impl LadderStore for PgStore {
    async fn insert_rift_run(
        &self,
        tx: &mut Tx<'_>,
        run: &RiftRun,
        at: DateTime<Utc>,
    ) -> Result<bool, DbError> {
        let members: Vec<Uuid> = run.members.iter().map(|m| m.0).collect();
        let classes: Vec<&str> = run.members.iter().map(|m| m.1.as_str()).collect();
        let res = sqlx::query(
            "INSERT INTO rift_runs (id, realm, instance, level, members, classes, time_ms, \
             success, at) VALUES ($1, $2, $1, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (id) DO NOTHING",
        )
        .bind(run.instance)
        .bind(run.realm as i16)
        .bind(i16::from(run.level))
        .bind(members)
        .bind(classes)
        .bind(ms(run.time_ms))
        .bind(run.success)
        .bind(at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(res.rows_affected() > 0)
    }

    async fn put_ladder(&self, tx: &mut Tx<'_>, e: &LadderWrite) -> Result<(), DbError> {
        sqlx::query(
            "INSERT INTO ladder_entries (realm, board, class, character_id, score, time_ms, \
             detail, at) \
             SELECT $1, $2, class, id, $4, $5, $6, $7 FROM characters \
             WHERE id = $3 AND realm = $1 AND deleted_at IS NULL AND NOT wanderer \
             AND NOT EXISTS (SELECT 1 FROM seasons s WHERE s.id = $1 AND $1 > 0 \
                             AND (s.frozen_at IS NOT NULL OR s.ends_at <= $7)) \
             ON CONFLICT (realm, board, character_id) DO UPDATE SET \
             class = EXCLUDED.class, score = EXCLUDED.score, time_ms = EXCLUDED.time_ms, \
             detail = EXCLUDED.detail, at = EXCLUDED.at \
             WHERE EXCLUDED.score > ladder_entries.score \
             OR (EXCLUDED.score = ladder_entries.score \
                 AND EXCLUDED.time_ms < ladder_entries.time_ms)",
        )
        .bind(e.realm as i16)
        .bind(e.board)
        .bind(e.character)
        .bind(e.score)
        .bind(e.time_ms.map(ms))
        .bind(Json(&e.detail))
        .bind(e.at)
        .execute(tx.executor())
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn ladder(
        &self,
        conn: Conn<'_>,
        realm: u16,
        board: i16,
        class: Option<&str>,
        limit: i64,
    ) -> Result<Vec<LadderRow>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<LadderDbRow> = sqlx::query_as(
            "SELECT l.character_id, c.name, c.class, c.level, l.score, l.time_ms, l.detail, l.at \
             FROM ladder_entries l \
             JOIN characters c ON c.id = l.character_id AND c.deleted_at IS NULL AND NOT c.wanderer \
             WHERE l.realm = $1 AND l.board = $2 AND ($3::text IS NULL OR l.class = $3) \
             ORDER BY l.score DESC, l.time_ms, l.at, l.character_id LIMIT $4",
        )
        .bind(realm as i16)
        .bind(board)
        .bind(class)
        .bind(limit)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|r| LadderRow {
                character_id: r.character_id,
                name: r.name,
                class: r.class,
                level: u16_of(r.level),
                score: r.score,
                time_ms: r.time_ms.and_then(|t| u32::try_from(t).ok()),
                detail: r.detail.0,
                at: r.at,
            })
            .collect())
    }

    async fn ladder_realms(&self, conn: Conn<'_>, board: i16) -> Result<Vec<u16>, DbError> {
        let mut g = conn.acquire().await?;
        let rows: Vec<(i16,)> = sqlx::query_as(
            "SELECT DISTINCT realm FROM ladder_entries WHERE board = $1 ORDER BY realm",
        )
        .bind(board)
        .fetch_all(&mut *g)
        .await
        .map_err(DbError::from_sqlx)?;
        Ok(rows.into_iter().map(|r| u16_of(r.0)).collect())
    }
}
