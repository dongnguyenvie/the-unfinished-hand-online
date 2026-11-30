//! Social bus ports (mmo.md §11, M11, P14) over `rb_infra_pubsub`, the shared cache and queue:
//! topics and payloads as `rb_mod_social` (P13) and `rb_mod_zones` publish them, the
//! `mmo:mute:<user_id>` key, the `chat.log` job and the chat history lists.

use std::sync::Arc;

use rb_game_host::{
    BusChat, ChatHistory, ChatLog, ChatLogLine, Mutes, PortError, SocialBus, SocialEvent,
    SocialSubscription, SocialTopic,
};
use rb_game_ticket::mmo::{
    CHAT_HISTORY_KEEP, CHAT_HISTORY_TTL_S, CHAT_LOG_JOB, ChatBusDto, ChatHistoryDto, GmTeleportDto,
    KICK_REPLACED, KICK_SEASON_ENDED, MailNoticeDto, TerritoryDto, WORLD_CHANNEL, faction_channel,
    gm_channel, guild_channel, kick_channel, mail_channel, mute_key, party_channel,
    whisper_channel, zone_chat_channel,
};
use rb_infra_cache::Cache;
use rb_infra_pubsub::{PubSub, Subscription};
use rb_infra_queue::{EnqueueOptions, Queue, QueueExt};
use rb_sim_netcode::{ChatChannel, KickReason};
use serde::{Deserialize, Serialize};

fn down(e: impl std::fmt::Display) -> PortError {
    PortError::Unavailable(e.to_string())
}

/// The pubsub topic of `t`.
pub fn topic_name(t: &SocialTopic) -> String {
    match t {
        SocialTopic::Party(id) => party_channel(id),
        SocialTopic::Guild(id) => guild_channel(id),
        SocialTopic::Whisper(id) => whisper_channel(id),
        SocialTopic::Kick(id) => kick_channel(id),
        SocialTopic::Mail(id) => mail_channel(id),
        SocialTopic::Gm(id) => gm_channel(id),
        SocialTopic::ZoneChat(key) => zone_chat_channel(key),
        SocialTopic::Faction(h) => faction_channel(*h),
        SocialTopic::World => WORLD_CHANNEL.to_owned(),
    }
}

const CHANNELS: [(ChatChannel, &str); 11] = [
    (ChatChannel::Say, "say"),
    (ChatChannel::Yell, "yell"),
    (ChatChannel::Zone, "zone"),
    (ChatChannel::Party, "party"),
    (ChatChannel::Raid, "raid"),
    (ChatChannel::Guild, "guild"),
    (ChatChannel::Faction, "faction"),
    (ChatChannel::Whisper, "whisper"),
    (ChatChannel::System, "system"),
    (ChatChannel::World, "world"),
    (ChatChannel::Offline, "offline"),
];

pub fn channel_name(c: ChatChannel) -> &'static str {
    CHANNELS
        .iter()
        .find(|(k, _)| *k == c)
        .map_or("system", |(_, n)| n)
}

fn channel_of(name: &str) -> Option<ChatChannel> {
    CHANNELS.iter().find(|(_, n)| *n == name).map(|(c, _)| *c)
}

/// The `chat_log.channel` number: the channel's place in [`ChatChannel`] (say 0 … world 9).
pub fn channel_code(c: ChatChannel) -> u8 {
    CHANNELS.iter().position(|(k, _)| *k == c).unwrap_or(0) as u8
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MemberRef {
    character_id: String,
}

/// `PartyChanged` / `GuildChanged` of `rb_mod_social_port`: the fields the node reads.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Changed {
    id: String,
    version: i64,
    members: Vec<MemberRef>,
    #[serde(default)]
    tag: Option<String>,
}

/// A party or guild invite notice (only its id matters here).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InviteNotice {
    #[allow(dead_code)]
    invite_id: String,
}

/// `KickNotice`: a ban, or the end of the character's season (P26, `season_ended`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KickNotice {
    #[allow(dead_code)]
    character_id: String,
    #[serde(default)]
    reason: String,
}

/// A debug kit command on the GM channel; `None` when the payload is not one. One that does not
/// decode (a mistyped field) is logged: the API checks only the op name and has answered 200.
#[cfg(feature = "debug-tools")]
fn debug_command(payload: &[u8]) -> Option<SocialEvent> {
    let value: serde_json::Value = serde_json::from_slice(payload).ok()?;
    value.get("debug")?;
    let decoded = serde_json::from_value::<rb_game_ticket::mmo::DebugCmdDto>(value);
    Some(match decoded {
        Ok(c) => SocialEvent::Debug(Box::new(c.debug)),
        Err(error) => {
            tracing::warn!(
                %error,
                payload = %String::from_utf8_lossy(payload),
                "debug op rejected: it does not decode"
            );
            SocialEvent::Other
        }
    })
}

/// Decodes one payload of `topic`.
pub fn decode(topic: &SocialTopic, payload: &[u8]) -> SocialEvent {
    match topic {
        SocialTopic::Kick(_) => {
            if payload == KICK_REPLACED {
                return SocialEvent::Kick {
                    reason: KickReason::Replaced,
                };
            }
            match serde_json::from_slice::<KickNotice>(payload) {
                // The season is over: not a sanction. Its characters wait out of the world for
                // the merge, which the next `/enter` reports (`SEASON_ENDED`).
                Ok(k) if k.reason == KICK_SEASON_ENDED => SocialEvent::Kick {
                    reason: KickReason::MatchEnded,
                },
                Ok(_) => SocialEvent::Kick {
                    reason: KickReason::Banned,
                },
                Err(_) => SocialEvent::Other,
            }
        }
        SocialTopic::Gm(_) => {
            #[cfg(feature = "debug-tools")]
            if crate::config::debug_tools_on()
                && let Some(event) = debug_command(payload)
            {
                return event;
            }
            serde_json::from_slice::<GmTeleportDto>(payload).map_or(SocialEvent::Other, |t| {
                SocialEvent::Teleport { x: t.x, z: t.z }
            })
        }
        SocialTopic::Mail(_) => serde_json::from_slice::<MailNoticeDto>(payload)
            .ok()
            .and_then(|m| m.mail)
            .map_or(SocialEvent::Other, |m| SocialEvent::Mail(Box::new(m))),
        _ => {
            if matches!(topic, SocialTopic::World)
                && let Ok(t) = serde_json::from_slice::<TerritoryDto>(payload)
            {
                return SocialEvent::Territory(t);
            }
            if let Ok(c) = serde_json::from_slice::<ChatBusDto>(payload) {
                return match channel_of(&c.channel) {
                    Some(channel) => SocialEvent::Chat(BusChat {
                        channel,
                        from_character: c.from_character,
                        from: c.from,
                        guild_tag: c.guild_tag,
                        text: c.text,
                        to: c.to,
                    }),
                    None => SocialEvent::Other,
                };
            }
            let Ok(ch) = serde_json::from_slice::<Changed>(payload) else {
                if serde_json::from_slice::<InviteNotice>(payload).is_ok() {
                    return SocialEvent::Invite;
                }
                // Anything newer.
                return SocialEvent::Other;
            };
            let members = ch.members.into_iter().map(|m| m.character_id).collect();
            let party = match topic {
                SocialTopic::Party(_) => true,
                SocialTopic::Guild(_) => false,
                // On a whisper channel: a guild has a tag, a party does not.
                _ => ch.tag.is_none(),
            };
            if party {
                SocialEvent::Party {
                    party_id: ch.id,
                    version: ch.version,
                    members,
                }
            } else {
                SocialEvent::Guild {
                    guild_id: ch.id,
                    version: ch.version,
                    tag: ch.tag.unwrap_or_default(),
                    members,
                }
            }
        }
    }
}

pub fn encode(c: &BusChat) -> Vec<u8> {
    serde_json::to_vec(&bus_dto(c)).unwrap_or_default()
}

fn bus_dto(c: &BusChat) -> ChatBusDto {
    ChatBusDto {
        channel: channel_name(c.channel).to_owned(),
        from_character: c.from_character.clone(),
        from: c.from.clone(),
        guild_tag: c.guild_tag.clone(),
        text: c.text.clone(),
        to: c.to.clone(),
    }
}

/// The history scope of a topic (`rb_game_ticket::mmo::chat_history_key`); `None` for the
/// topics whose lines are not kept.
pub fn history_scope(t: &SocialTopic) -> Option<String> {
    match t {
        SocialTopic::World => Some("world".to_owned()),
        SocialTopic::ZoneChat(key) => Some(format!("zone:{key}")),
        SocialTopic::Party(id) => Some(format!("party:{id}")),
        SocialTopic::Guild(id) => Some(format!("guild:{id}")),
        _ => None,
    }
}

/// The chat history (issue 114): one capped list per scope in the shared cache.
pub struct CacheChatHistory(pub Arc<dyn Cache>);

#[async_trait::async_trait]
impl ChatHistory for CacheChatHistory {
    async fn keep(
        &self,
        topic: &SocialTopic,
        line: &BusChat,
        from_user: &str,
        unix_ms: u64,
    ) -> Result<(), PortError> {
        let Some(scope) = history_scope(topic) else {
            return Ok(());
        };
        let dto = ChatHistoryDto {
            line: bus_dto(line),
            from_user: from_user.to_owned(),
            unix_ms,
        };
        let json = serde_json::to_vec(&dto).map_err(|e| PortError::BadData(e.to_string()))?;
        self.0
            .push_capped(
                &rb_game_ticket::mmo::chat_history_key(&scope),
                &json,
                CHAT_HISTORY_KEEP,
                std::time::Duration::from_secs(CHAT_HISTORY_TTL_S),
            )
            .await
            .map_err(down)
    }
}

/// [`SocialBus`] over any [`PubSub`] driver (Redis in production, memory in tests).
pub struct PubSubSocial(pub Arc<dyn PubSub>);

struct Sub {
    topic: SocialTopic,
    sub: Subscription,
}

#[async_trait::async_trait]
impl SocialSubscription for Sub {
    async fn recv(&mut self) -> Option<SocialEvent> {
        let m = self.sub.recv().await?;
        Some(decode(&self.topic, &m.payload))
    }
}

#[async_trait::async_trait]
impl SocialBus for PubSubSocial {
    async fn subscribe(
        &self,
        topic: &SocialTopic,
    ) -> Result<Box<dyn SocialSubscription>, PortError> {
        let sub = self.0.subscribe(&topic_name(topic)).await.map_err(down)?;
        Ok(Box::new(Sub {
            topic: topic.clone(),
            sub,
        }))
    }

    async fn publish(&self, topic: &SocialTopic, chat: &BusChat) -> Result<(), PortError> {
        self.0
            .publish(&topic_name(topic), &encode(chat))
            .await
            .map_err(down)
    }
}

/// `mmo:mute:<user_id>` in the shared cache.
pub struct CacheMutes(pub Arc<dyn Cache>);

#[async_trait::async_trait]
impl Mutes for CacheMutes {
    async fn muted(&self, user_id: &str) -> Result<bool, PortError> {
        Ok(self
            .0
            .get(&mute_key(user_id))
            .await
            .map_err(down)?
            .is_some())
    }
}

/// `ChatLogEntry` / `ChatLogBatch` of `rb_mod_social_port`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LogEntry<'a> {
    channel: u8,
    scope: &'a str,
    from_character: &'a str,
    text: &'a str,
    at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize)]
struct LogBatch<'a> {
    entries: Vec<LogEntry<'a>>,
}

/// The `chat.log` job on the shared queue (run by `rb_mod_social` in `bins/worker`).
pub struct QueueChatLog(pub Arc<dyn Queue>);

pub fn log_batch(lines: &[ChatLogLine]) -> serde_json::Value {
    let batch = LogBatch {
        entries: lines
            .iter()
            .map(|l| LogEntry {
                channel: channel_code(l.channel),
                scope: &l.scope,
                from_character: &l.from_character,
                text: &l.text,
                at: chrono::DateTime::from_timestamp_millis(l.unix_ms as i64).unwrap_or_default(),
            })
            .collect(),
    };
    serde_json::to_value(&batch).unwrap_or_default()
}

#[async_trait::async_trait]
impl ChatLog for QueueChatLog {
    async fn append(&self, lines: &[ChatLogLine]) -> Result<(), PortError> {
        self.0
            .enqueue_json(CHAT_LOG_JOB, &log_batch(lines), EnqueueOptions::new())
            .await
            .map(|_| ())
            .map_err(down)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[cfg(feature = "debug-tools")]
    #[test]
    fn a_mistyped_debug_op_is_no_event_and_a_whole_one_is() {
        use rb_game_ticket::mmo::DebugOpDto;

        let fraction = br#"{"debug":{"op":"teleport","x":494.5,"z":0}}"#;
        assert_eq!(debug_command(fraction), Some(SocialEvent::Other));
        let whole = br#"{"debug":{"op":"teleport","x":495,"z":0}}"#;
        assert_eq!(
            debug_command(whole),
            Some(SocialEvent::Debug(Box::new(DebugOpDto::Teleport {
                x: 495,
                z: 0
            })))
        );
        // A GM teleport is not a debug command: it falls through to its own decoder.
        assert_eq!(debug_command(br#"{"x":1,"z":2}"#), None);
    }

    #[test]
    fn decodes_what_the_api_publishes() {
        // `PartyChanged` as `rb_mod_social` writes it (P13).
        let party = br#"{"id":"p1","version":3,"kind":0,"lootRule":1,"leader":"c1",
            "members":[{"characterId":"c1","slot":0},{"characterId":"c2","slot":1}]}"#;
        assert_eq!(
            decode(&SocialTopic::Party("p1".into()), party),
            SocialEvent::Party {
                party_id: "p1".into(),
                version: 3,
                members: vec!["c1".into(), "c2".into()],
            }
        );
        // The same on a joiner's whisper channel.
        assert!(matches!(
            decode(&SocialTopic::Whisper("c2".into()), party),
            SocialEvent::Party { .. }
        ));
        let guild = br#"{"id":"g1","version":2,"name":"Inkwell","tag":"INK","faction":1,
            "leader":"c1","members":[{"characterId":"c1","rank":0}]}"#;
        assert_eq!(
            decode(&SocialTopic::Whisper("c1".into()), guild),
            SocialEvent::Guild {
                guild_id: "g1".into(),
                version: 2,
                tag: "INK".into(),
                members: vec!["c1".into()],
            }
        );
        let invite = br#"{"inviteId":"i","partyId":"p","inviterId":"c","inviterName":"W"}"#;
        assert_eq!(
            decode(&SocialTopic::Whisper("c2".into()), invite),
            SocialEvent::Invite
        );
        // A friend request or acceptance (`FriendNotice`, §11.8) reads as an invite too.
        let friend = br#"{"inviteId":"r","fromId":"c","fromName":"W","kind":"request"}"#;
        assert_eq!(
            decode(&SocialTopic::Whisper("c2".into()), friend),
            SocialEvent::Invite
        );
        // A notice the node does not know.
        assert_eq!(
            decode(&SocialTopic::Whisper("c2".into()), br#"{"newThing":1}"#),
            SocialEvent::Other
        );
        // `/enter` (replaced) and a ban (`KickNotice`).
        assert_eq!(
            decode(&SocialTopic::Kick("c".into()), b"replaced"),
            SocialEvent::Kick {
                reason: KickReason::Replaced
            }
        );
        assert_eq!(
            decode(
                &SocialTopic::Kick("c".into()),
                br#"{"characterId":"c","reason":"spam"}"#
            ),
            SocialEvent::Kick {
                reason: KickReason::Banned
            }
        );
        assert_eq!(
            decode(
                &SocialTopic::Kick("c".into()),
                br#"{"characterId":"c","reason":"season_ended"}"#
            ),
            SocialEvent::Kick {
                reason: KickReason::MatchEnded
            }
        );
    }

    #[test]
    fn chat_round_trips() {
        let c = BusChat {
            channel: ChatChannel::Whisper,
            from_character: "a".into(),
            from: "Wren".into(),
            guild_tag: "INK".into(),
            text: "psst".into(),
            to: Some("b".into()),
        };
        assert_eq!(
            decode(&SocialTopic::Whisper("b".into()), &encode(&c)),
            SocialEvent::Chat(c)
        );
        // A GM teleport as `rb_mod_characters` publishes it (P31).
        assert_eq!(topic_name(&SocialTopic::Gm("c".into())), "mmo:gm:c");
        assert_eq!(
            decode(&SocialTopic::Gm("c".into()), br#"{"x":12,"z":-3}"#),
            SocialEvent::Teleport { x: 12, z: -3 }
        );
        assert_eq!(topic_name(&SocialTopic::World), "mmo:world");
        assert_eq!(topic_name(&SocialTopic::Mail("c".into())), "mmo:mail:c");
    }

    #[tokio::test]
    async fn history_keeps_the_newest_public_lines() {
        let cache: Arc<dyn Cache> = Arc::new(rb_infra_cache::memory::MemoryCache::new(100));
        let h = CacheChatHistory(cache.clone());
        let line = |text: &str| BusChat {
            channel: ChatChannel::Zone,
            from_character: "c".into(),
            from: "Wren".into(),
            guild_tag: String::new(),
            text: text.into(),
            to: None,
        };
        let zone = SocialTopic::ZoneChat("ow:0:0".into());
        for n in 0..(CHAT_HISTORY_KEEP + 3) {
            h.keep(&zone, &line(&n.to_string()), "u", n as u64)
                .await
                .unwrap();
        }
        h.keep(&SocialTopic::Whisper("x".into()), &line("psst"), "u", 1)
            .await
            .unwrap();
        let lists = cache
            .list_many(&["mmo:chat:hist:zone:ow:0:0", "mmo:chat:hist:whisper:x"])
            .await
            .unwrap();
        assert_eq!(lists[0].len(), CHAT_HISTORY_KEEP);
        assert!(lists[1].is_empty(), "whispers are never kept");
        let first: ChatHistoryDto = serde_json::from_slice(&lists[0][0]).unwrap();
        assert_eq!(first.line.text, "3");
        assert_eq!(first.line.channel, "zone");
        assert_eq!(first.unix_ms, 3);
        assert_eq!(
            serde_json::to_value(&first).unwrap(),
            serde_json::json!({"channel": "zone", "fromCharacter": "c", "from": "Wren",
                "guildTag": "", "text": "3", "fromUser": "u", "unixMs": 3})
        );
    }

    #[test]
    fn the_log_batch_has_the_archive_shape() {
        let v = log_batch(&[ChatLogLine {
            channel: ChatChannel::Party,
            scope: "p1".into(),
            from_character: "c1".into(),
            text: "hi".into(),
            unix_ms: 0,
        }]);
        assert_eq!(
            v,
            serde_json::json!({"entries": [{"channel": 3, "scope": "p1", "fromCharacter": "c1",
                "text": "hi", "at": "1970-01-01T00:00:00Z"}]})
        );
    }
}
