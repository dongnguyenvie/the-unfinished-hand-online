//! `enterZone`: `POST /v1/mmo/enter` (mmo.md §4.3).

use std::sync::Arc;

use axum::extract::State;
use chrono::{DateTime, Utc};
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::app::{EnterRequest, Entered, UseCases};

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnterZoneBody {
    character_id: String,
    // The region of a new instance; `local` when absent.
    #[serde(default)]
    region: Option<String>,
    // The instance whose game server just refused the character as full: skipped for 10 s.
    #[serde(default)]
    skip_instance: Option<String>,
}

// The zone a ticket enters.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoneBody {
    // `ow:<zx>:<zz>`, `dg:<zx>:<zz>:<site>:<theme>` or `rd:…` (mmo.md §5.1).
    key: String,
    // 1.. per zone, realm and tier.
    channel: u16,
    name: String,
}

// A join ticket for a zone instance.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoneTicketBody {
    instance_id: String,
    // The game server's WebSocket URL.
    server_url: String,
    // Base64url; sent in the netcode Hello (ticket v2).
    ticket: String,
    ticket_expires_at: DateTime<Utc>,
    zone: ZoneBody,
    // The character's lease epoch for this entry.
    epoch: u64,
}

impl From<Entered> for ZoneTicketBody {
    fn from(e: Entered) -> Self {
        Self {
            instance_id: e.instance_id.hyphenated().to_string(),
            server_url: e.server_url,
            ticket: e.ticket,
            ticket_expires_at: e.expires_at,
            zone: ZoneBody {
                key: e.zone_key,
                channel: e.channel,
                name: e.zone_name,
            },
            epoch: e.epoch,
        }
    }
}

#[utoipa::path(
    post,
    path = "/mmo/enter",
    operation_id = "enterZone",
    tag = "zones",
    summary = "A ticket into the zone of one of the member's characters",
    security(("memberBearer" = [])),
    request_body = EnterZoneBody,
    responses((status = 200, description = "OK", body = ZoneTicketBody))
)]
pub(super) async fn enter_zone(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Json(body): Json<EnterZoneBody>,
) -> HttpResult<Json<ZoneTicketBody>> {
    let req = EnterRequest {
        character_id: body.character_id,
        region: body.region,
        skip_instance: body.skip_instance,
    };
    let e = cases.enter(&member.user_id, &req).await?;
    Ok(Json(e.into()))
}
