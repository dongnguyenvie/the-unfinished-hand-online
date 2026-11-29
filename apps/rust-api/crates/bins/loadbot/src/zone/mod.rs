//! `--scenario zone` (mmo.md T2): N bots that sign in, enter the overworld through the REST API
//! and play a zone with the real client (`ZoneClient`): they wander, fight, chat, travel between
//! zones and trade at the market. The debug kit sets them up (level, god mode, gold, items, the
//! home zone), so the node must run with `DEBUG_TOOLS=1`.
//!
//! Setup runs `--setup` bots at a time; once every bot is ready (or failed) the run warms up, then
//! measures for `--duration`. The report holds the client side; `scripts/load/zone.mjs` adds the
//! server metrics, CPU, RAM and the database and Redis load around it.

mod api;
mod bot;
mod stats;
mod ws;

use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use hdrhistogram::Histogram;
use rb_sim_netcode::zone::{TerrainKey, zone_terrain};
use rb_sim_world::zone::terrain::ZoneTerrain;
use serde_json::{Value, json};
use tokio::sync::{Semaphore, watch};
use tokio::time::{Duration, Instant};

use crate::args::ZoneArgs;
use api::Api;
use stats::ZoneBotStats;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarketRole {
    Seller,
    Buyer,
}

/// What one bot does in the run.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub index: u32,
    pub home: (i8, i8),
    /// Transfer bots: the other zone.
    pub away: Option<(i8, i8)>,
    pub fight: bool,
    pub market: Option<MarketRole>,
}

/// Shared by every bot of the run.
pub struct Shared {
    pub args: ZoneArgs,
    pub api: Api,
    pub content_hash: u64,
    /// `ContentDb.npcs` index of the market clerk (`EntityInfo.def`).
    pub clerk_def: Option<u16>,
    pub setup: Semaphore,
    pub ready: AtomicU32,
    pub failed: AtomicU32,
    measuring: AtomicBool,
    epoch: Instant,
    /// One terrain per zone for all the bots (`ZoneClient::preload_terrain`). Each welcome into
    /// another zone generated it (about 160 ms) on a tokio worker, which held the bots queued
    /// there past their ticks: with 800 bots their clocks lost a quarter of their ticks and sent
    /// most inputs late (docs/decisions.md, capacity ramp).
    terrains: Mutex<Vec<((i32, TerrainKey), ZoneTerrain)>>,
}

impl Shared {
    /// The bots' clock (µs since the run started).
    pub fn now_us(&self) -> u64 {
        self.epoch.elapsed().as_micros() as u64
    }

    /// A copy of the terrain of `(world_seed, key)`, generated once (off the async workers).
    pub fn terrain(&self, world_seed: i32, key: TerrainKey) -> Box<ZoneTerrain> {
        let k = (world_seed, key);
        {
            let held = self.terrains.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((_, t)) = held.iter().find(|(at, _)| *at == k) {
                return Box::new(t.clone());
            }
        }
        let t = tokio::task::block_in_place(|| zone_terrain(world_seed, key));
        let mut held = self.terrains.lock().unwrap_or_else(|e| e.into_inner());
        if !held.iter().any(|(at, _)| *at == k) {
            held.push((k, t.clone()));
        }
        Box::new(t)
    }

    pub fn measuring(&self) -> bool {
        self.measuring.load(Ordering::Relaxed)
    }
}

/// The bots' roles: per home zone, the first `--market` % trade (sellers and buyers in turn),
/// the next `--transfer` % travel; `--fight` % of the rest fight.
pub fn plans(a: &ZoneArgs) -> Vec<Plan> {
    let zones = a.zones.len() as u32;
    let mut out = Vec::with_capacity(a.bots as usize);
    for z in 0..zones {
        // Bots `z`, `z + zones`, ...: the homes interleave, so a partial setup is still spread.
        let mine: Vec<u32> = (z..a.bots).step_by(zones as usize).collect();
        let n = mine.len() as u32;
        // Only the market zone's bots trade: the others would crowd its channel.
        let market = if a.zones[z as usize] == a.market_zone {
            n * a.market_pct / 100
        } else {
            0
        };
        let travel = n * a.transfer_pct / 100;
        let rest = n - market - travel;
        let fighters = rest * a.fight_pct / 100;
        for (k, index) in mine.into_iter().enumerate() {
            let k = k as u32;
            let mut p = Plan {
                index: a.first + index,
                home: a.zones[z as usize],
                away: None,
                fight: false,
                market: None,
            };
            if k < market {
                p.home = a.market_zone;
                p.market = Some(if k.is_multiple_of(2) {
                    MarketRole::Seller
                } else {
                    MarketRole::Buyer
                });
            } else if k < market + travel {
                p.away = a.away.filter(|w| *w != p.home);
                p.fight = true;
            } else {
                p.fight = k - market - travel < fighters;
            }
            out.push(p);
        }
    }
    out.sort_by_key(|p| p.index);
    out
}

pub struct ZoneRun {
    pub totals: ZoneBotStats,
    pub bots: u32,
    pub ready: u32,
    pub failed: u32,
    pub setup_s: f64,
    pub measured_s: f64,
    /// Bots per home zone and role.
    pub roles: Value,
}

pub async fn run(args: ZoneArgs) -> Result<ZoneRun, String> {
    let bytes = std::fs::read(&args.content)
        .map_err(|e| format!("{}: {e} (run `pnpm generate`)", args.content.display()))?;
    let content = rb_sim_content::Content::decode(&bytes)
        .map_err(|e| format!("{}: {e}", args.content.display()))?;
    let clerk_def = content
        .db
        .npcs
        .find("rowan")
        .and_then(|i| u16::try_from(i).ok());
    let api = Api::new(&args.api)?;
    api.debug_ping()
        .await
        .map_err(|e| format!("the debug kit is off or the API is down: {e}"))?;
    let plans = plans(&args);
    let roles = roles(&plans);
    let sh = Arc::new(Shared {
        content_hash: content.hash,
        clerk_def,
        api,
        setup: Semaphore::new(args.setup),
        ready: AtomicU32::new(0),
        failed: AtomicU32::new(0),
        measuring: AtomicBool::new(false),
        epoch: Instant::now(),
        terrains: Mutex::new(Vec::new()),
        args,
    });
    drop(content);
    let (stop_tx, stop_rx) = watch::channel(false);
    let started = Instant::now();
    let tasks: Vec<_> = plans
        .into_iter()
        .map(|p| tokio::spawn(bot::run(sh.clone(), p, stop_rx.clone())))
        .collect();
    let total = tasks.len() as u32;
    let mut last = Instant::now();
    loop {
        let (ready, failed) = (
            sh.ready.load(Ordering::Relaxed),
            sh.failed.load(Ordering::Relaxed),
        );
        if ready + failed >= total {
            break;
        }
        if last.elapsed() > Duration::from_secs(5) {
            last = Instant::now();
            eprintln!("loadbot zone: setup {ready} ready, {failed} failed of {total}");
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let setup_s = started.elapsed().as_secs_f64();
    if sh.args.go_stdin {
        eprintln!(
            "loadbot zone: {} ready, {} failed in {setup_s:.1}s; waiting for go",
            sh.ready.load(Ordering::Relaxed),
            sh.failed.load(Ordering::Relaxed),
        );
        wait_for_go().await?;
    }
    eprintln!(
        "loadbot zone: {} ready, {} failed in {setup_s:.1}s; warming up {:?}",
        sh.ready.load(Ordering::Relaxed),
        sh.failed.load(Ordering::Relaxed),
        sh.args.warmup
    );
    tokio::time::sleep(sh.args.warmup).await;
    sh.measuring.store(true, Ordering::Relaxed);
    let measure_from = Instant::now();
    eprintln!("loadbot zone: measuring {:?}", sh.args.duration);
    tokio::time::sleep(sh.args.duration).await;
    sh.measuring.store(false, Ordering::Relaxed);
    eprintln!("loadbot zone: measured, stopping");
    let measured_s = measure_from.elapsed().as_secs_f64();
    let _ = stop_tx.send(true);
    let mut totals = ZoneBotStats::default();
    for t in tasks {
        if let Ok(s) = t.await {
            totals.merge(&s);
        }
    }
    Ok(ZoneRun {
        totals,
        bots: total,
        ready: sh.ready.load(Ordering::Relaxed),
        failed: sh.failed.load(Ordering::Relaxed),
        setup_s,
        measured_s,
        roles,
    })
}

/// `--go-stdin`: one line on stdin starts the warmup (the bots keep playing meanwhile).
async fn wait_for_go() -> Result<(), String> {
    tokio::task::spawn_blocking(|| {
        let mut line = String::new();
        std::io::stdin()
            .read_line(&mut line)
            .map(|_| ())
            .map_err(|e| format!("--go-stdin: {e}"))
    })
    .await
    .map_err(|e| format!("--go-stdin: {e}"))?
}

fn roles(plans: &[Plan]) -> Value {
    let mut m = serde_json::Map::new();
    for p in plans {
        let key = format!("{}:{}", p.home.0, p.home.1);
        let e = m.entry(key).or_insert_with(
            || json!({ "bots": 0, "fight": 0, "wander": 0, "transfer": 0, "sell": 0, "buy": 0 }),
        );
        let bump = |e: &mut Value, k: &str| {
            e[k] = json!(e[k].as_u64().unwrap_or(0) + 1);
        };
        bump(e, "bots");
        match p.market {
            Some(MarketRole::Seller) => bump(e, "sell"),
            Some(MarketRole::Buyer) => bump(e, "buy"),
            None if p.away.is_some() => bump(e, "transfer"),
            None if p.fight => bump(e, "fight"),
            None => bump(e, "wander"),
        }
    }
    Value::Object(m)
}

fn quantiles(h: &Histogram<u32>, scale: f64) -> Value {
    if h.is_empty() {
        return Value::Null;
    }
    let q = |p: f64| (h.value_at_quantile(p) as f64 / scale * 100.0).round() / 100.0;
    json!({
        "count": h.len(),
        "p10": q(0.1),
        "p50": q(0.5),
        "p90": q(0.9),
        "p99": q(0.99),
        "max": (h.max() as f64 / scale * 100.0).round() / 100.0,
    })
}

pub fn report(args: &ZoneArgs, r: &ZoneRun) -> String {
    let t = &r.totals;
    let s = r.measured_s.max(1e-3);
    let ready = f64::from(r.ready.max(1));
    let errors: serde_json::Map<String, Value> = t
        .errors
        .iter()
        .map(|(k, e)| {
            (
                (*k).to_owned(),
                json!({ "count": e.count, "first": e.first }),
            )
        })
        .collect();
    let v = json!({
        "scenario": "zone",
        "bots": r.bots,
        "ready": r.ready,
        "failed": r.failed,
        "zones": args.zones.iter().map(|z| format!("{}:{}", z.0, z.1)).collect::<Vec<_>>(),
        "away": args.away.map(|z| format!("{}:{}", z.0, z.1)),
        "roles": r.roles,
        "instances": t.instances.len(),
        "setup_s": (r.setup_s * 10.0).round() / 10.0,
        "measured_s": (r.measured_s * 10.0).round() / 10.0,
        "setup_worst_ms": {
            "sign_in": t.sign_in_us / 1000,
            "enter_rest": t.enter_rest_us / 1000,
            "enter_to_welcome": t.enter_us / 1000,
        },
        "per_client": {
            "down_bytes_s": (t.bytes_in as f64 / s / ready).round(),
            "up_bytes_s": (t.bytes_out as f64 / s / ready).round(),
            "down_msgs_s": (t.msgs_in as f64 / s / ready * 10.0).round() / 10.0,
            "deltas_s": (t.deltas as f64 / s / ready * 10.0).round() / 10.0,
            "down_bytes_per_delta": if t.deltas > 0 { (t.bytes_in as f64 / t.deltas as f64).round() } else { 0.0 },
        },
        "total": {
            "down_bytes_s": (t.bytes_in as f64 / s).round(),
            "up_bytes_s": (t.bytes_out as f64 / s).round(),
        },
        "rtt_ms": quantiles(&t.rtt_us, 1000.0),
        "lead_ms": quantiles(&t.lead_us, 1000.0),
        "lead_negative": t.lead_negative,
        "wake_late_ms": quantiles(&t.wake_late_us, 1000.0),
        "ahead_ticks_plus_100": quantiles(&t.ahead_ticks, 1.0),
        "bot_negative_pct": quantiles(&t.bot_negative_pct, 1.0),
        "delta_gap_ms": quantiles(&t.delta_gap_us, 1000.0),
        "transfer_ms": quantiles(&t.transfer_us, 1000.0),
        "transfers": { "done": t.transfers, "measured": t.transfers_measured, "failed": t.transfers_failed },
        "actions": {
            "sent": t.actions_sent,
            "ok": t.actions_ok,
            "rate_limited": t.actions_limited,
            "invalid": t.actions_invalid,
            "unsupported": t.actions_unsupported,
            "casts": t.casts,
            "spawn_requests": t.spawns,
        },
        "chat": { "sent": t.chat_out, "received": t.chat_in },
        "market": {
            "browses": t.market_browses,
            "sent": t.market_sent,
            "ok": t.market_ok,
            "refused": t.market_refused,
        },
        "debug_ops": { "sent": t.debug_ops, "errors": t.debug_op_errors, "setup_resent": t.setup_resent },
        "client": {
            "resyncs": t.resyncs,
            "corrections": t.corrections,
            "decode_errors": t.decode_errors,
            "max_entities_in_view": t.max_entities,
        },
        "disconnects": t.lost,
        "lost_in_setup": t.lost_setup,
        "reentered": t.reentered,
        "errors": errors,
    });
    let mut out = serde_json::to_string_pretty(&v).unwrap_or_default();
    let _ = writeln!(out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_split_roles_per_zone() {
        let a = ZoneArgs {
            bots: 200,
            zones: vec![(0, 0), (1, 0)],
            ..ZoneArgs::default()
        };
        let p = plans(&a);
        assert_eq!(p.len(), 200);
        assert!(p.iter().enumerate().all(|(i, p)| p.index as usize == i));
        let market = p.iter().filter(|p| p.market.is_some()).count();
        let travel = p.iter().filter(|p| p.away.is_some()).count();
        assert_eq!(market, 10);
        assert_eq!(travel, 20);
        // Market bots all live at the clerk's zone.
        assert!(
            p.iter()
                .filter(|p| p.market.is_some())
                .all(|p| p.home == (0, 0))
        );
        let fighters = p.iter().filter(|p| p.fight && p.away.is_none()).count();
        assert_eq!(fighters, 85);
    }

    #[test]
    fn first_offsets_the_bot_indices() {
        let a = ZoneArgs {
            bots: 50,
            first: 1000,
            zones: vec![(0, 0), (1, 0)],
            ..ZoneArgs::default()
        };
        let p = plans(&a);
        assert_eq!(p.len(), 50);
        assert!(
            p.iter()
                .enumerate()
                .all(|(i, p)| p.index as usize == 1000 + i)
        );
    }
}
