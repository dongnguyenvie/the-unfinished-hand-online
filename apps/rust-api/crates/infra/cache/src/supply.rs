//! A supply of values in a cache, each handed out at most once: one side [`fill`](Supply::fill)s
//! the gaps with values it has never put before, any number of takers [`take`](Supply::take)
//! them. A taken value is gone (`GETDEL`), and a lost, evicted or overwritten one is only
//! wasted. The one danger is a store that went back in time and offers a taken value again, so
//! every key carries [`Cache::incarnation`]: after a restart, a restore or a failover the supply
//! is empty until it is filled again.
//!
//! [`Supply`] is a pool of slots any taker may take from; [`IdSupply`] holds one value for each
//! id, so nobody else's demand can use it up.

use std::time::Duration;

use crate::{Cache, Result};

/// `slots` keys `<name>:<incarnation>:<slot>`, each living `ttl` (zero = until taken).
#[derive(Debug, Clone, Copy)]
pub struct Supply {
    name: &'static str,
    slots: usize,
    ttl: Duration,
}

/// The keys [`Supply::gaps`] or [`IdSupply::gap`] found empty, under the incarnation of that
/// moment.
#[derive(Debug)]
pub struct Gaps(Vec<String>);

impl Gaps {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Supply {
    pub const fn new(name: &'static str, slots: usize, ttl: Duration) -> Self {
        Self { name, slots, ttl }
    }

    fn keys(&self, incarnation: &str) -> Vec<String> {
        (0..self.slots)
            .map(|slot| format!("{}:{incarnation}:{slot}", self.name))
            .collect()
    }

    /// Every key with whether it holds a value.
    async fn look(&self, cache: &dyn Cache, incarnation: &str) -> Result<Vec<(String, bool)>> {
        let keys = self.keys(incarnation);
        let refs: Vec<&str> = keys.iter().map(String::as_str).collect();
        let values = cache.get_many(&refs).await?;
        Ok(keys
            .into_iter()
            .zip(values.into_iter().map(|v| v.is_some()))
            .collect())
    }

    /// The slots to fill.
    pub async fn gaps(&self, cache: &dyn Cache) -> Result<Gaps> {
        let incarnation = cache.incarnation().await?;
        let empty = self.look(cache, &incarnation).await?;
        Ok(Gaps(
            empty
                .into_iter()
                .filter_map(|(key, full)| (!full).then_some(key))
                .collect(),
        ))
    }

    /// Puts one value in each gap, as far as both go. No value may ever be given to `fill`
    /// twice. Two fillers of the same gap waste one value.
    pub async fn fill(&self, cache: &dyn Cache, gaps: Gaps, values: &[Vec<u8>]) -> Result<()> {
        fill(cache, gaps, values, self.ttl).await
    }

    /// A value nobody else gets, or `None` when there is none to give.
    pub async fn take(&self, cache: &dyn Cache) -> Result<Option<Vec<u8>>> {
        let incarnation = cache.incarnation().await?;
        for (key, full) in self.look(cache, &incarnation).await? {
            if !full {
                continue;
            }
            if let Some(value) = take_in(cache, &incarnation, &key).await? {
                return Ok(value);
            }
        }
        Ok(None)
    }
}

/// One key `<name>:<incarnation>:<id>` per id, living `ttl` (zero = until taken).
#[derive(Debug, Clone, Copy)]
pub struct IdSupply {
    name: &'static str,
    ttl: Duration,
}

impl IdSupply {
    pub const fn new(name: &'static str, ttl: Duration) -> Self {
        Self { name, ttl }
    }

    fn key(&self, incarnation: &str, id: &str) -> String {
        format!("{}:{incarnation}:{id}", self.name)
    }

    /// The gap to fill for `id`: none when it holds a value, whose life then starts again, so
    /// it lasts `ttl` from this call.
    pub async fn gap(&self, cache: &dyn Cache, id: &str) -> Result<Gaps> {
        let key = self.key(&cache.incarnation().await?, id);
        Ok(Gaps(if cache.touch(&key, self.ttl).await? {
            Vec::new()
        } else {
            vec![key]
        }))
    }

    /// [`Supply::fill`], with the same rule: no value may ever be given to `fill` twice.
    pub async fn fill(&self, cache: &dyn Cache, gap: Gaps, value: &[u8]) -> Result<()> {
        fill(cache, gap, &[value.to_vec()], self.ttl).await
    }

    /// The value of `id`, which nobody else gets, or `None` when it holds none.
    pub async fn take(&self, cache: &dyn Cache, id: &str) -> Result<Option<Vec<u8>>> {
        let incarnation = cache.incarnation().await?;
        let key = self.key(&incarnation, id);
        Ok(take_in(cache, &incarnation, &key).await?.flatten())
    }
}

async fn fill(cache: &dyn Cache, gaps: Gaps, values: &[Vec<u8>], ttl: Duration) -> Result<()> {
    for (key, value) in gaps.0.iter().zip(values) {
        cache.set(key, value, ttl).await?;
    }
    Ok(())
}

/// Takes `key` of the life `incarnation`. The outer `None`: there was nothing under the key.
/// The inner one: the store may have gone back in time, so what it gave is dropped.
async fn take_in(
    cache: &dyn Cache,
    incarnation: &str,
    key: &str,
) -> Result<Option<Option<Vec<u8>>>> {
    let Some(value) = cache.take(key).await? else {
        return Ok(None);
    };
    // A store that restarted since the id was read may have just given back a value that was
    // taken before: the id is checked again, after the take.
    let now = cache.incarnation().await?;
    Ok(Some((now == incarnation).then_some(value)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use std::sync::Mutex;

    use async_trait::async_trait;

    use super::*;
    use crate::memory::MemoryCache;

    /// A store that can go back in time: it keeps its keys across a "restart", which is the
    /// worst a restart that lost the last deletes could do.
    struct Restartable {
        inner: MemoryCache,
        /// The id now, and how many calls of `incarnation` still answer it before a restart.
        life: Mutex<(u32, Option<u32>)>,
    }

    impl Restartable {
        fn new() -> Self {
            Self {
                inner: MemoryCache::new(1_000),
                life: Mutex::new((1, None)),
            }
        }

        fn restart(&self) {
            self.life.lock().unwrap().0 += 1;
        }

        /// Restarts right after the next call of `incarnation` has answered.
        fn restart_after_next_id(&self) {
            self.life.lock().unwrap().1 = Some(1);
        }
    }

    #[async_trait]
    impl Cache for Restartable {
        async fn get(&self, key: &str) -> Result<Option<Vec<u8>>> {
            self.inner.get(key).await
        }
        async fn get_many(&self, keys: &[&str]) -> Result<Vec<Option<Vec<u8>>>> {
            self.inner.get_many(keys).await
        }
        async fn incarnation(&self) -> Result<String> {
            let mut life = self.life.lock().unwrap();
            let id = life.0.to_string();
            match life.1 {
                Some(1) => *life = (life.0 + 1, None),
                Some(n) => life.1 = Some(n - 1),
                None => {}
            }
            Ok(id)
        }
        async fn set(&self, key: &str, value: &[u8], ttl: Duration) -> Result<()> {
            self.inner.set(key, value, ttl).await
        }
        async fn delete(&self, keys: &[&str]) -> Result<()> {
            self.inner.delete(keys).await
        }
        async fn touch(&self, key: &str, ttl: Duration) -> Result<bool> {
            self.inner.touch(key, ttl).await
        }
        async fn take(&self, key: &str) -> Result<Option<Vec<u8>>> {
            self.inner.take(key).await
        }
        async fn incr(&self, key: &str, ttl: Duration) -> Result<i64> {
            self.inner.incr(key, ttl).await
        }
        async fn close(&self) -> Result<()> {
            self.inner.close().await
        }
    }

    const SUPPLY: Supply = Supply::new("t:supply", 4, Duration::from_secs(60));

    async fn fill(cache: &dyn Cache, values: &[&str]) {
        let gaps = SUPPLY.gaps(cache).await.unwrap();
        let values: Vec<Vec<u8>> = values.iter().map(|v| v.as_bytes().to_vec()).collect();
        SUPPLY.fill(cache, gaps, &values).await.unwrap();
    }

    #[tokio::test]
    async fn a_restarted_store_offers_nothing_from_before() {
        let cache = Restartable::new();
        fill(&cache, &["a", "b", "c", "d"]).await;
        assert!(SUPPLY.gaps(&cache).await.unwrap().is_empty());
        cache.restart();
        assert_eq!(SUPPLY.take(&cache).await.unwrap(), None);
        assert_eq!(SUPPLY.gaps(&cache).await.unwrap().len(), 4);
        fill(&cache, &["e"]).await;
        assert_eq!(SUPPLY.take(&cache).await.unwrap(), Some(b"e".to_vec()));
    }

    #[tokio::test]
    async fn a_value_taken_across_a_restart_is_dropped() {
        let cache = Restartable::new();
        fill(&cache, &["a"]).await;
        cache.restart_after_next_id();
        assert_eq!(SUPPLY.take(&cache).await.unwrap(), None);
    }

    const BY_ID: IdSupply = IdSupply::new("t:by-id", Duration::from_secs(60));

    async fn fill_id(cache: &dyn Cache, id: &str, value: &str) {
        let gap = BY_ID.gap(cache, id).await.unwrap();
        BY_ID.fill(cache, gap, value.as_bytes()).await.unwrap();
    }

    #[tokio::test]
    async fn a_restarted_store_offers_no_id_its_old_value() {
        let cache = Restartable::new();
        fill_id(&cache, "a", "1").await;
        cache.restart();
        assert_eq!(BY_ID.take(&cache, "a").await.unwrap(), None);
        assert_eq!(BY_ID.gap(&cache, "a").await.unwrap().len(), 1);
        fill_id(&cache, "a", "2").await;
        cache.restart_after_next_id();
        assert_eq!(BY_ID.take(&cache, "a").await.unwrap(), None);
    }
}
