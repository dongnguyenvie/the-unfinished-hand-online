//! `characterSeason`: `GET /v1/mmo/characters/{id}/season` (§14.5, P26). The season journey of
//! one of my seasonal characters.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Serialize;
use utoipa::ToSchema;

use super::current_season::SeasonBody;
use crate::app::{GoalView, SeasonJourney, UseCases};

// One journey goal. Its text is `season.<season>.goal.<id>`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SeasonGoalBody {
    id: String,
    // level, world_tier, mastery or keystone
    kind: String,
    target: u32,
    // The character's value toward `target`.
    progress: u32,
    // The reward: gold and, on some goals, a title (a `titles` key).
    gold: u32,
    #[schema(required = true)]
    title: Option<String>,
    claimed: bool,
}

impl From<&GoalView> for SeasonGoalBody {
    fn from(g: &GoalView) -> Self {
        Self {
            id: g.id.to_owned(),
            kind: g.kind.to_owned(),
            target: g.target,
            progress: g.progress,
            gold: g.gold,
            title: g.title.map(str::to_owned),
            claimed: g.claimed,
        }
    }
}

// The character's season and its journey goals.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CharacterSeasonOutputBody {
    season: SeasonBody,
    // The season is over: nothing more can be claimed.
    ended: bool,
    goals: Vec<SeasonGoalBody>,
}

impl From<&SeasonJourney> for CharacterSeasonOutputBody {
    fn from(j: &SeasonJourney) -> Self {
        Self {
            season: (&j.season).into(),
            ended: j.ended,
            goals: j.goals.iter().map(Into::into).collect(),
        }
    }
}

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}/season",
    operation_id = "characterSeason",
    tag = "characters",
    summary = "The season journey of one of my seasonal characters",
    security(("memberBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    responses((status = 200, description = "OK", body = CharacterSeasonOutputBody))
)]
pub(super) async fn character_season(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(id): Path<String>,
) -> HttpResult<Json<CharacterSeasonOutputBody>> {
    let journey = cases.season_journey(&member.user_id, &id).await?;
    Ok(Json((&journey).into()))
}
