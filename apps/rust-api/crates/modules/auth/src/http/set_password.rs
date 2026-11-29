//! `setPassword`: `PUT /v1/auth/password`; sets or changes the member's password and ends the
//! member's other sessions.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::{OkOutputBody, check_max, client_meta};
use crate::app::UseCases;

// The current password (when one is set) and the new one.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetPasswordInput {
    #[schema(max_length = 256, nullable = false)]
    current_password: Option<String>,
    #[schema(max_length = 256)]
    new_password: String,
}

#[utoipa::path(
    put,
    path = "/auth/password",
    operation_id = "setPassword",
    tag = "auth",
    summary = "Set or change my password",
    security(("memberBearer" = [])),
    request_body = SetPasswordInput,
    responses((status = 200, description = "OK", body = OkOutputBody))
)]
pub(super) async fn set_password(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(m): MemberAuth,
    ctx: RequestContext,
    Json(body): Json<SetPasswordInput>,
) -> HttpResult<Json<OkOutputBody>> {
    if let Some(c) = &body.current_password {
        check_max("body.currentPassword", c, 256)?;
    }
    check_max("body.newPassword", &body.new_password, 256)?;
    cases
        .set_password(
            &m.user_id,
            &m.session_id,
            body.current_password.as_deref(),
            &body.new_password,
            &client_meta(&ctx),
        )
        .await?;
    Ok(Json(OkOutputBody::new(true)))
}
