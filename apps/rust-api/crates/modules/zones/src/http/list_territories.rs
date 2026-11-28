//! `listTerritories`: `GET /v1/mmo/territories` (mmo.md §15.7).

use std::sync::Arc;

use axum::extract::{Query, State};
use rb_kernel_http::{HttpResult, Json};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::app::UseCases;
use crate::domain::HOUSE_KEYS;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct TerritoriesQuery {
    // The realm; the eternal realm 0 when absent.
    #[serde(default)]
    realm: u16,
}

// Who holds one territory.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TerritoryBody {
    // `ow:<zx>:<zz>`.
    zone_key: String,
    // `sepia`, `graphite` or `chalk`; absent while unheld.
    #[serde(skip_serializing_if = "Option::is_none")]
    owner: Option<String>,
    // The summed score of the war that decided it, in sepia, graphite, chalk order.
    score: Vec<u64>,
    // That war's start, in minutes since the Unix epoch.
    war: u32,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TerritoriesBody {
    // Territories a war has decided; one not listed is unheld.
    territories: Vec<TerritoryBody>,
}

#[utoipa::path(
    get,
    path = "/mmo/territories",
    operation_id = "listTerritories",
    tag = "zones",
    summary = "Who holds each territory",
    params(TerritoriesQuery),
    responses((status = 200, description = "OK", body = TerritoriesBody))
)]
pub(super) async fn list_territories(
    State(cases): State<Arc<UseCases>>,
    Query(q): Query<TerritoriesQuery>,
) -> HttpResult<Json<TerritoriesBody>> {
    let rows = cases.territories(q.realm).await?;
    Ok(Json(TerritoriesBody {
        territories: rows
            .into_iter()
            .map(|t| TerritoryBody {
                zone_key: t.zone_key,
                owner: t
                    .owner
                    .and_then(|h| HOUSE_KEYS.get(usize::from(h)))
                    .map(|k| (*k).to_owned()),
                score: t.score.to_vec(),
                war: t.war,
            })
            .collect(),
    }))
}
