//! `acceptGuildInvite`: `POST /v1/mmo/guilds/invites/{id}/accept`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::GuildBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct AcceptGuildInvitePath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/guilds/invites/{id}/accept",
    operation_id = "acceptGuildInvite",
    tag = "social",
    summary = "Accept a guild invite",
    security(("memberBearer" = [])),
    params(AcceptGuildInvitePath),
    responses((status = 200, description = "OK", body = GuildBody))
)]
pub(super) async fn accept_guild_invite(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<AcceptGuildInvitePath>,
) -> HttpResult<Json<GuildBody>> {
    let details = cases.accept_guild_invite(&member.user_id, &path.id).await?;
    Ok(Json(details.into()))
}
