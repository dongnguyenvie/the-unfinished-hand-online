//! Shapes shared by several operations.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use rb_game_ticket::mmo::ItemDto;

use crate::app::{CharacterRow, WornPiece};

// A character's look: content keys of the `looks` table.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CharacterLookBody {
    tunic: String,
    hair: String,
    // Empty for the default face and hair style, and for no cloak of its own.
    face: String,
    hair_style: String,
    cloak: String,
}

// A character as its owner sees it on the select screen.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CharacterBody {
    id: String,
    name: String,
    // A `classes` key (`warden`, …).
    class: String,
    look: CharacterLookBody,
    // 0 eternal, n season n.
    realm: u16,
    level: u16,
    xp: u64,
    gold: u64,
    // The world tier it plays in (1–4).
    world_tier: u8,
    // `ow:<zx>:<zz>` or a dungeon key.
    zone_key: String,
    played_seconds: u64,
    created_at: DateTime<Utc>,
    // The drawn worn items, only in `listCharacters` (the select screen dresses the hero in them).
    #[serde(skip_serializing_if = "Option::is_none")]
    worn: Option<Vec<WornBody>>,
}

// A worn item the select screen draws: weapons and armour, not jewels or the mount.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WornBody {
    // The equip slot index: helm 0 … boots 4, mainhand 8, offhand 9.
    slot: u16,
    // An `item_bases` key.
    base: String,
    // A `uniques` key.
    #[serde(skip_serializing_if = "Option::is_none")]
    unique: Option<String>,
    // 0 common … 4 unique.
    rarity: u8,
    ilvl: u16,
    // +0..+10.
    upgrade: u8,
}

impl CharacterBody {
    /// The body with the character's worn items out of `worn` (all of the account's).
    pub fn with_worn(r: CharacterRow, worn: &[WornPiece]) -> Self {
        let id = r.id;
        let mut body = Self::from(r);
        body.worn = Some(
            worn.iter()
                .filter(|w| w.character == id)
                .map(|w| WornBody {
                    slot: w.slot,
                    base: w.base.clone(),
                    unique: w.unique.clone(),
                    rarity: w.rarity,
                    ilvl: w.ilvl,
                    upgrade: w.upgrade,
                })
                .collect(),
        );
        body
    }
}

impl From<CharacterRow> for CharacterBody {
    fn from(r: CharacterRow) -> Self {
        Self {
            id: r.id.hyphenated().to_string(),
            name: r.name,
            class: r.class,
            look: CharacterLookBody {
                tunic: r.look.tunic,
                hair: r.look.hair,
                face: r.look.face,
                hair_style: r.look.hair_style,
                cloak: r.look.cloak,
            },
            realm: r.realm,
            level: r.state.level,
            xp: r.state.xp,
            gold: r.state.gold,
            world_tier: r.state.world_tier,
            zone_key: r.state.zone_key,
            played_seconds: r.state.played_s,
            created_at: r.created_at,
            worn: None,
        }
    }
}

// An item as the market and the mailbox show it. `uid` is a decimal string (it may pass 2^53).
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemBody {
    uid: String,
    // An `item_bases` key.
    base: String,
    // 0 common … 4 unique.
    rarity: u8,
    ilvl: u16,
    // 0 normal, 1 sacred, 2 ancestral.
    quality: u8,
    affixes: Vec<ItemAffixBody>,
    #[schema(required = true)]
    aspect: Option<String>,
    #[schema(required = true)]
    unique_id: Option<String>,
    #[schema(required = true)]
    set_id: Option<String>,
    #[schema(required = true)]
    class: Option<String>,
    // A `gems` key per socket, null for an empty one.
    sockets: Vec<Option<String>>,
    upgrade: u8,
    durability: u16,
    durability_max: u16,
    // A unique's power roll (0–65535), null for the default middle roll.
    #[schema(required = true)]
    power_roll: Option<u16>,
}

// One rolled affix: an `affixes` key and its roll (0–65535).
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemAffixBody {
    id: String,
    roll: u16,
    greater: bool,
}

impl From<&ItemDto> for ItemBody {
    fn from(i: &ItemDto) -> Self {
        Self {
            uid: i.uid.to_string(),
            base: i.base.clone(),
            rarity: i.rarity,
            ilvl: i.ilvl,
            quality: i.quality,
            affixes: i
                .affixes
                .iter()
                .map(|a| ItemAffixBody {
                    id: a.id.clone(),
                    roll: a.roll,
                    greater: a.greater,
                })
                .collect(),
            aspect: i.aspect.as_ref().map(|a| a.id.clone()),
            unique_id: i.unique_id.clone(),
            set_id: i.set_id.clone(),
            class: i.class.clone(),
            sockets: i.sockets.clone(),
            upgrade: i.upgrade,
            durability: i.durability,
            durability_max: i.durability_max,
            power_roll: i.power_roll,
        }
    }
}

// ---- Staff operations (P31) -----------------------------------------------------------------

/// The admin and the client of a staff request, for the permission check and the audit log.
pub(super) fn staff(
    admin: &rb_kernel_http::AdminPrincipal,
    ctx: rb_kernel_http::RequestContext,
) -> crate::app::Staff {
    crate::app::Staff {
        admin_id: admin.admin_id.clone(),
        ip: ctx.client.ip,
        user_agent: ctx.client.user_agent,
        request_id: ctx.request_id,
    }
}

/// The wanderers service's routes (issue 116): `X-Wanderers-Key` must be `WANDERERS_KEY`, else
/// the route answers 404 as if it were not there.
pub(super) fn wanderers_key(
    headers: &axum::http::HeaderMap,
    cases: &crate::app::UseCases,
) -> Result<(), rb_kernel_http::HttpError> {
    let key = headers
        .get(rb_kernel_http::SERVICE_KEY_HEADER)
        .and_then(|v| v.to_str().ok());
    if rb_kernel_http::service_key_matches(key, cases.wanderers_key()) {
        Ok(())
    } else {
        Err(rb_kernel_http::HttpError(
            rb_kernel_core::AppError::not_found("not found"),
        ))
    }
}
