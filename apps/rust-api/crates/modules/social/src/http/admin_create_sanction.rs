//! `adminCreateSanction`: `POST /v1/admin/social/sanctions`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{AdminAuth, HttpResult, Json};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::SocialSanctionBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminCreateSanctionInput {
    #[schema(format = Uuid)]
    pub user_id: String,
    pub kind: u8,
    pub duration_seconds: Option<u64>,
    pub reason: String,
}

#[utoipa::path(
    post,
    path = "/admin/social/sanctions",
    operation_id = "adminCreateSanction",
    tag = "admin-social",
    summary = "Mute or ban a user",
    security(("adminBearer" = [])),
    request_body = AdminCreateSanctionInput,
    responses((status = 201, description = "Created", body = SocialSanctionBody))
)]
pub(super) async fn admin_create_sanction(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    Json(body): Json<AdminCreateSanctionInput>,
) -> HttpResult<(StatusCode, Json<SocialSanctionBody>)> {
    let row = cases
        .create_sanction(
            &admin.admin_id,
            &body.user_id,
            body.kind,
            body.duration_seconds,
            &body.reason,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}
