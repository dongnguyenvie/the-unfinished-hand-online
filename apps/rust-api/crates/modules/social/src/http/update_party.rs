//! `updateParty`: `PATCH /v1/mmo/parties/{id}`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::schemas::PartyBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct UpdatePartyPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdatePartyInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    #[schema(format = Uuid)]
    pub leader: Option<String>,
    pub loot_rule: Option<u8>,
    pub kind: Option<u8>,
}

#[utoipa::path(
    patch,
    path = "/mmo/parties/{id}",
    operation_id = "updateParty",
    tag = "social",
    summary = "Update party leader, loot rule, or kind",
    security(("memberBearer" = [])),
    params(UpdatePartyPath),
    request_body = UpdatePartyInput,
    responses((status = 200, description = "OK", body = PartyBody))
)]
pub(super) async fn update_party(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<UpdatePartyPath>,
    Json(body): Json<UpdatePartyInput>,
) -> HttpResult<Json<PartyBody>> {
    let details = cases
        .update_party(
            &member.user_id,
            &path.id,
            &body.character_id,
            body.leader.as_deref(),
            body.loot_rule,
            body.kind,
        )
        .await?;
    Ok(Json(details.into()))
}
