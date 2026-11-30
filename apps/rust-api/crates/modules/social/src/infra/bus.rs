//! Social bus backed by `rb_infra_pubsub::PubSub`.

use std::sync::Arc;

use async_trait::async_trait;
use rb_infra_pubsub::PubSub;
use rb_kernel_core::AppError;
use rb_mod_social_port::{
    FriendNotice, GuildChanged, GuildInviteNotice, KickNotice, PartyChanged, PartyInviteNotice,
    guild_topic, kick_topic, party_topic, whisper_topic,
};
use serde::Serialize;

use crate::app::SocialBus;

pub struct PubSubBus(pub Arc<dyn PubSub>);

impl PubSubBus {
    async fn publish_json<T: Serialize>(&self, topic: &str, msg: &T) -> Result<(), AppError> {
        let bytes = serde_json::to_vec(msg)
            .map_err(|e| AppError::internal(format!("social bus serialize: {e}")))?;
        self.0
            .publish(topic, &bytes)
            .await
            .map_err(|e| AppError::internal(format!("social bus publish: {e}")))
    }
}

#[async_trait]
impl SocialBus for PubSubBus {
    /// The party channel, and each member's whisper channel: a node learns of a party its
    /// character just joined before it subscribes to the party (P14; at most 20 members).
    async fn publish_party(&self, msg: &PartyChanged) -> Result<(), AppError> {
        self.publish_json(&party_topic(&msg.id), msg).await?;
        for m in &msg.members {
            self.publish_json(&whisper_topic(&m.character_id), msg)
                .await?;
        }
        Ok(())
    }

    async fn publish_guild_to(&self, target_id: &str, msg: &GuildChanged) -> Result<(), AppError> {
        self.publish_json(&whisper_topic(target_id), msg).await
    }

    async fn publish_guild(&self, msg: &GuildChanged) -> Result<(), AppError> {
        self.publish_json(&guild_topic(&msg.id), msg).await
    }

    async fn publish_party_invite(
        &self,
        target_id: &str,
        msg: &PartyInviteNotice,
    ) -> Result<(), AppError> {
        self.publish_json(&whisper_topic(target_id), msg).await
    }

    async fn publish_guild_invite(
        &self,
        target_id: &str,
        msg: &GuildInviteNotice,
    ) -> Result<(), AppError> {
        self.publish_json(&whisper_topic(target_id), msg).await
    }

    async fn publish_kick(&self, character_id: &str, msg: &KickNotice) -> Result<(), AppError> {
        self.publish_json(&kick_topic(character_id), msg).await
    }

    async fn publish_friend(&self, target_id: &str, msg: &FriendNotice) -> Result<(), AppError> {
        self.publish_json(&whisper_topic(target_id), msg).await
    }
}
