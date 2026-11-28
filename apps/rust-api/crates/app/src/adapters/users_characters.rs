//! `rb_mod_users` consumes the characters module's part of the data export (`characters.json`,
//! docs/specs/mmo.md §3).

use async_trait::async_trait;
use rb_kernel_core::AppError;
use rb_kernel_platform::Deps;
use rb_mod_characters::CharactersProvider;
use rb_mod_users::GameDataExport;
use serde_json::Value;

/// The characters provider as the users module's [`GameDataExport`].
pub struct UsersCharacters {
    provider: CharactersProvider,
}

impl UsersCharacters {
    /// The provider alone: the characters module itself is built once, by `modules::characters`.
    pub fn new(deps: &Deps) -> Self {
        Self {
            provider: CharactersProvider::new(deps),
        }
    }
}

#[async_trait]
impl GameDataExport for UsersCharacters {
    async fn files(&self, user_id: &str) -> Result<Vec<(String, Value)>, AppError> {
        let doc = self.provider.cases.export_member(user_id).await?;
        Ok(vec![("characters.json".to_owned(), doc)])
    }
}
