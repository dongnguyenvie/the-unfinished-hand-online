//! `listCharacters`: `GET /v1/mmo/characters`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Serialize;
use utoipa::ToSchema;

use super::schemas::CharacterBody;
use crate::app::UseCases;

// The account's live characters, oldest first, each with its drawn worn items.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListCharactersOutputBody {
    characters: Vec<CharacterBody>,
}

#[utoipa::path(
    get,
    path = "/mmo/characters",
    operation_id = "listCharacters",
    tag = "characters",
    summary = "List my characters",
    security(("memberBearer" = [])),
    responses((status = 200, description = "OK", body = ListCharactersOutputBody))
)]
pub(super) async fn list_characters(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
) -> HttpResult<Json<ListCharactersOutputBody>> {
    let (rows, worn) = cases.list_with_worn(&member.user_id).await?;
    Ok(Json(ListCharactersOutputBody {
        characters: rows
            .into_iter()
            .map(|r| CharacterBody::with_worn(r, &worn))
            .collect(),
    }))
}
