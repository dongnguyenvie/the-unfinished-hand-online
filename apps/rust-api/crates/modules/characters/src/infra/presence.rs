//! `mmo:online:<character_id>` in the shared cache, written by the node (§4.5).

use std::sync::Arc;

use async_trait::async_trait;
use rb_game_ticket::mmo::online_key;
use rb_infra_cache::Cache;
use rb_kernel_core::AppError;
use uuid::Uuid;

use crate::app::Presence;

pub struct CachePresence(pub Arc<dyn Cache>);

#[async_trait]
impl Presence for CachePresence {
    async fn online(&self, character: Uuid) -> Result<bool, AppError> {
        let key = online_key(&character.hyphenated().to_string());
        Ok(self
            .0
            .get(&key)
            .await
            .map_err(AppError::internal)?
            .is_some())
    }

    /// One `MGET` for the lot.
    async fn online_many(&self, characters: &[Uuid]) -> Result<Vec<bool>, AppError> {
        if characters.is_empty() {
            return Ok(Vec::new());
        }
        let keys: Vec<String> = characters
            .iter()
            .map(|c| online_key(&c.hyphenated().to_string()))
            .collect();
        let refs: Vec<&str> = keys.iter().map(String::as_str).collect();
        Ok(self
            .0
            .get_many(&refs)
            .await
            .map_err(AppError::internal)?
            .into_iter()
            .map(|v| v.is_some())
            .collect())
    }
}
