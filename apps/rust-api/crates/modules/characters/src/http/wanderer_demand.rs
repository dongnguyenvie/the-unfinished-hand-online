//! `wandererDemand`: `GET /v1/internal/wanderers/demand`, for the wanderers service only (issue
//! 116, `X-Wanderers-Key`). Where the real players in the world are and their levels: no ids or
//! names.

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use rb_kernel_http::{HttpResult, Json};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::schemas::wanderers_key;
use crate::app::{UseCases, WandererDemand};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WandererDemandQuery {
    /// Look back this many seconds (1 to 600, default 90).
    window_s: Option<u32>,
}

// A real player in the world.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WandererDemandPlayer {
    realm: u16,
    level: u16,
    // `ow:<zx>:<zz>` or another zone key.
    zone_key: String,
    x: f32,
    z: f32,
}

// The real players in the world, newest first.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WandererDemandOutputBody {
    players: Vec<WandererDemandPlayer>,
}

impl From<WandererDemand> for WandererDemandPlayer {
    fn from(d: WandererDemand) -> Self {
        Self {
            realm: d.realm,
            level: d.level,
            zone_key: d.zone_key,
            x: d.x,
            z: d.z,
        }
    }
}

#[utoipa::path(
    get,
    path = "/internal/wanderers/demand",
    operation_id = "wandererDemand",
    tag = "internal",
    summary = "Where the real players are (wanderers service only)",
    params(WandererDemandQuery),
    responses(
        (status = 200, description = "OK", body = WandererDemandOutputBody),
        (status = 404, description = "WANDERERS_KEY is not set or does not match")
    )
)]
pub(super) async fn wanderer_demand(
    State(cases): State<Arc<UseCases>>,
    headers: HeaderMap,
    Query(q): Query<WandererDemandQuery>,
) -> HttpResult<Json<WandererDemandOutputBody>> {
    wanderers_key(&headers, &cases)?;
    let players = cases.wanderer_demand(q.window_s.unwrap_or(90)).await?;
    Ok(Json(WandererDemandOutputBody {
        players: players.into_iter().map(Into::into).collect(),
    }))
}
