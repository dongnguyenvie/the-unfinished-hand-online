//! `signUpWithEmail`: `POST /v1/auth/sign-up/email`, public and rate limited per hashed client
//! address (10 per 10 minutes), plus the email code limits.

use std::sync::Arc;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use rb_kernel_http::{HttpError, Json, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::{OtpLocale, RequestOtpOutputBody, check_max, client_meta, rate_limited};
use crate::app::UseCases;

// Mails a code to the address; `verifyEmailOtp` on the challenge signs in and sets the password.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SignUpWithEmailInput {
    #[schema(max_length = 320)]
    email: String,
    #[schema(max_length = 256)]
    password: String,
    #[serde(default)]
    #[schema(inline)]
    locale: OtpLocale,
}

#[utoipa::path(
    post,
    path = "/auth/sign-up/email",
    operation_id = "signUpWithEmail",
    tag = "auth",
    summary = "Sign up with an email and a password",
    request_body = SignUpWithEmailInput,
    responses((status = 200, description = "OK", body = RequestOtpOutputBody))
)]
pub(super) async fn sign_up_with_email(
    State(cases): State<Arc<UseCases>>,
    ctx: RequestContext,
    Json(body): Json<SignUpWithEmailInput>,
) -> Response {
    if let Some(wait) = cases
        .public_retry_after("signUpWithEmail", &ctx.client.ip)
        .await
    {
        return rate_limited(wait);
    }
    if let Err(e) = check_max("body.email", &body.email, 320)
        .and_then(|()| check_max("body.password", &body.password, 256))
    {
        return HttpError(e).into_response();
    }
    let ip = client_meta(&ctx).ip;
    match cases
        .sign_up_with_email(&body.email, &body.password, body.locale.into(), &ip)
        .await
    {
        Ok(c) => Json(RequestOtpOutputBody {
            challenge: c.into(),
        })
        .into_response(),
        Err(e) => HttpError(e).into_response(),
    }
}
