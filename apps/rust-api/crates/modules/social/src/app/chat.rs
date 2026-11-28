//! Chat archive batch writer (`chat.log`) and 14-day retention prune (§11.1).

use chrono::Duration;
use rb_kernel_core::AppError;
use rb_mod_social_port::ChatLogBatch;

use super::UseCases;
use crate::domain::CHAT_RETENTION_DAYS;

impl UseCases {
    pub async fn archive_chat_batch(&self, batch: &ChatLogBatch) -> Result<u64, AppError> {
        if batch.entries.is_empty() {
            return Ok(0);
        }
        let mut tx = self.db.begin().await?;
        let inserted = self
            .store
            .insert_chat_batch(&mut tx, &batch.entries)
            .await?;
        tx.commit().await?;
        Ok(inserted)
    }

    pub async fn prune_chat_log(&self) -> Result<u64, AppError> {
        let cutoff = self.clock.now() - Duration::days(CHAT_RETENTION_DAYS);
        let mut tx = self.db.begin().await?;
        let removed = self.store.prune_chat_log(&mut tx, cutoff).await?;
        tx.commit().await?;
        tracing::info!(removed, "social_chat_log_pruned");
        Ok(removed)
    }
}
