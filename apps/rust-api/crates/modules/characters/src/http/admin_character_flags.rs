//! `adminCharacterFlags`: `GET /v1/admin/characters/{id}/flags` (mmo.md §16.4, P31). The newest flags of one character.

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_kernel_core::enums::PermissionKey;
use rb_kernel_http::{AdminAuth, HttpResult, Json, Path, RequestContext};
use serde::Serialize;
use utoipa::ToSchema;

use super::schemas::staff;
use crate::app::UseCases;

// One flag.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CharacterFlagBody {
    id: i64,
    // The lease and save that raised it; 0 for the hourly review.
    epoch: u64,
    seq: u64,
    // `action_spam`, `input_flood`, `hourly_*`, `kill_trading` or a refused save's reason.
    reason: String,
    #[schema(value_type = Object)]
    detail: serde_json::Value,
    #[schema(required = true)]
    reviewed_at: Option<DateTime<Utc>>,
    at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminCharacterFlagsOutputBody {
    flags: Vec<CharacterFlagBody>,
}

#[utoipa::path(
    get,
    path = "/admin/characters/{id}/flags",
    operation_id = "adminCharacterFlags",
    tag = "admin-characters",
    summary = "Flags of a character",
    security(("adminBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    responses((status = 200, description = "OK", body = AdminCharacterFlagsOutputBody))
)]
pub(super) async fn admin_character_flags(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Path(id): Path<String>,
) -> HttpResult<Json<AdminCharacterFlagsOutputBody>> {
    let staff = staff(&admin, ctx);
    cases
        .require(
            &admin,
            &staff,
            "adminCharacterFlags",
            PermissionKey::UserRead,
        )
        .await?;
    let flags = cases
        .character_flags(&id)
        .await?
        .into_iter()
        .map(|f| CharacterFlagBody {
            id: f.id,
            epoch: f.epoch,
            seq: f.seq,
            reason: f.reason,
            detail: f.detail,
            reviewed_at: f.reviewed_at,
            at: f.at,
        })
        .collect();
    Ok(Json(AdminCharacterFlagsOutputBody { flags }))
}
