//! `rb_mod_perf` (issue #172, `docs/specs/server.md` §5.12): anonymous performance reports from
//! real players, and the staff summary of them.
//!
//! - `perfReport` (`POST /v1/perf/reports`, public): one cumulative report per play session, the
//!   newest replacing the older. No account, character, email or IP is stored; the IP only keys
//!   the rate limit, hashed.
//! - `adminPerfSummary` (`GET /v1/admin/perf/summary`, `metrics:read`) and
//!   `rb_bin_cli perf summary [days]`: the reports grouped by OS, browser and GPU vendor.
//! - `perf.prune` (daily): reports are kept 30 days.
//!
//! Layout as every module: [`domain`] (no IO), [`app`] (one use case per file, ports),
//! [`infra`] (sqlx), [`http`] (one file per operation).

pub mod app;
pub mod domain;
pub mod http;
pub mod infra;

use std::sync::Arc;

use rb_infra_queue::{HandlerOptions, JobError};
use rb_kernel_platform::{Deps, EventRouter, JobRegistry, Module, ModuleRouter, QueueError};

use crate::app::{Audit, UseCases};

/// The module name: the tag of its operations and its job lane.
pub const NAME: &str = "perf";

/// The daily job deleting reports older than 30 days.
pub const PRUNE_JOB: &str = "perf.prune";

/// The use cases on the shared components (the module, and the CLI's `perf summary`).
pub fn use_cases(deps: &Deps, audit: Arc<dyn Audit>) -> Arc<UseCases> {
    Arc::new(UseCases::new(
        Arc::new(infra::PgStore),
        deps.db.clone(),
        deps.clock.clone(),
        deps.ratelimit.clone(),
        audit,
        deps.guards.clone(),
    ))
}

/// The perf module, built once at boot by `rb_app::modules::perf`.
pub struct PerfModule {
    cases: Arc<UseCases>,
}

impl PerfModule {
    /// Wires the repository and the use cases; `audit` records refused staff reads (the adapter of
    /// the admin module's `AuditProvider`).
    pub fn new(deps: &Deps, audit: Arc<dyn Audit>) -> Self {
        Self {
            cases: use_cases(deps, audit),
        }
    }
}

impl Module for PerfModule {
    fn name(&self) -> &'static str {
        NAME
    }

    fn router(&self) -> ModuleRouter {
        http::router(self.cases.clone())
    }

    fn jobs(&self, jobs: &mut JobRegistry, _outbox: &dyn EventRouter) -> Result<(), QueueError> {
        let cases = self.cases.clone();
        jobs.register_typed(
            PRUNE_JOB,
            HandlerOptions::default(),
            move |_payload: serde_json::Value, _job| {
                let cases = cases.clone();
                async move {
                    cases
                        .prune()
                        .await
                        .map(|_| ())
                        .map_err(|e| JobError::retry(e.to_string()))
                }
            },
        )?;
        jobs.schedule(PRUNE_JOB, "30 3 * * *", PRUNE_JOB, &serde_json::json!({}))?;
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod testutil {
    // Fakes of the HTTP tests: a repository in memory, a lazy pool nothing queries, a memory
    // limiter and a fixed clock. The `PgStore` test uses `TEST_DATABASE_URL`.

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use async_trait::async_trait;
    use chrono::{DateTime, Utc};
    use rb_infra_cache::memory::MemoryCache;
    use rb_infra_ratelimit::{FixedWindow, Rule};
    use rb_kernel_core::{AppError, FixedClock};
    use rb_kernel_db::{Conn, Db, DbError, DbOptions, Tx};
    use rb_kernel_http::{AdminPrincipal, AdminValidator, Guards, ValidateFuture};
    use rb_mod_admin_port::StaffAction;

    use crate::app::{Audit, Limits, Repository, UseCases};
    use crate::domain::{CauseCount, PerfReport, SummaryRow};

    pub(crate) fn at(s: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
    }

    #[derive(Default)]
    pub(crate) struct FakeRepo {
        rows: Mutex<Vec<PerfReport>>,
        upserts: AtomicUsize,
    }

    impl FakeRepo {
        pub(crate) fn new() -> Arc<Self> {
            Arc::new(Self::default())
        }

        pub(crate) fn stored(&self) -> Vec<PerfReport> {
            self.rows.lock().unwrap().clone()
        }

        pub(crate) fn upserts(&self) -> usize {
            self.upserts.load(Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl Repository for FakeRepo {
        async fn upsert(
            &self,
            _conn: Conn<'_>,
            r: &PerfReport,
            _now: DateTime<Utc>,
        ) -> Result<(), DbError> {
            self.upserts.fetch_add(1, Ordering::SeqCst);
            let mut rows = self.rows.lock().unwrap();
            rows.retain(|x| x.session_id != r.session_id);
            rows.push(r.clone());
            Ok(())
        }

        async fn summary(
            &self,
            _conn: Conn<'_>,
            _since: DateTime<Utc>,
            _limit: i64,
        ) -> Result<(Vec<SummaryRow>, Option<SummaryRow>), DbError> {
            let n = self.rows.lock().unwrap().len() as i64;
            let row = |key: &str| SummaryRow {
                os: key.to_owned(),
                browser: key.to_owned(),
                gpu_vendor: key.to_owned(),
                sessions: n,
                play_minutes: 4.0,
                frame_p50_ms: 16.6,
                frame_p95_ms: 24.3,
                frame_p95_worst_ms: 24.3,
                fps_avg: 58.3,
                hitch50_per_min: 0.5,
                hitch100_per_min: 0.25,
            };
            Ok((vec![row("windows")], (n > 0).then(|| row("all"))))
        }

        async fn causes(
            &self,
            _conn: Conn<'_>,
            _since: DateTime<Utc>,
            _limit: i64,
        ) -> Result<Vec<CauseCount>, DbError> {
            Ok(vec![])
        }

        async fn prune(&self, _conn: Conn<'_>, _before: DateTime<Utc>) -> Result<u64, DbError> {
            Ok(0)
        }
    }

    /// An audit that writes nothing.
    pub(crate) struct NoAudit;

    #[async_trait]
    impl Audit for NoAudit {
        async fn record(&self, _tx: &mut Tx<'_>, _action: StaffAction) -> Result<(), AppError> {
            Ok(())
        }
    }

    /// Every bearer token is a staff account of the role it names (`Bearer admin`).
    struct RoleIsToken;

    impl AdminValidator for RoleIsToken {
        fn validate_admin_token<'a>(
            &'a self,
            token: &'a str,
        ) -> ValidateFuture<'a, AdminPrincipal> {
            Box::pin(async move {
                Ok(AdminPrincipal {
                    admin_id: "00000000-0000-4000-8000-000000000001".into(),
                    session_id: "s".into(),
                    role: token.to_owned(),
                })
            })
        }
    }

    /// A pool that never connects: the fake repository ignores the connection.
    pub(crate) fn lazy_db() -> Db {
        Db::connect_lazy(&DbOptions::new("postgres://u:p@127.0.0.1:1/none")).expect("lazy pool")
    }

    pub(crate) fn limits(per_ip: u32, per_session: u32) -> Limits {
        let window = Duration::from_secs(3_600);
        Limits {
            per_ip: Rule {
                limit: per_ip,
                window,
            },
            per_session: Rule {
                limit: per_session,
                window,
            },
        }
    }

    pub(crate) fn cases(repo: Arc<FakeRepo>, limits: Limits) -> Arc<UseCases> {
        let guards = Guards::new();
        guards.bind_admin(Arc::new(RoleIsToken)).unwrap();
        Arc::new(
            UseCases::new(
                repo,
                lazy_db(),
                Arc::new(FixedClock::new(at("2026-11-30T12:00:00Z"))),
                Arc::new(FixedWindow::new(Arc::new(MemoryCache::new(1_000)), "rl:")),
                Arc::new(NoAudit),
                Arc::new(guards),
            )
            .with_limits(limits),
        )
    }

    /// The database of the integration tests, when the run has one.
    pub(crate) fn database_url() -> Option<String> {
        std::env::var("TEST_DATABASE_URL")
            .ok()
            .filter(|u| !u.is_empty())
    }

    async fn call(
        cases: Arc<UseCases>,
        req: axum::http::Request<axum::body::Body>,
    ) -> (axum::http::StatusCode, serde_json::Value) {
        use tower::ServiceExt;
        let (router, _) = rb_kernel_http::OpenApiRouter::new()
            .nest("/v1", crate::http::router(cases))
            .split_for_parts();
        let res = router.oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    /// POSTs `body` as `content_type` on the module router (under `/v1`, as `rb_app` nests it).
    pub(crate) async fn post(
        cases: Arc<UseCases>,
        path: &str,
        content_type: &str,
        body: String,
    ) -> (axum::http::StatusCode, serde_json::Value) {
        let req = axum::http::Request::builder()
            .method("POST")
            .uri(path)
            .header("content-type", content_type)
            .body(axum::body::Body::from(body))
            .unwrap();
        call(cases, req).await
    }

    /// GETs `path`, with `Authorization: Bearer <role>` when a role is given.
    pub(crate) async fn get_as(
        cases: Arc<UseCases>,
        path: &str,
        role: Option<&str>,
    ) -> (axum::http::StatusCode, serde_json::Value) {
        let mut req = axum::http::Request::builder().uri(path);
        if let Some(role) = role {
            req = req.header("authorization", format!("Bearer {role}"));
        }
        call(cases, req.body(axum::body::Body::empty()).unwrap()).await
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use crate::testutil::{FakeRepo, cases, limits};

    #[tokio::test]
    async fn router_operations() {
        let (_, doc) = rb_kernel_http::OpenApiRouter::new()
            .nest(
                "/v1",
                crate::http::router(cases(FakeRepo::new(), limits(1, 1))),
            )
            .split_for_parts();
        let v: Value = serde_json::to_value(&doc).unwrap();
        let mut ops = Vec::new();
        for (path, item) in v["paths"].as_object().unwrap() {
            for (method, op) in item.as_object().unwrap() {
                ops.push(format!(
                    "{method} {path} {} {}",
                    op["operationId"].as_str().unwrap(),
                    op["tags"][0].as_str().unwrap()
                ));
            }
        }
        ops.sort();
        assert_eq!(
            ops,
            [
                "get /v1/admin/perf/summary adminPerfSummary admin-perf",
                "post /v1/perf/reports perfReport perf",
            ]
        );
    }
}
