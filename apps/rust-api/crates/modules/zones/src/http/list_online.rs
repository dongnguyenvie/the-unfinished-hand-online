//! `listOnline`: `GET /v1/mmo/characters/{id}/online` (mmo.md §11.6).

use std::sync::Arc;

use axum::extract::{Path, State};
use rb_kernel_http::{HttpResult, Json, MemberAuth};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::{OnlinePlayer, UseCases};

// One other hero in the world.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OnlinePlayerBody {
    character_id: String,
    name: String,
    // `warden`, `tamer`, ...
    class: String,
    level: u16,
    // `ow:<zx>:<zz>`, `dg:<site>:<n>`, ...
    zone_key: String,
    // In the caller's zone instance.
    same_zone: bool,
    // Where they were a few seconds ago, in metres; only in the caller's zone instance.
    #[serde(skip_serializing_if = "Option::is_none")]
    x: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    z: Option<f32>,
    // In the caller's party.
    party: bool,
    // In the caller's guild.
    guild: bool,
    // Their guild's tag; empty without a guild.
    guild_tag: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OnlineBody {
    // The caller's zone.
    zone_key: String,
    // Same zone instance first, then the same zone, then by name; at most 200.
    players: Vec<OnlinePlayerBody>,
}

impl From<OnlinePlayer> for OnlinePlayerBody {
    fn from(p: OnlinePlayer) -> Self {
        Self {
            character_id: p.character_id,
            name: p.name,
            class: p.class,
            level: p.level,
            zone_key: p.zone_key,
            same_zone: p.same_zone,
            x: p.pos.map(|(x, _)| x),
            z: p.pos.map(|(_, z)| z),
            party: p.party,
            guild: p.guild,
            guild_tag: p.guild_tag,
        }
    }
}

#[utoipa::path(
    get,
    path = "/mmo/characters/{id}/online",
    operation_id = "listOnline",
    tag = "zones",
    summary = "Heroes online in the realm of a character that is in the world",
    description = "Read from the game nodes' rosters, a few seconds old. 404 when the character is \
                   not the member's or not in the world.",
    security(("memberBearer" = [])),
    params(("id" = String, Path, description = "The character id")),
    responses((status = 200, description = "OK", body = OnlineBody))
)]
pub(super) async fn list_online(
    State(cases): State<Arc<UseCases>>,
    MemberAuth(member): MemberAuth,
    Path(id): Path<String>,
) -> HttpResult<Json<OnlineBody>> {
    let list = cases.online(&member.user_id, &id).await?;
    Ok(Json(OnlineBody {
        zone_key: list.zone_key,
        players: list.players.into_iter().map(Into::into).collect(),
    }))
}
