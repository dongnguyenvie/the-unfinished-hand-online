//! `transferZone`: `POST /v1/mmo/transfer` (mmo.md §7.2).

use std::sync::Arc;

use axum::extract::State;
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Deserialize;
use utoipa::ToSchema;

use super::enter_zone::ZoneTicketBody;
use crate::app::{TransferRequest, UseCases};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransferZoneBody {
    // The one-time token of the game server's zone transfer message (32 lowercase hex chars).
    token: String,
    // The region of a new instance; `local` when absent.
    #[serde(default)]
    region: Option<String>,
}

#[utoipa::path(
    post,
    path = "/mmo/transfer",
    operation_id = "transferZone",
    tag = "zones",
    summary = "A ticket into the zone a character just travelled to (gate, door, waystone, drain)",
    description = "The token is read once. On any refusal the client enters through `/mmo/enter`.",
    security(("memberBearer" = [])),
    request_body = TransferZoneBody,
    responses((status = 200, description = "OK", body = ZoneTicketBody))
)]
pub(super) async fn transfer_zone(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<TransferZoneBody>,
) -> HttpResult<Json<ZoneTicketBody>> {
    let req = TransferRequest {
        token: body.token,
        region: body.region,
    };
    let e = cases.transfer(&member.user_id, &req).await?;
    Ok(Json(e.into()))
}
