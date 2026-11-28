//! `currentSeason`: `GET /v1/mmo/seasons/current` (§14.5, P26). The season a new seasonal
//! character joins, if one runs now.

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::{SeasonInfo, UseCases};

// A season: realm `number`, from `startsAt` to `endsAt`. Its text is `season.<key>.name`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SeasonBody {
    // The `seasons` content key.
    key: String,
    // The realm of its characters.
    number: u16,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
}

impl From<&SeasonInfo> for SeasonBody {
    fn from(s: &SeasonInfo) -> Self {
        Self {
            key: s.key.clone(),
            number: s.number,
            starts_at: s.starts_at,
            ends_at: s.ends_at,
        }
    }
}

// The season running now; null between seasons.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurrentSeasonOutputBody {
    #[schema(required = true)]
    season: Option<SeasonBody>,
}

#[utoipa::path(
    get,
    path = "/mmo/seasons/current",
    operation_id = "currentSeason",
    tag = "characters",
    summary = "The season running now",
    security(("memberBearer" = [])),
    responses((status = 200, description = "OK", body = CurrentSeasonOutputBody))
)]
pub(super) async fn current_season(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
) -> HttpResult<Json<CurrentSeasonOutputBody>> {
    let season = cases.current_season().await?;
    Ok(Json(CurrentSeasonOutputBody {
        season: season.as_ref().map(Into::into),
    }))
}
