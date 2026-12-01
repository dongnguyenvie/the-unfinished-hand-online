//! `rb_bin_wanderers`: a few computer-played characters that keep the world from feeling empty
//! when real players are online (issue 116, `docs/specs/mmo.md` §11.7). Each wanderer is a real
//! account (flagged `wanderer`, never shown as such), a real character and the real zone client
//! over a WebSocket, as `rb_bin_loadbot` plays them; the API refuses them the economy and the
//! rankings. `WANDERERS_ENABLED` is the one switch (`docs/deploy.md`).

mod api;
mod bot;
mod config;
mod director;
mod levels;
mod pool;
mod rng;
mod ws;

use std::process::ExitCode;
use std::sync::Arc;

use tracing_subscriber::EnvFilter;

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = term.recv() => {}
                    _ = tokio::signal::ctrl_c() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

fn logging() {
    let level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_owned());
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(level));
    let json = std::env::var("APP_ENV").is_ok_and(|v| v == "production");
    let fmt = tracing_subscriber::fmt().with_env_filter(filter);
    let _ = if json {
        fmt.json().flatten_event(true).try_init()
    } else {
        fmt.try_init()
    };
}

fn main() -> ExitCode {
    logging();
    let cfg = match config::Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("wanderers: {e}");
            return ExitCode::from(2);
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("wanderers")
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("wanderers: runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    runtime.block_on(serve(cfg))
}

async fn serve(cfg: config::Config) -> ExitCode {
    // Off (or not set up): the service stays up doing nothing, so the switch needs no compose
    // change, and nobody plays.
    if let Some(why) = cfg.not_ready() {
        tracing::info!(why, "wanderers: off");
        shutdown_signal().await;
        return ExitCode::SUCCESS;
    }
    let (content_hash, grounds) = match std::fs::read(&cfg.content_path)
        .map_err(|e| e.to_string())
        .and_then(|b| rb_sim_content::Content::decode(&b).map_err(|e| e.to_string()))
    {
        Ok(c) => (c.hash, bot::grounds(&c)),
        Err(e) => {
            eprintln!("wanderers: {}: {e}", cfg.content_path.display());
            return ExitCode::from(2);
        }
    };
    let pool = match pool::Pool::load(&cfg.pool_path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("wanderers: {e}");
            return ExitCode::from(2);
        }
    };
    let api = match api::Api::new(&cfg.api_url, &cfg.key) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("wanderers: {e}");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!(
        max = cfg.max,
        per_zone = cfg.per_zone,
        per_zone_min = cfg.per_zone_min,
        chat_every_s = cfg.chat_every_s,
        reset_s = cfg.reset_s,
        names = pool.names.len(),
        "wanderers: on"
    );
    let sh = Arc::new(director::Shared::new(cfg, api, pool, content_hash, grounds));
    let (stop, stop_rx) = tokio::sync::watch::channel(false);
    let director = tokio::spawn(director::run(sh, stop_rx));
    shutdown_signal().await;
    tracing::info!("wanderers: stopping");
    let _ = stop.send(true);
    let _ = director.await;
    ExitCode::SUCCESS
}
