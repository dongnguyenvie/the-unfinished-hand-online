//! `characterNameAvailability`: `GET /v1/mmo/character-names/{name}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::UseCases;

// Whether a character name is free; an invalid name answers INVALID_CHARACTER_NAME.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CharacterNameAvailabilityOutputBody {
    // The name as it would be stored (NFKC, trimmed).
    name: String,
    available: bool,
}

#[utoipa::path(
    get,
    path = "/mmo/character-names/{name}",
    operation_id = "characterNameAvailability",
    tag = "characters",
    summary = "Check a character name",
    security(("memberBearer" = [])),
    params(("name" = String, Path, description = "The name to check")),
    responses((status = 200, description = "OK", body = CharacterNameAvailabilityOutputBody))
)]
pub(super) async fn character_name_availability(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
    Path(name): Path<String>,
) -> HttpResult<Json<CharacterNameAvailabilityOutputBody>> {
    let (name, available) = cases.name_available(&name).await?;
    Ok(Json(CharacterNameAvailabilityOutputBody {
        name,
        available,
    }))
}
