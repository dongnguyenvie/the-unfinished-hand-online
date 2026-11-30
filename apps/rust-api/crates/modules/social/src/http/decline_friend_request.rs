//! `declineFriendRequest`: `POST /v1/mmo/friends/requests/{id}/decline`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct DeclineFriendRequestPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/friends/requests/{id}/decline",
    operation_id = "declineFriendRequest",
    tag = "social",
    summary = "Decline a friend request (its target's account)",
    security(("memberBearer" = [])),
    params(DeclineFriendRequestPath),
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn decline_friend_request(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<DeclineFriendRequestPath>,
) -> HttpResult<StatusCode> {
    cases
        .decline_friend_request(&member.user_id, &path.id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
