//! `inviteParty`: `POST /v1/mmo/parties/{id}/invites`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::schemas::InviteCreatedBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct InvitePartyPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InvitePartyInput {
    #[schema(format = Uuid)]
    pub character_id: String,
    pub character_name: String,
}

#[utoipa::path(
    post,
    path = "/mmo/parties/{id}/invites",
    operation_id = "inviteParty",
    tag = "social",
    summary = "Invite a character to a party",
    security(("memberBearer" = [])),
    params(InvitePartyPath),
    request_body = InvitePartyInput,
    responses((status = 201, description = "Created", body = InviteCreatedBody))
)]
pub(super) async fn invite_party(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<InvitePartyPath>,
    Json(body): Json<InvitePartyInput>,
) -> HttpResult<(StatusCode, Json<InviteCreatedBody>)> {
    let invite_id = cases
        .invite_to_party(
            &member.user_id,
            &path.id,
            &body.character_id,
            &body.character_name,
        )
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(InviteCreatedBody {
            invite_id: invite_id.hyphenated().to_string(),
        }),
    ))
}
