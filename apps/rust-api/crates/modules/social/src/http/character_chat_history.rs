//! `characterChatHistory`: `GET /v1/mmo/characters/{id}/chat-history`.

use std::sync::Arc;

use axum::extract::{Query, State};
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::ChatHistoryBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct CharacterChatHistoryPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct CharacterChatHistoryQuery {
    /// The zone whose zone-wide lines to add (the World tab); left out, World, party and guild
    /// only.
    #[param(max_length = 64)]
    pub zone_key: Option<String>,
}

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}/chat-history",
    operation_id = "characterChatHistory",
    tag = "social",
    summary = "The kept public chat lines a character sees: World, its zone, party and guild",
    security(("memberBearer" = [])),
    params(CharacterChatHistoryPath, CharacterChatHistoryQuery),
    responses((status = 200, description = "OK", body = ChatHistoryBody))
)]
pub(super) async fn character_chat_history(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<CharacterChatHistoryPath>,
    Query(query): Query<CharacterChatHistoryQuery>,
) -> HttpResult<Json<ChatHistoryBody>> {
    let lines = cases
        .chat_history(&member.user_id, &path.id, query.zone_key.as_deref())
        .await?;
    Ok(Json(ChatHistoryBody {
        lines: lines.into_iter().map(Into::into).collect(),
    }))
}
