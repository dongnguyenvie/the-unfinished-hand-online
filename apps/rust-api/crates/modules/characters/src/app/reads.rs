//! The member's reads: list, one character, name availability.

use rb_kernel_core::AppError;

use super::{CharacterRow, UseCases, WornPiece, uuid_of};
use crate::domain::{CharactersError, name_key, normalize_name};

impl UseCases {
    /// `GET /v1/mmo/characters`: the live characters of the account, oldest first.
    pub async fn list(&self, user_id: &str) -> Result<Vec<CharacterRow>, AppError> {
        let user = uuid_of(user_id)?;
        Ok(self.store.list(self.db.conn(), user).await?)
    }

    /// `GET /v1/mmo/characters` as the select screen draws it: [`Self::list`] and the drawn
    /// worn items of those characters.
    pub async fn list_with_worn(
        &self,
        user_id: &str,
    ) -> Result<(Vec<CharacterRow>, Vec<WornPiece>), AppError> {
        let user = uuid_of(user_id)?;
        let rows = self.store.list(self.db.conn(), user).await?;
        let worn = if rows.is_empty() {
            Vec::new()
        } else {
            self.store.worn(self.db.conn(), user).await?
        };
        Ok((rows, worn))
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

    /// Lookup for `rb_mod_social` via `rb_app` adapter.
    pub async fn get_owned_row(
        &self,
        conn: rb_kernel_db::Conn<'_>,
        id: uuid::Uuid,
        user: uuid::Uuid,
    ) -> Result<Option<CharacterRow>, AppError> {
        Ok(self.store.get(conn, id, user).await?)
    }

    pub async fn get_row_by_id(
        &self,
        conn: rb_kernel_db::Conn<'_>,
        id: uuid::Uuid,
    ) -> Result<Option<CharacterRow>, AppError> {
        Ok(self.store.get_by_id(conn, id).await?)
    }

    /// The live characters of `ids`, in no order (one query).
    pub async fn get_rows_by_ids(
        &self,
        conn: rb_kernel_db::Conn<'_>,
        ids: &[uuid::Uuid],
    ) -> Result<Vec<CharacterRow>, AppError> {
        Ok(self.store.get_by_ids(conn, ids).await?)
    }

    pub async fn get_row_by_name(
        &self,
        conn: rb_kernel_db::Conn<'_>,
        name: &str,
    ) -> Result<Option<CharacterRow>, AppError> {
        Ok(self.store.get_by_name_key(conn, &name_key(name)).await?)
    }

    pub async fn list_user_rows(
        &self,
        conn: rb_kernel_db::Conn<'_>,
        user: uuid::Uuid,
    ) -> Result<Vec<CharacterRow>, AppError> {
        Ok(self.store.list(conn, user).await?)
    }

    pub async fn is_character_online(&self, id: uuid::Uuid) -> Result<bool, AppError> {
        self.presence.online(id).await
    }

    /// [`Self::is_character_online`] of each of `ids`, in their order.
    pub async fn are_characters_online(&self, ids: &[uuid::Uuid]) -> Result<Vec<bool>, AppError> {
        self.presence.online_many(ids).await
    }

    pub async fn open_mail_count(
        &self,
        conn: rb_kernel_db::Conn<'_>,
        id: uuid::Uuid,
    ) -> Result<i64, AppError> {
        Ok(self.store.count_open_mail(conn, id).await?)
    }

    pub async fn set_character_faction(
        &self,
        tx: &mut rb_kernel_db::Tx<'_>,
        id: uuid::Uuid,
        faction: Option<i16>,
    ) -> Result<(), AppError> {
        Ok(self.store.set_faction(tx, id, faction).await?)
    }

    pub async fn deduct_character_gold(
        &self,
        tx: &mut rb_kernel_db::Tx<'_>,
        id: uuid::Uuid,
        amount: i64,
    ) -> Result<bool, AppError> {
        Ok(self.store.deduct_gold(tx, id, amount).await?)
    }
}
