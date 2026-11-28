//! `lookupCharacter`: `GET /v1/mmo/social/lookup/{name}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::CharacterRefBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct LookupCharacterPath {
    pub name: String,
}

#[utoipa::path(
    get,
    path = "/mmo/social/lookup/{name}",
    operation_id = "lookupCharacter",
    tag = "social",
    summary = "The character id behind a name (whisper target)",
    security(("memberBearer" = [])),
    params(LookupCharacterPath),
    responses((status = 200, description = "OK", body = CharacterRefBody))
)]
pub(super) async fn lookup_character(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
    Path(path): Path<LookupCharacterPath>,
) -> HttpResult<Json<CharacterRefBody>> {
    let (id, name) = cases.lookup_character(&path.name).await?;
    Ok(Json(CharacterRefBody {
        character_id: id.hyphenated().to_string(),
        name,
    }))
}
