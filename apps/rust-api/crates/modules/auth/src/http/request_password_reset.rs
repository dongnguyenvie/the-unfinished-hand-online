//! `requestPasswordReset`: `POST /v1/auth/password/forgot`, public and rate limited per hashed
//! client address (10 per 10 minutes), plus the email code limits.

use std::sync::Arc;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use rb_kernel_http::{HttpError, Json, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::{OtpLocale, RequestOtpOutputBody, check_max, client_meta, rate_limited};
use crate::app::UseCases;

// Mails a reset code to the account's verified address; the same answer for any identifier.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RequestPasswordResetInput {
    #[schema(max_length = 320)]
    identifier: String,
    #[serde(default)]
    #[schema(inline)]
    locale: OtpLocale,
}

#[utoipa::path(
    post,
    path = "/auth/password/forgot",
    operation_id = "requestPasswordReset",
    tag = "auth",
    summary = "Email a password reset code",
    request_body = RequestPasswordResetInput,
    responses((status = 200, description = "OK", body = RequestOtpOutputBody))
)]
pub(super) async fn request_password_reset(
    State(cases): State<Arc<UseCases>>,
    ctx: RequestContext,
    Json(body): Json<RequestPasswordResetInput>,
) -> Response {
    if let Some(wait) = cases
        .public_retry_after("requestPasswordReset", &ctx.client.ip)
        .await
    {
        return rate_limited(wait);
    }
    if let Err(e) = check_max("body.identifier", &body.identifier, 320) {
        return HttpError(e).into_response();
    }
    let ip = client_meta(&ctx).ip;
    match cases
        .request_password_reset(&body.identifier, body.locale.into(), &ip)
        .await
    {
        Ok(c) => Json(RequestOtpOutputBody {
            challenge: c.into(),
        })
        .into_response(),
        Err(e) => HttpError(e).into_response(),
    }
}
