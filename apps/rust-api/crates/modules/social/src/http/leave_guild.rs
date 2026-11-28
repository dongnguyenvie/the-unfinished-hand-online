//! `leaveGuild`: `POST /v1/mmo/guilds/{id}/leave`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct LeaveGuildPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LeaveGuildInput {
    #[schema(format = Uuid)]
    pub character_id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/guilds/{id}/leave",
    operation_id = "leaveGuild",
    tag = "social",
    summary = "Leave a guild",
    security(("memberBearer" = [])),
    params(LeaveGuildPath),
    request_body = LeaveGuildInput,
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn leave_guild(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<LeaveGuildPath>,
    Json(body): Json<LeaveGuildInput>,
) -> HttpResult<StatusCode> {
    cases
        .leave_guild(&member.user_id, &path.id, &body.character_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
