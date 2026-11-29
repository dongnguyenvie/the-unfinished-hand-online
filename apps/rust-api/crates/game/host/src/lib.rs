//! Wires shards, net and tickets into one game server process (`docs/specs/server.md` §5.6).
//! Shards are OS threads; sessions run on the io runtime; everything that allocates or frees
//! (room builds, effects, metrics, heartbeat, admin) runs on the side runtime.

mod admin;
mod admission;
mod builder;
#[cfg(feature = "debug-tools")]
mod debug;
mod drain;
mod effects;
mod heartbeat;
mod metrics;
mod open_rooms;
mod outbox;
mod ports;
mod router;
mod social;
mod state;
mod zone;

use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::time::{Duration, Instant};

use rb_game_net::{NetError, SessionConfig, WsConfig, WsListener};
use rb_game_room::zone::AvatarRecord;
use rb_game_room::{ModeSpec, RoomDefaults};
use rb_game_shard::{
    MetricsPipe, SAVE_POOL, SavePipe, ShardConfig, ShardCtl, ShardMetrics, TickClock, spawn_shard,
};

pub use admission::HostAdmission;
#[cfg(feature = "debug-tools")]
pub use debug::set_zone_soft_cap as set_debug_zone_soft_cap;
pub use drain::Draining;
pub use metrics::HostMetrics;
pub use outbox::TokioOutbox;
pub use ports::{
    BusChat, CharacterSource, ChatLog, ChatLogLine, HandoffStore, JoinVerifier, MatchResultSink,
    MatchSpec, Mutes, OpenRoom, PortError, Presence, Providers, ReplayStore, RoomDirectory,
    SaveSink, ServerStatus, SocialBus, SocialEvent, SocialProviders, SocialSubscription,
    SocialTopic, UidBlocks, ZoneProviders,
};
pub use social::{CHAT_LOG_EVERY, clean_text};

use crate::state::{HostState, ShardRef};

/// How long the shutdown waits for zone saves still being queued.
const SAVE_FLUSH: Duration = Duration::from_secs(10);

/// Effect queue depth shared by all shards.
const EFFECT_QUEUE: usize = 4096;

pub struct HostConfig {
    pub server_id: String,
    pub region: String,
    pub public_url: String,
    pub ws: WsConfig,
    pub session: SessionConfig,
    pub admin_bind: SocketAddr,
    pub shards: Vec<ShardConfig>,
    pub modes: &'static [ModeSpec],
    pub room_defaults: RoomDefaults,
    pub drain_grace: Duration,
}

pub struct Runtimes {
    pub io: tokio::runtime::Handle,
    pub side: tokio::runtime::Handle,
}

#[derive(Debug, thiserror::Error)]
pub enum HostError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("net: {0}")]
    Net(#[from] NetError),
    #[error("config: {0}")]
    Config(&'static str),
    #[error("runtime task failed")]
    Join,
}

/// Runs the node until `shutdown` resolves, then drains: `draining = true` → `Drain` to every
/// shard → wait for rooms = 0 or `drain_grace` → sessions close → `Shutdown` → join threads.
pub async fn run(
    cfg: HostConfig,
    p: Providers,
    rt: Runtimes,
    shutdown: impl Future<Output = ()> + Send,
) -> Result<(), HostError> {
    if cfg.shards.is_empty() {
        return Err(HostError::Config("no shards"));
    }
    if cfg.modes.is_empty() {
        return Err(HostError::Config("no game modes"));
    }
    let epoch = Instant::now();
    let clock = TickClock::new(epoch);
    let n = cfg.shards.len();

    // The save pool (mmo.md §4.4): records go to the shards empty and come back after the job
    // is queued. Allocated here, once.
    let save_pool = match &p.zones {
        Some(_) => {
            let (tx, rx) = crossbeam_channel::bounded::<Box<AvatarRecord>>(SAVE_POOL);
            for _ in 0..SAVE_POOL {
                let _ = tx.try_send(Box::new(AvatarRecord::blank()));
            }
            Some((tx, rx))
        }
        None => None,
    };

    // Shards and their queues.
    let (effects_tx, effects_rx) = crossbeam_channel::bounded(EFFECT_QUEUE);
    let (full_tx, full_rx) = crossbeam_channel::bounded::<Box<ShardMetrics>>(n * 2);
    let mut empties = Vec::with_capacity(n);
    let mut shards = Vec::with_capacity(n);
    let mut threads = Vec::with_capacity(n);
    for (i, mut sc) in cfg.shards.into_iter().enumerate() {
        sc.index = i as u16;
        if let Some((_, rx)) = &save_pool {
            sc.saves = Some(SavePipe { empty: rx.clone() });
        }
        let max_rooms = u32::from(sc.max_rooms);
        let max_zones = u32::from(sc.max_zones);
        // One spare set per shard waits in its `empty` queue.
        let (empty_tx, empty_rx) = crossbeam_channel::bounded::<Box<ShardMetrics>>(2);
        let _ = empty_tx.try_send(Box::new(ShardMetrics::new(i as u16)));
        let h = spawn_shard(
            sc,
            clock,
            effects_tx.clone(),
            MetricsPipe {
                full_tx: full_tx.clone(),
                empty_rx,
            },
        )?;
        empties.push(empty_tx);
        shards.push(ShardRef {
            ctl: h.ctl.clone(),
            rooms: h.rooms.clone(),
            max_rooms,
            max_zones,
        });
        threads.push(h.thread);
    }
    // Only the shards hold senders now: the pump ends when the last shard thread exits.
    drop(effects_tx);
    drop(full_tx);

    let (open_rooms, open_rx) = open_rooms::OpenRooms::new();
    let host = Arc::new(HostState {
        server_id: cfg.server_id,
        region: cfg.region,
        public_url: cfg.public_url,
        modes: cfg.modes,
        room_defaults: cfg.room_defaults,
        providers: p,
        router: router::RoomRouter::default(),
        shards,
        draining: Draining::default(),
        next_session: AtomicU64::new(1),
        metrics: HostMetrics::new(n),
        clock,
        side: rt.side.clone(),
        directory_ok: AtomicBool::new(false),
        open_rooms,
        zones: zone::ZoneBook::default(),
        social: social::SocialHub::default(),
        save_pool: save_pool.map(|(tx, _)| tx),
    });
    let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);

    // Effects: blocking pump → dispatcher, both on the side runtime.
    let (pump_tx, pump_rx) = tokio::sync::mpsc::channel(1024);
    let pump = rt
        .side
        .spawn_blocking(move || effects::pump(effects_rx, full_rx, pump_tx));
    let dispatcher = rt
        .side
        .spawn(effects::dispatch(host.clone(), pump_rx, empties));

    // The social bus: `ChatSend` routing and the `chat.log` batch (side).
    social::SocialHub::start(&host, stop_rx.clone());

    // Heartbeat and admin (side).
    heartbeat::beat_once(&host).await;
    rt.side.spawn(heartbeat::run(host.clone(), stop_rx.clone()));
    rt.side
        .spawn(open_rooms::run(host.clone(), open_rx, stop_rx.clone()));
    let admin = rt
        .side
        .spawn(admin::bind(cfg.admin_bind))
        .await
        .map_err(|_| HostError::Join)??;
    tracing::info!(addr = %admin.local_addr()?, "admin listening");
    rt.side
        .spawn(admin::serve(admin, host.clone(), stop_rx.clone()));

    // WebSocket sessions (io).
    let listener = rt
        .io
        .spawn(WsListener::bind(cfg.ws))
        .await
        .map_err(|_| HostError::Join)??;
    tracing::info!(addr = %listener.local_addr()?, server_id = %host.server_id, "game listening");
    let adm = Arc::new(HostAdmission::new(host.clone()));
    let sessions = rt.io.spawn(rb_game_net::serve(
        listener,
        adm,
        cfg.session,
        epoch,
        stop_rx,
    ));

    shutdown.await;
    tracing::info!("shutdown requested: draining");

    // Drain.
    host.draining.set();
    host.zones.drain();
    heartbeat::beat_once(&host).await;
    for s in &host.shards {
        let _ = s.ctl.try_send(ShardCtl::Drain);
    }
    let until = Instant::now() + cfg.drain_grace;
    while host.rooms() > 0 && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // Sessions get `Kick{ServerShutdown}`, then shards abort what is left.
    let _ = stop_tx.send(true);
    let _ = tokio::time::timeout(Duration::from_secs(2), sessions).await;
    for s in &host.shards {
        let _ = s
            .ctl
            .send_timeout(ShardCtl::Shutdown, Duration::from_secs(1));
    }
    let joined = rt
        .side
        .spawn_blocking(move || {
            for t in threads {
                if t.join().is_err() {
                    tracing::error!("shard thread panicked");
                }
            }
        })
        .await;
    if joined.is_err() {
        return Err(HostError::Join);
    }
    let _ = pump.await;
    let _ = tokio::time::timeout(Duration::from_secs(5), dispatcher).await;
    // The `Drain` saves are spawned tasks: they must reach the queue before the runtime stops.
    let until = Instant::now() + SAVE_FLUSH;
    while host.zones.saves_in_flight() > 0 && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    if host.zones.saves_in_flight() > 0 {
        tracing::error!(
            left = host.zones.saves_in_flight(),
            "zone saves lost at shutdown"
        );
    }
    tracing::info!("game node stopped");
    Ok(())
}
