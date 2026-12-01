use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use rb_game_ticket::directory::{HEARTBEAT_S, SERVER_TTL_S};
use rb_sim_netcode::NET_PROTO_VERSION;
use rb_sim_netcode::zone::zone_fingerprint;

use crate::ports::ServerStatus;
use crate::state::HostState;

pub(crate) fn status(h: &HostState) -> ServerStatus {
    let content_hash = h.providers.zones.as_ref().map_or(0, |z| z.content_hash);
    ServerStatus {
        server_id: h.server_id.clone(),
        region: h.region.clone(),
        public_url: h.public_url.clone(),
        proto: NET_PROTO_VERSION,
        rooms: h.rooms(),
        capacity: h.capacity(),
        players: h.metrics.players(),
        draining: h.draining.get(),
        unix_ms: (h.providers.unix_ms)(),
        content_hash,
        zone_fingerprint: if h.providers.zones.is_some() {
            zone_fingerprint(content_hash)
        } else {
            0
        },
    }
}

pub(crate) async fn beat_once(h: &HostState) {
    let s = status(h);
    match h
        .providers
        .directory
        .heartbeat(&s, Duration::from_secs(SERVER_TTL_S))
        .await
    {
        Ok(()) => h.directory_ok.store(true, Ordering::Relaxed),
        Err(e) => {
            h.directory_ok.store(false, Ordering::Relaxed);
            tracing::warn!(error = %e, "heartbeat failed");
        }
    }
}

/// `ServerStatus` and the zone instances every 2 s, TTL 6 s.
pub(crate) async fn run(h: Arc<HostState>, mut stop: tokio::sync::watch::Receiver<bool>) {
    let mut every = tokio::time::interval(Duration::from_secs(HEARTBEAT_S));
    let mut n = 0u64;
    loop {
        tokio::select! {
            _ = every.tick() => {
                beat_once(&h).await;
                crate::zone::beat(&h, n).await;
                n = n.wrapping_add(1);
            }
            _ = stop.changed() => if *stop.borrow() { return },
        }
    }
}
