//! `sortHouse`: `POST /v1/mmo/houses/sort`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::CharacterHouseBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SortHouseInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    pub house: String,
}

#[utoipa::path(
    post,
    path = "/mmo/houses/sort",
    operation_id = "sortHouse",
    tag = "social",
    summary = "Sort a level 10+ character into an academy house",
    security(("memberBearer" = [])),
    request_body = SortHouseInput,
    responses((status = 200, description = "OK", body = CharacterHouseBody))
)]
pub(super) async fn sort_house(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<SortHouseInput>,
) -> HttpResult<Json<CharacterHouseBody>> {
    let row = cases
        .sort_house(&member.user_id, &body.character_id, &body.house)
        .await?;
    Ok(Json(CharacterHouseBody::from_row(row, 0)))
}
