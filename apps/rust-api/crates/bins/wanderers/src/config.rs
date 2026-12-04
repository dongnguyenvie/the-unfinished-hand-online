//! The service's settings, from the environment (`WANDERERS_*` and `SCRAPERS_*`,
//! docs/deploy.md). The binaries do not load `.env` files. The key, the addresses and the timings
//! under `WANDERERS_*` serve both casts.

use std::path::PathBuf;

use crate::cast::{SCRAPER_FIRST_SLOT, SLOT_END};

/// The API's key check wants at least this many characters (`rb_kernel_config` validate).
const KEY_MIN: usize = 32;

/// The default of `SCRAPERS_LOOK_S`, and the most it may be (a day).
const LOOK_S: u64 = 210;
const LOOK_S_MAX: u64 = 86_400;

/// The Scrapers' account slots: the most of them at once.
const SCRAPER_SLOTS: u32 = (SLOT_END - SCRAPER_FIRST_SLOT) as u32;

#[derive(Clone, Debug)]
pub struct Config {
    /// `WANDERERS_ENABLED`: the wanderers' switch. Off: no wanderer plays.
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
    /// `SCRAPERS_ENABLED`: the Scrapers' switch (mmo.md §11.9), whatever the wanderers'.
    pub scrapers_enabled: bool,
    /// `SCRAPERS_MAX`: Scrapers in the world at once.
    pub scrapers_max: u32,
    /// `SCRAPERS_PER_ZONE`: in a zone of theirs with a player.
    pub scrapers_per_zone: u32,
    /// `SCRAPERS_LOOK_S`: the mean seconds between a calm Scraper's looks for somebody to hunt,
    /// each wait 4/7 to 10/7 of it (the default 210: 2 to 5 minutes).
    pub scrapers_look_s: u64,
    /// `SCRAPERS_POOL_PATH`: their names and lines (`scrapers.json` beside the wanderers').
    pub scrapers_pool_path: PathBuf,
}

fn num<T: std::str::FromStr>(
    var: &impl Fn(&str) -> Option<String>,
    name: &str,
    default: T,
) -> Result<T, String> {
    match var(name) {
        None => Ok(default),
        Some(v) => v.parse().map_err(|_| format!("{name}: not a number: {v}")),
    }
}

fn flag(var: &impl Fn(&str) -> Option<String>, name: &str, default: bool) -> Result<bool, String> {
    match var(name).as_deref() {
        None => Ok(default),
        Some("1" | "true" | "on" | "yes") => Ok(true),
        Some("0" | "false" | "off" | "no") => Ok(false),
        Some(v) => Err(format!("{name}: not true or false: {v}")),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Self::from_vars(|name| std::env::var(name).ok())
    }

    /// The settings from the variables `get` knows (an empty one counts as unset).
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let var = |name: &str| {
            get(name)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let pool_path = var("WANDERERS_POOL_PATH").map_or_else(
            || PathBuf::from("content/gen/wanderers.json"),
            PathBuf::from,
        );
        let scrapers_pool_path = var("SCRAPERS_POOL_PATH")
            .map_or_else(|| pool_path.with_file_name("scrapers.json"), PathBuf::from);
        let c = Self {
            enabled: flag(&var, "WANDERERS_ENABLED", false)?,
            key: var("WANDERERS_KEY").unwrap_or_default(),
            api_url: var("WANDERERS_API_URL")
                .unwrap_or_else(|| "http://127.0.0.1:7001".to_owned())
                .trim_end_matches('/')
                .to_owned(),
            game_url: var("WANDERERS_GAME_URL"),
            origin: var("WANDERERS_ORIGIN"),
            max: num(&var, "WANDERERS_MAX", 48)?,
            per_zone: num(&var, "WANDERERS_PER_ZONE", 8)?,
            per_zone_min: num(&var, "WANDERERS_PER_ZONE_MIN", 4)?,
            chat_every_s: num(&var, "WANDERERS_CHAT_EVERY_S", 180)?,
            reset_s: num(&var, "WANDERERS_RESET_S", 259_200)?,
            poll_s: num(&var, "WANDERERS_POLL_S", 20)?,
            session_min: num(&var, "WANDERERS_SESSION_MIN", 40)?,
            en_pct: num(&var, "WANDERERS_EN_PCT", 10)?,
            content_path: var("WANDERERS_CONTENT_PATH")
                .map_or_else(|| PathBuf::from("content/gen/content.bin"), PathBuf::from),
            pool_path,
            scrapers_enabled: flag(&var, "SCRAPERS_ENABLED", true)?,
            scrapers_max: num(&var, "SCRAPERS_MAX", SCRAPER_SLOTS)?,
            scrapers_per_zone: num(&var, "SCRAPERS_PER_ZONE", 4)?,
            scrapers_look_s: num(&var, "SCRAPERS_LOOK_S", LOOK_S)?,
            scrapers_pool_path,
        };
        if c.scrapers_max > SCRAPER_SLOTS {
            return Err(format!(
                "SCRAPERS_MAX: at most {SCRAPER_SLOTS} (account slots {SCRAPER_FIRST_SLOT} up)"
            ));
        }
        if !(1..=LOOK_S_MAX).contains(&c.scrapers_look_s) {
            return Err(format!("SCRAPERS_LOOK_S: 1 to {LOOK_S_MAX}"));
        }
        if c.max > u32::from(SLOT_END) {
            return Err("WANDERERS_MAX: at most 512 (the account slots)".to_owned());
        }
        if c.en_pct > 100 {
            return Err("WANDERERS_EN_PCT: 0 to 100".to_owned());
        }
        Ok(c)
    }

    fn no_key(&self) -> Option<&'static str> {
        (self.key.len() < KEY_MIN)
            .then_some("WANDERERS_KEY is missing or shorter than 32 characters")
    }

    /// Why no wanderer can play, or `None` when they can.
    pub fn not_ready(&self) -> Option<&'static str> {
        if !self.enabled {
            Some("WANDERERS_ENABLED is off")
        } else if let Some(why) = self.no_key() {
            Some(why)
        } else if self.max == 0 || self.per_zone == 0 {
            Some("WANDERERS_MAX or WANDERERS_PER_ZONE is 0")
        } else {
            None
        }
    }

    /// Why no Scraper can play, or `None` when they can.
    pub fn scrapers_not_ready(&self) -> Option<&'static str> {
        if !self.scrapers_enabled {
            Some("SCRAPERS_ENABLED is off")
        } else if let Some(why) = self.no_key() {
            Some(why)
        } else if self.scrapers_max == 0 || self.scrapers_per_zone == 0 {
            Some("SCRAPERS_MAX or SCRAPERS_PER_ZONE is 0")
        } else if self.enabled && self.max > u32::from(SCRAPER_FIRST_SLOT) {
            Some("WANDERERS_MAX reaches into the Scrapers' account slots (500 up)")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(vars: &[(&str, &str)]) -> Result<Config, String> {
        Config::from_vars(|name| {
            vars.iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_owned())
        })
    }

    const KEY: (&str, &str) = ("WANDERERS_KEY", "0123456789abcdef0123456789abcdef");

    #[test]
    fn each_cast_has_its_own_switch() {
        let c = config(&[KEY]).unwrap_or_else(|e| panic!("{e}"));
        assert!(c.not_ready().is_some() && c.scrapers_not_ready().is_none());
        assert_eq!((c.scrapers_max, c.scrapers_per_zone), (12, 4));
        let c = config(&[
            KEY,
            ("WANDERERS_ENABLED", "true"),
            ("SCRAPERS_ENABLED", "false"),
        ])
        .unwrap_or_else(|e| panic!("{e}"));
        assert!(c.not_ready().is_none() && c.scrapers_not_ready().is_some());
        let c = config(&[]).unwrap_or_else(|e| panic!("{e}"));
        assert!(c.scrapers_not_ready().is_some());
    }

    #[test]
    fn the_scrapers_look_for_prey_this_often() {
        let c = config(&[]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.scrapers_look_s, 210);
        let c = config(&[("SCRAPERS_LOOK_S", "12")]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.scrapers_look_s, 12);
        assert!(config(&[("SCRAPERS_LOOK_S", "0")]).is_err());
        assert!(config(&[("SCRAPERS_LOOK_S", "86401")]).is_err());
        assert!(config(&[("SCRAPERS_LOOK_S", "soon")]).is_err());
    }

    #[test]
    fn the_scrapers_keep_to_their_slots_and_pool() {
        assert!(config(&[("SCRAPERS_MAX", "13")]).is_err());
        let c = config(&[KEY, ("WANDERERS_ENABLED", "true"), ("WANDERERS_MAX", "501")])
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(c.not_ready().is_none() && c.scrapers_not_ready().is_some());
        let c = config(&[("WANDERERS_POOL_PATH", "/share/game/wanderers.json")])
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            c.scrapers_pool_path,
            PathBuf::from("/share/game/scrapers.json")
        );
        let c = config(&[("SCRAPERS_POOL_PATH", "x.json")]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(c.scrapers_pool_path, PathBuf::from("x.json"));
    }
}
