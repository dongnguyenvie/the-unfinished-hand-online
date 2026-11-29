//! `resetPassword`: `POST /v1/auth/password/reset`, public and rate limited per hashed client
//! address (10 per 10 minutes); the code allows 5 tries.

use std::sync::Arc;

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use rb_kernel_http::{HttpError, Json, RequestContext};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::{
    ConsentInput, DeviceInput, SessionOutputBody, check_max, check_uuid, rate_limited,
    sign_in_context,
};
use crate::app::UseCases;

// Sets a new password with the mailed reset code and signs in; every other session ends.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResetPasswordInput {
    #[schema(format = Uuid)]
    challenge_id: String,
    #[schema(max_length = 16)]
    code: String,
    #[schema(max_length = 256)]
    new_password: String,
    #[schema(nullable = false)]
    consent: Option<ConsentInput>,
    device: DeviceInput,
}

#[utoipa::path(
    post,
    path = "/auth/password/reset",
    operation_id = "resetPassword",
    tag = "auth",
    summary = "Set a new password with a reset code",
    request_body = ResetPasswordInput,
    responses((status = 200, description = "OK", body = SessionOutputBody))
)]
pub(super) async fn reset_password(
    State(cases): State<Arc<UseCases>>,
    ctx: RequestContext,
    Json(body): Json<ResetPasswordInput>,
) -> Response {
    if let Some(wait) = cases
        .public_retry_after("resetPassword", &ctx.client.ip)
        .await
    {
        return rate_limited(wait);
    }
    let checked = check_uuid("body.challengeId", &body.challenge_id)
        .and_then(|()| check_max("body.code", &body.code, 16))
        .and_then(|()| check_max("body.newPassword", &body.new_password, 256))
        .and_then(|()| sign_in_context(body.consent, body.device, &ctx));
    let sc = match checked {
        Ok(sc) => sc,
        Err(e) => return HttpError(e).into_response(),
    };
    match cases
        .reset_password(&body.challenge_id, &body.code, &body.new_password, &sc)
        .await
    {
        Ok(out) => Json(SessionOutputBody::from(out)).into_response(),
        Err(e) => HttpError(e).into_response(),
    }
}
