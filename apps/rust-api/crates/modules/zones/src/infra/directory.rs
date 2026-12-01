//! The shared cache: MMO keys (`mmo:*`), zone loads and claims (`game:zone:*`), server statuses
//! and zone specs (`game:srv:*`, `game:match:*`).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use rb_game_ticket::directory::{
    MATCH_TTL_S, MatchSpecDto, ServerStatusDto, ZONE_NEW_TTL_S, ZONE_PENDING_TTL_S,
    ZONE_SKIP_TTL_S, ZoneInstanceDto, match_key, server_key, zone_key, zone_new_key,
    zone_pending_key, zone_skip_key,
};
use rb_game_ticket::mmo::{
    CHAR_TTL_S, CharacterDto, CharacterSaveDto, KICK_REPLACED, RosterDto, TERRITORY_TTL_S,
    TRANSFER_TTL_S, TerritoryDto, TransferDto, WORLD_CHANNEL, ZONE_STATE_TTL_S, ZoneStateDto,
    char_key, hand_key, kick_channel, online_account_key, roster_key, territory_key, transfer_key,
    zone_state_key,
};
use rb_infra_cache::Cache;
use rb_infra_pubsub::PubSub;
use rb_kernel_core::AppError;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::app::{PickedServer, ServerPicker, ServerVersions, ZoneDirectory};

pub struct CacheZoneDirectory {
    cache: Arc<dyn Cache>,
    pubsub: Arc<dyn PubSub>,
}

impl CacheZoneDirectory {
    pub fn new(cache: Arc<dyn Cache>, pubsub: Arc<dyn PubSub>) -> Self {
        Self { cache, pubsub }
    }

    async fn json<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, AppError> {
        let Some(raw) = self.cache.get(key).await.map_err(AppError::internal)? else {
            return Ok(None);
        };
        match serde_json::from_slice(&raw) {
            Ok(v) => Ok(Some(v)),
            Err(e) => {
                tracing::warn!(key, error = %e, "bad cache entry");
                Ok(None)
            }
        }
    }

    async fn put<T: serde::Serialize>(&self, key: &str, v: &T, ttl_s: u64) -> Result<(), AppError> {
        let json = serde_json::to_vec(v).map_err(AppError::internal)?;
        self.cache
            .set(key, &json, Duration::from_secs(ttl_s))
            .await
            .map_err(AppError::internal)
    }
}

fn id(u: Uuid) -> String {
    u.hyphenated().to_string()
}

#[async_trait]
impl ZoneDirectory for CacheZoneDirectory {
    async fn handoff(&self, character_id: &str) -> Result<Option<CharacterSaveDto>, AppError> {
        self.json(&hand_key(character_id)).await
    }

    async fn put_character(&self, c: &CharacterDto) -> Result<(), AppError> {
        self.put(&char_key(&c.character_id, c.lease_epoch), c, CHAR_TTL_S)
            .await
    }

    async fn online_character(&self, user_id: &str) -> Result<Option<String>, AppError> {
        let raw = self
            .cache
            .get(&online_account_key(user_id))
            .await
            .map_err(AppError::internal)?;
        Ok(raw.and_then(|r| String::from_utf8(r).ok()))
    }

    async fn kick(&self, character_id: &str) -> Result<(), AppError> {
        self.pubsub
            .publish(&kick_channel(character_id), KICK_REPLACED)
            .await
            .map_err(AppError::internal)
    }

    async fn load(&self, instance: Uuid) -> Result<Option<ZoneInstanceDto>, AppError> {
        self.json(&zone_key(&id(instance))).await
    }

    async fn claim(&self, instance: Uuid) -> Result<u32, AppError> {
        let n = self
            .cache
            .incr(
                &zone_pending_key(&id(instance)),
                Duration::from_secs(ZONE_PENDING_TTL_S),
            )
            .await
            .map_err(AppError::internal)?;
        Ok(n.clamp(0, i64::from(u32::MAX)) as u32)
    }

    async fn skipped(&self, instance: Uuid, character_id: &str) -> Result<bool, AppError> {
        Ok(self
            .cache
            .get(&zone_skip_key(&id(instance), character_id))
            .await
            .map_err(AppError::internal)?
            .is_some())
    }

    async fn skip(&self, instance: Uuid, character_id: &str) -> Result<(), AppError> {
        self.cache
            .set(
                &zone_skip_key(&id(instance), character_id),
                b"1",
                Duration::from_secs(ZONE_SKIP_TTL_S),
            )
            .await
            .map_err(AppError::internal)
    }

    async fn create_lock(&self, zone: &str, realm: u16, tier: u8) -> Result<bool, AppError> {
        let n = self
            .cache
            .incr(
                &zone_new_key(zone, realm, tier),
                Duration::from_secs(ZONE_NEW_TTL_S),
            )
            .await
            .map_err(AppError::internal)?;
        Ok(n == 1)
    }

    async fn release_create_lock(&self, zone: &str, realm: u16, tier: u8) -> Result<(), AppError> {
        self.cache
            .delete(&[&zone_new_key(zone, realm, tier)])
            .await
            .map_err(AppError::internal)
    }

    async fn put_spec(&self, spec: &MatchSpecDto) -> Result<(), AppError> {
        self.put(&match_key(&spec.match_id), spec, MATCH_TTL_S)
            .await
    }

    async fn take_transfer(&self, token: &str) -> Result<Option<TransferDto>, AppError> {
        let key = transfer_key(token);
        let Some(raw) = self.cache.take(&key).await.map_err(AppError::internal)? else {
            return Ok(None);
        };
        match serde_json::from_slice(&raw) {
            Ok(t) => Ok(Some(t)),
            Err(e) => {
                tracing::warn!(key, error = %e, "bad transfer entry");
                Ok(None)
            }
        }
    }

    async fn restore_transfer(&self, token: &str, t: &TransferDto) -> Result<(), AppError> {
        self.put(&transfer_key(token), t, TRANSFER_TTL_S).await
    }

    async fn spec(&self, match_id: &str) -> Result<Option<MatchSpecDto>, AppError> {
        self.json(&match_key(match_id)).await
    }

    async fn put_territory(&self, t: &TerritoryDto) -> Result<(), AppError> {
        self.put(&territory_key(t.realm, &t.zone_key), t, TERRITORY_TTL_S)
            .await
    }

    async fn publish_territory(&self, t: &TerritoryDto) -> Result<(), AppError> {
        let json = serde_json::to_vec(t).map_err(AppError::internal)?;
        self.pubsub
            .publish(WORLD_CHANNEL, &json)
            .await
            .map_err(AppError::internal)
    }

    async fn put_zone_state(&self, state: &ZoneStateDto) -> Result<(), AppError> {
        self.put(
            &zone_state_key(state.realm, &state.zone_key),
            state,
            ZONE_STATE_TTL_S,
        )
        .await
    }
}

/// How long the status list is reused.
const CACHE_FOR: Duration = Duration::from_secs(1);

/// Reads `game:srv:<id>` for each configured id (`MATCHMAKING_GAME_SERVERS`).
pub struct CacheServerPicker {
    cache: Arc<dyn Cache>,
    servers: Vec<String>,
    proto: u16,
    seen: Mutex<Option<(Instant, Arc<Vec<ServerStatusDto>>)>>,
}

impl CacheServerPicker {
    pub fn new(cache: Arc<dyn Cache>, servers: Vec<String>, proto: u16) -> Self {
        Self {
            cache,
            servers,
            proto,
            seen: Mutex::new(None),
        }
    }

    async fn statuses(&self) -> Result<Arc<Vec<ServerStatusDto>>, AppError> {
        if let Ok(g) = self.seen.lock()
            && let Some((at, list)) = g.as_ref()
            && at.elapsed() < CACHE_FOR
        {
            return Ok(list.clone());
        }
        let mut list = Vec::with_capacity(self.servers.len());
        for id in &self.servers {
            let raw = self
                .cache
                .get(&server_key(id))
                .await
                .map_err(AppError::internal)?;
            let Some(raw) = raw else { continue };
            match serde_json::from_slice::<ServerStatusDto>(&raw) {
                Ok(s) => list.push(s),
                Err(e) => tracing::warn!(server = %id, error = %e, "bad game server status"),
            }
        }
        let list = Arc::new(list);
        if let Ok(mut g) = self.seen.lock() {
            *g = Some((Instant::now(), list.clone()));
        }
        Ok(list)
    }
}

/// `rooms / capacity` as a comparable fraction (cross-multiplied).
fn less_loaded(a: &ServerStatusDto, b: &ServerStatusDto) -> bool {
    u64::from(a.rooms) * u64::from(b.capacity.max(1))
        < u64::from(b.rooms) * u64::from(a.capacity.max(1))
}

#[async_trait]
impl ServerPicker for CacheServerPicker {
    async fn pick(&self, region: &str) -> Result<Option<PickedServer>, AppError> {
        let list = self.statuses().await?;
        let mut best: Option<&ServerStatusDto> = None;
        for s in list.iter() {
            if s.region != region || s.proto != self.proto || s.draining || s.rooms >= s.capacity {
                continue;
            }
            if best.is_none_or(|b| less_loaded(s, b)) {
                best = Some(s);
            }
        }
        Ok(best.map(|s| PickedServer {
            server_id: s.server_id.clone(),
            public_url: s.public_url.clone(),
        }))
    }

    async fn versions(&self) -> Result<Option<ServerVersions>, AppError> {
        let list = self.statuses().await?;
        // Zone nodes only; one that is draining is the old build of a release, so it ranks last.
        let best = list
            .iter()
            .filter(|s| s.zone_fingerprint != 0)
            .min_by_key(|s| s.draining);
        Ok(best.map(|s| ServerVersions {
            content_hash: s.content_hash,
            zone_fingerprint: s.zone_fingerprint,
        }))
    }

    async fn url_of(&self, server_id: &str) -> Result<Option<String>, AppError> {
        Ok(self
            .statuses()
            .await?
            .iter()
            .find(|s| s.server_id == server_id)
            .map(|s| s.public_url.clone()))
    }

    async fn rosters(&self) -> Result<Vec<RosterDto>, AppError> {
        let keys: Vec<String> = self.servers.iter().map(|id| roster_key(id)).collect();
        let refs: Vec<&str> = keys.iter().map(String::as_str).collect();
        let raw = self
            .cache
            .get_many(&refs)
            .await
            .map_err(AppError::internal)?;
        Ok(raw
            .into_iter()
            .flatten()
            .filter_map(|r| match serde_json::from_slice::<RosterDto>(&r) {
                Ok(d) => Some(d),
                Err(e) => {
                    tracing::warn!(error = %e, "bad game server roster");
                    None
                }
            })
            .collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use rb_game_ticket::mmo::kick_channel;
    use rb_infra_cache::memory::MemoryCache;
    use rb_infra_pubsub::memory::MemoryPubSub;

    use super::*;

    fn dir() -> CacheZoneDirectory {
        CacheZoneDirectory::new(
            Arc::new(MemoryCache::new(1024)),
            Arc::new(MemoryPubSub::new(16)),
        )
    }

    /// §6.4: every claim counts once; a skip is per character and instance.
    #[tokio::test]
    async fn claims_count_and_skips_are_per_character() {
        let d = dir();
        let a = Uuid::from_u128(1);
        let b = Uuid::from_u128(2);
        assert_eq!(d.claim(a).await.unwrap(), 1);
        assert_eq!(d.claim(a).await.unwrap(), 2);
        assert_eq!(d.claim(b).await.unwrap(), 1);
        assert!(!d.skipped(a, "c1").await.unwrap());
        d.skip(a, "c1").await.unwrap();
        assert!(d.skipped(a, "c1").await.unwrap());
        assert!(!d.skipped(a, "c2").await.unwrap());
        assert!(!d.skipped(b, "c1").await.unwrap());
    }

    /// One creator per (zone, realm, tier) until it releases the lock.
    #[tokio::test]
    async fn the_create_lock_is_exclusive() {
        let d = dir();
        assert!(d.create_lock("ow:0:0", 1, 1).await.unwrap());
        assert!(!d.create_lock("ow:0:0", 1, 1).await.unwrap());
        assert!(d.create_lock("ow:0:0", 1, 2).await.unwrap(), "another tier");
        assert!(
            d.create_lock("ow:0:0", 2, 1).await.unwrap(),
            "another realm"
        );
        d.release_create_lock("ow:0:0", 1, 1).await.unwrap();
        assert!(d.create_lock("ow:0:0", 1, 1).await.unwrap());
    }

    /// §7.2: a transfer token is read once.
    #[tokio::test]
    async fn a_transfer_is_taken_once() {
        use rb_game_ticket::mmo::ZoneEntryDto;
        let d = dir();
        let t = TransferDto {
            character_id: "c1".into(),
            user_id: "u1".into(),
            epoch: 3,
            seq: 9,
            from_instance: "i1".into(),
            from_zone: "ow:0:0".into(),
            zone_key: "ow:1:0".into(),
            kind: 0,
            entry: ZoneEntryDto::Point { x: 1.0, z: 2.0 },
            min_level: 1,
            party: None,
            skip_instance: None,
            key_affixes: Vec::new(),
        };
        let tok = "ab".repeat(16);
        assert_eq!(d.take_transfer(&tok).await.unwrap(), None);
        d.restore_transfer(&tok, &t).await.unwrap();
        assert_eq!(d.take_transfer(&tok).await.unwrap(), Some(t));
        assert_eq!(d.take_transfer(&tok).await.unwrap(), None);
    }

    /// §4.3 step 2: the kick reaches the node holding the other character.
    #[tokio::test]
    async fn a_kick_is_published_on_the_character_channel() {
        let ps = Arc::new(MemoryPubSub::new(16));
        let d = CacheZoneDirectory::new(Arc::new(MemoryCache::new(1024)), ps.clone());
        let mut sub = ps.subscribe(&kick_channel("c1")).await.unwrap();
        d.kick("c1").await.unwrap();
        let m = sub.recv().await.unwrap();
        assert_eq!(m.payload, b"replaced");
    }
}
