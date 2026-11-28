//! `createParty`: `POST /v1/mmo/parties`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::PartyBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreatePartyInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    #[serde(default)]
    pub kind: u8,
    #[serde(default)]
    pub loot_rule: u8,
}

#[utoipa::path(
    post,
    path = "/mmo/parties",
    operation_id = "createParty",
    tag = "social",
    summary = "Create a party or raid",
    security(("memberBearer" = [])),
    request_body = CreatePartyInput,
    responses((status = 201, description = "Created", body = PartyBody))
)]
pub(super) async fn create_party(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<CreatePartyInput>,
) -> HttpResult<(StatusCode, Json<PartyBody>)> {
    let details = cases
        .create_party(
            &member.user_id,
            &body.character_id,
            body.kind,
            body.loot_rule,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(details.into())))
}
