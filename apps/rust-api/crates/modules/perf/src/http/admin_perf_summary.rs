//! `adminPerfSummary`: `GET /v1/admin/perf/summary`, the players' performance reports grouped by
//! OS, browser and GPU vendor.

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_kernel_core::enums::PermissionKey;
use rb_kernel_http::{AdminAuth, HttpResult, Json, Query, RequestContext};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::app::{Meta, UseCases};
use crate::domain::{CauseCount, Summary, SummaryRow};

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AdminPerfSummaryQuery {
    /// The last days to cover, 1 to 30 (the reports kept); 7 by default
    #[param(minimum = 1, maximum = 30)]
    days: Option<u32>,
}

/// One group of sessions; the total row has `all` in its three keys.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PerfSummaryRowBody {
    os: String,
    browser: String,
    gpu_vendor: String,
    sessions: i64,
    play_minutes: f64,
    /// Median over sessions of each session's p50 frame time
    frame_p50_ms: f64,
    /// Median over sessions of each session's p95 frame time
    frame_p95_ms: f64,
    /// p95 over sessions of each session's p95 frame time (the worst sessions)
    frame_p95_worst_ms: f64,
    /// Median over sessions of the average FPS
    fps_avg: f64,
    /// Frames over 50 ms per minute, weighted by play time
    hitch50_per_min: f64,
    /// Frames over 100 ms per minute, weighted by play time
    hitch100_per_min: f64,
}

impl From<SummaryRow> for PerfSummaryRowBody {
    fn from(r: SummaryRow) -> Self {
        Self {
            os: r.os,
            browser: r.browser,
            gpu_vendor: r.gpu_vendor,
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

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PerfCauseBody {
    cause: String,
    count: i64,
}

impl From<CauseCount> for PerfCauseBody {
    fn from(c: CauseCount) -> Self {
        Self {
            cause: c.cause,
            count: c.count,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdminPerfSummaryOutputBody {
    days: u32,
    since: DateTime<Utc>,
    /// Every session of the window; null when there is none
    #[schema(required = true)]
    total: Option<PerfSummaryRowBody>,
    /// Most sessions first, at most 200
    groups: Vec<PerfSummaryRowBody>,
    /// The most logged hitch causes
    causes: Vec<PerfCauseBody>,
    /// The same summary as a text table
    text: String,
}

impl From<Summary> for AdminPerfSummaryOutputBody {
    fn from(s: Summary) -> Self {
        let text = s.to_text();
        Self {
            days: s.days,
            since: s.since,
            total: s.total.map(Into::into),
            groups: s.groups.into_iter().map(Into::into).collect(),
            causes: s.causes.into_iter().map(Into::into).collect(),
            text,
        }
    }
}

#[utoipa::path(
    get,
    path = "/admin/perf/summary",
    operation_id = "adminPerfSummary",
    tag = "admin-perf",
    summary = "Players' performance reports by OS, browser and GPU vendor",
    security(("adminBearer" = [])),
    params(AdminPerfSummaryQuery),
    responses((status = 200, description = "OK", body = AdminPerfSummaryOutputBody))
)]
pub(super) async fn admin_perf_summary(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Query(q): Query<AdminPerfSummaryQuery>,
) -> HttpResult<Json<AdminPerfSummaryOutputBody>> {
    let meta = Meta {
        ip: ctx.client.ip,
        user_agent: ctx.client.user_agent,
        request_id: ctx.request_id,
    };
    cases
        .require(
            &admin,
            &meta,
            "adminPerfSummary",
            PermissionKey::MetricsRead,
        )
        .await?;
    let summary = cases.summary(q.days.unwrap_or(7)).await?;
    Ok(Json(summary.into()))
}

#[cfg(test)]
mod tests {
    use crate::testutil::*;

    #[tokio::test]
    async fn the_summary_needs_a_staff_token() {
        let c = cases(FakeRepo::new(), limits(100, 100));
        let (status, p) = get_as(c, "/v1/admin/perf/summary?days=7", None).await;
        assert_eq!(status, 401, "{p}");
    }

    #[tokio::test]
    async fn the_summary_answers_staff() {
        let repo = FakeRepo::new();
        let c = cases(repo.clone(), limits(100, 100));
        let (status, p) = get_as(c.clone(), "/v1/admin/perf/summary?days=90", Some("admin")).await;
        assert_eq!(status, 200, "{p}");
        // Days past the 30 kept are cut to 30.
        assert_eq!(p["days"], 30);
        assert!(p["total"].is_null());
        let input = crate::domain::sample_input();
        c.submit(&input).await.unwrap();
        let (status, p) = get_as(c, "/v1/admin/perf/summary", Some("moderator")).await;
        assert_eq!(status, 200, "{p}");
        assert_eq!(p["days"], 7);
        assert_eq!(p["total"]["sessions"], 1);
        assert_eq!(p["groups"][0]["os"], "windows");
        assert!(p["text"].as_str().unwrap().contains("windows"));
    }
}
