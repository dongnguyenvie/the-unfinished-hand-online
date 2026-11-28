//! `adminLiftSanction`: `DELETE /v1/admin/social/sanctions/{id}`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{AdminAuth, HttpResult, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct AdminLiftSanctionPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    delete,
    path = "/admin/social/sanctions/{id}",
    operation_id = "adminLiftSanction",
    tag = "admin-social",
    summary = "Lift a social sanction",
    security(("adminBearer" = [])),
    params(AdminLiftSanctionPath),
    responses((status = 204, description = "No Content"))
)]
pub(super) async fn admin_lift_sanction(
    State(cases): State<Arc<UseCases>>,
    AdminAuth(admin): AdminAuth,
    Path(path): Path<AdminLiftSanctionPath>,
) -> HttpResult<StatusCode> {
    cases.lift_sanction(&admin.admin_id, &path.id).await?;
    Ok(StatusCode::NO_CONTENT)
}
