//! `wandererSession`: `POST /v1/internal/wanderers/session`, for the wanderers service only
//! (issue 116): `X-Wanderers-Key: $WANDERERS_KEY`, 404 when the key is not set or does not
//! match. Opens a session for the account of a wanderer slot, creating it the first time.

use std::sync::Arc;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use rb_kernel_core::AppError;
use rb_kernel_http::{HttpError, Json, RequestContext, SERVICE_KEY_HEADER, service_key_matches};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::{DeviceInput, SessionOutputBody, sign_in_context};
use crate::app::UseCases;

// The slot of the wanderer to sign in.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WandererSessionInput {
    // 0 to 511.
    slot: u16,
    device: DeviceInput,
}

#[utoipa::path(
    post,
    path = "/internal/wanderers/session",
    operation_id = "wandererSession",
    tag = "internal",
    summary = "Open a session for a wanderer slot (wanderers service only)",
    request_body = WandererSessionInput,
    responses(
        (status = 200, description = "OK", body = SessionOutputBody),
        (status = 404, description = "WANDERERS_KEY is not set or does not match")
    )
)]
pub(super) async fn wanderer_session(
    State(cases): State<Arc<UseCases>>,
    headers: HeaderMap,
    ctx: RequestContext,
    Json(body): Json<WandererSessionInput>,
) -> Response {
    let key = headers
        .get(SERVICE_KEY_HEADER)
        .and_then(|v| v.to_str().ok());
    if !service_key_matches(key, cases.wanderers_key()) {
        return HttpError(AppError::not_found("not found")).into_response();
    }
    let sc = match sign_in_context(None, body.device, &ctx) {
        Ok(sc) => sc,
        Err(e) => return HttpError(e).into_response(),
    };
    match cases.wanderer_session(body.slot, sc).await {
        Ok(out) => Json(SessionOutputBody::from(out)).into_response(),
        Err(e) => HttpError(e).into_response(),
    }
}
