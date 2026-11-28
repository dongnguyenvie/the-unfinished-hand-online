//! `updateGuild`: `PATCH /v1/mmo/guilds/{id}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::schemas::GuildBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct UpdateGuildPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateGuildInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    #[schema(format = Uuid)]
    pub leader: Option<String>,
    pub house: Option<String>,
}

#[utoipa::path(
    patch,
    path = "/mmo/guilds/{id}",
    operation_id = "updateGuild",
    tag = "social",
    summary = "Update guild leader or house",
    security(("memberBearer" = [])),
    params(UpdateGuildPath),
    request_body = UpdateGuildInput,
    responses((status = 200, description = "OK", body = GuildBody))
)]
pub(super) async fn update_guild(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<UpdateGuildPath>,
    Json(body): Json<UpdateGuildInput>,
) -> HttpResult<Json<GuildBody>> {
    let details = cases
        .update_guild(
            &member.user_id,
            &path.id,
            &body.character_id,
            body.leader.as_deref(),
            body.house.as_deref(),
        )
        .await?;
    Ok(Json(details.into()))
}
