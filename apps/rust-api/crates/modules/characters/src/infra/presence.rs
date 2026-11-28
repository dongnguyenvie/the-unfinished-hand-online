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
}
