//! `claimSeasonGoal`: `POST /v1/mmo/characters/{id}/season/claim` (§14.5, P26). Mails the
//! reward of a reached journey goal, once; it is taken at a mailbox like any mail.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::ToSchema;

use super::character_season::CharacterSeasonOutputBody;
use crate::app::UseCases;

// The goal to claim.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClaimSeasonGoalInput {
    // A goal id of the season's journey.
    #[schema(max_length = 64)]
    goal: String,
}

#[utoipa::path(
    post,
    path = "/mmo/characters/{id}/season/claim",
    operation_id = "claimSeasonGoal",
    tag = "characters",
    summary = "Claim the reward of a reached season goal",
    security(("memberBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = ClaimSeasonGoalInput,
    responses((status = 200, description = "OK", body = CharacterSeasonOutputBody))
)]
pub(super) async fn claim_season_goal(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(id): Path<String>,
    Json(body): Json<ClaimSeasonGoalInput>,
) -> HttpResult<Json<CharacterSeasonOutputBody>> {
    let journey = cases
        .claim_season_goal(&member.user_id, &id, &body.goal)
        .await?;
    Ok(Json((&journey).into()))
}
