//! The service's settings, from the environment (`WANDERERS_*`, docs/deploy.md). The binaries do
//! not load `.env` files.

use std::path::PathBuf;

/// The API's key check wants at least this many characters (`rb_kernel_config` validate).
const KEY_MIN: usize = 32;

#[derive(Clone, Debug)]
pub struct Config {
    /// `WANDERERS_ENABLED`: the one switch. Off: the service idles and nobody plays.
    pub enabled: bool,
    /// `WANDERERS_KEY`: the API's `X-Wanderers-Key` (the same value as the API's).
    pub key: String,
    /// `WANDERERS_API_URL`: the API root, without `/v1`.
    pub api_url: String,
    /// `WANDERERS_GAME_URL`: dial this instead of the ticket's `serverUrl` (one node, an
    /// internal address); empty: the ticket's.
    pub game_url: Option<String>,
    /// `WANDERERS_ORIGIN`: the `Origin` header of the socket (the game checks it against
    /// `GAME_ALLOWED_ORIGINS`).
    pub origin: Option<String>,
    /// `WANDERERS_MAX`: wanderers in the world at once, every zone together.
    pub max: u32,
    /// `WANDERERS_PER_ZONE`: at most this many in one zone.
    pub per_zone: u32,
    /// `WANDERERS_PER_ZONE_MIN`: at least this many in a zone with a player (each zone wants
    /// this many to `per_zone`, changing hourly); at most `per_zone`, at least 1.
    pub per_zone_min: u32,
    /// `WANDERERS_CHAT_EVERY_S`: at most one unprompted line per zone this often, on average.
    pub chat_every_s: u64,
    /// `WANDERERS_RESET_S`: characters older than this are deleted and made again.
    pub reset_s: u64,
    /// `WANDERERS_POLL_S`: how often the director asks where the players are.
    pub poll_s: u64,
    /// `WANDERERS_SESSION_MIN`: the mean minutes of one session.
    pub session_min: u64,
    /// `WANDERERS_EN_PCT`: the share of wanderers who chat in English.
    pub en_pct: u32,
    /// `WANDERERS_CONTENT_PATH`: `content.bin` (its hash is the client's).
    pub content_path: PathBuf,
    /// `WANDERERS_POOL_PATH`: the names and lines (`content/gen/wanderers.json`).
    pub pool_path: PathBuf,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

fn num<T: std::str::FromStr>(name: &str, default: T) -> Result<T, String> {
    match var(name) {
        None => Ok(default),
        Some(v) => v.parse().map_err(|_| format!("{name}: not a number: {v}")),
    }
}

fn flag(name: &str, default: bool) -> Result<bool, String> {
    match var(name).as_deref() {
        None => Ok(default),
        Some("1" | "true" | "on" | "yes") => Ok(true),
        Some("0" | "false" | "off" | "no") => Ok(false),
        Some(v) => Err(format!("{name}: not true or false: {v}")),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let c = Self {
            enabled: flag("WANDERERS_ENABLED", false)?,
            key: var("WANDERERS_KEY").unwrap_or_default(),
            api_url: var("WANDERERS_API_URL")
                .unwrap_or_else(|| "http://127.0.0.1:7001".to_owned())
                .trim_end_matches('/')
                .to_owned(),
            game_url: var("WANDERERS_GAME_URL"),
            origin: var("WANDERERS_ORIGIN"),
            max: num("WANDERERS_MAX", 48)?,
            per_zone: num("WANDERERS_PER_ZONE", 8)?,
            per_zone_min: num("WANDERERS_PER_ZONE_MIN", 4)?,
            chat_every_s: num("WANDERERS_CHAT_EVERY_S", 180)?,
            reset_s: num("WANDERERS_RESET_S", 259_200)?,
            poll_s: num("WANDERERS_POLL_S", 20)?,
            session_min: num("WANDERERS_SESSION_MIN", 40)?,
            en_pct: num("WANDERERS_EN_PCT", 10)?,
            content_path: var("WANDERERS_CONTENT_PATH")
                .map_or_else(|| PathBuf::from("content/gen/content.bin"), PathBuf::from),
            pool_path: var("WANDERERS_POOL_PATH").map_or_else(
                || PathBuf::from("content/gen/wanderers.json"),
                PathBuf::from,
            ),
        };
        if c.max > 512 {
            return Err("WANDERERS_MAX: at most 512 (the account slots)".to_owned());
        }
        if c.en_pct > 100 {
            return Err("WANDERERS_EN_PCT: 0 to 100".to_owned());
        }
        Ok(c)
    }

    /// Why the service cannot play, or `None` when it can.
    pub fn not_ready(&self) -> Option<&'static str> {
        if !self.enabled {
            Some("WANDERERS_ENABLED is off")
        } else if self.key.len() < KEY_MIN {
            Some("WANDERERS_KEY is missing or shorter than 32 characters")
        } else if self.max == 0 || self.per_zone == 0 {
            Some("WANDERERS_MAX or WANDERERS_PER_ZONE is 0")
        } else {
            None
        }
    }
}
