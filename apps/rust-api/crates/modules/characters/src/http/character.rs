//! `character`: `GET /v1/mmo/characters/{id}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};

use super::schemas::CharacterBody;
use crate::app::UseCases;

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}",
    operation_id = "character",
    tag = "characters",
    summary = "One of my characters",
    security(("memberBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    responses((status = 200, description = "OK", body = CharacterBody))
)]
pub(super) async fn character(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(id): Path<String>,
) -> HttpResult<Json<CharacterBody>> {
    Ok(Json(cases.get(&member.user_id, &id).await?.into()))
}
