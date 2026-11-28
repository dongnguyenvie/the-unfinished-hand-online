//! `adminSocialReports`: `GET /v1/admin/social/reports`.

use std::sync::Arc;

use axum::extract::{Query, State};
use rb_kernel_http::{AdminAuth, HttpResult, Json};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::SocialReportBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AdminSocialReportsQuery {
    pub status: Option<u8>,
    pub limit: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/admin/social/reports",
    operation_id = "adminSocialReports",
    tag = "admin-social",
    summary = "List player reports",
    security(("adminBearer" = [])),
    params(AdminSocialReportsQuery),
    responses((status = 200, description = "OK", body = Vec<SocialReportBody>))
)]
pub(super) async fn admin_social_reports(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(_admin): AdminAuth,
    Query(query): Query<AdminSocialReportsQuery>,
) -> HttpResult<Json<Vec<SocialReportBody>>> {
    let rows = cases
        .list_reports(query.status, query.limit.unwrap_or(50))
        .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}
