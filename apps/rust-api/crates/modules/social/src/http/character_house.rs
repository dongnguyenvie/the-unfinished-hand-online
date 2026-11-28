//! `characterHouse`: `GET /v1/mmo/characters/{id}/house`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::CharacterHouseBody;
use crate::app::UseCases;
use crate::domain::SocialError;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct CharacterHousePath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}/house",
    operation_id = "characterHouse",
    tag = "social",
    summary = "Get a character's academy house and reputation",
    security(("memberBearer" = [])),
    params(CharacterHousePath),
    responses((status = 200, description = "OK", body = CharacterHouseBody))
)]
pub(super) async fn character_house(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
    Path(path): Path<CharacterHousePath>,
) -> HttpResult<Json<CharacterHouseBody>> {
    let (row, season) = cases.get_character_house(&path.id).await?;
    let row = row.ok_or_else(|| rb_kernel_core::AppError::from(SocialError::HouseNotSorted))?;
    Ok(Json(CharacterHouseBody::from_row(row, season)))
}
