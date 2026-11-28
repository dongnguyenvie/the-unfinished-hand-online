//! `adminGmLevel`: `POST /v1/admin/characters/{id}/gm/level` (mmo.md §16.4, P31 follow-up). Sets the saved level of a character that is not in the world; audited.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_core::enums::PermissionKey;
use rb_kernel_http::{AdminAuth, HttpResult, Json, Path, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::staff;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminGmLevelInput {
    pub level: u16,
    // For the audit log.
    pub reason: String,
}

#[utoipa::path(
    post,
    path = "/admin/characters/{id}/gm/level",
    operation_id = "adminGmLevel",
    tag = "admin-characters",
    summary = "Set the level of a character that is not in the world",
    security(("adminBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = AdminGmLevelInput,
    responses((status = 204, description = "Saved; the character enters with it next time"))
)]
pub(super) async fn admin_gm_level(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Path(id): Path<String>,
    Json(body): Json<AdminGmLevelInput>,
) -> HttpResult<StatusCode> {
    let staff = staff(&admin, ctx);
    cases
        .require(&admin, &staff, "adminGmLevel", PermissionKey::AdminWrite)
        .await?;
    cases
        .gm_set_level(&staff, &id, body.level, &body.reason)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
