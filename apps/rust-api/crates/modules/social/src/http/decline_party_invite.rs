//! `declinePartyInvite`: `POST /v1/mmo/partys/invites/{id}/decline`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct DeclinePartyInvitePath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/partys/invites/{id}/decline",
    operation_id = "declinePartyInvite",
    tag = "social",
    summary = "Decline a party invite",
    security(("memberBearer" = [])),
    params(DeclinePartyInvitePath),
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn decline_party_invite(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<DeclinePartyInvitePath>,
) -> HttpResult<StatusCode> {
    cases
        .decline_party_invite(&member.user_id, &path.id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
