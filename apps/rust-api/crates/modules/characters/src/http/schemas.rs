//! Shapes shared by several operations.

use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::CharacterRow;

// A character's look: content keys of the `looks` table.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CharacterLookBody {
    tunic: String,
    hair: String,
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
            },
            realm: r.realm,
            level: r.state.level,
            xp: r.state.xp,
            gold: r.state.gold,
            world_tier: r.state.world_tier,
            zone_key: r.state.zone_key,
            played_seconds: r.state.played_s,
            created_at: r.created_at,
        }
    }
}
