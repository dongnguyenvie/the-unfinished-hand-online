//! `characterSocial`: `GET /v1/mmo/characters/{id}/social`.

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::IntoParams;

use super::schemas::SocialOverviewBody;
use crate::app::UseCases;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct CharacterSocialPath {
    #[param(format = Uuid)]
    pub id: String,
}

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}/social",
    operation_id = "characterSocial",
    tag = "social",
    summary = "A character's party, guild, pending invites and unclaimed mail count",
    security(("memberBearer" = [])),
    params(CharacterSocialPath),
    responses((status = 200, description = "OK", body = SocialOverviewBody))
)]
pub(super) async fn character_social(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(path): Path<CharacterSocialPath>,
) -> HttpResult<Json<SocialOverviewBody>> {
    let overview = cases.social_overview(&member.user_id, &path.id).await?;
    Ok(Json(overview.into()))
}
