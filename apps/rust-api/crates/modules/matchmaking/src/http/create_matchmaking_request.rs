//! `createMatchmakingRequest`: `POST /v1/matchmaking/requests`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::app::UseCases;

// The queue to join.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateMatchmakingRequestInput {
    // `arena1`, `arena2` or `arena3` (mmo.md §15.8).
    mode: String,
    #[schema(nullable = false)]
    region: Option<String>,
}

// The queued request.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateMatchmakingRequestOutputBody {
    request_id: String,
    // `queued`.
    status: String,
}

#[utoipa::path(
    post,
    path = "/matchmaking/requests",
    operation_id = "createMatchmakingRequest",
    tag = "matchmaking",
    summary = "Join a matchmaking queue",
    security(("memberBearer" = [])),
    request_body = CreateMatchmakingRequestInput,
    responses((status = 202, description = "Queued", body = CreateMatchmakingRequestOutputBody))
)]
pub(super) async fn create_matchmaking_request(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<CreateMatchmakingRequestInput>,
) -> HttpResult<(StatusCode, Json<CreateMatchmakingRequestOutputBody>)> {
    let e = cases
        .enqueue(&member.user_id, &body.mode, body.region.as_deref())
        .await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(CreateMatchmakingRequestOutputBody {
            request_id: e.id.hyphenated().to_string(),
            status: "queued".to_owned(),
        }),
    ))
}
