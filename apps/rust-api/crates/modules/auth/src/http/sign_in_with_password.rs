//! `signInWithPassword`: `POST /v1/auth/password/sign-in`, public; 20 per 10 minutes per hashed
//! client address, and a lockout per account (mmo.md §3.1).

use std::sync::Arc;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use rb_kernel_http::{HttpError, Json, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::{ConsentInput, DeviceInput, SessionOutputBody, check_max, sign_in_context};
use crate::app::UseCases;

// Signs in with a username or an email (one field) and a password.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SignInWithPasswordInput {
    #[schema(max_length = 320)]
    identifier: String,
    #[schema(max_length = 256)]
    password: String,
    #[schema(nullable = false)]
    consent: Option<ConsentInput>,
    device: DeviceInput,
}

#[utoipa::path(
    post,
    path = "/auth/password/sign-in",
    operation_id = "signInWithPassword",
    tag = "auth",
    summary = "Sign in with a username or email and a password",
    request_body = SignInWithPasswordInput,
    responses((status = 200, description = "OK", body = SessionOutputBody))
)]
pub(super) async fn sign_in_with_password(
    State(cases): State<Arc<UseCases>>,
    ctx: RequestContext,
    Json(body): Json<SignInWithPasswordInput>,
) -> Response {
    let checked = check_max("body.identifier", &body.identifier, 320)
        .and_then(|()| check_max("body.password", &body.password, 256))
        .and_then(|()| sign_in_context(body.consent, body.device, &ctx));
    let sc = match checked {
        Ok(sc) => sc,
        Err(e) => return HttpError(e).into_response(),
    };
    match cases
        .sign_in_with_password(&body.identifier, &body.password, &sc)
        .await
    {
        Ok(out) => Json(SessionOutputBody::from(out)).into_response(),
        Err(e) => HttpError(e).into_response(),
    }
}
