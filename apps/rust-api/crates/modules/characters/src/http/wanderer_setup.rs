//! `wandererSetup`: `POST /v1/internal/wanderers/characters/{id}/setup`, for the wanderers
//! service only (issue 116): `X-Wanderers-Key` and the wanderer account's own session. Marks the
//! character as a wanderer and sets the zone, place and level it enters with next.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use rb_kernel_http::{HttpResult, Json, MemberAuth, Path};
use serde::Deserialize;
use utoipa::ToSchema;

use super::schemas::wanderers_key;
use crate::app::{UseCases, WandererSetup};

// Where and at what level the wanderer enters next.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WandererSetupInput {
    // 1 to 99.
    level: u16,
    // An overworld zone key, `ow:<zx>:<zz>`.
    zone: String,
    // World metres, inside the zone.
    x: f32,
    z: f32,
    // A Scraper (§11.9): false for a plain wanderer.
    #[serde(default)]
    scraper: bool,
}

#[utoipa::path(
    post,
    path = "/internal/wanderers/characters/{id}/setup",
    operation_id = "wandererSetup",
    tag = "internal",
    summary = "Set up a wanderer before it enters (wanderers service only)",
    security(("memberBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    request_body = WandererSetupInput,
    responses(
        (status = 204, description = "Saved; the character enters with it next time"),
        (status = 404, description = "WANDERERS_KEY is not set or does not match")
    )
)]
pub(super) async fn wanderer_setup(
    State(cases): State<Arc<UseCases>>,
    headers: HeaderMap,
    MemberAuth(member): MemberAuth,
    Path(id): Path<String>,
    Json(body): Json<WandererSetupInput>,
) -> HttpResult<StatusCode> {
    wanderers_key(&headers, &cases)?;
    let setup = WandererSetup {
        level: body.level,
        zone_key: body.zone,
        x: body.x,
        z: body.z,
        scraper: body.scraper,
    };
    cases.wanderer_setup(&member.user_id, &id, &setup).await?;
    Ok(StatusCode::NO_CONTENT)
}
