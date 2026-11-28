//! Zone ports over the shared cache and queue (mmo.md §4.3–§4.5): `mmo:char:<id>:<epoch>`
//! (written by the API at `/enter`), `mmo:hand:<id>`, `mmo:online:*`, the item uid block pool and
//! the `characters.save` and `characters.save-pair` jobs (run by `bins/worker`).

use std::sync::Arc;
use std::time::Duration;

use rb_game_host::{CharacterSource, HandoffStore, PortError, Presence, SaveSink, UidBlocks};
use rb_game_ticket::mmo::{
    ARENA_RESULT_JOB, ArenaResultDto, CharacterDto, CharacterFlagDto, CharacterSaveDto,
    CharacterSavePairDto, FLAG_JOB, RIFT_RESULT_JOB, RiftResultDto, SAVE_JOB, SAVE_PAIR_JOB,
    TerritoryDto, TransferDto, UID_BLOCK_MAX, UID_POOL_KEY, UID_POOL_SLOTS, UID_POOL_TTL_S,
    WAR_SCORE_JOB, WarScoreDto, ZONE_STATE_JOB, ZoneStateDto, char_key, hand_key,
    online_account_key, online_key, territory_key, transfer_key, zone_state_key,
};
use rb_infra_cache::Cache;
use rb_infra_cache::supply::Supply;
use rb_infra_queue::{EnqueueOptions, Queue, QueueExt};

use super::redis_directory::id_str;

fn down(e: impl std::fmt::Display) -> PortError {
    PortError::Unavailable(e.to_string())
}

fn bad(e: impl std::fmt::Display) -> PortError {
    PortError::BadData(e.to_string())
}

/// `mmo:char:<id>:<epoch>`.
pub struct CacheCharacters(pub Arc<dyn Cache>);

#[async_trait::async_trait]
impl CharacterSource for CacheCharacters {
    async fn load(
        &self,
        character_id: &[u8; 16],
        epoch: u64,
    ) -> Result<Option<CharacterDto>, PortError> {
        let raw = self
            .0
            .get(&char_key(&id_str(character_id), epoch))
            .await
            .map_err(down)?;
        let Some(raw) = raw else { return Ok(None) };
        let c: CharacterDto = serde_json::from_slice(&raw).map_err(bad)?;
        if c.lease_epoch != epoch {
            return Err(bad(format!(
                "mmo:char epoch {} under key epoch {epoch}",
                c.lease_epoch
            )));
        }
        Ok(Some(c))
    }
}

/// `mmo:hand:<id>`: the last save of a leaving character, applied by the next `/enter` (M18).
pub struct CacheHandoff(pub Arc<dyn Cache>);

#[async_trait::async_trait]
impl HandoffStore for CacheHandoff {
    async fn put(&self, save: &CharacterSaveDto, ttl: Duration) -> Result<(), PortError> {
        let json = serde_json::to_vec(save).map_err(bad)?;
        self.0
            .set(&hand_key(&save.character_id), &json, ttl)
            .await
            .map_err(down)
    }

    async fn put_transfer(
        &self,
        token: &str,
        transfer: &TransferDto,
        ttl: Duration,
    ) -> Result<(), PortError> {
        let json = serde_json::to_vec(transfer).map_err(bad)?;
        self.0
            .set(&transfer_key(token), &json, ttl)
            .await
            .map_err(down)
    }

    async fn load_zone_state(
        &self,
        realm: u16,
        zone_key: &str,
    ) -> Result<Option<ZoneStateDto>, PortError> {
        let raw = self
            .0
            .get(&zone_state_key(realm, zone_key))
            .await
            .map_err(down)?;
        let Some(raw) = raw else { return Ok(None) };
        serde_json::from_slice(&raw).map(Some).map_err(bad)
    }

    async fn load_territory(
        &self,
        realm: u16,
        zone_key: &str,
    ) -> Result<Option<TerritoryDto>, PortError> {
        let raw = self
            .0
            .get(&territory_key(realm, zone_key))
            .await
            .map_err(down)?;
        let Some(raw) = raw else { return Ok(None) };
        serde_json::from_slice(&raw).map(Some).map_err(bad)
    }

    async fn put_zone_state(&self, state: &ZoneStateDto, ttl: Duration) -> Result<(), PortError> {
        let json = serde_json::to_vec(state).map_err(bad)?;
        self.0
            .set(&zone_state_key(state.realm, &state.zone_key), &json, ttl)
            .await
            .map_err(down)
    }
}

/// `mmo:online:<character>` = this node's server id, `mmo:online:acct:<user>` = the character.
pub struct CachePresence {
    pub cache: Arc<dyn Cache>,
    pub server_id: String,
}

#[async_trait::async_trait]
impl Presence for CachePresence {
    async fn online(
        &self,
        character_id: &str,
        user_id: &str,
        ttl: Duration,
    ) -> Result<(), PortError> {
        self.cache
            .set(&online_key(character_id), self.server_id.as_bytes(), ttl)
            .await
            .map_err(down)?;
        self.cache
            .set(&online_account_key(user_id), character_id.as_bytes(), ttl)
            .await
            .map_err(down)
    }

    async fn offline(&self, character_id: &str, user_id: &str) -> Result<(), PortError> {
        let key = online_key(character_id);
        // Only this node's claim: after a transfer the next node owns the key.
        let mine = self.cache.get(&key).await.map_err(down)?;
        if mine.as_deref() == Some(self.server_id.as_bytes()) {
            self.cache.delete(&[&key]).await.map_err(down)?;
        }
        let acct = online_account_key(user_id);
        let named = self.cache.get(&acct).await.map_err(down)?;
        if named.as_deref() == Some(character_id.as_bytes()) && mine.is_some() {
            self.cache.delete(&[&acct]).await.map_err(down)?;
        }
        Ok(())
    }

    async fn is_online(&self, character_id: &str) -> Result<bool, PortError> {
        Ok(self
            .cache
            .get(&online_key(character_id))
            .await
            .map_err(down)?
            .is_some())
    }
}

/// One block of the pool per zone room (§8.6). The API reserves the blocks in Postgres and
/// fills the pool before it issues a zone ticket; the node never makes up a block, so a lost
/// cache cannot make it repeat one. An empty pool fails the room: the next ticket fills it.
pub struct CacheUidBlocks(pub Arc<dyn Cache>);

const UID_POOL: Supply = Supply::new(
    UID_POOL_KEY,
    UID_POOL_SLOTS,
    Duration::from_secs(UID_POOL_TTL_S),
);

#[async_trait::async_trait]
impl UidBlocks for CacheUidBlocks {
    async fn take(&self) -> Result<u64, PortError> {
        let value = UID_POOL
            .take(self.0.as_ref())
            .await
            .map_err(down)?
            .ok_or_else(|| PortError::Unavailable("the uid block pool is empty".into()))?;
        std::str::from_utf8(&value)
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .filter(|b| (1..=UID_BLOCK_MAX).contains(b))
            .ok_or_else(|| bad("a uid block of the pool is not one"))
    }
}

/// `characters.save` on the shared queue. The dedupe id makes a retried enqueue a no-op.
pub struct QueueSaves(pub Arc<dyn Queue>);

#[async_trait::async_trait]
impl SaveSink for QueueSaves {
    async fn save(&self, save: &CharacterSaveDto) -> Result<(), PortError> {
        let id = format!(
            "{SAVE_JOB}:{}:{}:{}",
            save.character_id, save.epoch, save.seq
        );
        self.0
            .enqueue_json(SAVE_JOB, save, EnqueueOptions::new().dedupe_id(id))
            .await
            .map(|_| ())
            .map_err(down)
    }

    async fn save_pair(&self, pair: &CharacterSavePairDto) -> Result<(), PortError> {
        let id = format!("{SAVE_PAIR_JOB}:{}", pair.trade_id);
        self.0
            .enqueue_json(SAVE_PAIR_JOB, pair, EnqueueOptions::new().dedupe_id(id))
            .await
            .map(|_| ())
            .map_err(down)
    }

    async fn save_war_score(&self, score: &WarScoreDto) -> Result<(), PortError> {
        let id = format!(
            "{WAR_SCORE_JOB}:{}:{}:{}",
            score.instance, score.war, score.seq
        );
        self.0
            .enqueue_json(WAR_SCORE_JOB, score, EnqueueOptions::new().dedupe_id(id))
            .await
            .map(|_| ())
            .map_err(down)
    }

    async fn save_arena_result(&self, result: &ArenaResultDto) -> Result<(), PortError> {
        let id = format!("{ARENA_RESULT_JOB}:{}", result.match_id);
        self.0
            .enqueue_json(
                ARENA_RESULT_JOB,
                result,
                EnqueueOptions::new().dedupe_id(id),
            )
            .await
            .map(|_| ())
            .map_err(down)
    }

    async fn save_rift_result(&self, result: &RiftResultDto) -> Result<(), PortError> {
        let id = format!("{RIFT_RESULT_JOB}:{}", result.instance);
        self.0
            .enqueue_json(RIFT_RESULT_JOB, result, EnqueueOptions::new().dedupe_id(id))
            .await
            .map(|_| ())
            .map_err(down)
    }

    async fn flag(&self, flag: &CharacterFlagDto) -> Result<(), PortError> {
        let id = format!(
            "{FLAG_JOB}:{}:{}:{}:{}",
            flag.character_id, flag.epoch, flag.reason, flag.at_unix_ms
        );
        self.0
            .enqueue_json(FLAG_JOB, flag, EnqueueOptions::new().dedupe_id(id))
            .await
            .map(|_| ())
            .map_err(down)
    }

    async fn save_zone_state(&self, state: &ZoneStateDto) -> Result<(), PortError> {
        let id = format!(
            "{ZONE_STATE_JOB}:{}:{}:{}:{}",
            state.realm, state.zone_key, state.epoch, state.seq
        );
        self.0
            .enqueue_json(ZONE_STATE_JOB, state, EnqueueOptions::new().dedupe_id(id))
            .await
            .map(|_| ())
            .map_err(down)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use rb_game_ticket::mmo::UID_BLOCK_KEY;
    use rb_infra_cache::memory::MemoryCache;

    use super::*;

    /// A cache that lost its data gives the node nothing to count up from: it waits for a block
    /// the API reserved.
    #[tokio::test]
    async fn a_room_takes_a_block_of_the_pool_and_never_makes_one_up() {
        let cache: Arc<dyn Cache> = Arc::new(MemoryCache::new(1_000));
        let uids = CacheUidBlocks(cache.clone());
        assert!(uids.take().await.is_err());
        cache
            .set(UID_BLOCK_KEY, b"41", Duration::ZERO)
            .await
            .unwrap();
        assert!(uids.take().await.is_err());

        let gaps = UID_POOL.gaps(cache.as_ref()).await.unwrap();
        let blocks = [b"42".to_vec(), b"43".to_vec()];
        UID_POOL.fill(cache.as_ref(), gaps, &blocks).await.unwrap();
        let mut got = vec![uids.take().await.unwrap(), uids.take().await.unwrap()];
        got.sort_unstable();
        assert_eq!(got, [42, 43]);
        assert!(uids.take().await.is_err());

        let gaps = UID_POOL.gaps(cache.as_ref()).await.unwrap();
        UID_POOL
            .fill(cache.as_ref(), gaps, &[b"0".to_vec()])
            .await
            .unwrap();
        assert!(matches!(uids.take().await, Err(PortError::BadData(_))));
    }
}
