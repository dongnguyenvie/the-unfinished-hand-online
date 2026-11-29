//! The game server composition root (`docs/specs/server.md` §5.7): config, adapters, the mode
//! table and observability. `bins/game` adds runtimes, OS hooks and the allocator.

pub mod adapters;
mod config;
pub mod modes;
pub mod observe;

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use rb_game_host::{HostConfig, Providers, RoomDirectory, SocialProviders, ZoneProviders};
use rb_game_net::{SessionConfig, WsConfig};
use rb_game_room::RoomDefaults;
use rb_game_shard::ShardConfig;
use rb_game_ticket::TicketVerifier;

pub use config::{DirectoryKind, GameConfig, LOADBOT_KIDS, parse_ticket_keys};

use crate::adapters::{
    CacheCharacters, CacheDirectory, CacheHandoff, CacheMutes, CachePresence, CacheUidBlocks,
    DevDirectory, LogResultSink, NoopReplayStore, PubSubSocial, QueueChatLog, QueueSaves,
    TicketJoinVerifier,
};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("config: {0}")]
    Config(String),
    #[error("observability: {0}")]
    Observability(String),
    #[error("directory: {0}")]
    Directory(String),
    #[error("content: {0}")]
    Content(String),
    #[error("queue: {0}")]
    Queue(String),
    #[error("pubsub: {0}")]
    PubSub(String),
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// The zone ports: `content.bin` (decoded once and kept for the process), the cache and the
/// Redis queue the API's worker reads (`QUEUE_DRIVER=redis` there, same URL and prefix).
async fn zones(
    cfg: &GameConfig,
    cache: Arc<dyn rb_infra_cache::Cache>,
) -> Result<ZoneProviders, AppError> {
    let bytes = std::fs::read(&cfg.content_path)
        .map_err(|e| AppError::Content(format!("GAME_CONTENT_PATH {}: {e}", cfg.content_path)))?;
    let content = rb_sim_content::Content::decode(&bytes)
        .map_err(|e| AppError::Content(format!("{}: {e}", cfg.content_path)))?;
    tracing::info!(hash = content.hash, path = %cfg.content_path, "content loaded");
    let content: &'static rb_sim_content::Content = Box::leak(Box::new(content));
    let queue = rb_infra_queue::QueueService::connect(rb_infra_queue::QueueDriver::Redis(
        rb_infra_queue::RedisOptions::new(cfg.redis_url.as_str(), cfg.redis_prefix.as_str()),
    ))
    .await
    .map_err(|e| AppError::Queue(e.to_string()))?;
    let queue: Arc<dyn rb_infra_queue::Queue> = Arc::new(queue);
    // The social bus (M11): the API's pubsub, same Redis and prefix.
    let pubsub =
        rb_infra_pubsub::redis_driver::RedisPubSub::connect(&cfg.redis_url, &cfg.redis_prefix, 0)
            .await
            .map_err(|e| AppError::PubSub(e.to_string()))?;
    let social = SocialProviders {
        bus: Arc::new(PubSubSocial(Arc::new(pubsub))),
        mutes: Arc::new(CacheMutes(cache.clone())),
        log: Arc::new(QueueChatLog(queue.clone())),
    };
    Ok(ZoneProviders {
        characters: Arc::new(CacheCharacters(cache.clone())),
        saves: Arc::new(QueueSaves(queue)),
        handoff: Arc::new(CacheHandoff(cache.clone())),
        presence: Arc::new(CachePresence {
            cache: cache.clone(),
            server_id: cfg.server_id.clone(),
        }),
        uids: Arc::new(CacheUidBlocks(cache)),
        content: &content.db,
        content_hash: content.hash,
        afk_xp: cfg.afk_xp,
        social: Some(social),
    })
}

/// Host config and adapters from `cfg`. Shard thread hooks (pinning, priority) are set by the
/// binary on the returned `ShardConfig`s.
pub async fn build(cfg: &GameConfig) -> Result<(HostConfig, Providers), AppError> {
    #[cfg(feature = "debug-tools")]
    if config::debug_tools_on() {
        tracing::warn!("DEBUG_TOOLS=1: the debug kit is ON (debug ops accepted on mmo:gm:*)");
        if let Some(cap) = config::debug_zone_soft_cap() {
            tracing::warn!(
                cap,
                "GAME_DEBUG_ZONE_SOFT_CAP: zone instances report this soft cap"
            );
            rb_game_host::set_debug_zone_soft_cap(cap);
        }
    }
    let verifier = TicketVerifier::new(&cfg.server_id, &cfg.ticket_keys)
        .map_err(|e| AppError::Config(format!("GAME_TICKET_KEYS: {e}")))?;
    let mut cache: Option<Arc<dyn rb_infra_cache::Cache>> = None;
    let directory: Arc<dyn RoomDirectory> = match cfg.directory {
        DirectoryKind::Dev => {
            tracing::warn!(
                mode = cfg.dev_mode,
                "dev directory: any match id opens a room here"
            );
            Arc::new(DevDirectory {
                server_id: cfg.server_id.clone(),
                mode: cfg.dev_mode,
            })
        }
        DirectoryKind::Redis => {
            let c = rb_infra_cache::redis_driver::RedisCache::connect(
                &cfg.redis_url,
                &cfg.redis_prefix,
            )
            .await
            .map_err(|e| AppError::Directory(e.to_string()))?;
            let c: Arc<dyn rb_infra_cache::Cache> = Arc::new(c);
            cache = Some(c.clone());
            Arc::new(CacheDirectory(c))
        }
    };
    let zones = match (cfg.zones, cache) {
        (true, Some(cache)) => Some(zones(cfg, cache).await?),
        (true, None) => {
            return Err(AppError::Config(
                "GAME_ZONES needs GAME_DIRECTORY=redis".into(),
            ));
        }
        (false, _) => None,
    };
    let providers = Providers {
        verifier: Arc::new(TicketJoinVerifier(verifier)),
        directory,
        results: Arc::new(LogResultSink),
        replays: Arc::new(NoopReplayStore),
        unix_ms: Arc::new(unix_ms),
        zones,
    };
    let mut ws = WsConfig::new(cfg.bind);
    ws.allowed_origins = cfg.allowed_origins.clone();
    let shards = (0..cfg.shard_count())
        .map(|i| {
            let mut s = ShardConfig::new(i as u16);
            s.max_rooms = cfg.max_rooms_per_shard;
            s.max_zones = cfg.zones_per_shard;
            s.spin_us = cfg.spin_us;
            s
        })
        .collect();
    let host = HostConfig {
        server_id: cfg.server_id.clone(),
        region: cfg.region.clone(),
        public_url: cfg.public_url.clone(),
        ws,
        session: SessionConfig::default(),
        admin_bind: cfg.admin_bind,
        shards,
        modes: modes::MODES,
        room_defaults: RoomDefaults::default(),
        drain_grace: cfg.drain_grace,
    };
    Ok((host, providers))
}
