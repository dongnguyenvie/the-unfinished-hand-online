//! `signUpWithUsername`: `POST /v1/auth/sign-up/username`, public; 10 per 10 minutes on the
//! shared public limit and 10 sign-ups per hour per hashed client address.

use std::sync::Arc;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use rb_kernel_http::{HttpError, Json, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::{
    ConsentInput, DeviceInput, SessionOutputBody, check_max, rate_limited, sign_in_context,
};
use crate::app::UseCases;

// Creates an account with a username and a password, no email.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SignUpWithUsernameInput {
    // 3 to 20 letters, digits or `_`; unique case-insensitively.
    #[schema(max_length = 64)]
    username: String,
    #[schema(max_length = 256)]
    password: String,
    consent: ConsentInput,
    device: DeviceInput,
}

#[utoipa::path(
    post,
    path = "/auth/sign-up/username",
    operation_id = "signUpWithUsername",
    tag = "auth",
    summary = "Sign up with a username and a password",
    request_body = SignUpWithUsernameInput,
    responses((status = 200, description = "OK", body = SessionOutputBody))
)]
pub(super) async fn sign_up_with_username(
    State(cases): State<Arc<UseCases>>,
    ctx: RequestContext,
    Json(body): Json<SignUpWithUsernameInput>,
) -> Response {
    if let Some(wait) = cases
        .public_retry_after("signUpWithUsername", &ctx.client.ip)
        .await
    {
        return rate_limited(wait);
    }
    let checked = check_max("body.username", &body.username, 64)
        .and_then(|()| check_max("body.password", &body.password, 256))
        .and_then(|()| sign_in_context(Some(body.consent), body.device, &ctx));
    let sc = match checked {
        Ok(sc) => sc,
        Err(e) => return HttpError(e).into_response(),
    };
    match cases
        .sign_up_with_username(&body.username, &body.password, &sc)
        .await
    {
        Ok(out) => Json(SessionOutputBody::from(out)).into_response(),
        Err(e) => HttpError(e).into_response(),
    }
}
