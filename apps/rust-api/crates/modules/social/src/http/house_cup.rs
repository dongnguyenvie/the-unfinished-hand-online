//! `houseCup`: `GET /v1/mmo/houses/cup`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json};

use super::schemas::HouseCupBody;
use crate::app::UseCases;

#[utoipa::path(
    get,
    path = "/mmo/houses/cup",
    operation_id = "houseCup",
    tag = "social",
    summary = "Get academy house cup standings",
    responses((status = 200, description = "OK", body = HouseCupBody))
)]
pub(super) async fn house_cup(
    State(cases): State<Arc<UseCases>>,
) -> HttpResult<Json<HouseCupBody>> {
    let rows = cases.house_cup_standings().await?;
    Ok(Json(HouseCupBody {
        standings: rows.into_iter().map(Into::into).collect(),
    }))
}
