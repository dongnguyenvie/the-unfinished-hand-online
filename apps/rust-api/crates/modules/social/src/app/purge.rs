//! Event listeners: `characters.deleted` (drop from party/guild) and `users.purged` (§3).

use rb_kernel_core::AppError;

use super::{UseCases, uuid_of};

impl UseCases {
    pub async fn on_character_deleted(&self, character_id: &str) -> Result<(), AppError> {
        let char_id = uuid_of(character_id, "character")?;
        let mut tx = self.db.begin().await?;
        let party_changed =
            if let Some(pid) = self.store.character_party(tx.conn(), char_id).await? {
                self.remove_party_member_tx(&mut tx, pid, char_id).await?
            } else {
                None
            };
        let guild_changed =
            if let Some(gid) = self.store.character_guild(tx.conn(), char_id).await? {
                self.remove_guild_member_tx(&mut tx, gid, char_id).await?
            } else {
                None
            };
        self.store.purge_character_social(&mut tx, char_id).await?;
        tx.commit().await?;

        if let Some(msg) = party_changed {
            self.publish_or_warn(
                "party_changed",
                &msg.id,
                None,
                self.bus.publish_party(&msg).await,
            );
        }
        if let Some(msg) = guild_changed {
            self.publish_or_warn(
                "guild_changed",
                &msg.id,
                None,
                self.bus.publish_guild(&msg).await,
            );
        }
        Ok(())
    }

    pub async fn purge_member(&self, user_id: &str) -> Result<u64, AppError> {
        let user = uuid_of(user_id, "user")?;
        let mut tx = self.db.begin().await?;
        let removed = self.store.purge_user_social(&mut tx, user).await?;
        tx.commit().await?;
        let _ = self.mutes.clear_mute(user_id).await;
        tracing::info!(user_id, removed, "social_purged");
        Ok(removed)
    }
}
