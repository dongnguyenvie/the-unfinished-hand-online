//! `removeFriend`: `DELETE /v1/mmo/characters/{id}/friends/{friendId}`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
#[serde(rename_all = "camelCase")]
pub struct RemoveFriendPath {
    #[param(format = Uuid)]
    pub id: String,
    #[param(format = Uuid)]
    pub friend_id: String,
}

#[utoipa::path(
    delete,
    path = "/mmo/characters/{id}/friends/{friendId}",
    operation_id = "removeFriend",
    tag = "social",
    summary = "End a friendship (both lists)",
    security(("memberBearer" = [])),
    params(RemoveFriendPath),
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn remove_friend(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<RemoveFriendPath>,
) -> HttpResult<StatusCode> {
    cases
        .remove_friend(&member.user_id, &path.id, &path.friend_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
