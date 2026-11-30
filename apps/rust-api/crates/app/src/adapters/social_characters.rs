//! `rb_mod_social` consumes character lookups (one by one, or a friend list's in one read), faction updates, and offline gold deductions
//! from `rb_mod_characters`.

use async_trait::async_trait;
use rb_kernel_core::AppError;
use rb_kernel_db::{Conn, Tx};
use rb_kernel_platform::Deps;
use rb_mod_characters::{CharactersProvider, app::CharacterRow};
use rb_mod_social::app::{CharacterCard, CharacterDirectory, CharacterSummary};
use uuid::Uuid;

pub struct SocialCharacters {
    provider: CharactersProvider,
}

impl SocialCharacters {
    pub fn new(deps: &Deps) -> Self {
        Self {
            provider: CharactersProvider::new(deps),
        }
    }
}

fn to_summary(r: CharacterRow) -> CharacterSummary {
    CharacterSummary {
        id: r.id,
        user_id: r.user_id,
        name: r.name,
        level: r.state.level as i16,
        gold: r.state.gold as i64,
        realm: r.realm as i16,
        faction: r.state.faction.map(i16::from),
    }
}

#[async_trait]
impl CharacterDirectory for SocialCharacters {
    async fn find_owned(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<CharacterSummary>, AppError> {
        Ok(self
            .provider
            .cases
            .get_owned_row(conn, character_id, user_id)
            .await?
            .map(to_summary))
    }

    async fn find_by_id(
        &self,
        conn: Conn<'_>,
        character_id: Uuid,
    ) -> Result<Option<CharacterSummary>, AppError> {
        Ok(self
            .provider
            .cases
            .get_row_by_id(conn, character_id)
            .await?
            .map(to_summary))
    }

    async fn find_by_name(
        &self,
        conn: Conn<'_>,
        name: &str,
    ) -> Result<Option<CharacterSummary>, AppError> {
        Ok(self
            .provider
            .cases
            .get_row_by_name(conn, name)
            .await?
            .map(to_summary))
    }

    async fn list_user_character_ids(
        &self,
        conn: Conn<'_>,
        user_id: Uuid,
    ) -> Result<Vec<Uuid>, AppError> {
        Ok(self
            .provider
            .cases
            .list_user_rows(conn, user_id)
            .await?
            .into_iter()
            .map(|r| r.id)
            .collect())
    }

    async fn is_online(&self, character_id: Uuid) -> Result<bool, AppError> {
        self.provider.cases.is_character_online(character_id).await
    }

    async fn cards(&self, conn: Conn<'_>, ids: &[Uuid]) -> Result<Vec<CharacterCard>, AppError> {
        Ok(self
            .provider
            .cases
            .get_rows_by_ids(conn, ids)
            .await?
            .into_iter()
            .map(|r| CharacterCard {
                id: r.id,
                name: r.name,
                level: r.state.level as i16,
                class: r.class,
                zone_key: r.state.zone_key,
            })
            .collect())
    }

    async fn online_many(&self, ids: &[Uuid]) -> Result<Vec<bool>, AppError> {
        self.provider.cases.are_characters_online(ids).await
    }

    async fn unclaimed_mail(&self, conn: Conn<'_>, character_id: Uuid) -> Result<i64, AppError> {
        self.provider
            .cases
            .open_mail_count(conn, character_id)
            .await
    }

    async fn set_faction(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        faction: Option<i16>,
    ) -> Result<(), AppError> {
        self.provider
            .cases
            .set_character_faction(tx, character_id, faction)
            .await
    }

    async fn deduct_gold_offline(
        &self,
        tx: &mut Tx<'_>,
        character_id: Uuid,
        amount: i64,
    ) -> Result<bool, AppError> {
        self.provider
            .cases
            .deduct_character_gold(tx, character_id, amount)
            .await
    }
}
