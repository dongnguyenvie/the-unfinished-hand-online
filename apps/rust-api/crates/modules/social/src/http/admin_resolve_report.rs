//! `adminResolveReport`: `POST /v1/admin/social/reports/{id}/resolve`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{AdminAuth, HttpResult, Json, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::schemas::SocialReportBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct AdminResolveReportPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminResolveReportInput {
    pub status: u8,
}

#[utoipa::path(
    post,
    path = "/admin/social/reports/{id}/resolve",
    operation_id = "adminResolveReport",
    tag = "admin-social",
    summary = "Resolve or dismiss a player report",
    security(("adminBearer" = [])),
    params(AdminResolveReportPath),
    request_body = AdminResolveReportInput,
    responses((status = 200, description = "OK", body = SocialReportBody))
)]
pub(super) async fn admin_resolve_report(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(_admin): AdminAuth,
    Path(path): Path<AdminResolveReportPath>,
    Json(body): Json<AdminResolveReportInput>,
) -> HttpResult<Json<SocialReportBody>> {
    let row = cases.resolve_report(&path.id, body.status).await?;
    Ok(Json(row.into()))
}
