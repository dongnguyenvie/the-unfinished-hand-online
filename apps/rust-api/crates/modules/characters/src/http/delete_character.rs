//! `deleteCharacter`: `DELETE /v1/mmo/characters/{id}`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, MemberAuth, Path};

use crate::app::UseCases;

#[utoipa::path(
    delete,
    path = "/mmo/characters/{id}",
    operation_id = "deleteCharacter",
    tag = "characters",
    summary = "Delete a character",
    description = "Frees its name. Refused with CHARACTER_ONLINE while it is in the world.",
    security(("memberBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    responses((status = 204, description = "Deleted"))
)]
pub(super) async fn delete_character(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(id): Path<String>,
) -> HttpResult<StatusCode> {
    cases.delete(&member.user_id, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
