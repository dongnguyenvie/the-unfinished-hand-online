//! `characterFriends`: `GET /v1/mmo/characters/{id}/friends`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::FriendListBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct CharacterFriendsPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}/friends",
    operation_id = "characterFriends",
    tag = "social",
    summary = "A character's friends (online first) and its waiting friend requests",
    security(("memberBearer" = [])),
    params(CharacterFriendsPath),
    responses((status = 200, description = "OK", body = FriendListBody))
)]
pub(super) async fn character_friends(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<CharacterFriendsPath>,
) -> HttpResult<Json<FriendListBody>> {
    let list = cases.friend_list(&member.user_id, &path.id).await?;
    Ok(Json(list.into()))
}
