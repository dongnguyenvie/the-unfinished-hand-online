//! `createReport`: `POST /v1/mmo/reports`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::SocialReportBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateReportInput {
    #[schema(format = Uuid)]
    pub reporter_character_id: String,
    #[schema(format = Uuid)]
    pub target_character_id: String,
    pub reason: u8,
    #[serde(default)]
    pub chat_ids: Vec<i64>,
}

#[utoipa::path(
    post,
    path = "/mmo/reports",
    operation_id = "createReport",
    tag = "social",
    summary = "Report a character for moderation",
    security(("memberBearer" = [])),
    request_body = CreateReportInput,
    responses((status = 201, description = "Created", body = SocialReportBody))
)]
pub(super) async fn create_report(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<CreateReportInput>,
) -> HttpResult<(StatusCode, Json<SocialReportBody>)> {
    let row = cases
        .create_report(
            &member.user_id,
            &body.reporter_character_id,
            &body.target_character_id,
            body.reason,
            body.chat_ids,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(row.into())))
}
