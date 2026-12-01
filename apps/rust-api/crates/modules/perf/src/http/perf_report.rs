//! `perfReport`: `POST /v1/perf/reports`, public and anonymous.
//!
//! The body is read as bytes, not through the `Json` extractor: `navigator.sendBeacon` on leave
//! sends a string as `text/plain`, which needs no CORS preflight, and the extractor would refuse
//! it with 415. Whatever the content type, the body must be the JSON below.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::http::header::HeaderName;
use rb_kernel_core::{AppError, FieldError, codes};
use rb_kernel_http::{HttpResult, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::app::UseCases;
use crate::domain::ReportInput;

/// The web page is cross-origin isolated (`Cross-Origin-Embedder-Policy: require-corp`): without this header the
/// response to a beacon, a no-cors request, is blocked and the console logs an error for every report.
const CORP: HeaderName = HeaderName::from_static("cross-origin-resource-policy");

/// The most bytes a report may take.
pub(crate) const MAX_BODY: usize = 4 * 1024;

/// A performance report (`docs/specs/server.md` §5.12). Numbers out of range are clamped.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PerfReportInput {
    /// Random per page load, never tied to an account
    #[schema(format = Uuid)]
    session_id: String,
    /// Seconds of play measured (in the world, tab visible)
    play_seconds: u32,
    frames: u32,
    fps_avg: f64,
    /// The FPS of the slowest 5 % of frames
    fps_p5: f64,
    frame_p50_ms: f64,
    frame_p95_ms: f64,
    frame_p99_ms: f64,
    /// Frames over 50 ms per minute of play
    hitch50_per_min: f64,
    /// Frames over 100 ms per minute of play
    hitch100_per_min: f64,
    /// Hitch cause -> count, from the client's hitch log (at most 16)
    #[serde(default)]
    hitch_causes: Option<BTreeMap<String, u32>>,
    /// The Graphics setting: auto, high, medium or low
    graphics: String,
    /// The Frame rate setting: 30, 60, or 0 for the display refresh
    frame_cap: u32,
    /// The render scale the client's auto resolution reached
    auto_scale: f64,
    /// The WebGL renderer string (unmasked when the browser allows)
    #[schema(max_length = 160)]
    gpu: String,
    /// chrome, edge, firefox, safari, samsung, opera; anything else is other
    browser: String,
    browser_major: u32,
    /// windows, macos, linux, android, ios, chromeos; anything else is other
    os: String,
    /// Touch controls
    touch: bool,
    /// The window in CSS pixels
    screen_w: u32,
    screen_h: u32,
    dpr: f64,
    /// Page start to the first drawn world (ms)
    #[serde(default)]
    first_load_ms: Option<u32>,
    /// Page start to the sign-in card (ms)
    #[serde(default)]
    sign_in_ms: Option<u32>,
    /// The zone key at the time of the report
    #[schema(max_length = 32)]
    zone: String,
}

impl From<PerfReportInput> for ReportInput {
    fn from(b: PerfReportInput) -> Self {
        Self {
            session_id: b.session_id,
            play_seconds: b.play_seconds,
            frames: b.frames,
            fps_avg: b.fps_avg,
            fps_p5: b.fps_p5,
            frame_p50_ms: b.frame_p50_ms,
            frame_p95_ms: b.frame_p95_ms,
            frame_p99_ms: b.frame_p99_ms,
            hitch50_per_min: b.hitch50_per_min,
            hitch100_per_min: b.hitch100_per_min,
            hitch_causes: b.hitch_causes,
            graphics: b.graphics,
            frame_cap: b.frame_cap,
            auto_scale: b.auto_scale,
            gpu: b.gpu,
            browser: b.browser,
            browser_major: b.browser_major,
            os: b.os,
            touch: b.touch,
            screen_w: b.screen_w,
            screen_h: b.screen_h,
            dpr: b.dpr,
            first_load_ms: b.first_load_ms,
            sign_in_ms: b.sign_in_ms,
            zone: b.zone,
        }
    }
}

#[utoipa::path(
    post,
    path = "/perf/reports",
    operation_id = "perfReport",
    tag = "perf",
    summary = "Send an anonymous performance report (public)",
    description = "One per play session, sent again on leave: the newest report of a session \
                   replaces the older. Stores no account, IP or name. Accepts the JSON as \
                   text/plain too (navigator.sendBeacon). Limited per IP and per session.",
    request_body = PerfReportInput,
    responses(
        (status = 204, description = "Stored"),
        (status = 400, description = "Not JSON"),
        (status = 413, description = "Over 4 KiB"),
        (status = 422, description = "A field is missing or invalid"),
        (status = 429, description = "Too many reports")
    )
)]
pub(super) async fn perf_report(
    State(cases): State<Arc<UseCases>>,
    ctx: RequestContext,
    body: Bytes,
) -> HttpResult<([(HeaderName, &'static str); 1], StatusCode)> {
    cases.admit(&ctx.client.ip).await?;
    if body.len() > MAX_BODY {
        return Err(
            AppError::new(413, codes::PAYLOAD_TOO_LARGE, "a report is at most 4 KiB").into(),
        );
    }
    let input: PerfReportInput = serde_json::from_slice(&body).map_err(|e| {
        if e.is_data() {
            AppError::validation([FieldError::new("body", e.to_string())])
        } else {
            AppError::bad_request(codes::BAD_REQUEST, "the body is not JSON")
        }
    })?;
    cases.submit(&input.into()).await?;
    Ok(([(CORP, "cross-origin")], StatusCode::NO_CONTENT))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::testutil::*;

    fn body() -> serde_json::Value {
        json!({
            "sessionId": "3f2b8c1e-6a2d-4f5b-9c1a-0d9e8f7a6b5c",
            "playSeconds": 240, "frames": 14000,
            "fpsAvg": 58.3, "fpsP5": 41.2,
            "frameP50Ms": 16.6, "frameP95Ms": 24.3, "frameP99Ms": 38.0,
            "hitch50PerMin": 0.5, "hitch100PerMin": 0.25,
            "graphics": "auto", "frameCap": 60, "autoScale": 0.85,
            "gpu": "ANGLE (Intel, Intel(R) UHD Graphics 620 Direct3D11 vs_5_0 ps_5_0, D3D11)",
            "browser": "chrome", "browserMajor": 131, "os": "windows", "touch": false,
            "screenW": 1536, "screenH": 864, "dpr": 1.25,
            "firstLoadMs": 3200, "signInMs": 4100, "zone": "ow:0:0"
        })
    }

    #[tokio::test]
    async fn a_valid_report_is_stored() {
        let repo = FakeRepo::new();
        let c = cases(repo.clone(), limits(100, 100));
        // sendBeacon's text/plain.
        let (status, _) = post(
            c.clone(),
            "/v1/perf/reports",
            "text/plain",
            body().to_string(),
        )
        .await;
        assert_eq!(status, 204);
        let stored = repo.stored();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].gpu_vendor, "intel");
        assert_eq!(stored[0].zone, "ow:0:0");
        // fetch's application/json, the same session: one row, replaced.
        let mut b = body();
        b["playSeconds"] = json!(600);
        b["hitchCauses"] = json!({"shader": 2, "gc": 1});
        let (status, _) = post(c, "/v1/perf/reports", "application/json", b.to_string()).await;
        assert_eq!(status, 204);
        let stored = repo.stored();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].play_seconds, 600);
        assert_eq!(stored[0].hitch_causes.as_ref().unwrap()["shader"], 2);
    }

    #[tokio::test]
    async fn a_stored_report_may_be_read_by_a_cross_origin_isolated_page() {
        use tower::ServiceExt;
        let c = cases(FakeRepo::new(), limits(100, 100));
        let (router, _) = rb_kernel_http::OpenApiRouter::new()
            .nest("/v1", crate::http::router(c))
            .split_for_parts();
        let req = axum::http::Request::builder()
            .method("POST")
            .uri("/v1/perf/reports")
            .header("content-type", "text/plain")
            .body(axum::body::Body::from(body().to_string()))
            .unwrap();
        let res = router.oneshot(req).await.unwrap();
        assert_eq!(res.status(), 204);
        assert_eq!(
            res.headers()["cross-origin-resource-policy"],
            "cross-origin"
        );
    }

    #[tokio::test]
    async fn a_malformed_report_is_refused() {
        let repo = FakeRepo::new();
        let c = cases(repo.clone(), limits(100, 100));
        let (status, _) = post(
            c.clone(),
            "/v1/perf/reports",
            "text/plain",
            "{not json".into(),
        )
        .await;
        assert_eq!(status, 400);
        // A missing field and an unknown one (an account id is refused, not ignored).
        let mut b = body();
        b.as_object_mut().unwrap().remove("frames");
        let (status, p) = post(c.clone(), "/v1/perf/reports", "text/plain", b.to_string()).await;
        assert_eq!(status, 422, "{p}");
        let mut b = body();
        b["userId"] = json!("u-1");
        let (status, _) = post(c.clone(), "/v1/perf/reports", "text/plain", b.to_string()).await;
        assert_eq!(status, 422);
        // A negative count is not a u32.
        let mut b = body();
        b["frames"] = json!(-3);
        let (status, _) = post(c.clone(), "/v1/perf/reports", "text/plain", b.to_string()).await;
        assert_eq!(status, 422);
        // Out of their sets.
        let mut b = body();
        b["graphics"] = json!("ultra");
        b["sessionId"] = json!("not-a-uuid");
        let (status, p) = post(c.clone(), "/v1/perf/reports", "text/plain", b.to_string()).await;
        assert_eq!(status, 422);
        assert_eq!(p["code"], "VALIDATION_FAILED");
        // Too big.
        let mut b = body();
        b["gpu"] = json!("x".repeat(5000));
        let (status, _) = post(c, "/v1/perf/reports", "text/plain", b.to_string()).await;
        assert_eq!(status, 413);
        assert!(repo.stored().is_empty());
    }

    #[tokio::test]
    async fn the_ip_limit_holds() {
        let repo = FakeRepo::new();
        let c = cases(repo.clone(), limits(5, 100));
        for i in 0..5 {
            let mut b = body();
            b["sessionId"] = json!(format!("3f2b8c1e-6a2d-4f5b-9c1a-0d9e8f7a6b{i:02}"));
            let (status, _) =
                post(c.clone(), "/v1/perf/reports", "text/plain", b.to_string()).await;
            assert_eq!(status, 204);
        }
        let (status, p) = post(
            c.clone(),
            "/v1/perf/reports",
            "text/plain",
            body().to_string(),
        )
        .await;
        assert_eq!(status, 429, "{p}");
        assert_eq!(p["code"], "RATE_LIMITED");
        // Malformed reports count too: a flood of garbage is cut as early.
        let (status, _) = post(c, "/v1/perf/reports", "text/plain", "{".into()).await;
        assert_eq!(status, 429);
        assert_eq!(repo.stored().len(), 5);
    }

    #[tokio::test]
    async fn the_session_limit_holds() {
        let repo = FakeRepo::new();
        let c = cases(repo.clone(), limits(100, 3));
        for _ in 0..3 {
            let (status, _) = post(
                c.clone(),
                "/v1/perf/reports",
                "text/plain",
                body().to_string(),
            )
            .await;
            assert_eq!(status, 204);
        }
        let (status, _) = post(c, "/v1/perf/reports", "text/plain", body().to_string()).await;
        assert_eq!(status, 429);
        assert_eq!(repo.upserts(), 3);
    }
}
