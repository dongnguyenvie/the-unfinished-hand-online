//! `leaveParty`: `POST /v1/mmo/parties/{id}/leave`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct LeavePartyPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LeavePartyInput {
    #[schema(format = Uuid)]
    pub character_id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/parties/{id}/leave",
    operation_id = "leaveParty",
    tag = "social",
    summary = "Leave a party",
    security(("memberBearer" = [])),
    params(LeavePartyPath),
    request_body = LeavePartyInput,
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn leave_party(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<LeavePartyPath>,
    Json(body): Json<LeavePartyInput>,
) -> HttpResult<StatusCode> {
    cases
        .leave_party(&member.user_id, &path.id, &body.character_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
