//! `wandererReset`: `POST /v1/internal/wanderers/reset`, for the wanderers service only (issue
//! 116): `X-Wanderers-Key` and the wanderer account's own session. Deletes every character of the
//! account and all they own; the service then makes new ones with new names.

use std::sync::Arc;

use axum::extract::State;
use axum::http::HeaderMap;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Serialize;
use utoipa::ToSchema;

use super::schemas::wanderers_key;
use crate::app::UseCases;

// What the reset removed.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WandererResetOutputBody {
    // Live characters deleted.
    removed: u64,
}

#[utoipa::path(
    post,
    path = "/internal/wanderers/reset",
    operation_id = "wandererReset",
    tag = "internal",
    summary = "Delete a wanderer account's characters (wanderers service only)",
    security(("memberBearer" = [])),
    responses(
        (status = 200, description = "OK", body = WandererResetOutputBody),
        (status = 404, description = "WANDERERS_KEY is not set or does not match")
    )
)]
pub(super) async fn wanderer_reset(
    State(cases): State<Arc<UseCases>>,
    headers: HeaderMap,
    MemberAuth(member): MemberAuth,
) -> HttpResult<Json<WandererResetOutputBody>> {
    wanderers_key(&headers, &cases)?;
    let removed = cases.wanderer_reset(&member.user_id).await?;
    Ok(Json(WandererResetOutputBody { removed }))
}
