//! Item uid blocks (mmo.md §8.6). Every block is reserved in Postgres (`item_uid_blocks`)
//! before anything can use it, so no loss of the cache makes one come back. The API keeps one
//! block per process for its own items, its counter in memory (a restart takes a new block; the
//! rest of the old one is never used), and leaves the game nodes their rooms' blocks: one under
//! the instance of every zone ticket, and a pool of spares.

use std::ops::RangeInclusive;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use rb_game_ticket::mmo::{
    UID_BLOCK_KEY, UID_BLOCK_MAX, UID_BLOCK_TTL_S, UID_COUNTER_MAX, UID_POOL_KEY, UID_POOL_SLOTS,
    UID_ROOM_KEY, item_uid,
};
use rb_infra_cache::Cache;
use rb_infra_cache::supply::{IdSupply, Supply};
use rb_kernel_core::AppError;
use rb_kernel_db::{Db, DbError};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::app::UidSource;

const BLOCK_TTL: Duration = Duration::from_secs(UID_BLOCK_TTL_S);
const UID_POOL: Supply = Supply::new(UID_POOL_KEY, UID_POOL_SLOTS, BLOCK_TTL);
const UID_ROOM: IdSupply = IdSupply::new(UID_ROOM_KEY, BLOCK_TTL);

pub struct PgUids {
    db: Db,
    cache: Arc<dyn Cache>,
    /// One reservation at a time in this process, so the cache's copy of the mark only rises.
    reserving: Mutex<()>,
    /// `(block, next counter)`; `None` before the first take.
    state: Mutex<Option<(u64, u64)>>,
}

impl PgUids {
    pub fn new(db: Db, cache: Arc<dyn Cache>) -> Self {
        Self {
            db,
            cache,
            reserving: Mutex::new(()),
            state: Mutex::new(None),
        }
    }

    /// The highest block the cache knows of; 0 without one.
    async fn cached_mark(&self) -> Result<u64, AppError> {
        let value = self
            .cache
            .get(UID_BLOCK_KEY)
            .await
            .map_err(AppError::internal)?;
        let Some(value) = value else { return Ok(0) };
        std::str::from_utf8(&value)
            .ok()
            .and_then(|s| s.parse().ok())
            .filter(|mark| *mark <= UID_BLOCK_MAX)
            .ok_or_else(|| AppError::internal("mmo:uidblock is not a uid block"))
    }

    /// `n` blocks nobody has had. The statement commits alone, never inside a caller's
    /// transaction: a rollback would give blocks back that may be in use already.
    async fn reserve(&self, n: u64) -> Result<RangeInclusive<u64>, AppError> {
        let _one = self.reserving.lock().await;
        let floor = self.cached_mark().await?;
        let mut conn = self.db.conn().acquire().await?;
        let row: Option<(i64,)> = sqlx::query_as(
            "UPDATE item_uid_blocks SET high_water = GREATEST(high_water, $1) + $2 \
             WHERE GREATEST(high_water, $1) + $2 <= $3 RETURNING high_water",
        )
        .bind(i64::try_from(floor).map_err(AppError::internal)?)
        .bind(i64::try_from(n).map_err(AppError::internal)?)
        .bind(i64::try_from(UID_BLOCK_MAX).map_err(AppError::internal)?)
        .fetch_optional(&mut *conn)
        .await
        .map_err(DbError::from_sqlx)?;
        let (mark,) = row.ok_or_else(|| AppError::internal("out of item uid blocks"))?;
        let mark = u64::try_from(mark).map_err(AppError::internal)?;
        // For a database that is later restored from before this reservation.
        self.cache
            .set(UID_BLOCK_KEY, mark.to_string().as_bytes(), Duration::ZERO)
            .await
            .map_err(AppError::internal)?;
        Ok(mark - n + 1..=mark)
    }
}

#[async_trait]
impl UidSource for PgUids {
    async fn take(&self, n: usize) -> Result<Vec<u64>, AppError> {
        let mut state = self.state.lock().await;
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            let (block, next) = match *state {
                Some((b, c)) if c <= UID_COUNTER_MAX => (b, c),
                _ => (*self.reserve(1).await?.start(), 1),
            };
            let uid = item_uid(block, next).ok_or_else(|| AppError::internal("uid range"))?;
            out.push(uid);
            *state = Some((block, next + 1));
        }
        Ok(out)
    }

    async fn supply_room(&self, instance: Uuid) -> Result<(), AppError> {
        let cache = self.cache.as_ref();
        let instance = instance.hyphenated().to_string();
        let gap = UID_ROOM
            .gap(cache, &instance)
            .await
            .map_err(AppError::internal)?;
        if gap.is_empty() {
            return Ok(());
        }
        let block = self.reserve(1).await?.start().to_string();
        UID_ROOM
            .fill(cache, gap, block.as_bytes())
            .await
            .map_err(AppError::internal)
    }

    async fn supply_spares(&self) -> Result<(), AppError> {
        let cache = self.cache.as_ref();
        let gaps = UID_POOL.gaps(cache).await.map_err(AppError::internal)?;
        if gaps.is_empty() {
            return Ok(());
        }
        let n = u64::try_from(gaps.len()).map_err(AppError::internal)?;
        let blocks: Vec<Vec<u8>> = self
            .reserve(n)
            .await?
            .map(|block| block.to_string().into_bytes())
            .collect();
        UID_POOL
            .fill(cache, gaps, &blocks)
            .await
            .map_err(AppError::internal)
    }
}
