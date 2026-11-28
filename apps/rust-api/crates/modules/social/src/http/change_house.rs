//! `changeHouse`: `POST /v1/mmo/houses/change`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::CharacterHouseBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeHouseInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    pub house: String,
}

#[utoipa::path(
    post,
    path = "/mmo/houses/change",
    operation_id = "changeHouse",
    tag = "social",
    summary = "Change academy house (once per season, gold cost, resets reputation)",
    security(("memberBearer" = [])),
    request_body = ChangeHouseInput,
    responses((status = 200, description = "OK", body = CharacterHouseBody))
)]
pub(super) async fn change_house(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<ChangeHouseInput>,
) -> HttpResult<Json<CharacterHouseBody>> {
    let row = cases
        .change_house(&member.user_id, &body.character_id, &body.house)
        .await?;
    let season = row.changed_season.unwrap_or(0);
    Ok(Json(CharacterHouseBody::from_row(row, season)))
}
