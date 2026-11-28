//! The member's reads: list, one character, name availability.

use rb_kernel_core::AppError;

use super::{CharacterRow, UseCases, uuid_of};
use crate::domain::{CharactersError, name_key, normalize_name};

impl UseCases {
    /// `GET /v1/mmo/characters`: the live characters of the account, oldest first.
    pub async fn list(&self, user_id: &str) -> Result<Vec<CharacterRow>, AppError> {
        let user = uuid_of(user_id)?;
        Ok(self.store.list(self.db.conn(), user).await?)
    }

    /// `GET /v1/mmo/characters/{id}`.
    pub async fn get(&self, user_id: &str, id: &str) -> Result<CharacterRow, AppError> {
        let (user, id) = (uuid_of(user_id)?, uuid_of(id)?);
        self.store
            .get(self.db.conn(), id, user)
            .await?
            .ok_or_else(|| CharactersError::NotFound.into())
    }

    /// `GET /v1/mmo/character-names/{name}`: the stored form of the name and whether it is
    /// free. An invalid name is refused like at creation.
    pub async fn name_available(&self, name: &str) -> Result<(String, bool), AppError> {
        let name = normalize_name(name).map_err(CharactersError::BadName)?;
        let free = self
            .store
            .name_free(self.db.conn(), &name_key(&name))
            .await?;
        Ok((name, free))
    }
}
