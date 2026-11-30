//! `sendFriendRequest`: `POST /v1/mmo/characters/{id}/friends/requests`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_core::{AppError, FieldError};
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::schemas::FriendRequestSentBody;
use crate::app::{FriendSent, SendFriendTo, UseCases};

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct SendFriendRequestPath {
    /// The sender.
    #[param(format = Uuid)]
    pub id: String,
}

/// The target, by name or by id (exactly one of them).
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SendFriendRequestInput {
    #[serde(default)]
    pub character_name: Option<String>,
    #[serde(default)]
    #[schema(format = Uuid)]
    pub character_id: Option<String>,
}

#[utoipa::path(
    post,
    path = "/mmo/characters/{id}/friends/requests",
    operation_id = "sendFriendRequest",
    tag = "social",
    summary = "Ask a character to be friends; accepts at once when they had asked first",
    description = "20 requests per character per 10 minutes (429 `RATE_LIMITED`).",
    security(("memberBearer" = [])),
    params(SendFriendRequestPath),
    request_body = SendFriendRequestInput,
    responses((status = 201, description = "Created", body = FriendRequestSentBody))
)]
pub(super) async fn send_friend_request(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<SendFriendRequestPath>,
    Json(body): Json<SendFriendRequestInput>,
) -> HttpResult<(StatusCode, Json<FriendRequestSentBody>)> {
    let name = body.character_name.filter(|n| !n.trim().is_empty());
    let to = match (name, body.character_id) {
        (Some(name), None) => SendFriendTo::Name(name),
        (None, Some(id)) => SendFriendTo::Id(id),
        _ => {
            return Err(AppError::validation([FieldError::new(
                "body",
                "give characterName or characterId",
            )])
            .into());
        }
    };
    let sent = cases
        .send_friend_request(&member.user_id, &path.id, to)
        .await?;
    let body = match sent {
        FriendSent::Requested(id) => FriendRequestSentBody {
            request_id: Some(id.hyphenated().to_string()),
            friends: false,
        },
        FriendSent::Friends => FriendRequestSentBody {
            request_id: None,
            friends: true,
        },
    };
    Ok((StatusCode::CREATED, Json(body)))
}
