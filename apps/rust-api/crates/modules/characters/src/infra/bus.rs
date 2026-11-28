//! `mmo:mail:<character_id>` on `rb_infra_pubsub` (§13.7, P21).

use std::sync::Arc;

use async_trait::async_trait;
use rb_game_ticket::mmo::{GmTeleportDto, MailNoticeDto, gm_channel, kick_channel, mail_channel};
use rb_infra_pubsub::PubSub;
use rb_kernel_core::AppError;
use rb_mod_social_port::KickNotice;
use uuid::Uuid;

use crate::app::{GmBus, MailBus};

pub struct PubSubMailBus(pub Arc<dyn PubSub>);

#[async_trait]
impl MailBus for PubSubMailBus {
    async fn mail(&self, character: Uuid, notice: &MailNoticeDto) -> Result<(), AppError> {
        let bytes = serde_json::to_vec(notice)
            .map_err(|e| AppError::internal(format!("mail notice: {e}")))?;
        self.0
            .publish(&mail_channel(&character.hyphenated().to_string()), &bytes)
            .await
            .map_err(|e| AppError::internal(format!("mail notice: {e}")))
    }
}

/// `mmo:gm:<id>` (teleport) and `mmo:kick:<id>` (kick) on the shared pubsub (P31).
pub struct PubSubGmBus(pub Arc<dyn PubSub>);

impl PubSubGmBus {
    async fn send(&self, channel: &str, msg: &impl serde::Serialize) -> Result<(), AppError> {
        let bytes =
            serde_json::to_vec(msg).map_err(|e| AppError::internal(format!("gm command: {e}")))?;
        self.0
            .publish(channel, &bytes)
            .await
            .map_err(|e| AppError::internal(format!("gm command: {e}")))
    }
}

#[async_trait]
impl GmBus for PubSubGmBus {
    async fn teleport(&self, character: Uuid, to: &GmTeleportDto) -> Result<(), AppError> {
        self.send(&gm_channel(&character.hyphenated().to_string()), to)
            .await
    }

    async fn kick(&self, character: Uuid, notice: &KickNotice) -> Result<(), AppError> {
        self.send(&kick_channel(&character.hyphenated().to_string()), notice)
            .await
    }
}
