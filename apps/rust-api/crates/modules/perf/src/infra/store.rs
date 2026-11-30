//! `perf_reports` on Postgres.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rb_kernel_db::{Conn, DbError};

use crate::app::Repository;
use crate::domain::{CauseCount, PerfReport, SummaryRow};

/// Postgres implementation of [`Repository`]. Stateless: the connection comes in as a [`Conn`].
pub struct PgStore;

/// A row of the summary query; the total row has no group (`GROUPING SETS`).
#[derive(sqlx::FromRow)]
struct GroupRow {
    total: bool,
    os: Option<String>,
    browser: Option<String>,
    gpu_vendor: Option<String>,
    sessions: i64,
    play_minutes: f64,
    frame_p50_ms: f64,
    frame_p95_ms: f64,
    frame_p95_worst_ms: f64,
    fps_avg: f64,
    hitch50_per_min: f64,
    hitch100_per_min: f64,
}

impl From<GroupRow> for SummaryRow {
    fn from(r: GroupRow) -> Self {
        let all = || "all".to_owned();
        Self {
            os: r.os.unwrap_or_else(all),
            browser: r.browser.unwrap_or_else(all),
            gpu_vendor: r.gpu_vendor.unwrap_or_else(all),
            sessions: r.sessions,
            play_minutes: r.play_minutes,
            frame_p50_ms: r.frame_p50_ms,
            frame_p95_ms: r.frame_p95_ms,
            frame_p95_worst_ms: r.frame_p95_worst_ms,
            fps_avg: r.fps_avg,
            hitch50_per_min: r.hitch50_per_min,
            hitch100_per_min: r.hitch100_per_min,
        }
    }
}

const UPSERT: &str = "INSERT INTO perf_reports (session_id, first_at, received_at, reports, play_seconds, \
     frames, fps_avg, fps_p5, frame_p50_ms, frame_p95_ms, frame_p99_ms, hitch50_per_min, \
     hitch100_per_min, hitch_causes, graphics, frame_cap, auto_scale, gpu, gpu_vendor, browser, \
     browser_major, os, touch, screen_w, screen_h, dpr, first_load_ms, sign_in_ms, zone) \
     VALUES ($1, $2, $2, 1, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, \
     $18, $19, $20, $21, $22, $23, $24, $25, $26, $27) \
     ON CONFLICT (session_id) DO UPDATE SET received_at = EXCLUDED.received_at, \
     reports = perf_reports.reports + 1, play_seconds = EXCLUDED.play_seconds, \
     frames = EXCLUDED.frames, fps_avg = EXCLUDED.fps_avg, fps_p5 = EXCLUDED.fps_p5, \
     frame_p50_ms = EXCLUDED.frame_p50_ms, frame_p95_ms = EXCLUDED.frame_p95_ms, \
     frame_p99_ms = EXCLUDED.frame_p99_ms, hitch50_per_min = EXCLUDED.hitch50_per_min, \
     hitch100_per_min = EXCLUDED.hitch100_per_min, hitch_causes = EXCLUDED.hitch_causes, \
     graphics = EXCLUDED.graphics, frame_cap = EXCLUDED.frame_cap, \
     auto_scale = EXCLUDED.auto_scale, gpu = EXCLUDED.gpu, gpu_vendor = EXCLUDED.gpu_vendor, \
     browser = EXCLUDED.browser, browser_major = EXCLUDED.browser_major, os = EXCLUDED.os, \
     touch = EXCLUDED.touch, screen_w = EXCLUDED.screen_w, screen_h = EXCLUDED.screen_h, \
     dpr = EXCLUDED.dpr, first_load_ms = EXCLUDED.first_load_ms, \
     sign_in_ms = EXCLUDED.sign_in_ms, zone = EXCLUDED.zone";

// Per group: the median and p95 over sessions of each session's frame times, the median FPS and
// the hitches per minute weighted by play time; `()` adds the row of every session.
const SUMMARY: &str = "SELECT GROUPING(os, browser, gpu_vendor) <> 0 AS total, os, browser, gpu_vendor, \
     count(*) AS sessions, \
     coalesce(sum(play_seconds), 0)::float8 / 60 AS play_minutes, \
     coalesce(percentile_cont(0.5) WITHIN GROUP (ORDER BY frame_p50_ms), 0)::float8 AS frame_p50_ms, \
     coalesce(percentile_cont(0.5) WITHIN GROUP (ORDER BY frame_p95_ms), 0)::float8 AS frame_p95_ms, \
     coalesce(percentile_cont(0.95) WITHIN GROUP (ORDER BY frame_p95_ms), 0)::float8 AS frame_p95_worst_ms, \
     coalesce(percentile_cont(0.5) WITHIN GROUP (ORDER BY fps_avg), 0)::float8 AS fps_avg, \
     coalesce(sum(hitch50_per_min * play_seconds) / nullif(sum(play_seconds), 0), 0)::float8 \
       AS hitch50_per_min, \
     coalesce(sum(hitch100_per_min * play_seconds) / nullif(sum(play_seconds), 0), 0)::float8 \
       AS hitch100_per_min \
     FROM perf_reports WHERE received_at >= $1 \
     GROUP BY GROUPING SETS ((os, browser, gpu_vendor), ()) \
     ORDER BY total DESC, sessions DESC, os, browser, gpu_vendor \
     LIMIT $2";

const CAUSES: &str = "SELECT c.key AS cause, sum(c.value::bigint)::bigint AS count \
     FROM perf_reports, jsonb_each_text(perf_reports.hitch_causes) AS c \
     WHERE received_at >= $1 GROUP BY c.key ORDER BY count DESC, cause LIMIT $2";

#[async_trait]
impl Repository for PgStore {
    async fn upsert(
        &self,
        conn: Conn<'_>,
        r: &PerfReport,
        now: DateTime<Utc>,
    ) -> Result<(), DbError> {
        let causes = r
            .hitch_causes
            .as_ref()
            .map(|m| serde_json::to_value(m).unwrap_or_default());
        let mut guard = conn.acquire().await?;
        sqlx::query(UPSERT)
            .bind(r.session_id)
            .bind(now)
            .bind(r.play_seconds)
            .bind(r.frames)
            .bind(r.fps_avg)
            .bind(r.fps_p5)
            .bind(r.frame_p50_ms)
            .bind(r.frame_p95_ms)
            .bind(r.frame_p99_ms)
            .bind(r.hitch50_per_min)
            .bind(r.hitch100_per_min)
            .bind(causes)
            .bind(&r.graphics)
            .bind(r.frame_cap)
            .bind(r.auto_scale)
            .bind(&r.gpu)
            .bind(&r.gpu_vendor)
            .bind(&r.browser)
            .bind(r.browser_major)
            .bind(&r.os)
            .bind(r.touch)
            .bind(r.screen_w)
            .bind(r.screen_h)
            .bind(r.dpr)
            .bind(r.first_load_ms)
            .bind(r.sign_in_ms)
            .bind(&r.zone)
            .execute(&mut *guard)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(())
    }

    async fn summary(
        &self,
        conn: Conn<'_>,
        since: DateTime<Utc>,
        limit: i64,
    ) -> Result<(Vec<SummaryRow>, Option<SummaryRow>), DbError> {
        let mut guard = conn.acquire().await?;
        // +1: the total row comes first and is not a group.
        let rows: Vec<GroupRow> = sqlx::query_as(SUMMARY)
            .bind(since)
            .bind(limit + 1)
            .fetch_all(&mut *guard)
            .await
            .map_err(DbError::from_sqlx)?;
        let mut total = None;
        let mut groups = Vec::with_capacity(rows.len());
        for r in rows {
            if r.total {
                // Postgres answers the empty grouping set with one row even over no input (NULLs, coalesced).
                if r.sessions > 0 {
                    total = Some(r.into());
                }
            } else {
                groups.push(r.into());
            }
        }
        Ok((groups, total))
    }

    async fn causes(
        &self,
        conn: Conn<'_>,
        since: DateTime<Utc>,
        limit: i64,
    ) -> Result<Vec<CauseCount>, DbError> {
        let mut guard = conn.acquire().await?;
        let rows: Vec<(String, i64)> = sqlx::query_as(CAUSES)
            .bind(since)
            .bind(limit)
            .fetch_all(&mut *guard)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(rows
            .into_iter()
            .map(|(cause, count)| CauseCount { cause, count })
            .collect())
    }

    async fn prune(&self, conn: Conn<'_>, before: DateTime<Utc>) -> Result<u64, DbError> {
        let mut guard = conn.acquire().await?;
        let done = sqlx::query("DELETE FROM perf_reports WHERE received_at < $1")
            .bind(before)
            .execute(&mut *guard)
            .await
            .map_err(DbError::from_sqlx)?;
        Ok(done.rows_affected())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use chrono::Duration;
    use rb_kernel_db::{Db, DbOptions};

    use super::*;
    use crate::domain::validate;
    use crate::testutil::{at, database_url};

    /// The migrated database of the run (`TEST_DATABASE_URL`), `None` (skip) when the run has none.
    fn db() -> Option<Db> {
        let Some(url) = database_url() else {
            eprintln!("skipped: TEST_DATABASE_URL is not set");
            return None;
        };
        Some(Db::connect_lazy(&DbOptions::new(url)).unwrap())
    }

    fn report(id: u8, os: &str, gpu: &str, p95: f64, causes: &[(&str, u32)]) -> PerfReport {
        let mut input = crate::domain::sample_input();
        input.session_id = format!("3f2b8c1e-6a2d-4f5b-9c1a-0d9e8f7a6b{id:02}");
        input.os = os.into();
        input.gpu = gpu.into();
        input.frame_p95_ms = p95;
        input.hitch_causes = (!causes.is_empty()).then(|| {
            causes
                .iter()
                .map(|(k, v)| ((*k).to_owned(), *v))
                .collect::<BTreeMap<_, _>>()
        });
        validate(&input).unwrap()
    }

    #[tokio::test]
    async fn upsert_summary_and_prune() {
        let Some(db) = db() else { return };
        // One transaction, rolled back: the shared database is untouched.
        let mut tx = db.begin().await.unwrap();
        sqlx::query("DELETE FROM perf_reports")
            .execute(tx.executor())
            .await
            .unwrap();
        let now = at("2026-11-30T12:00:00Z");
        let nv = "ANGLE (NVIDIA, NVIDIA GeForce RTX 3060 Direct3D11)";
        let intel = "ANGLE (Intel, Intel(R) UHD Graphics 620 Direct3D11)";
        PgStore
            .upsert(
                tx.conn(),
                &report(1, "windows", nv, 20.0, &[("shader", 2)]),
                now,
            )
            .await
            .unwrap();
        // The same session again: replaced, counted twice.
        PgStore
            .upsert(
                tx.conn(),
                &report(1, "windows", nv, 22.0, &[("shader", 3)]),
                now,
            )
            .await
            .unwrap();
        PgStore
            .upsert(
                tx.conn(),
                &report(2, "windows", nv, 30.0, &[("gc", 1)]),
                now,
            )
            .await
            .unwrap();
        PgStore
            .upsert(tx.conn(), &report(3, "linux", intel, 40.0, &[]), now)
            .await
            .unwrap();
        // An old one, outside the window and pruned.
        PgStore
            .upsert(
                tx.conn(),
                &report(4, "linux", intel, 90.0, &[]),
                now - Duration::days(31),
            )
            .await
            .unwrap();
        let (n, p95): (i32, f32) =
            sqlx::query_as("SELECT reports, frame_p95_ms FROM perf_reports WHERE session_id = $1")
                .bind(report(1, "windows", nv, 0.0, &[]).session_id)
                .fetch_one(tx.executor())
                .await
                .unwrap();
        assert_eq!((n, p95), (2, 22.0));

        let since = now - Duration::days(7);
        let (groups, total) = PgStore.summary(tx.conn(), since, 200).await.unwrap();
        let total = total.unwrap();
        assert_eq!((total.os.as_str(), total.sessions), ("all", 3));
        assert_eq!(groups.len(), 2);
        assert_eq!(
            (
                groups[0].os.as_str(),
                groups[0].gpu_vendor.as_str(),
                groups[0].sessions
            ),
            ("windows", "nvidia", 2)
        );
        assert!(
            (groups[0].frame_p95_ms - 26.0).abs() < 1e-3,
            "{:?}",
            groups[0]
        );
        assert_eq!(
            (groups[1].os.as_str(), groups[1].gpu_vendor.as_str()),
            ("linux", "intel")
        );
        let causes = PgStore.causes(tx.conn(), since, 10).await.unwrap();
        assert_eq!(
            causes
                .iter()
                .map(|c| (c.cause.as_str(), c.count))
                .collect::<Vec<_>>(),
            [("shader", 3), ("gc", 1)]
        );

        let pruned = PgStore
            .prune(tx.conn(), now - Duration::days(30))
            .await
            .unwrap();
        assert_eq!(pruned, 1);
        // An empty window has no total row.
        let (groups, total) = PgStore
            .summary(tx.conn(), now + Duration::days(1), 200)
            .await
            .unwrap();
        assert!(groups.is_empty() && total.is_none());
        tx.rollback().await.unwrap();
    }
}
