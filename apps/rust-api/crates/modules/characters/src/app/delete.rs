//! `DELETE /v1/mmo/characters/{id}`: a soft delete; the name is free again. Refused while a node
//! holds the character (§16.2). Its rows stay until the account purge.

use rb_infra_events::PublisherExt;
use rb_kernel_core::AppError;
use rb_mod_characters_port::{CharacterRef, DELETED};

use super::{UseCases, uuid_of};
use crate::domain::CharactersError;

impl UseCases {
    pub async fn delete(&self, user_id: &str, id: &str) -> Result<(), AppError> {
        let (user, id) = (uuid_of(user_id)?, uuid_of(id)?);
        let mut tx = self.db.begin().await?;
        let Some(row) = self.store.lock(&mut tx, id, user).await? else {
            return Err(CharactersError::NotFound.into());
        };
        if self.presence.online(id).await? {
            return Err(CharactersError::Online.into());
        }
        if !self
            .store
            .soft_delete(&mut tx, id, user, self.clock.now())
            .await?
        {
            return Err(CharactersError::NotFound.into());
        }
        self.events
            .publish_json(
                &mut tx,
                DELETED,
                &CharacterRef {
                    character_id: id.hyphenated().to_string(),
                    user_id: user.hyphenated().to_string(),
                    realm: row.realm,
                },
            )
            .await
            .map_err(AppError::internal)?;
        tx.commit().await?;
        tracing::info!(character_id = %id, "character_deleted");
        Ok(())
    }
}
