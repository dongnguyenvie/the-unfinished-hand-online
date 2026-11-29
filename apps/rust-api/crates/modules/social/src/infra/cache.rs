//! Mute cache (`mmo:mute:<user_id>`) and the kept chat lines (`mmo:chat:hist:<scope>`), backed
//! by `rb_infra_cache::Cache`.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use rb_infra_cache::Cache;
use rb_kernel_core::AppError;
use rb_mod_social_port::{ChatHistoryLine, chat_history_key, mute_cache_key};

use crate::app::{ChatHistoryReader, MuteCache};

pub struct CacheMute(pub Arc<dyn Cache>);

#[async_trait]
impl MuteCache for CacheMute {
    async fn set_mute(&self, user_id: &str, ttl: Duration) -> Result<(), AppError> {
        self.0
            .set(&mute_cache_key(user_id), b"1", ttl)
            .await
            .map_err(|e| AppError::internal(format!("cache mute set: {e}")))
    }

    async fn clear_mute(&self, user_id: &str) -> Result<(), AppError> {
        let key = mute_cache_key(user_id);
        self.0
            .delete(&[key.as_str()])
            .await
            .map_err(|e| AppError::internal(format!("cache mute del: {e}")))
    }
}

pub struct CacheChatHistory(pub Arc<dyn Cache>);

#[async_trait]
impl ChatHistoryReader for CacheChatHistory {
    async fn read(&self, scopes: &[String]) -> Result<Vec<Vec<ChatHistoryLine>>, AppError> {
        let keys: Vec<String> = scopes.iter().map(|s| chat_history_key(s)).collect();
        let refs: Vec<&str> = keys.iter().map(String::as_str).collect();
        let lists = self
            .0
            .list_many(&refs)
            .await
            .map_err(|e| AppError::internal(format!("cache chat history: {e}")))?;
        Ok(lists
            .into_iter()
            .map(|l| {
                l.iter()
                    .filter_map(|raw| serde_json::from_slice(raw).ok())
                    .collect()
            })
            .collect())
    }
}
