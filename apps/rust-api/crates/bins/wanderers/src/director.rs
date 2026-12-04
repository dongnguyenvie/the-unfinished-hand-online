//! The director, one for each cast ([`crate::cast`]): every `WANDERERS_POLL_S` it asks the API
//! where the real players are, and keeps the cast's minimum to its most in each of its zones that
//! has one (at most its maximum in all). A zone left without players keeps its characters for
//! [`LINGER_US`], then they log off; with nobody online, nobody plays. Each one is one task
//! ([`crate::bot::run`]) on one account slot; between two sessions a slot rests, so the same faces
//! come and go. A zone gets the free slot whose character is closest to the level wanted there
//! ([`crate::levels`]).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use rb_sim_netcode::zone::{TerrainKey, zone_terrain};
use rb_sim_world::zone::terrain::path::{PATH_REACHED, PathFinder};
use rb_sim_world::zone::terrain::{CollisionGrid, ZoneTerrain};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Duration, Instant};

use crate::api::{Api, Player};
use crate::cast::Cast;
use crate::config::Config;
use crate::levels::{self, leans_below};
use crate::pool::Lang;
use crate::rng::Rng;

/// A zone whose last player left keeps its wanderers this long (a player who only changed zone
/// or reloaded finds them still there).
pub const LINGER_US: u64 = 90_000_000;
/// The players seen in this window (their last save) and online now count.
const DEMAND_WINDOW_S: u32 = 120;
/// A zone that wants more wanderers gets the next one this long after the last (mean).
const STAGGER_US: u64 = 60_000_000;
/// But while it is below its minimum, this long (a newcomer sees the minimum within a minute or so).
const FILL_US: u64 = STAGGER_US / 4;
const _: () = assert!(FILL_US * 3 <= STAGGER_US);
/// A slot rests this share of a session between two sessions (mean; 6 minutes for 40).
const SLOT_REST_DIV: u64 = 7;
/// But at least this long.
const SLOT_REST_MIN_US: u64 = 10_000_000;

/// Shared by every cast: its director and its characters.
pub struct Shared {
    pub cfg: Config,
    pub api: Api,
    pub content_hash: u64,
    /// The hunting grounds of the content (`spots`).
    pub grounds: Vec<crate::bot::Ground>,
    /// How far each skill of the content reaches, by skill id.
    ranges: Vec<f32>,
    epoch: Instant,
    /// The access token of each slot's account.
    tokens: Mutex<BTreeMap<u16, String>>,
    /// One terrain per zone for every wanderer (`ZoneClient::preload_terrain`).
    terrains: Mutex<Vec<((i32, TerrainKey), ZoneTerrain)>>,
    /// One A* finder for every wanderer: its tables are the size of a zone's grid.
    paths: Mutex<PathFinder>,
}

impl Shared {
    pub fn new(cfg: Config, api: Api, content: &rb_sim_content::Content) -> Self {
        Self {
            cfg,
            api,
            content_hash: content.hash,
            grounds: crate::bot::grounds(content),
            ranges: content.db.skills.rows().iter().map(|s| s.range).collect(),
            epoch: Instant::now(),
            tokens: Mutex::new(BTreeMap::new()),
            terrains: Mutex::new(Vec::new()),
            paths: Mutex::new(PathFinder::new()),
        }
    }

    /// How far skill `id` reaches (0: no such skill).
    pub fn range(&self, id: u16) -> f32 {
        self.ranges.get(usize::from(id)).copied().unwrap_or(0.0)
    }

    /// The service's clock (µs since it started).
    pub fn now_us(&self) -> u64 {
        self.epoch.elapsed().as_micros() as u64
    }

    pub fn token(&self, slot: u16) -> Option<String> {
        let held = self.tokens.lock().unwrap_or_else(|e| e.into_inner());
        held.get(&slot).cloned()
    }

    pub fn set_token(&self, slot: u16, token: Option<String>) {
        let mut held = self.tokens.lock().unwrap_or_else(|e| e.into_inner());
        match token {
            Some(t) => held.insert(slot, t),
            None => held.remove(&slot),
        };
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
            // A handful of zones at most: the oldest goes past eight.
            if held.len() >= 8 {
                held.remove(0);
            }
            held.push((k, t.clone()));
        }
        Box::new(t)
    }

    /// A route from `from` to `to` around what blocks the way (the auto-walk's A*, `client.md`
    /// §9.6), its waypoints written to `out`; how many. A route that ends short of `to` is asked
    /// again from its end.
    pub fn route(
        &self,
        grid: &CollisionGrid,
        from: (f32, f32),
        to: (f32, f32),
        out: &mut [(f32, f32)],
    ) -> usize {
        let mut finder = self.paths.lock().unwrap_or_else(|e| e.into_inner());
        let found = finder.find(grid, from.0, from.1, to.0, to.1) & !PATH_REACHED;
        let mut n = 0;
        for (o, p) in out.iter_mut().zip(finder.points().as_chunks::<2>().0) {
            *o = (p[0], p[1]);
            n += 1;
        }
        n.min(found as usize)
    }
}

/// Where a wanderer goes and at what level (one real player's zone, level and place).
#[derive(Clone, Debug)]
pub struct Target {
    pub realm: u16,
    pub zone_key: String,
    pub level: u16,
    pub near: (f32, f32),
}

/// One account slot of the service.
struct Slot {
    index: u16,
    lang: Lang,
    /// Resting until then (µs), or playing.
    rest_until_us: u64,
    play: Option<Playing>,
}

struct Playing {
    zone: (u16, String),
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

/// A zone with players: when one was last seen, and when the next wanderer may come.
struct ZoneWant {
    seen_us: u64,
    next_us: u64,
    players: Vec<Player>,
}

/// Runs `cast` until `shutdown` turns true, then asks everyone of it to log off and waits.
pub async fn run(sh: Arc<Shared>, cast: Arc<Cast>, mut shutdown: watch::Receiver<bool>) {
    let mut rng = Rng::new(sh.now_us() ^ 0x5741_4E44 ^ u64::from(cast.first_slot) << 40);
    let mut slots: Vec<Slot> = cast
        .slots()
        .map(|i| Slot {
            index: i,
            lang: if Rng::new(u64::from(i) + 7).below(100) < u64::from(sh.cfg.en_pct) {
                Lang::En
            } else {
                Lang::Vi
            },
            rest_until_us: 0,
            play: None,
        })
        .collect();
    let mut zones: BTreeMap<(u16, String), ZoneWant> = BTreeMap::new();
    let poll = Duration::from_secs(sh.cfg.poll_s.max(1));
    let slot_rest_us =
        (sh.cfg.session_min.saturating_mul(60_000_000) / SLOT_REST_DIV).max(SLOT_REST_MIN_US);
    let mut failures = 0u32;
    loop {
        let now = sh.now_us();
        // Sessions that ended: the slot rests.
        for s in &mut slots {
            if s.play.as_ref().is_some_and(|p| p.task.is_finished()) {
                s.play = None;
                s.rest_until_us = now + rng.around(slot_rest_us);
            }
        }
        match sh.api.demand(DEMAND_WINDOW_S).await {
            Ok(players) => {
                failures = 0;
                for z in zones.values_mut() {
                    z.players.clear();
                }
                for p in players {
                    if !cast.plays_in(&p.zone_key) {
                        continue;
                    }
                    let z = zones
                        .entry((p.realm, p.zone_key.clone()))
                        .or_insert_with(|| ZoneWant {
                            seen_us: now,
                            // The first wanderer of a zone comes soon, not at once.
                            next_us: now + rng.around(STAGGER_US / 3),
                            players: Vec::new(),
                        });
                    z.seen_us = now;
                    z.players.push(p);
                }
            }
            Err(e) => {
                failures += 1;
                // The API is away: what is playing goes on; the zones age out as usual.
                if failures == 1 || failures.is_multiple_of(30) {
                    tracing::warn!(error = %e, "{}s: demand", cast.name);
                }
            }
        }
        zones.retain(|_, z| now.saturating_sub(z.seen_us) < LINGER_US);
        // Wanderers in a zone that is no longer wanted log off.
        for s in &mut slots {
            if let Some(p) = &s.play
                && !zones.contains_key(&p.zone)
            {
                let _ = p.stop.send(true);
            }
        }
        let playing = slots.iter().filter(|s| s.play.is_some()).count() as u32;
        let mut room = cast.max.saturating_sub(playing);
        let keys: Vec<(u16, String)> = zones.keys().cloned().collect();
        for key in keys {
            if room == 0 {
                break;
            }
            let Some(z) = zones.get_mut(&key) else {
                continue;
            };
            if z.players.is_empty() || now < z.next_us {
                continue;
            }
            let here = slots
                .iter()
                .filter(|s| s.play.as_ref().is_some_and(|p| p.zone == key))
                .count() as u32;
            let below = slots
                .iter()
                .filter(|s| s.play.as_ref().is_some_and(|p| p.zone == key))
                .filter(|s| leans_below(s.index))
                .count() as u32;
            let (lo, hi) = (cast.per_zone_min, cast.per_zone);
            if here >= want(&key.1, now, lo, hi) {
                continue;
            }
            let free: Vec<u16> = slots
                .iter()
                .filter(|s| s.play.is_none() && now >= s.rest_until_us)
                .map(|s| s.index)
                .filter(|s| cast.levels.fits_zone(*s, below, here))
                .collect();
            if free.is_empty() {
                continue;
            }
            let p = &z.players[rng.below(z.players.len() as u64) as usize];
            // The free slot whose character is closest to the level this player asks for.
            let picked =
                levels::pick_slot(&free, cast.levels, &cast.roster(), key.0, p.level, &mut rng);
            let Some(pick) = picked else {
                break;
            };
            let target = Target {
                realm: key.0,
                zone_key: key.1.clone(),
                level: p.level,
                near: (p.x, p.z),
            };
            z.next_us = now + rng.around(next_gap(here + 1, lo, hi));
            let Some(slot) = slots.iter_mut().find(|s| s.index == pick) else {
                break;
            };
            let (stop, stop_rx) = watch::channel(false);
            tracing::info!(slot = slot.index, zone = %key.1, realm = key.0, "{}: logs in", cast.name);
            let task = tokio::spawn(crate::bot::run(
                sh.clone(),
                cast.clone(),
                slot.index,
                slot.lang,
                target,
                stop_rx,
            ));
            slot.play = Some(Playing {
                zone: key,
                stop,
                task,
            });
            room -= 1;
        }
        tokio::select! {
            _ = shutdown.wait_for(|s| *s) => break,
            () = tokio::time::sleep(poll) => {}
        }
    }
    for s in &slots {
        if let Some(p) = &s.play {
            let _ = p.stop.send(true);
        }
    }
    for s in slots {
        if let Some(p) = s.play {
            let _ = tokio::time::timeout(Duration::from_secs(10), p.task).await;
        }
    }
}

/// How many wanderers zone `key` wants now: `min` to `max` (`min` held to 1..=`max`), changing
/// every hour per zone, so one zone has four and another eight.
fn want(key: &str, now_us: u64, min: u32, max: u32) -> u32 {
    let hi = max.max(1);
    let lo = min.clamp(1, hi);
    let hour = now_us / 3_600_000_000;
    let mut h = 0xcbf2_9ce4_8422_2325_u64 ^ hour;
    for b in key.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    lo + (h % u64::from(hi - lo + 1)) as u32
}

/// The mean wait for the next wanderer of a zone that has `here` (the one just sent included):
/// short while below the minimum, the normal stagger above it, so the rest trickle in.
fn next_gap(here: u32, min: u32, max: u32) -> u64 {
    if here < min.clamp(1, max.max(1)) {
        FILL_US
    } else {
        STAGGER_US
    }
}

#[cfg(test)]
mod tests {
    use super::{FILL_US, STAGGER_US, next_gap, want};

    #[test]
    fn zones_want_min_to_per_zone() {
        let mut seen = [false; 9];
        for k in ["ow:0:0", "ow:1:0", "ow:0:-1", "ow:2:3"] {
            for h in 0..24 {
                let n = want(k, h * 3_600_000_000, 4, 8);
                assert!((4..=8).contains(&n));
                seen[n as usize] = true;
            }
            assert_eq!(want(k, 0, 1, 1), 1);
            // A minimum above the maximum is held to it; 0 counts as 1.
            assert_eq!(want(k, 0, 9, 4), 4);
            assert!((1..=2).contains(&want(k, 0, 0, 2)));
        }
        assert!(seen[4..=8].iter().filter(|s| **s).count() >= 4, "{seen:?}");
    }

    #[test]
    fn a_zone_below_its_minimum_fills_faster() {
        // 4 wanted at least: the first three sent are followed fast, the fourth and later trickle.
        assert_eq!(next_gap(1, 4, 8), FILL_US);
        assert_eq!(next_gap(3, 4, 8), FILL_US);
        assert_eq!(next_gap(4, 4, 8), STAGGER_US);
        assert_eq!(next_gap(7, 4, 8), STAGGER_US);
        // The minimum is held to the maximum.
        assert_eq!(next_gap(2, 9, 2), STAGGER_US);
    }
}
