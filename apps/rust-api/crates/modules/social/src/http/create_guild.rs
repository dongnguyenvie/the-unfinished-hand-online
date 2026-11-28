//! `createGuild`: `POST /v1/mmo/guilds`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::GuildBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateGuildInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    pub name: String,
    pub tag: String,
    pub house: Option<String>,
}

#[utoipa::path(
    post,
    path = "/mmo/guilds",
    operation_id = "createGuild",
    tag = "social",
    summary = "Create a guild",
    security(("memberBearer" = [])),
    request_body = CreateGuildInput,
    responses((status = 201, description = "Created", body = GuildBody))
)]
pub(super) async fn create_guild(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<CreateGuildInput>,
) -> HttpResult<(StatusCode, Json<GuildBody>)> {
    let details = cases
        .create_guild(
            &member.user_id,
            &body.character_id,
            &body.name,
            &body.tag,
            body.house.as_deref(),
        )
        .await?;
    Ok((StatusCode::CREATED, Json(details.into())))
}
