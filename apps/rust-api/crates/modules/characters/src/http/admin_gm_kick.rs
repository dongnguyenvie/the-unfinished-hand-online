//! `adminGmKick`: `POST /v1/admin/characters/{id}/gm/kick` (mmo.md §16.4, P31). Closes the connection of an online character; audited.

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
pub struct AdminGmKickInput {
    // For the audit log, and sent to the node.
    pub reason: String,
}

#[utoipa::path(
    post,
    path = "/admin/characters/{id}/gm/kick",
    operation_id = "adminGmKick",
    tag = "admin-characters",
    summary = "Kick an online character",
    security(("adminBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = AdminGmKickInput,
    responses((status = 202, description = "Accepted: sent to the node that holds the character"))
)]
pub(super) async fn admin_gm_kick(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Path(id): Path<String>,
    Json(body): Json<AdminGmKickInput>,
) -> HttpResult<StatusCode> {
    let staff = staff(&admin, ctx);
    cases
        .require(&admin, &staff, "adminGmKick", PermissionKey::AdminWrite)
        .await?;
    cases.gm_kick(&staff, &id, &body.reason).await?;
    Ok(StatusCode::ACCEPTED)
}
