//! `adminReviewCharacterFlags`: `POST /v1/admin/characters/{id}/flags/review` (mmo.md §16.4, P31). Marks open flags reviewed.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_core::enums::PermissionKey;
use rb_kernel_http::{AdminAuth, HttpResult, Json, Path, RequestContext};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::schemas::staff;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminReviewCharacterFlagsInput {
    // The newest flag id the admin has seen; later flags stay open.
    pub up_to_id: i64,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminReviewCharacterFlagsOutputBody {
    reviewed: u64,
}

#[utoipa::path(
    post,
    path = "/admin/characters/{id}/flags/review",
    operation_id = "adminReviewCharacterFlags",
    tag = "admin-characters",
    summary = "Mark the flags of a character reviewed",
    security(("adminBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = AdminReviewCharacterFlagsInput,
    responses((status = 200, description = "OK", body = AdminReviewCharacterFlagsOutputBody))
)]
pub(super) async fn admin_review_character_flags(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    ctx: RequestContext,
    Path(id): Path<String>,
    Json(body): Json<AdminReviewCharacterFlagsInput>,
) -> HttpResult<Json<AdminReviewCharacterFlagsOutputBody>> {
    let staff = staff(&admin, ctx);
    cases
        .require(
            &admin,
            &staff,
            "adminReviewCharacterFlags",
            PermissionKey::AdminWrite,
        )
        .await?;
    let reviewed = cases.review_flags(&staff, &id, body.up_to_id).await?;
    Ok(Json(AdminReviewCharacterFlagsOutputBody { reviewed }))
}
