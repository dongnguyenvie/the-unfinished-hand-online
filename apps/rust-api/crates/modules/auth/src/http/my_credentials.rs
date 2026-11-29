//! `myCredentials`: `GET /v1/auth/credentials`; how the member signs in, for the account page.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::UseCases;

// The member's username, whether a password is set, and the address a reset is mailed to.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MyCredentialsOutputBody {
    #[schema(required = true)]
    username: Option<String>,
    has_password: bool,
    // `null`: the account cannot recover a forgotten password.
    #[schema(required = true)]
    recovery_email: Option<String>,
}

#[utoipa::path(
    get,
    path = "/auth/credentials",
    operation_id = "myCredentials",
    tag = "auth",
    summary = "How I sign in",
    security(("memberBearer" = [])),
    responses((status = 200, description = "OK", body = MyCredentialsOutputBody))
)]
pub(super) async fn my_credentials(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(m): MemberAuth,
) -> HttpResult<Json<MyCredentialsOutputBody>> {
    let c = cases.my_credentials(&m.user_id).await?;
    Ok(Json(MyCredentialsOutputBody {
        username: c.username,
        has_password: c.has_password,
        recovery_email: c.recovery_email,
    }))
}
