//! `serverVersion`: `GET /v1/mmo/version`, public and never cached. The client compares it with
//! its own content hash and zone fingerprint to tell a release in progress from a dropped network.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use rb_kernel_http::{HttpResult, Json};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::UseCases;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ServerVersionBody {
    // The game node's content bundle hash, 16 lower-case hex digits; absent while no zone node is up.
    #[serde(skip_serializing_if = "Option::is_none")]
    content_hash: Option<String>,
    // The zone `Hello` fingerprint the node accepts, 16 lower-case hex digits; absent as above.
    #[serde(skip_serializing_if = "Option::is_none")]
    zone_fingerprint: Option<String>,
}

#[utoipa::path(
    get,
    path = "/mmo/version",
    operation_id = "serverVersion",
    tag = "zones",
    summary = "The versions the game server's zones accept",
    responses((status = 200, description = "OK", body = ServerVersionBody))
)]
pub(super) async fn server_version(State(cases): State<Arc<UseCases>>) -> HttpResult<Response> {
    let v = cases.server_versions().await?;
    let body = ServerVersionBody {
        content_hash: v.map(|v| format!("{:016x}", v.content_hash)),
        zone_fingerprint: v.map(|v| format!("{:016x}", v.zone_fingerprint)),
    };
    let mut res = Json(body).into_response();
    res.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(res)
}
