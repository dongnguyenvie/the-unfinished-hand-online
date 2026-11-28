//! `adminGmTeleport`: `POST /v1/admin/characters/{id}/gm/teleport` (mmo.md §16.4, P31). Moves an online character inside its zone; audited.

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
pub struct AdminGmTeleportInput {
    // Metres, in the zone the character is in.
    pub x: i32,
    pub z: i32,
    // For the audit log.
    pub reason: String,
}

#[utoipa::path(
    post,
    path = "/admin/characters/{id}/gm/teleport",
    operation_id = "adminGmTeleport",
    tag = "admin-characters",
    summary = "Teleport an online character",
    security(("adminBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = AdminGmTeleportInput,
    responses((status = 202, description = "Accepted: sent to the node that holds the character"))
)]
pub(super) async fn admin_gm_teleport(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Path(id): Path<String>,
    Json(body): Json<AdminGmTeleportInput>,
) -> HttpResult<StatusCode> {
    let staff = staff(&admin, ctx);
    cases
        .require(&admin, &staff, "adminGmTeleport", PermissionKey::AdminWrite)
        .await?;
    cases
        .gm_teleport(&staff, &id, body.x, body.z, &body.reason)
        .await?;
    Ok(StatusCode::ACCEPTED)
}
