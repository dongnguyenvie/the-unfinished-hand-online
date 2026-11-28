//! `getGuild`: `GET /v1/mmo/guilds/{id}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::GuildBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct GetGuildPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    get,
    path = "/mmo/guilds/{id}",
    operation_id = "getGuild",
    tag = "social",
    summary = "Get a guild",
    security(("memberBearer" = [])),
    params(GetGuildPath),
    responses((status = 200, description = "OK", body = GuildBody))
)]
pub(super) async fn get_guild(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
    Path(path): Path<GetGuildPath>,
) -> HttpResult<Json<GuildBody>> {
    let details = cases.get_guild(&path.id).await?;
    Ok(Json(details.into()))
}
