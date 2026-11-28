//! `acceptPartyInvite`: `POST /v1/mmo/parties/invites/{id}/accept`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::PartyBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct AcceptPartyInvitePath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/parties/invites/{id}/accept",
    operation_id = "acceptPartyInvite",
    tag = "social",
    summary = "Accept a party invite",
    security(("memberBearer" = [])),
    params(AcceptPartyInvitePath),
    responses((status = 200, description = "OK", body = PartyBody))
)]
pub(super) async fn accept_party_invite(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<AcceptPartyInvitePath>,
) -> HttpResult<Json<PartyBody>> {
    let details = cases.accept_party_invite(&member.user_id, &path.id).await?;
    Ok(Json(details.into()))
}
