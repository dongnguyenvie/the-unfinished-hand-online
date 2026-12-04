//! `rb_bin_wanderers`: computer-played characters, played while real players are online: the
//! wanderers that keep the world from feeling empty (issue 116, `docs/specs/mmo.md` §11.7) and the
//! Scrapers, the hostile faction (§11.9). Each is a real account, a real character and the real
//! zone client over a WebSocket, as `rb_bin_loadbot` plays them; the API refuses them the economy
//! and the rankings. A wanderer is never shown as such; a Scraper always is. Each cast has its own
//! switch (`WANDERERS_ENABLED`, `SCRAPERS_ENABLED`, `docs/deploy.md`), and one process plays it.

mod api;
mod bot;
mod cast;
mod config;
mod director;
mod hunter;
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
    let wanderers_off = cfg.not_ready();
    let scrapers_off = cfg.scrapers_not_ready();
    if let Some(why) = wanderers_off {
        tracing::info!(why, "wanderers: off");
    }
    if let Some(why) = scrapers_off {
        tracing::info!(why, "scrapers: off");
    }
    if wanderers_off.is_some() && scrapers_off.is_some() {
        shutdown_signal().await;
        return ExitCode::SUCCESS;
    }
    let content = match std::fs::read(&cfg.content_path)
        .map_err(|e| e.to_string())
        .and_then(|b| rb_sim_content::Content::decode(&b).map_err(|e| e.to_string()))
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("wanderers: {}: {e}", cfg.content_path.display());
            return ExitCode::from(2);
        }
    };
    let mut casts = Vec::new();
    if wanderers_off.is_none() {
        match pool::Pool::load(&cfg.pool_path) {
            Ok(pool) => {
                tracing::info!(
                    max = cfg.max,
                    per_zone = cfg.per_zone,
                    per_zone_min = cfg.per_zone_min,
                    chat_every_s = cfg.chat_every_s,
                    reset_s = cfg.reset_s,
                    names = pool.names.len(),
                    "wanderers: on"
                );
                casts.push(cast::Cast::wanderers(&cfg, pool));
            }
            Err(e) => {
                eprintln!("wanderers: {e}");
                return ExitCode::from(2);
            }
        }
    }
    if scrapers_off.is_none() {
        // Without its names and lines the faction is off; the wanderers play on.
        match pool::Pool::load(&cfg.scrapers_pool_path) {
            Ok(pool) => {
                let names = pool.names.len();
                let cast = cast::Cast::scrapers(&cfg, pool, &content);
                let (zones, camp) = cast.grounds_kept();
                tracing::info!(
                    max = cast.max,
                    per_zone = cast.per_zone,
                    names,
                    zones,
                    camp,
                    "scrapers: on"
                );
                casts.push(cast);
            }
            Err(e) => tracing::warn!(error = %e, "scrapers: off"),
        }
    }
    if casts.is_empty() {
        shutdown_signal().await;
        return ExitCode::SUCCESS;
    }
    let api = match api::Api::new(&cfg.api_url, &cfg.key) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("wanderers: {e}");
            return ExitCode::FAILURE;
        }
    };
    let grounds = bot::grounds(&content);
    let sh = Arc::new(director::Shared::new(cfg, api, content.hash, grounds));
    let (stop, stop_rx) = tokio::sync::watch::channel(false);
    let directors: Vec<_> = casts
        .into_iter()
        .map(|c| tokio::spawn(director::run(sh.clone(), Arc::new(c), stop_rx.clone())))
        .collect();
    shutdown_signal().await;
    tracing::info!("wanderers: stopping");
    let _ = stop.send(true);
    for d in directors {
        let _ = d.await;
    }
    ExitCode::SUCCESS
}
