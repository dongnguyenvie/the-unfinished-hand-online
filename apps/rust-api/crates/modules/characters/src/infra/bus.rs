//! `mmo:mail:<character_id>` on `rb_infra_pubsub` (§13.7, P21).

use std::sync::Arc;

use async_trait::async_trait;
use rb_game_ticket::mmo::{MailNoticeDto, mail_channel};
use rb_infra_pubsub::PubSub;
use rb_kernel_core::AppError;
use uuid::Uuid;

use crate::app::MailBus;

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
