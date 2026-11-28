//! `getParty`: `GET /v1/mmo/parties/{id}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::PartyBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct GetPartyPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    get,
    path = "/mmo/parties/{id}",
    operation_id = "getParty",
    tag = "social",
    summary = "Get a party",
    security(("memberBearer" = [])),
    params(GetPartyPath),
    responses((status = 200, description = "OK", body = PartyBody))
)]
pub(super) async fn get_party(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
    Path(path): Path<GetPartyPath>,
) -> HttpResult<Json<PartyBody>> {
    let details = cases.get_party(&path.id).await?;
    Ok(Json(details.into()))
}
