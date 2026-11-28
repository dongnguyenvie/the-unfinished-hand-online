//! `rb_mod_characters_port`: what other modules may use of the characters module: event topics
//! and their payloads. A consumer never depends on `rb_mod_characters`; it declares the trait it
//! needs in its own crate and `rb_app` adapts the characters provider to it
//! (`adapters/<consumer>_characters.rs`). The DTOs a game node reads and writes live in
//! `rb_game_ticket::mmo` (mmo.md M12).

use serde::{Deserialize, Serialize};

/// Topic `characters.created`: a member made a character.
pub const CREATED: &str = "characters.created";

/// Topic `characters.deleted`: a member deleted a character (soft delete; the name is free
/// again). Social drops the character from its party and guild (P13).
pub const DELETED: &str = "characters.deleted";

/// The payload of `characters.created` and `characters.deleted`: ids, not entities. Delivery is
/// at least once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterRef {
    pub character_id: String,
    pub user_id: String,
    pub realm: u16,
}
