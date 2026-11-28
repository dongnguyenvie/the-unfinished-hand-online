//! The `users.purged` listener (§3): deletes the account's characters and everything they own.
//! Idempotent: a second delivery finds nothing.

use rb_kernel_core::AppError;

use super::{Purged, UseCases, uuid_of};

impl UseCases {
    pub async fn purge_member(&self, user_id: &str) -> Result<Purged, AppError> {
        let user = uuid_of(user_id)?;
        let mut tx = self.db.begin().await?;
        let out = self.store.purge_user(&mut tx, user).await?;
        tx.commit().await?;
        tracing::info!(
            user_id,
            characters = out.characters,
            items = out.items,
            "characters_purged"
        );
        Ok(out)
    }
}
