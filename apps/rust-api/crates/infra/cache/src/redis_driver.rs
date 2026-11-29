//! Redis driver (`CACHE_DRIVER=redis`): one string key per entry under a key prefix (config
//! `REDIS_KEY_PREFIX`), expiry by PX, `incr` as one Lua script so the first hit's window is kept;
//! `push_capped` is one script too, `list_many` one pipeline of `LRANGE`.
//!
//! One multiplexed connection ([`ConnectionManager`], reconnects on its own) carries every call.
//! A deadpool pool of multiplexed connections sent `UNWATCH` + `PING` on every checkout, which was
//! close to half of all Redis commands under the zone load test (mmo T2, `docs/performance.md`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use redis::AsyncCommands;
use redis::aio::ConnectionManager;

use crate::{Cache, CacheError, Result};

/// Adds 1 and sets the expiry only when the key has none (a fixed window).
const INCR_SCRIPT: &str = "local n = redis.call('INCR', KEYS[1])
if tonumber(ARGV[1]) > 0 and redis.call('PTTL', KEYS[1]) < 0 then
  redis.call('PEXPIRE', KEYS[1], ARGV[1])
end
return n";

/// Appends to a list, keeps its newest ARGV[2] values and sets its expiry (0 = none). A plain
/// value at the key is replaced.
const PUSH_CAPPED_SCRIPT: &str = "local t = redis.call('TYPE', KEYS[1]).ok
if t ~= 'list' and t ~= 'none' then
  redis.call('DEL', KEYS[1])
end
redis.call('RPUSH', KEYS[1], ARGV[1])
redis.call('LTRIM', KEYS[1], -tonumber(ARGV[2]), -1)
if tonumber(ARGV[3]) > 0 then
  redis.call('PEXPIRE', KEYS[1], ARGV[3])
else
  redis.call('PERSIST', KEYS[1])
end
return 0";

fn backend(e: impl std::fmt::Display) -> CacheError {
    CacheError::Backend(e.to_string())
}

/// Redis-backed [`Cache`].
pub struct RedisCache {
    conn: ConnectionManager,
    prefix: String,
    closed: AtomicBool,
}

impl RedisCache {
    /// Connects to `url` (`redis://` or `rediss://`) and pings it; every key is `prefix + key`.
    pub async fn connect(url: &str, prefix: &str) -> Result<Self> {
        let client = redis::Client::open(url).map_err(backend)?;
        let mut conn = ConnectionManager::new(client).await.map_err(backend)?;
        redis::cmd("PING")
            .query_async::<()>(&mut conn)
            .await
            .map_err(backend)?;
        Ok(Self {
            conn,
            prefix: prefix.to_owned(),
            closed: AtomicBool::new(false),
        })
    }

    /// A handle on the shared connection (a cheap clone).
    async fn conn(&self) -> Result<ConnectionManager> {
        if self.closed.load(Ordering::Acquire) {
            return Err(CacheError::Closed);
        }
        Ok(self.conn.clone())
    }

    fn key(&self, key: &str) -> String {
        format!("{}{key}", self.prefix)
    }
}

/// Whole milliseconds, a positive ttl rounded up to at least 1 (Redis stores milliseconds).
fn ttl_millis(ttl: Duration) -> u64 {
    if ttl.is_zero() {
        0
    } else {
        u64::try_from(ttl.as_millis()).unwrap_or(u64::MAX).max(1)
    }
}

#[async_trait]
impl Cache for RedisCache {
    async fn get(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let mut c = self.conn().await?;
        c.get(self.key(key)).await.map_err(backend)
    }

    async fn get_many(&self, keys: &[&str]) -> Result<Vec<Option<Vec<u8>>>> {
        let mut c = self.conn().await?;
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let ks: Vec<String> = keys.iter().map(|k| self.key(k)).collect();
        redis::cmd("MGET")
            .arg(ks)
            .query_async(&mut c)
            .await
            .map_err(backend)
    }

    /// The server's `run_id`: new at every start, and a replica has its own.
    async fn incarnation(&self) -> Result<String> {
        let mut c = self.conn().await?;
        let info: String = redis::cmd("INFO")
            .arg("server")
            .query_async(&mut c)
            .await
            .map_err(backend)?;
        info.lines()
            .find_map(|l| l.strip_prefix("run_id:"))
            .map(|id| id.trim().to_owned())
            .ok_or_else(|| backend("INFO server has no run_id"))
    }

    async fn set(&self, key: &str, value: &[u8], ttl: Duration) -> Result<()> {
        let mut c = self.conn().await?;
        let k = self.key(key);
        match ttl_millis(ttl) {
            0 => c.set::<_, _, ()>(k, value).await,
            ms => c.pset_ex::<_, _, ()>(k, value, ms).await,
        }
        .map_err(backend)
    }

    async fn delete(&self, keys: &[&str]) -> Result<()> {
        if keys.is_empty() {
            return Ok(());
        }
        let mut c = self.conn().await?;
        let ks: Vec<String> = keys.iter().map(|k| self.key(k)).collect();
        c.del::<_, ()>(ks).await.map_err(backend)
    }

    async fn touch(&self, key: &str, ttl: Duration) -> Result<bool> {
        let mut c = self.conn().await?;
        let mut cmd = redis::cmd("GETEX");
        cmd.arg(self.key(key));
        match ttl_millis(ttl) {
            0 => cmd.arg("PERSIST"),
            ms => cmd.arg("PX").arg(ms),
        };
        let value: Option<Vec<u8>> = cmd.query_async(&mut c).await.map_err(backend)?;
        Ok(value.is_some())
    }

    async fn take(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let mut c = self.conn().await?;
        redis::cmd("GETDEL")
            .arg(self.key(key))
            .query_async(&mut c)
            .await
            .map_err(backend)
    }

    async fn incr(&self, key: &str, ttl: Duration) -> Result<i64> {
        let mut c = self.conn().await?;
        redis::Script::new(INCR_SCRIPT)
            .key(self.key(key))
            .arg(ttl_millis(ttl))
            .invoke_async::<i64>(&mut c)
            .await
            .map_err(|e| {
                if e.to_string().contains("not an integer") {
                    CacheError::NotInteger
                } else {
                    backend(e)
                }
            })
    }

    async fn push_capped(&self, key: &str, value: &[u8], keep: usize, ttl: Duration) -> Result<()> {
        let mut c = self.conn().await?;
        redis::Script::new(PUSH_CAPPED_SCRIPT)
            .key(self.key(key))
            .arg(value)
            .arg(keep.max(1))
            .arg(ttl_millis(ttl))
            .invoke_async::<()>(&mut c)
            .await
            .map_err(backend)
    }

    async fn list_many(&self, keys: &[&str]) -> Result<Vec<Vec<Vec<u8>>>> {
        let mut c = self.conn().await?;
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut p = redis::pipe();
        for k in keys {
            p.cmd("LRANGE").arg(self.key(k)).arg(0).arg(-1);
        }
        p.query_async(&mut c).await.map_err(backend)
    }

    async fn close(&self) -> Result<()> {
        self.closed.store(true, Ordering::Release);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    /// `UNWATCH` calls the server has seen (`INFO commandstats`).
    async fn unwatch_calls(c: &mut ConnectionManager) -> u64 {
        let info: String = redis::cmd("INFO")
            .arg("commandstats")
            .query_async(c)
            .await
            .unwrap();
        info.lines()
            .find_map(|l| l.strip_prefix("cmdstat_unwatch:calls="))
            .and_then(|l| l.split(',').next())
            .and_then(|n| n.parse().ok())
            .unwrap_or(0)
    }

    /// A call is one command: no checkout round trip (`UNWATCH` + `PING`) in front of it, which
    /// the deadpool pool sent and which was close to half of Redis's load (mmo T2).
    #[tokio::test]
    async fn a_call_sends_no_checkout_commands() {
        let Ok(url) = std::env::var("REDIS_URL") else {
            eprintln!("skipped: REDIS_URL is not set");
            return;
        };
        let prefix = format!("rbtest:checkout:{}:", std::process::id());
        let cache = RedisCache::connect(&url, &prefix).await.unwrap();
        let mut probe = ConnectionManager::new(redis::Client::open(url).unwrap())
            .await
            .unwrap();
        let before = unwatch_calls(&mut probe).await;
        for i in 0..50 {
            let k = format!("k{i}");
            cache.set(&k, b"v", Duration::from_secs(5)).await.unwrap();
            assert_eq!(cache.get(&k).await.unwrap().as_deref(), Some(&b"v"[..]));
        }
        cache.delete(&["k0", "k1"]).await.unwrap();
        assert_eq!(unwatch_calls(&mut probe).await, before);
    }
}
