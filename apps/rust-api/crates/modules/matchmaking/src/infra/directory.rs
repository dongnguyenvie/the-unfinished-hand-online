//! The game directory in the shared cache (D9): server status reads and match spec writes.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use rb_game_ticket::directory::{
    MATCH_TTL_S, MatchSpecDto, ServerStatusDto, match_key, server_key,
};
use rb_infra_cache::Cache;
use rb_kernel_core::AppError;

use crate::app::{MatchSpecWriter, PickedServer, ServerPicker};

/// How long the status list is reused.
const CACHE_FOR: Duration = Duration::from_secs(1);

/// Reads `game:srv:<id>` for each configured id.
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
}

/// Writes `game:match:<id>` (TTL 15 min).
pub struct CacheMatchSpecWriter(pub Arc<dyn Cache>);

#[async_trait]
impl MatchSpecWriter for CacheMatchSpecWriter {
    async fn write(&self, spec: &MatchSpecDto) -> Result<(), AppError> {
        let json = serde_json::to_vec(spec).map_err(AppError::internal)?;
        self.0
            .set(
                &match_key(&spec.match_id),
                &json,
                Duration::from_secs(MATCH_TTL_S),
            )
            .await
            .map_err(AppError::internal)
    }
}
