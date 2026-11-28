//! `enterArena`: `POST /v1/mmo/arena/enter` (mmo.md §15.8).

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::enter_zone::ZoneTicketBody;
use crate::app::{ArenaEnterRequest, UseCases};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnterArenaBody {
    character_id: String,
    // `match.matchId` of the matched arena request.
    match_id: String,
}

#[utoipa::path(
    post,
    path = "/mmo/arena/enter",
    operation_id = "enterArena",
    tag = "zones",
    summary = "A ticket into the room of the member's arena match for one of their characters",
    description = "The match's ticket is not used: the character is leased and gets a zone \
        ticket. Nothing of the match is saved; `/mmo/enter` afterwards returns the character \
        to where it was.",
    security(("memberBearer" = [])),
    request_body = EnterArenaBody,
    responses((status = 200, description = "OK", body = ZoneTicketBody))
)]
pub(super) async fn enter_arena(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<EnterArenaBody>,
) -> HttpResult<Json<ZoneTicketBody>> {
    let req = ArenaEnterRequest {
        character_id: body.character_id,
        match_id: body.match_id,
    };
    let e = cases.enter_arena(&member.user_id, &req).await?;
    Ok(Json(e.into()))
}
