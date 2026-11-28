//! MMO transfer end to end on a running local stack (mmo.md §4.3–§4.4, §7, §19 T1): the real
//! API, worker and two game nodes on real Postgres and Redis, driven like the web client drives
//! them. A character signs in with the e-mailed code, enters, walks through a road gate and
//! back, loses a transfer token to a later `/mmo/enter`, and is moved by a node drain; after
//! each leg the database holds the lease, the zone and the same items and gold.
//!
//! `scripts/transfer-e2e.sh` boots the stack and sets the `STACK_*` variables; without them the
//! test does nothing.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use rb_game_ticket::directory::WORLD_SEED;
use rb_game_ticket::mmo::UID_BLOCK_KEY;
use rb_infra_cache::Cache;
use rb_infra_cache::redis_driver::RedisCache;
use rb_sim_content::Content;
use rb_sim_netcode::zone::{ZONE_PROTO_VERSION, ZoneTransfer, ZoneWelcome, zone_fingerprint};
use rb_sim_netcode::{
    Hello, InputFrame, MsgTag, Reject, decode_control, encode_control, encode_input, peek_tag,
};
use rb_sim_world::zone::terrain::{GateSide, ZoneTerrain};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use tokio_tungstenite::tungstenite::Message;

/// `min_level` of `ow:1:0`.
const RING_1_LEVEL: i16 = 10;
const GOLD: i64 = 1234;

type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// What `scripts/transfer-e2e.sh` booted.
struct Stack {
    /// `http://127.0.0.1:<port>/v1`.
    api: String,
    database: String,
    redis: String,
    /// `REDIS_KEY_PREFIX` of the stack.
    prefix: String,
    /// The worker's log: with no `SMTP_HOST` it writes each mail there.
    mail_log: String,
    /// `(public url, pid)` of each game node.
    nodes: Vec<(String, u32)>,
    content: String,
}

impl Stack {
    fn from_env() -> Option<Self> {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let api = var("STACK_API_URL")?;
        let nodes = var("STACK_NODES")
            .expect("STACK_NODES: url=pid,url=pid")
            .split(',')
            .map(|n| {
                let (url, pid) = n.rsplit_once('=').expect("url=pid");
                (url.to_owned(), pid.parse().expect("pid"))
            })
            .collect();
        Some(Self {
            api,
            database: var("STACK_DATABASE_URL").expect("STACK_DATABASE_URL"),
            redis: var("STACK_REDIS_URL").expect("STACK_REDIS_URL"),
            prefix: var("STACK_REDIS_PREFIX").expect("STACK_REDIS_PREFIX"),
            mail_log: var("STACK_MAIL_LOG").expect("STACK_MAIL_LOG"),
            nodes,
            content: var("STACK_CONTENT").unwrap_or_else(|| {
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../../../../content/gen/content.bin"
                )
                .to_owned()
            }),
        })
    }
}

struct Api {
    http: reqwest::Client,
    base: String,
    token: String,
}

impl Api {
    async fn send(&self, req: reqwest::RequestBuilder) -> (u16, Value) {
        let req = if self.token.is_empty() {
            req
        } else {
            req.bearer_auth(&self.token)
        };
        let res = req.send().await.expect("the API answers");
        let status = res.status().as_u16();
        let body = res.text().await.unwrap_or_default();
        (
            status,
            serde_json::from_str(&body).unwrap_or(Value::String(body)),
        )
    }

    async fn get(&self, path: &str) -> Value {
        let (status, body) = self
            .send(self.http.get(format!("{}{path}", self.base)))
            .await;
        assert!((200..300).contains(&status), "GET {path}: {status} {body}");
        body
    }

    async fn post(&self, path: &str, body: &Value) -> (u16, Value) {
        let req = self
            .http
            .post(format!("{}{path}", self.base))
            .header("Content-Type", "application/json")
            .body(body.to_string());
        self.send(req).await
    }

    async fn post_ok(&self, path: &str, body: &Value) -> Value {
        let (status, out) = self.post(path, body).await;
        assert!((200..300).contains(&status), "POST {path}: {status} {out}");
        out
    }

    async fn enter(&self, character: &str) -> Entry {
        Entry::of(
            &self
                .post_ok("/mmo/enter", &json!({ "characterId": character }))
                .await,
        )
    }

    /// `/mmo/transfer` as `zone-travel.ts` calls it: a save still queued answers 409 and keeps
    /// the token.
    async fn transfer(&self, token: &str) -> Entry {
        for _ in 0..6 {
            let (status, body) = self.post("/mmo/transfer", &json!({ "token": token })).await;
            if status == 200 {
                return Entry::of(&body);
            }
            assert!(
                status == 409 && body["code"] == "OPERATION_IN_PROGRESS",
                "transfer refused: {status} {body}"
            );
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        panic!("the save stayed pending");
    }
}

/// A `ZoneTicketBody`.
#[derive(Debug, Clone)]
struct Entry {
    url: String,
    ticket: Vec<u8>,
    zone: String,
    epoch: i64,
    instance: String,
}

impl Entry {
    fn of(v: &Value) -> Self {
        let s = |x: &Value| x.as_str().expect("a string").to_owned();
        Self {
            url: s(&v["serverUrl"]),
            ticket: base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(s(&v["ticket"]))
                .expect("base64url ticket"),
            zone: s(&v["zone"]["key"]),
            epoch: v["epoch"].as_i64().expect("epoch"),
            instance: s(&v["instanceId"]),
        }
    }
}

/// The text without terminal colour codes.
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The first run of exactly six digits.
fn six_digits(s: &str) -> Option<String> {
    s.split(|c: char| !c.is_ascii_digit())
        .find(|run| run.len() == 6)
        .map(str::to_owned)
}

/// The code of the sign-in mail to `email`, once the worker has sent it.
async fn mailed_code(log: &str, email: &str) -> String {
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        let text = plain(&std::fs::read_to_string(log).unwrap_or_default());
        // The log line of that mail: its recipient, subject and text.
        if let Some(line) = text
            .lines()
            .find(|l| l.contains("mail (log driver)") && l.contains(email))
        {
            let body = &line[line.find("text").expect("a text field")..];
            if let Some(code) = six_digits(body) {
                return code;
            }
        }
        assert!(Instant::now() < until, "no code was mailed (log: {log})");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// Signs a new account in with the e-mailed code and the current legal versions.
async fn sign_in(api: &mut Api, mail_log: &str, run: u128) {
    let email = format!("stack-{run}@example.test");
    let out = api
        .post_ok(
            "/auth/email-otp",
            &json!({ "email": email, "locale": "en" }),
        )
        .await;
    let challenge = out["challenge"]["challengeId"].as_str().unwrap().to_owned();
    let code = mailed_code(mail_log, &email).await;
    let terms = api.get("/legal-documents/TERMS").await["document"]["version"].clone();
    let privacy = api.get("/legal-documents/PRIVACY").await["document"]["version"].clone();
    let out = api
        .post_ok(
            "/auth/email-otp/verify",
            &json!({
                "challengeId": challenge,
                "code": code,
                "consent": { "termsVersion": terms, "privacyVersion": privacy },
                "device": { "deviceId": uuid::Uuid::now_v7().to_string(), "platform": "WEB" },
            }),
        )
        .await;
    out["session"]["accessToken"]
        .as_str()
        .expect("an access token")
        .clone_into(&mut api.token);
}

/// The stack's Redis prefix is new but its database may not be, and item uid blocks come from
/// the counter `mmo:uidblock` alone (§8.6): a fresh counter issues uids the database already
/// holds (docs/deploy.md, a restore without Redis). So the counter is first moved to a run of
/// blocks no item or ledger row has used. Not simply past the highest one: `cargo test` on the
/// same database leaves rows in blocks all over the range.
async fn seed_uid_blocks(stack: &Stack, db: &PgPool, run: u128) {
    const ROOM: i64 = 64;
    let mut start = (run % 16_000_000) as i64 + 1;
    loop {
        let used: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM (SELECT uid FROM items UNION ALL \
             SELECT item_uid FROM character_ledger WHERE item_uid IS NOT NULL) u \
             WHERE (uid >> 40) & 16777215 BETWEEN $1 AND $2)",
        )
        .bind(start)
        .bind(start + ROOM)
        .fetch_one(db)
        .await
        .unwrap();
        if !used {
            break;
        }
        start = (start + 7919) % 16_000_000 + 1;
    }
    let redis = RedisCache::connect(&stack.redis, &stack.prefix)
        .await
        .unwrap();
    redis
        .set(
            UID_BLOCK_KEY,
            (start - 1).to_string().as_bytes(),
            Duration::ZERO,
        )
        .await
        .unwrap();
}

/// A name of letters only, new for each run.
fn name_of(mut run: u128) -> String {
    let mut name = String::from("Stack");
    for _ in 0..9 {
        name.push(char::from(b'a' + (run % 26) as u8));
        run /= 26;
    }
    name
}

/// An open road gate on the `side` of `ow:<zx>:0` toward its neighbour, and a straight walkable
/// run to it from the inside: where the run starts, and the stick that walks it.
fn gate_approach(zx: i32, side: GateSide) -> (f32, f32, i16) {
    let t = ZoneTerrain::generate_overworld(WORLD_SEED, zx, 0);
    let inward: f32 = if side == GateSide::East { -1.0 } else { 1.0 };
    for g in t.gates() {
        if g.side != side {
            continue;
        }
        let run = g.radius + 4.0;
        let open = (0..=(run as i32)).all(|i| {
            (-1..=1).all(|j| t.is_walkable(g.x + inward * (run - i as f32), g.z + j as f32))
        });
        if open {
            let stick = if side == GateSide::East {
                i16::MAX
            } else {
                -i16::MAX
            };
            return (g.x + inward * run, g.z, stick);
        }
    }
    panic!("no open {side:?} gate in ow:{zx}:0");
}

fn hello(content: &Content, ticket: &[u8]) -> Bytes {
    let mut buf = vec![0u8; MsgTag::Hello.max_size()];
    let n = encode_control(
        &Hello {
            proto: ZONE_PROTO_VERSION,
            fingerprint: zone_fingerprint(content.hash),
            ticket,
            resume_tick: None,
            build: 0,
        },
        &mut buf,
    )
    .unwrap();
    buf.truncate(n);
    Bytes::from(buf)
}

/// Joins the room of `entry` and reads to its `ZoneWelcome`; answers the room's tick.
async fn join(content: &Content, entry: &Entry) -> (Ws, u32) {
    let mut ws = tokio_tungstenite::connect_async(&entry.url)
        .await
        .unwrap()
        .0;
    ws.send(Message::Binary(hello(content, &entry.ticket)))
        .await
        .unwrap();
    let welcome = async {
        loop {
            match ws.next().await.expect("open until the welcome").unwrap() {
                Message::Binary(b) if peek_tag(&b) == Ok(MsgTag::Reject) => {
                    panic!("rejected: {:?}", decode_control::<Reject>(&b));
                }
                Message::Binary(b) if peek_tag(&b) == Ok(MsgTag::ZoneWelcome) => {
                    return decode_control::<ZoneWelcome>(&b).unwrap().server_tick;
                }
                Message::Close(c) => panic!("closed before the welcome: {c:?}"),
                _ => {}
            }
        }
    };
    let tick = tokio::time::timeout(Duration::from_secs(60), welcome)
        .await
        .expect("a welcome");
    (ws, tick)
}

/// Holds the stick to `move_x`, tagging inputs from the welcome's tick, for at most `limit`,
/// until the room sends a `ZoneTransfer` and closes. `None`: no transfer in that time.
async fn walk(ws: &mut Ws, welcome: u32, move_x: i16, limit: Duration) -> Option<ZoneTransfer> {
    let frame = InputFrame {
        buttons: 0,
        move_x,
        move_y: 0,
        aim: 0,
    };
    let mut buf = [0u8; 64];
    // Two ticks of lead, so the first frames arrive before their ticks.
    let mut tick = welcome + 2;
    let mut clock = tokio::time::interval(Duration::from_millis(50));
    let end = tokio::time::sleep(limit);
    tokio::pin!(end);
    let mut got = None;
    loop {
        tokio::select! {
            () = &mut end => return got,
            _ = clock.tick() => {
                if got.is_none() {
                    let n = encode_input(&mut buf, tick, 0, &[frame]).unwrap();
                    // A refused send: the room has handed the avatar over; its last frames
                    // are still to be read.
                    let _ = ws.send(Message::Binary(Bytes::copy_from_slice(&buf[..n]))).await;
                    tick += 1;
                }
            }
            m = ws.next() => match m {
                Some(Ok(Message::Binary(b))) if peek_tag(&b) == Ok(MsgTag::ZoneTransfer) => {
                    got = Some(decode_control::<ZoneTransfer>(&b).unwrap());
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return got,
                _ => {}
            }
        }
    }
}

fn transfer_text(m: &ZoneTransfer) -> (String, String) {
    let token = std::str::from_utf8(&m.token).unwrap().to_owned();
    let zone = std::str::from_utf8(&m.zone[..usize::from(m.zone_len)])
        .unwrap()
        .to_owned();
    (token, zone)
}

/// What the database holds of the character.
#[derive(Debug, Clone, PartialEq)]
struct Held {
    epoch: i64,
    seq: i64,
    zone: String,
    x: f32,
    z: f32,
    gold: i64,
    /// `(uid, owner kind, place, slot, base)` of every item the character owns.
    items: Vec<(i64, i16, i16, i16, String)>,
}

async fn held(db: &PgPool, character: uuid::Uuid) -> Held {
    let c = sqlx::query(
        "SELECT lease_epoch, save_seq, zone_key, pos_x, pos_z, gold FROM characters \
         WHERE id = $1",
    )
    .bind(character)
    .fetch_one(db)
    .await
    .unwrap();
    let items = sqlx::query(
        "SELECT uid, owner_kind, place, slot, base FROM items WHERE owner_id = $1 ORDER BY uid",
    )
    .bind(character)
    .fetch_all(db)
    .await
    .unwrap()
    .iter()
    .map(|r| (r.get(0), r.get(1), r.get(2), r.get(3), r.get(4)))
    .collect();
    Held {
        epoch: c.get(0),
        seq: c.get(1),
        zone: c.get(2),
        x: c.get(3),
        z: c.get(4),
        gold: c.get(5),
        items,
    }
}

async fn held_when(db: &PgPool, id: uuid::Uuid, what: &str, ok: impl Fn(&Held) -> bool) -> Held {
    let until = Instant::now() + Duration::from_secs(30);
    loop {
        let h = held(db, id).await;
        if ok(&h) {
            return h;
        }
        assert!(Instant::now() < until, "{what}: the database holds {h:?}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_character_travels_between_zones_on_the_local_stack() {
    let Some(stack) = Stack::from_env() else {
        eprintln!("STACK_API_URL not set (scripts/transfer-e2e.sh): nothing to do");
        return;
    };
    let content = Content::decode(
        &std::fs::read(&stack.content).expect("content.bin; run `pnpm generate:content`"),
    )
    .expect("valid content.bin");
    let db = PgPool::connect(&stack.database).await.unwrap();
    let run = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    seed_uid_blocks(&stack, &db, run).await;
    let mut api = Api {
        http: reqwest::Client::new(),
        base: stack.api.clone(),
        token: String::new(),
    };
    sign_in(&mut api, &stack.mail_log, run).await;
    let made = api
        .post_ok(
            "/mmo/characters",
            &json!({
                "name": name_of(run),
                "class": "warden",
                "look": { "tunic": "tunic_brick", "hair": "hair_ink" },
            }),
        )
        .await;
    let cid = made["id"].as_str().expect("a character id").to_owned();
    let id = uuid::Uuid::parse_str(&cid).unwrap();

    // Set up what play would take hours to reach: the level ring 1 opens at, some gold, and a
    // spot just inside the east road gate of the starting zone.
    let (gx, gz, east) = gate_approach(0, GateSide::East);
    sqlx::query(
        "UPDATE characters SET level = $2, gold = $3, pos_x = $4, pos_z = $5 WHERE id = $1",
    )
    .bind(id)
    .bind(RING_1_LEVEL)
    .bind(GOLD)
    .bind(gx)
    .bind(gz)
    .execute(&db)
    .await
    .unwrap();
    let start = held(&db, id).await;
    assert!(!start.items.is_empty(), "the starter kit");

    // Leg 1: through the east gate of ow:0:0.
    let a = api.enter(&cid).await;
    assert_eq!((a.zone.as_str(), a.epoch), ("ow:0:0", 1));
    let (mut ws, tick) = join(&content, &a).await;
    let msg = walk(&mut ws, tick, east, Duration::from_secs(20))
        .await
        .expect("a ZoneTransfer at the east gate");
    drop(ws);
    let (token, zone) = transfer_text(&msg);
    assert_eq!(zone, "ow:1:0");
    let b = api.transfer(&token).await;
    assert_eq!((b.zone.as_str(), b.epoch), ("ow:1:0", 2));
    assert_ne!(b.instance, a.instance);
    // The lease applied the handoff of epoch 1, or the worker had.
    let after_a = held(&db, id).await;
    assert_eq!(after_a.epoch, 2);
    assert_eq!(after_a.gold, GOLD);
    assert_eq!(after_a.items, start.items);
    assert!(
        after_a.x > gx + 1.0,
        "the walk was saved: x {} from {gx}",
        after_a.x
    );
    // The token is read once.
    let (status, body) = api.post("/mmo/transfer", &json!({ "token": token })).await;
    assert!(status >= 400, "a replayed token: {status} {body}");
    assert_eq!(held(&db, id).await.epoch, 2, "the replay took no lease");

    // Leg 2: arrive in ow:1:0 and walk back west through its gate.
    let (mut ws, tick) = join(&content, &b).await;
    let msg = walk(&mut ws, tick, -i16::MAX, Duration::from_secs(40))
        .await
        .expect("a ZoneTransfer at the west gate of ow:1:0");
    drop(ws);
    let (token, zone) = transfer_text(&msg);
    assert_eq!(zone, "ow:0:0");
    let c = api.transfer(&token).await;
    assert_eq!((c.zone.as_str(), c.epoch), ("ow:0:0", 3));
    let after_b = held(&db, id).await;
    assert_eq!(after_b.epoch, 3);
    assert_eq!(after_b.zone, "ow:1:0", "the handoff of epoch 2");
    assert!(after_b.x > 512.0, "inside ow:1:0: x {}", after_b.x);
    assert_eq!(after_b.gold, GOLD);
    assert_eq!(after_b.items, start.items);

    // Leg 3: through the east gate again (the transfer put the avatar just inside it), but the
    // client enters again instead of spending the token, as after a reload. `/enter` applies
    // the handoff; the token is then worth nothing.
    let (mut ws, tick) = join(&content, &c).await;
    let msg = walk(&mut ws, tick, east, Duration::from_secs(20))
        .await
        .expect("a ZoneTransfer back at the east gate");
    drop(ws);
    let (token, zone) = transfer_text(&msg);
    assert_eq!(zone, "ow:1:0");
    let d = api.enter(&cid).await;
    assert_eq!((d.zone.as_str(), d.epoch), ("ow:0:0", 4));
    let (status, body) = api.post("/mmo/transfer", &json!({ "token": token })).await;
    assert_eq!(status, 409, "a token older than the lease: {body}");
    let after_c = held(&db, id).await;
    assert_eq!(after_c.epoch, 4, "the stale token took no lease");
    assert_eq!(after_c.gold, GOLD);
    assert_eq!(after_c.items, start.items);

    // Leg 4: the node holding the character drains (a deploy): it hands the avatar over, and
    // the other node takes it.
    let (mut ws, tick) = join(&content, &d).await;
    // Presence is set once the avatar is in the world.
    assert!(
        walk(&mut ws, tick, 0, Duration::from_secs(2))
            .await
            .is_none()
    );
    let (_, pid) = stack
        .nodes
        .iter()
        .find(|(url, _)| *url == d.url)
        .expect("the ticket's node is one of STACK_NODES");
    let killed = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let msg = walk(&mut ws, tick + 40, 0, Duration::from_secs(30))
        .await
        .expect("a ZoneTransfer at the drain");
    drop(ws);
    let (token, zone) = transfer_text(&msg);
    assert_eq!(zone, d.zone);
    let e = api.transfer(&token).await;
    assert_eq!((e.zone.as_str(), e.epoch), (d.zone.as_str(), 5));
    assert_ne!(e.url, d.url, "placed on the node that is not draining");
    assert_ne!(e.instance, d.instance);
    let after_d = held(&db, id).await;
    assert_eq!(after_d.epoch, 5);
    assert_eq!(after_d.gold, GOLD);
    assert_eq!(after_d.items, start.items);

    // Play on the second node and drain it too: the save of lease 5 reaches the database
    // through the worker (nobody leases again).
    let (mut ws, tick) = join(&content, &e).await;
    assert!(
        walk(&mut ws, tick, 0, Duration::from_secs(2))
            .await
            .is_none()
    );
    let (_, pid) = stack
        .nodes
        .iter()
        .find(|(url, _)| *url == e.url)
        .expect("the ticket's node is one of STACK_NODES");
    let killed = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    walk(&mut ws, tick + 40, 0, Duration::from_secs(30)).await;
    drop(ws);
    let end = held_when(&db, id, "the worker applies lease 5's save", |h| {
        h.epoch == 5 && h.seq > 0
    })
    .await;
    assert_eq!(end.zone, d.zone);
    assert_eq!(end.gold, GOLD);
    assert_eq!(end.items, start.items);
    let flags: i64 =
        sqlx::query_scalar("SELECT count(*) FROM character_flags WHERE character_id = $1")
            .bind(id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(flags, 0, "no save was refused");
}
