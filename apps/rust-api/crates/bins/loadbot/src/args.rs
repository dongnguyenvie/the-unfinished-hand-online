//! The command line.

use std::path::PathBuf;
use std::time::Duration;

use lexopt::prelude::*;

pub const HELP: &str = "\
rb_bin_loadbot: headless zone bots over real WebSockets (mmo.md T2, docs/specs/server.md §5.11).

Characters come through the REST API with the debug kit on (DEBUG_TOOLS=1, a debug-tools build,
AUTH_EMAIL_OTP, TRUST_PROXY_HOPS=1). `pnpm load:zone` starts the stack and runs this.

  --scenario NAME     zone (the only scenario, and the default)
  --duration DUR      measuring window (default 120s)
  --seed N            bot plans and inputs (default 1)
  --threads N         runtime threads (default: cores)
  --report PATH       write the JSON report here (default: stdout)
  --api URL           the API root (default http://127.0.0.1:7001)
  --origin URL        the Origin of the game socket, one of GAME_ALLOWED_ORIGINS (default none)
  --bots N            bots (default 100)
  --zones LIST        home zones, the bots split evenly: zx:zz,... (default 0:0)
  --away ZONE         transfer bots travel between home and this zone, or none (default 0:-1)
  --market-zone ZONE  market bots live here, at the clerk (default 0:0)
  --content PATH      content.bin (default content/gen/content.bin)
  --setup N           bots setting up at once (default 16)
  --fight PCT         share of bots that fight (default 50)
  --market PCT        share at the market, half selling, half buying (default 10)
  --transfer PCT      share that travel between zones (default 10)
  --transfer-every D  mean time between transfers of one bot (default 60s)
  --market-every D    mean time between market ops of one bot (default 30s)
  --chat-every D      mean time between chat lines of one bot (default 30s)
  --warmup D          after every bot is ready, before measuring (default 10s)
  --tag NAME          account and character name prefix, letters (default lbt)
  --first N           index of the first bot (accounts, names, addresses), so several load bot
                      processes against one stack do not share bots (default 0)
  --go-stdin          once every bot is ready, wait for a line on stdin before the warmup, so
                      several processes measure the same window (`pnpm load:zone --procs`)
";

/// The load scenarios. The overworld zone (mode 5) is the only one: its bots sign in and enter
/// through the REST API (`/v1/mmo/enter`). Dungeons, raids, arenas and rifts have no scenario.
const SCENARIOS: [&str; 1] = ["zone"];

#[derive(Clone, Debug)]
pub struct Args {
    pub threads: Option<usize>,
    pub report: Option<PathBuf>,
    pub zone: ZoneArgs,
}

/// `--scenario zone`.
#[derive(Clone, Debug)]
pub struct ZoneArgs {
    pub api: String,
    /// The `Origin` header of the game socket, as a browser sends it.
    pub origin: Option<String>,
    pub bots: u32,
    pub zones: Vec<(i8, i8)>,
    pub away: Option<(i8, i8)>,
    pub market_zone: (i8, i8),
    pub content: PathBuf,
    pub setup: usize,
    pub fight_pct: u32,
    pub market_pct: u32,
    pub transfer_pct: u32,
    pub transfer_every_us: u64,
    pub market_every_us: u64,
    pub chat_every_us: u64,
    pub warmup: Duration,
    pub tag: String,
    /// `--first`: the first bot's index.
    pub first: u32,
    /// `--go-stdin`: wait for a line on stdin before the warmup.
    pub go_stdin: bool,
    pub monster: String,
    pub market_area: String,
    pub seed: u64,
    pub duration: Duration,
}

impl Default for ZoneArgs {
    fn default() -> Self {
        Self {
            api: "http://127.0.0.1:7001".to_owned(),
            origin: None,
            bots: 100,
            zones: vec![(0, 0)],
            away: Some((0, -1)),
            market_zone: (0, 0),
            content: PathBuf::from("content/gen/content.bin"),
            setup: 16,
            fight_pct: 50,
            market_pct: 10,
            transfer_pct: 10,
            transfer_every_us: 60_000_000,
            market_every_us: 30_000_000,
            chat_every_us: 30_000_000,
            warmup: Duration::from_secs(10),
            tag: "lbt".to_owned(),
            first: 0,
            go_stdin: false,
            monster: "sproutling".to_owned(),
            market_area: "hearthmere_market".to_owned(),
            seed: 1,
            duration: Duration::from_secs(120),
        }
    }
}

/// `zx:zz`.
fn zone(name: &str, s: &str) -> Result<(i8, i8), String> {
    let (x, z) = s
        .split_once(':')
        .ok_or_else(|| format!("--{name}: want zx:zz, got {s:?}"))?;
    Ok((number(name, x)?, number(name, z)?))
}

fn pct(name: &str, s: &str) -> Result<u32, String> {
    let v: u32 = number(name, s.trim_end_matches('%'))?;
    if v > 100 {
        return Err(format!("--{name}: want 0..=100"));
    }
    Ok(v)
}

/// `90`, `90s`, `2m`, `500ms`.
fn duration(s: &str) -> Result<Duration, String> {
    let (number, unit_ms) = if let Some(n) = s.strip_suffix("ms") {
        (n, 1)
    } else if let Some(n) = s.strip_suffix('s') {
        (n, 1000)
    } else if let Some(n) = s.strip_suffix('m') {
        (n, 60_000)
    } else {
        (s, 1000)
    };
    number
        .parse::<u64>()
        .ok()
        .filter(|&n| n > 0)
        .map(|n| Duration::from_millis(n.saturating_mul(unit_ms)))
        .ok_or_else(|| format!("bad duration {s:?}"))
}

fn number<T: std::str::FromStr>(name: &str, s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("--{name}: bad value {s:?}"))
}

/// `Ok(None)`: help was asked for.
pub fn parse() -> Result<Option<Args>, String> {
    let (mut threads, mut report) = (None, None);
    let mut z = ZoneArgs::default();
    let mut p = lexopt::Parser::from_env();
    let err = |e: lexopt::Error| e.to_string();
    while let Some(arg) = p.next().map_err(err)? {
        let name = match arg {
            Short('h') | Long("help") => return Ok(None),
            Long("go-stdin") => {
                z.go_stdin = true;
                continue;
            }
            Long(name) => name.to_owned(),
            other => return Err(other.unexpected().to_string()),
        };
        let v = p.value().map_err(err)?.string().map_err(err)?;
        match name.as_str() {
            "scenario" if SCENARIOS.contains(&v.as_str()) => {}
            "scenario" => return Err(format!("--scenario: unknown {v:?}")),
            "duration" => z.duration = duration(&v)?,
            "seed" => z.seed = number("seed", &v)?,
            "threads" => threads = Some(number("threads", &v)?),
            "report" => report = Some(PathBuf::from(v)),
            "api" => z.api = v,
            "origin" => z.origin = Some(v),
            "bots" => z.bots = number("bots", &v)?,
            "zones" => {
                z.zones = v
                    .split(',')
                    .map(|s| zone("zones", s.trim()))
                    .collect::<Result<_, _>>()?;
            }
            "away" => {
                z.away = if v == "none" {
                    None
                } else {
                    Some(zone("away", &v)?)
                }
            }
            "market-zone" => z.market_zone = zone("market-zone", &v)?,
            "content" => z.content = PathBuf::from(v),
            "setup" => z.setup = number::<usize>("setup", &v)?.max(1),
            "fight" => z.fight_pct = pct("fight", &v)?,
            "market" => z.market_pct = pct("market", &v)?,
            "transfer" => z.transfer_pct = pct("transfer", &v)?,
            "transfer-every" => z.transfer_every_us = duration(&v)?.as_micros() as u64,
            "market-every" => z.market_every_us = duration(&v)?.as_micros() as u64,
            "chat-every" => z.chat_every_us = duration(&v)?.as_micros() as u64,
            "warmup" => z.warmup = duration(&v)?,
            "tag" => {
                if v.is_empty() || !v.chars().all(|c| c.is_ascii_alphabetic()) || v.len() > 8 {
                    return Err("--tag: 1-8 letters".to_owned());
                }
                z.tag = v.to_ascii_lowercase();
            }
            "first" => z.first = number("first", &v)?,
            "monster" => z.monster = v,
            _ => return Err(format!("unknown option --{name}")),
        }
    }
    if z.zones.is_empty() || z.bots == 0 {
        return Err("--zones and --bots: at least one".to_owned());
    }
    if z.market_pct + z.transfer_pct > 100 {
        return Err("--market + --transfer: at most 100".to_owned());
    }
    Ok(Some(Args {
        threads,
        report,
        zone: z,
    }))
}
