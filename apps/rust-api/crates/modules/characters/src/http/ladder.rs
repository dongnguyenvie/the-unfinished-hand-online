//! `ladder`: `GET /v1/mmo/ladders/{board}` (§14.6, P25). Read-only, served from memory for
//! 60 s.

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_kernel_core::{AppError, FieldError};
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path, Query};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::app::{LadderRow, UseCases};
use crate::domain::{Board, WEEKLY_NAME, starter};

// The filters of `ladder`.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct LadderParams {
    /// 0 eternal, n season n
    #[serde(default)]
    realm: u16,
    /// A `classes` key; left out: every class
    #[serde(default)]
    #[param(max_length = 32)]
    class: Option<String>,
    /// The week of the `weekly` board (weeks from 1970, Monday 00:00 UTC); left out: this week
    #[serde(default)]
    week: Option<u16>,
}

// One ranked character.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LadderEntryBody {
    rank: u32,
    character_id: String,
    name: String,
    class: String,
    level: u16,
    // The rift level, the level of the level race or the mastery level.
    score: i64,
    // The run's time on the rift boards.
    #[schema(required = true)]
    time_ms: Option<u32>,
    // The classes of the run's party on the rift boards, else empty.
    party: Vec<String>,
    at: DateTime<Utc>,
}

fn entry(rank: usize, r: &LadderRow) -> LadderEntryBody {
    LadderEntryBody {
        rank: u32::try_from(rank + 1).unwrap_or(u32::MAX),
        character_id: r.character_id.hyphenated().to_string(),
        name: r.name.clone(),
        class: r.class.clone(),
        level: r.level,
        score: r.score,
        time_ms: r.time_ms,
        party: r.detail["classes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default(),
        at: r.at,
    }
}

// The top of a ladder, best first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LadderOutputBody {
    board: String,
    // The week of the `weekly` board, else absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    week: Option<u16>,
    entries: Vec<LadderEntryBody>,
}

fn invalid(location: &str, message: &str) -> AppError {
    AppError::validation([FieldError::new(location, message)])
}

#[utoipa::path(
    get,
    path = "/mmo/ladders/{board}",
    operation_id = "ladder",
    tag = "characters",
    summary = "The top 1000 of a ladder",
    security(("memberBearer" = [])),
    params(
        ("board" = String, Path, description = "level-race, rift-solo, rift-party, mastery or weekly"),
        LadderParams
    ),
    responses((status = 200, description = "OK", body = LadderOutputBody))
)]
pub(super) async fn ladder(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(_member): MemberAuth,
    Path(board): Path<String>,
    Query(params): Query<LadderParams>,
) -> HttpResult<Json<LadderOutputBody>> {
    let board = if board == WEEKLY_NAME {
        let now = cases.current_week();
        let week = params.week.unwrap_or(now);
        if week == 0 || week > now {
            return Err(invalid("query.week", "a week up to this one").into());
        }
        Board::Weekly(week)
    } else {
        Board::from_name(&board).ok_or_else(|| {
            invalid(
                "path.board",
                "one of level-race, rift-solo, rift-party, mastery, weekly",
            )
        })?
    };
    let class = params.class.as_deref().filter(|c| !c.is_empty());
    if class.is_some_and(|c| starter::class(c).is_none()) {
        return Err(invalid("query.class", "no such class").into());
    }
    let page = cases.ladder(params.realm, board, class).await?;
    Ok(Json(LadderOutputBody {
        board: board.name().to_owned(),
        week: match board {
            Board::Weekly(w) => Some(w),
            _ => None,
        },
        entries: page.iter().enumerate().map(|(i, r)| entry(i, r)).collect(),
    }))
}
