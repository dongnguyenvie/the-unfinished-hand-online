//! `adminSocialSanctions`: `GET /v1/admin/social/sanctions`.

use std::sync::Arc;

use axum::extract::{Query, State};
use rb_kernel_http::{AdminAuth, HttpResult, Json};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::SocialSanctionBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AdminSocialSanctionsQuery {
    #[param(format = Uuid)]
    pub user_id: Option<String>,
    pub limit: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/admin/social/sanctions",
    operation_id = "adminSocialSanctions",
    tag = "admin-social",
    summary = "List social sanctions",
    security(("adminBearer" = [])),
    params(AdminSocialSanctionsQuery),
    responses((status = 200, description = "OK", body = Vec<SocialSanctionBody>))
)]
pub(super) async fn admin_social_sanctions(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(_admin): AdminAuth,
    Query(query): Query<AdminSocialSanctionsQuery>,
) -> HttpResult<Json<Vec<SocialSanctionBody>>> {
    let rows = cases
        .list_sanctions(query.user_id.as_deref(), query.limit.unwrap_or(50))
        .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}
