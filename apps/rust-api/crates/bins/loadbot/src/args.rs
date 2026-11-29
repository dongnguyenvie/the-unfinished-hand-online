//! The command line.

use std::path::PathBuf;
use std::time::Duration;

use base64::Engine as _;
use lexopt::prelude::*;

use crate::netem::NetEm;

pub const HELP: &str = "\
rb_bin_loadbot: headless bots over real WebSockets (docs/specs/server.md §5.11).

The node under test runs GAME_DIRECTORY=dev, GAME_DEV_MODE matching the scenario
(arena8 = 1, duel = 2, arena8-sync = 3, open = 4), GAME_TICKET_KEYS with the load bot kid and
GAME_ALLOW_LOADBOT_KEYS=true. Raise `ulimit -n` for large runs.

  --server URL        game node (default ws://127.0.0.1:7000/play)
  --admin URL         admin endpoint, e.g. http://127.0.0.1:7001/metrics (server numbers)
  --server-id ID      the node's GAME_SERVER_ID (required)
  --key BASE64        32-byte Ed25519 seed of the load bot key (or env LOADBOT_KEY)
  --kid N             its key id (default 250)
  --scenario NAME     arena8 | duel | arena8-sync | open (default arena8)
  --rooms N           rooms (ramp: the upper limit) (default 1)
  --ramp R            add R rooms per second until --rooms or the server budget breaks
  --step-every DUR    budget check period while ramping (default 10s, needs --admin)
  --duration DUR      run length (default 120s)
  --verify-bots K     K bots run the full client and check state hashes (default 0)
  --rematch           when a match ends, its bots join a fresh one (soak runs past the match length)
  --input KIND        random | circle | idle (default random)
  --seed N            match ids and inputs (default 1)
  --threads N         runtime threads (default: cores)
  --net-rtt MS        verify bots only: a TCP-like path with this round trip (default 0)
  --net-jitter MS     up to this much more each way (default 0)
  --net-loss PCT      % of messages each way resent by TCP: one RTT + 20 ms later, holding
                      the ones behind (default 0)
  --report PATH       write the JSON report here (default: stdout)
  --hdr-out PREFIX    also write PREFIX-rtt.hgrm and PREFIX-frame-gap.hgrm

--scenario zone (mmo.md T2): characters through the REST API with the debug kit on
(DEBUG_TOOLS=1, a debug-tools build, AUTH_EMAIL_OTP, TRUST_PROXY_HOPS=1); --server-id and --key
are not used. `pnpm load:zone` starts the stack and runs this.

  --api URL           the API root (default http://127.0.0.1:7001)
  --origin URL        the Origin of the game socket, one of GAME_ALLOWED_ORIGINS (default none)
  --bots N            bots (default 100)
  --zones LIST        home zones, the bots split evenly: zx:zz,... (default 0:0)
  --away ZONE         transfer bots travel between home and this zone (default 0:-1)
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
    /// Copied from [`Args`].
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub name: &'static str,
    /// The mode id the node must create.
    pub mode: u16,
    pub bots_per_room: u8,
}

/// The match scenarios. The overworld zone (mode 5) is `--scenario zone` ([`ZoneArgs`]): its bots
/// sign in and enter through the REST API (`/v1/mmo/enter`) instead of signing their own tickets,
/// so it is not a row here. Dungeons, raids, arenas and rifts have no scenario.
const SCENARIOS: [Scenario; 4] = [
    Scenario {
        name: "arena8",
        mode: 1,
        bots_per_room: 8,
    },
    Scenario {
        name: "duel",
        mode: 2,
        bots_per_room: 2,
    },
    Scenario {
        name: "arena8-sync",
        mode: 3,
        bots_per_room: 8,
    },
    // The drop-in room (docs/specs/open-room.md): every bot takes a slot over.
    Scenario {
        name: "open",
        mode: 4,
        bots_per_room: 8,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    Random,
    Circle,
    Idle,
}

#[derive(Clone, Debug)]
pub struct Args {
    pub server: String,
    pub admin: Option<String>,
    pub server_id: String,
    pub key: [u8; 32],
    pub kid: u8,
    pub scenario: Scenario,
    pub rooms: u32,
    /// Rooms per second.
    pub ramp: Option<f64>,
    pub step_every: Duration,
    pub duration: Duration,
    pub verify_bots: u32,
    pub rematch: bool,
    pub input: InputKind,
    pub seed: u64,
    pub threads: Option<usize>,
    pub report: Option<PathBuf>,
    pub hdr_out: Option<String>,
    /// The path in front of the verify bots.
    pub net: NetEm,
    /// `--scenario zone`: the zone run instead of a match scenario.
    pub zone: Option<ZoneArgs>,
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

fn seed32(s: &str) -> Result<[u8; 32], String> {
    base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .ok()
        .and_then(|raw| raw.try_into().ok())
        // The value is a secret: it is not echoed.
        .ok_or_else(|| "--key: want 32 bytes in base64".to_owned())
}

/// `150` or `150ms`, in µs.
fn millis(name: &str, s: &str) -> Result<u64, String> {
    let ms: f64 = number(name, s.trim_end_matches("ms"))?;
    if !(ms.is_finite() && (0.0..=10_000.0).contains(&ms)) {
        return Err(format!("--{name}: want 0..=10000 ms"));
    }
    Ok((ms * 1000.0) as u64)
}

fn number<T: std::str::FromStr>(name: &str, s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("--{name}: bad value {s:?}"))
}

/// `Ok(None)`: help was asked for.
pub fn parse() -> Result<Option<Args>, String> {
    let mut a = Args {
        server: "ws://127.0.0.1:7000/play".to_owned(),
        admin: None,
        server_id: String::new(),
        key: [0; 32],
        kid: 250,
        scenario: SCENARIOS[0],
        rooms: 1,
        ramp: None,
        step_every: Duration::from_secs(10),
        duration: Duration::from_secs(120),
        verify_bots: 0,
        rematch: false,
        input: InputKind::Random,
        seed: 1,
        threads: None,
        report: None,
        hdr_out: None,
        net: NetEm::default(),
        zone: None,
    };
    let mut z = ZoneArgs::default();
    let mut key = None;
    let mut p = lexopt::Parser::from_env();
    let err = |e: lexopt::Error| e.to_string();
    while let Some(arg) = p.next().map_err(err)? {
        let name = match arg {
            Short('h') | Long("help") => return Ok(None),
            Long("rematch") => {
                a.rematch = true;
                continue;
            }
            Long("go-stdin") => {
                z.go_stdin = true;
                continue;
            }
            Long(name) => name.to_owned(),
            other => return Err(other.unexpected().to_string()),
        };
        let v = p.value().map_err(err)?.string().map_err(err)?;
        match name.as_str() {
            "server" => a.server = v,
            "admin" => a.admin = Some(v),
            "server-id" => a.server_id = v,
            "key" => key = Some(v),
            "kid" => a.kid = number("kid", &v)?,
            "scenario" if v == "zone" => a.zone = Some(ZoneArgs::default()),
            "scenario" => {
                a.zone = None;
                a.scenario = SCENARIOS
                    .into_iter()
                    .find(|s| s.name == v)
                    .ok_or_else(|| format!("--scenario: unknown {v:?}"))?;
            }
            "rooms" => a.rooms = number("rooms", &v)?,
            "ramp" => {
                let r: f64 = number("ramp", v.trim_end_matches("/s"))?;
                if !(r.is_finite() && r > 0.0) {
                    return Err("--ramp: want a rate above 0".to_owned());
                }
                a.ramp = Some(r);
            }
            "step-every" => a.step_every = duration(&v)?,
            "duration" => a.duration = duration(&v)?,
            "verify-bots" => a.verify_bots = number("verify-bots", &v)?,
            "input" => {
                a.input = match v.as_str() {
                    "random" => InputKind::Random,
                    "circle" => InputKind::Circle,
                    "idle" => InputKind::Idle,
                    _ => return Err(format!("--input: unknown {v:?}")),
                };
            }
            "seed" => a.seed = number("seed", &v)?,
            "threads" => a.threads = Some(number("threads", &v)?),
            "report" => a.report = Some(PathBuf::from(v)),
            "hdr-out" => a.hdr_out = Some(v),
            "net-rtt" => a.net.rtt_us = millis("net-rtt", &v)?,
            "net-jitter" => a.net.jitter_us = millis("net-jitter", &v)?,
            "net-loss" => {
                let pct: f64 = number("net-loss", v.trim_end_matches('%'))?;
                if !(pct.is_finite() && (0.0..=100.0).contains(&pct)) {
                    return Err("--net-loss: want 0..=100".to_owned());
                }
                a.net.loss_bp = (pct * 100.0).round() as u64;
            }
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
    if a.zone.is_some() {
        if z.zones.is_empty() || z.bots == 0 {
            return Err("--zones and --bots: at least one".to_owned());
        }
        if z.market_pct + z.transfer_pct > 100 {
            return Err("--market + --transfer: at most 100".to_owned());
        }
        z.seed = a.seed;
        z.duration = a.duration;
        a.zone = Some(z);
        return Ok(Some(a));
    }
    let key = key
        .or_else(|| std::env::var("LOADBOT_KEY").ok())
        .ok_or("--key (or LOADBOT_KEY) is required")?;
    a.key = seed32(&key)?;
    if a.server_id.is_empty() {
        return Err("--server-id is required".to_owned());
    }
    if a.rooms == 0 {
        return Err("--rooms: at least 1".to_owned());
    }
    Ok(Some(a))
}
