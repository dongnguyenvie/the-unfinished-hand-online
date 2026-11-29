//! The kept public chat lines a character sees when it comes in (§11.1, issue 114): World
//! (login lines), its zone, its party and its guild, the newest [`rb_mod_social_port::CHAT_HISTORY_KEEP`] of each.
//! Lines of a sender under a mute or ban in force are left out; the client hides the names it
//! blocks. Whispers and Say are never kept.

use std::collections::HashSet;

use rb_kernel_core::AppError;
use rb_mod_social_port::{
    ChatHistoryLine, WORLD_HISTORY_SCOPE, guild_history_scope, party_history_scope,
    zone_history_scope,
};
use uuid::Uuid;

use super::{UseCases, uuid_of};
use crate::domain::SocialError;

/// The longest zone key a history read takes.
const HISTORY_ZONE_KEY_MAX: usize = 64;

/// One line as the client gets it, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryLine {
    pub channel: String,
    pub from_character: String,
    pub from: String,
    pub guild_tag: String,
    pub text: String,
    pub unix_ms: u64,
}

fn valid_zone_key(k: &str) -> bool {
    !k.is_empty()
        && k.len() <= HISTORY_ZONE_KEY_MAX
        && k.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b':')
        })
}

impl UseCases {
    /// `GET /v1/mmo/characters/{id}/chat-history`, for the character's owner only.
    pub async fn chat_history(
        &self,
        user_id: &str,
        character_id: &str,
        zone_key: Option<&str>,
    ) -> Result<Vec<HistoryLine>, AppError> {
        let user = uuid_of(user_id, "user")?;
        let id = uuid_of(character_id, "no such character")?;
        if self
            .chars
            .find_owned(self.db.conn(), id, user)
            .await?
            .is_none()
        {
            return Err(SocialError::NotFound("no such character").into());
        }
        let Some(history) = self.history.as_ref() else {
            return Ok(Vec::new());
        };
        let mut scopes = vec![WORLD_HISTORY_SCOPE.to_owned()];
        if let Some(k) = zone_key.filter(|k| valid_zone_key(k)) {
            scopes.push(zone_history_scope(k));
        }
        if let Some(p) = self.store.character_party(self.db.conn(), id).await? {
            scopes.push(party_history_scope(&p.hyphenated().to_string()));
        }
        if let Some(g) = self.store.character_guild(self.db.conn(), id).await? {
            scopes.push(guild_history_scope(&g.hyphenated().to_string()));
        }
        let lines: Vec<ChatHistoryLine> =
            history.read(&scopes).await?.into_iter().flatten().collect();

        let senders: Vec<Uuid> = lines
            .iter()
            .filter_map(|l| Uuid::parse_str(&l.from_user).ok())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let held: HashSet<String> = self
            .store
            .sanctioned_users(self.db.conn(), &senders, self.clock.now())
            .await?
            .into_iter()
            .map(|u| u.hyphenated().to_string())
            .collect();
        Ok(merge(lines, &held))
    }
}

/// The lines of every scope by time (stable, so a scope keeps its order), without those of a
/// held sender, at most [`rb_mod_social_port::CHAT_HISTORY_KEEP`] per scope already.
fn merge(mut lines: Vec<ChatHistoryLine>, held: &HashSet<String>) -> Vec<HistoryLine> {
    lines.retain(|l| l.from_user.is_empty() || !held.contains(&l.from_user.to_ascii_lowercase()));
    lines.sort_by_key(|l| l.unix_ms);
    lines
        .into_iter()
        .map(|l| HistoryLine {
            channel: l.channel,
            from_character: l.from_character,
            from: l.from,
            guild_tag: l.guild_tag,
            text: l.text,
            unix_ms: l.unix_ms,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(from_user: &str, ms: u64, text: &str) -> ChatHistoryLine {
        ChatHistoryLine {
            channel: "zone".into(),
            from_character: String::new(),
            from: "a".into(),
            guild_tag: String::new(),
            text: text.into(),
            from_user: from_user.into(),
            unix_ms: ms,
        }
    }

    #[test]
    fn merges_by_time_and_drops_held_senders() {
        let held: HashSet<String> = ["u2".to_owned()].into();
        let out = merge(
            vec![
                line("u1", 30, "c"),
                line("u2", 10, "x"),
                line("u1", 20, "b"),
                line("", 5, "a"),
            ],
            &held,
        );
        let texts: Vec<&str> = out.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(texts, ["a", "b", "c"]);
    }

    #[test]
    fn zone_keys_are_checked() {
        assert!(valid_zone_key("hearthmere"));
        assert!(valid_zone_key("ow:0:0"));
        assert!(!valid_zone_key(""));
        assert!(!valid_zone_key("a b"));
        assert!(!valid_zone_key("a*"));
        assert!(!valid_zone_key(&"a".repeat(65)));
    }
}
