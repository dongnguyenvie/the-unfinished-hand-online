//! `cancelFriendRequest`: `POST /v1/mmo/friends/requests/{id}/cancel`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct CancelFriendRequestPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/friends/requests/{id}/cancel",
    operation_id = "cancelFriendRequest",
    tag = "social",
    summary = "Take back a friend request (its sender's account)",
    security(("memberBearer" = [])),
    params(CancelFriendRequestPath),
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn cancel_friend_request(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<CancelFriendRequestPath>,
) -> HttpResult<StatusCode> {
    cases
        .cancel_friend_request(&member.user_id, &path.id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
