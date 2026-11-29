//! `GAME_*` settings (§5.7). Read from the environment by hand, like `rb_kernel_config` does, so
//! ids such as `007` stay strings.

use std::net::SocketAddr;
use std::time::Duration;

use base64::Engine as _;

use crate::AppError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectoryKind {
    Redis,
    Dev,
}

#[derive(Clone, Debug)]
pub struct GameConfig {
    pub server_id: String,
    pub region: String,
    pub public_url: String,
    pub bind: SocketAddr,
    pub admin_bind: SocketAddr,
    pub io_threads: usize,
    pub side_threads: usize,
    /// 0 = auto.
    pub shards: usize,
    pub max_rooms_per_shard: u16,
    /// Zone rooms a shard takes at most (`GAME_ZONES_PER_SHARD`, default 4).
    pub zones_per_shard: u16,
    pub spin_us: u32,
    pub pin_cores: bool,
    pub sched_fifo: bool,
    pub ticket_keys: Vec<(u8, [u8; 32])>,
    pub directory: DirectoryKind,
    pub redis_url: String,
    /// Key prefix shared with the API cache (`REDIS_KEY_PREFIX` there).
    pub redis_prefix: String,
    /// The mode of a `GAME_DIRECTORY=dev` match (default 5, zone; the arena modes 1 to 4 are gone).
    pub dev_mode: u16,
    /// Zone rooms (mmo.md P9): characters from the cache, saves to the shared Redis queue.
    pub zones: bool,
    /// `content.bin` of `pnpm generate:content` (zone rooms only).
    pub content_path: String,
    /// `MMO_AFK_XP` (mmo.md §13.2): zone rooms allow AFK meditation. Off by default.
    pub afk_xp: bool,
    pub allowed_origins: Vec<String>,
    pub drain_grace: Duration,
    pub env: String,
    pub allow_loadbot_keys: bool,
    pub sentry_dsn: String,
    pub log_level: String,
}

/// `DEBUG_TOOLS=1`: the runtime half of the debug kit's gate (the other half is the `debug-tools`
/// cargo feature). Read once.
#[cfg(feature = "debug-tools")]
pub fn debug_tools_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("DEBUG_TOOLS").is_ok_and(|v| matches!(v.trim(), "1" | "true" | "on"))
    })
}

/// `GAME_DEBUG_ZONE_SOFT_CAP` (debug kit only): the soft cap overworld zone instances report, for
/// the zone load test (mmo.md T2). Unset, empty or unparsable keeps the two-thirds rule.
#[cfg(feature = "debug-tools")]
pub fn debug_zone_soft_cap() -> Option<u32> {
    var("DEBUG_ZONE_SOFT_CAP")
        .and_then(|v| v.trim().parse().ok())
        .filter(|c| *c > 0)
}

/// Key ids reserved for the load bot (250–255).
pub const LOADBOT_KIDS: core::ops::RangeInclusive<u8> = 250..=255;

fn var(name: &str) -> Option<String> {
    std::env::var(format!("GAME_{name}"))
        .ok()
        .filter(|v| !v.trim().is_empty())
}

fn or(name: &str, default: &str) -> String {
    var(name).unwrap_or_else(|| default.to_owned())
}

fn parse<T: std::str::FromStr>(name: &'static str, default: T) -> Result<T, AppError> {
    match var(name) {
        None => Ok(default),
        Some(v) => v
            .trim()
            .parse()
            .map_err(|_| AppError::Config(format!("GAME_{name}: bad value {v:?}"))),
    }
}

fn flag(name: &'static str) -> Result<bool, AppError> {
    match var(name).as_deref().map(str::trim) {
        None => Ok(false),
        Some("1" | "true" | "yes") => Ok(true),
        Some("0" | "false" | "no") => Ok(false),
        Some(v) => Err(AppError::Config(format!(
            "GAME_{name}: expected true or false, got {v:?}"
        ))),
    }
}

/// `MMO_*` settings are game rules rather than node settings, so they keep their own prefix.
fn mmo_flag(name: &'static str) -> Result<bool, AppError> {
    let v = std::env::var(format!("MMO_{name}")).unwrap_or_default();
    match v.trim() {
        "" | "0" | "false" | "no" => Ok(false),
        "1" | "true" | "yes" => Ok(true),
        v => Err(AppError::Config(format!(
            "MMO_{name}: expected true or false, got {v:?}"
        ))),
    }
}

/// `kid:base64pub,…`.
pub fn parse_ticket_keys(s: &str) -> Result<Vec<(u8, [u8; 32])>, AppError> {
    let mut keys = Vec::new();
    for item in s.split(',').map(str::trim).filter(|i| !i.is_empty()) {
        let bad = || {
            AppError::Config(format!(
                "GAME_TICKET_KEYS: bad entry {item:?} (want kid:base64)"
            ))
        };
        let (kid, key) = item.split_once(':').ok_or_else(bad)?;
        let kid: u8 = kid.trim().parse().map_err(|_| bad())?;
        let raw = base64::engine::general_purpose::STANDARD
            .decode(key.trim())
            .map_err(|_| bad())?;
        let key: [u8; 32] = raw.try_into().map_err(|_| bad())?;
        keys.push((kid, key));
    }
    Ok(keys)
}

impl GameConfig {
    pub fn from_env() -> Result<Self, AppError> {
        let server_id = var("SERVER_ID")
            .ok_or_else(|| AppError::Config("GAME_SERVER_ID is required".into()))?;
        let keys = var("TICKET_KEYS")
            .ok_or_else(|| AppError::Config("GAME_TICKET_KEYS is required".into()))?;
        let directory = match or("DIRECTORY", "redis").as_str() {
            "redis" => DirectoryKind::Redis,
            "dev" => DirectoryKind::Dev,
            v => {
                return Err(AppError::Config(format!(
                    "GAME_DIRECTORY: redis or dev, got {v:?}"
                )));
            }
        };
        let cfg = Self {
            server_id,
            region: or("REGION", "local"),
            public_url: or("PUBLIC_URL", "ws://localhost:7000/play"),
            bind: parse("BIND", SocketAddr::from(([0, 0, 0, 0], 7000)))?,
            admin_bind: parse("ADMIN_BIND", SocketAddr::from(([127, 0, 0, 1], 7001)))?,
            io_threads: parse("IO_THREADS", 2)?,
            side_threads: parse("SIDE_THREADS", 1)?,
            shards: parse("SHARDS", 0)?,
            max_rooms_per_shard: parse("MAX_ROOMS_PER_SHARD", 40)?,
            zones_per_shard: parse("ZONES_PER_SHARD", rb_game_shard::DEFAULT_ZONES_PER_SHARD)?,
            spin_us: parse("SPIN_US", rb_game_shard::DEFAULT_SPIN_US)?,
            pin_cores: flag("PIN_CORES")?,
            sched_fifo: flag("SCHED_FIFO")?,
            ticket_keys: parse_ticket_keys(&keys)?,
            directory,
            redis_url: var("REDIS_URL")
                .or_else(|| std::env::var("REDIS_URL").ok())
                .unwrap_or_default(),
            redis_prefix: var("REDIS_KEY_PREFIX")
                .or_else(|| std::env::var("REDIS_KEY_PREFIX").ok())
                .unwrap_or_else(|| "app:".to_owned()),
            dev_mode: parse("DEV_MODE", 5)?,
            zones: flag("ZONES")?,
            content_path: or("CONTENT_PATH", "content/gen/content.bin"),
            afk_xp: mmo_flag("AFK_XP")?,
            allowed_origins: or("ALLOWED_ORIGINS", "")
                .split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect(),
            drain_grace: Duration::from_secs(parse("DRAIN_GRACE_S", 900)?),
            env: or("ENV", "development"),
            allow_loadbot_keys: flag("ALLOW_LOADBOT_KEYS")?,
            sentry_dsn: std::env::var("SENTRY_DSN").unwrap_or_default(),
            log_level: std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_owned()),
        };
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn production(&self) -> bool {
        self.env == "production"
    }

    pub fn validate(&self) -> Result<(), AppError> {
        #[cfg(feature = "debug-tools")]
        if debug_tools_on()
            && (self.production()
                || std::env::var("APP_ENV").is_ok_and(|v| v.trim() == "production"))
        {
            return Err(AppError::Config(
                "DEBUG_TOOLS=1 with GAME_ENV/APP_ENV=production: the debug kit never runs in production"
                    .into(),
            ));
        }
        if self.server_id.len() > rb_game_ticket::SERVER_ID_MAX {
            return Err(AppError::Config(format!(
                "GAME_SERVER_ID: at most {} bytes",
                rb_game_ticket::SERVER_ID_MAX
            )));
        }
        if self.ticket_keys.is_empty() {
            return Err(AppError::Config("GAME_TICKET_KEYS: no key".into()));
        }
        if self.io_threads == 0 || self.side_threads == 0 {
            return Err(AppError::Config(
                "GAME_IO_THREADS and GAME_SIDE_THREADS must be ≥ 1".into(),
            ));
        }
        if crate::modes::mode(self.dev_mode).is_none() {
            return Err(AppError::Config(format!(
                "GAME_DEV_MODE: unknown mode {}",
                self.dev_mode
            )));
        }
        if self.zones_per_shard == 0 || self.zones_per_shard > self.max_rooms_per_shard {
            return Err(AppError::Config(format!(
                "GAME_ZONES_PER_SHARD: 1..=GAME_MAX_ROOMS_PER_SHARD ({}), got {}",
                self.max_rooms_per_shard, self.zones_per_shard
            )));
        }
        if self.directory == DirectoryKind::Redis && self.redis_url.is_empty() {
            return Err(AppError::Config(
                "GAME_DIRECTORY=redis needs GAME_REDIS_URL or REDIS_URL".into(),
            ));
        }
        if self.zones && self.directory != DirectoryKind::Redis {
            return Err(AppError::Config(
                "GAME_ZONES needs GAME_DIRECTORY=redis (characters and saves go through Redis)"
                    .into(),
            ));
        }
        if self.production() {
            if self.directory != DirectoryKind::Redis {
                return Err(AppError::Config(
                    "production needs GAME_DIRECTORY=redis".into(),
                ));
            }
            if !self.allow_loadbot_keys
                && self
                    .ticket_keys
                    .iter()
                    .any(|(k, _)| LOADBOT_KIDS.contains(k))
            {
                return Err(AppError::Config(
                    "GAME_TICKET_KEYS: kids 250–255 are load bot keys (set GAME_ALLOW_LOADBOT_KEYS=true)".into(),
                ));
            }
        }
        Ok(())
    }

    /// `SHARDS = 0`: cores − io − side − 1, at least 1.
    pub fn shard_count(&self) -> usize {
        if self.shards > 0 {
            return self.shards;
        }
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
        cores
            .saturating_sub(self.io_threads + self.side_threads + 1)
            .max(1)
    }
}
