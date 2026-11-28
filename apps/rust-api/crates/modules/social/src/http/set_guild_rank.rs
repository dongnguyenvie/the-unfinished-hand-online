//! `setGuildRank`: `PATCH /v1/mmo/guilds/{id}/members/{characterId}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::schemas::GuildBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct SetGuildRankPath {
    #[param(format = Uuid)]
    pub id: String,
    #[param(format = Uuid)]
    pub character_id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetGuildRankInput {
    #[schema(format = Uuid)]
    pub caller_character_id: String,
    pub rank: u8,
}

#[utoipa::path(
    patch,
    path = "/mmo/guilds/{id}/members/{character_id}",
    operation_id = "setGuildRank",
    tag = "social",
    summary = "Set a guild member's rank",
    security(("memberBearer" = [])),
    params(SetGuildRankPath),
    request_body = SetGuildRankInput,
    responses((status = 200, description = "OK", body = GuildBody))
)]
pub(super) async fn set_guild_rank(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<SetGuildRankPath>,
    Json(body): Json<SetGuildRankInput>,
) -> HttpResult<Json<GuildBody>> {
    let details = cases
        .set_guild_rank(
            &member.user_id,
            &path.id,
            &body.caller_character_id,
            &path.character_id,
            body.rank,
        )
        .await?;
    Ok(Json(details.into()))
}
