//! `declineGuildInvite`: `POST /v1/mmo/guilds/invites/{id}/decline`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct DeclineGuildInvitePath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/guilds/invites/{id}/decline",
    operation_id = "declineGuildInvite",
    tag = "social",
    summary = "Decline a guild invite",
    security(("memberBearer" = [])),
    params(DeclineGuildInvitePath),
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn decline_guild_invite(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<DeclineGuildInvitePath>,
) -> HttpResult<StatusCode> {
    cases
        .decline_guild_invite(&member.user_id, &path.id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
