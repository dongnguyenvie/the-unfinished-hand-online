//! `adminGmZone`: `POST /v1/admin/characters/{id}/gm/zone` (mmo.md §16.4, P31 follow-up). Sets the overworld zone a character that is not in the world enters in; audited.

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
pub struct AdminGmZoneInput {
    // An overworld zone key, `ow:<zx>:<zz>`.
    pub zone: String,
    // World metres inside that zone (default: its centre).
    #[serde(default)]
    pub x: Option<i32>,
    #[serde(default)]
    pub z: Option<i32>,
    // For the audit log.
    pub reason: String,
}

#[utoipa::path(
    post,
    path = "/admin/characters/{id}/gm/zone",
    operation_id = "adminGmZone",
    tag = "admin-characters",
    summary = "Set the zone a character that is not in the world enters in",
    security(("adminBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = AdminGmZoneInput,
    responses((status = 204, description = "Saved; the character enters with it next time"))
)]
pub(super) async fn admin_gm_zone(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Path(id): Path<String>,
    Json(body): Json<AdminGmZoneInput>,
) -> HttpResult<StatusCode> {
    let staff = staff(&admin, ctx);
    cases
        .require(&admin, &staff, "adminGmZone", PermissionKey::AdminWrite)
        .await?;
    cases
        .gm_set_zone(&staff, &id, &body.zone, body.x, body.z, &body.reason)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
