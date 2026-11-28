//! Item uids for the API (§8.6): one block of `incr mmo:uidblock` per process at a time, its
//! counter in memory. A restart takes a new block; the rest of the old one is never used.

use std::sync::Arc;

use async_trait::async_trait;
use rb_game_ticket::mmo::{UID_BLOCK_KEY, UID_BLOCK_MAX, UID_COUNTER_MAX, item_uid};
use rb_infra_cache::Cache;
use rb_kernel_core::AppError;
use tokio::sync::Mutex;

use crate::app::UidSource;

pub struct CacheUids {
    cache: Arc<dyn Cache>,
    /// `(block, next counter)`; `None` before the first take.
    state: Mutex<Option<(u64, u64)>>,
}

impl CacheUids {
    pub fn new(cache: Arc<dyn Cache>) -> Self {
        Self {
            cache,
            state: Mutex::new(None),
        }
    }

    async fn new_block(&self) -> Result<u64, AppError> {
        let b = self
            .cache
            .incr(UID_BLOCK_KEY, std::time::Duration::ZERO)
            .await
            .map_err(AppError::internal)?;
        let b = u64::try_from(b).map_err(AppError::internal)?;
        if b == 0 || b > UID_BLOCK_MAX {
            return Err(AppError::internal("mmo:uidblock is out of blocks"));
        }
        Ok(b)
    }
}

#[async_trait]
impl UidSource for CacheUids {
    async fn take(&self, n: usize) -> Result<Vec<u64>, AppError> {
        let mut state = self.state.lock().await;
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            let (block, next) = match *state {
                Some((b, c)) if c <= UID_COUNTER_MAX => (b, c),
                _ => (self.new_block().await?, 1),
            };
            let uid = item_uid(block, next).ok_or_else(|| AppError::internal("uid range"))?;
            out.push(uid);
            *state = Some((block, next + 1));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use rb_infra_cache::memory::MemoryCache;

    #[tokio::test]
    async fn blocks_and_counters() {
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(100));
        let a = CacheUids::new(cache.clone());
        let b = CacheUids::new(cache);
        let x = a.take(2).await.unwrap();
        let y = b.take(1).await.unwrap();
        assert_eq!(x, vec![(1 << 40) | 1, (1 << 40) | 2]);
        assert_eq!(y, vec![(2 << 40) | 1]);
        assert_eq!(a.take(1).await.unwrap(), vec![(1 << 40) | 3]);
    }
}
