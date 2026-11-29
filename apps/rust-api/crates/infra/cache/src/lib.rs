//! `rb_infra_cache`: a key-value cache with expiry.
//!
//! Values are copied in and out, a zero ttl means no expiry. Drivers sit behind cargo features:
//! `memory` (moka, default) and `redis` (one multiplexed `ConnectionManager`, one Lua script for `incr`).
//! Capped lists ([`Cache::push_capped`]) hold short histories such as the last chat lines.
//! [`supply`] hands out values at most once, even from a store that lost its last writes.

use std::time::Duration;

use async_trait::async_trait;

#[cfg(feature = "contract")]
pub mod contract;
#[cfg(feature = "memory")]
pub mod memory;
#[cfg(feature = "redis")]
pub mod redis_driver;
pub mod supply;

/// Cache failure.
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// `incr` on a key whose value is not an integer.
    #[error("cache: value is not an integer")]
    NotInteger,
    /// A call after `close`.
    #[error("cache: closed")]
    Closed,
    /// The backend failed (connection, protocol).
    #[error("cache: backend: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, CacheError>;

/// Stores bytes by key.
// async_trait on a `Result`-returning trait trips this lint (false positive).
#[allow(clippy::double_must_use)]
#[async_trait]
pub trait Cache: Send + Sync {
    /// The value, or `None` when the key is missing or expired.
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>>;
    /// [`Cache::get`] of every key, in order, in one round trip.
    async fn get_many(&self, keys: &[&str]) -> Result<Vec<Option<Vec<u8>>>>;
    /// An id of this life of the store. It changes whenever the store may have gone back in time
    /// (a restart, a restore, a failover), so a deleted key may be there again.
    async fn incarnation(&self) -> Result<String>;
    /// Stores `value`; a zero `ttl` keeps it until deleted.
    async fn set(&self, key: &str, value: &[u8], ttl: Duration) -> Result<()>;
    /// Removes the keys; missing keys are ignored.
    async fn delete(&self, keys: &[&str]) -> Result<()>;
    /// Starts the life of an existing key again, at `ttl` (zero = until deleted), in one step
    /// (`GETEX`). `false` when there is no such key: it never brings one back.
    async fn touch(&self, key: &str, ttl: Duration) -> Result<bool>;
    /// The value and its removal in one step (`GETDEL`): of two concurrent callers, one gets it.
    async fn take(&self, key: &str) -> Result<Option<Vec<u8>>>;
    /// Adds 1 to the integer at `key` and returns the new value. A missing key starts at 0 and
    /// gets `ttl` (zero = none); an existing key keeps its expiry (a fixed window).
    async fn incr(&self, key: &str, ttl: Duration) -> Result<i64>;
    /// Appends `value` to the list at `key`, keeps only its newest `keep` values and starts its
    /// life again at `ttl` (zero = none), in one step (`RPUSH`, `LTRIM`, `PEXPIRE`). A plain value
    /// at `key` is replaced by the list.
    /// Both drivers have it; a test double without lists fails here.
    async fn push_capped(
        &self,
        _key: &str,
        _value: &[u8],
        _keep: usize,
        _ttl: Duration,
    ) -> Result<()> {
        Err(CacheError::Backend("push_capped: no lists here".into()))
    }
    /// The lists of [`Cache::push_capped`] at every key, oldest value first, in one round trip;
    /// a missing key is an empty list.
    async fn list_many(&self, _keys: &[&str]) -> Result<Vec<Vec<Vec<u8>>>> {
        Err(CacheError::Backend("list_many: no lists here".into()))
    }
    /// Releases the cache; later calls fail with [`CacheError::Closed`].
    async fn close(&self) -> Result<()>;
}
