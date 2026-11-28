//! `kickParty`: `POST /v1/mmo/parties/{id}/kick`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct KickPartyPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KickPartyInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    #[schema(format = Uuid)]
    pub target_character_id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/parties/{id}/kick",
    operation_id = "kickParty",
    tag = "social",
    summary = "Kick a member from a party",
    security(("memberBearer" = [])),
    params(KickPartyPath),
    request_body = KickPartyInput,
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn kick_party(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<KickPartyPath>,
    Json(body): Json<KickPartyInput>,
) -> HttpResult<StatusCode> {
    cases
        .kick_from_party(
            &member.user_id,
            &path.id,
            &body.character_id,
            &body.target_character_id,
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
