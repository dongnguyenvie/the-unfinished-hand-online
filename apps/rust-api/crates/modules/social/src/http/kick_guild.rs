//! `kickGuild`: `POST /v1/mmo/guilds/{id}/kick`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct KickGuildPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KickGuildInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    #[schema(format = Uuid)]
    pub target_character_id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/guilds/{id}/kick",
    operation_id = "kickGuild",
    tag = "social",
    summary = "Kick a member from a guild",
    security(("memberBearer" = [])),
    params(KickGuildPath),
    request_body = KickGuildInput,
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn kick_guild(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<KickGuildPath>,
    Json(body): Json<KickGuildInput>,
) -> HttpResult<StatusCode> {
    cases
        .kick_from_guild(
            &member.user_id,
            &path.id,
            &body.character_id,
            &body.target_character_id,
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
