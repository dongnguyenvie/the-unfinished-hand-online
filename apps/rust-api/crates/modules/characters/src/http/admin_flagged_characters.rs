//! `adminFlaggedCharacters`: `GET /v1/admin/characters/flagged` (mmo.md §16.4, P31). Characters with unreviewed flags, the latest flagged first.

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_kernel_core::enums::PermissionKey;
use rb_kernel_http::{AdminAuth, HttpResult, Json, Query, RequestContext};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::schemas::staff;
use crate::app::UseCases;

/// The most rows of one page.
const PAGE_MAX: i64 = 200;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AdminFlaggedCharactersQuery {
    // Rows to return, 1 to 200 (default 50).
    pub limit: Option<i64>,
    // Rows to skip.
    pub offset: Option<i64>,
}

// A character with unreviewed flags.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FlaggedCharacterBody {
    character_id: String,
    user_id: String,
    name: String,
    // Unreviewed flags.
    open: i64,
    // Their distinct reasons.
    reasons: Vec<String>,
    last_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminFlaggedCharactersOutputBody {
    characters: Vec<FlaggedCharacterBody>,
}

#[utoipa::path(
    get,
    path = "/admin/characters/flagged",
    operation_id = "adminFlaggedCharacters",
    tag = "admin-characters",
    summary = "Flagged characters",
    security(("adminBearer" = [])),
    params(AdminFlaggedCharactersQuery),
    responses((status = 200, description = "OK", body = AdminFlaggedCharactersOutputBody))
)]
pub(super) async fn admin_flagged_characters(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Query(q): Query<AdminFlaggedCharactersQuery>,
) -> HttpResult<Json<AdminFlaggedCharactersOutputBody>> {
    let staff = staff(&admin, ctx);
    cases
        .require(
            &admin,
            &staff,
            "adminFlaggedCharacters",
            PermissionKey::UserRead,
        )
        .await?;
    let rows = cases
        .flagged_characters(
            q.limit.unwrap_or(50).clamp(1, PAGE_MAX),
            q.offset.unwrap_or(0).max(0),
        )
        .await?;
    let characters = rows
        .into_iter()
        .map(|r| FlaggedCharacterBody {
            character_id: r.character.hyphenated().to_string(),
            user_id: r.user_id.hyphenated().to_string(),
            name: r.name,
            open: r.open,
            reasons: r.reasons,
            last_at: r.last_at,
        })
        .collect();
    Ok(Json(AdminFlaggedCharactersOutputBody { characters }))
}
