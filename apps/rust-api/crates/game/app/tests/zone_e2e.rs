//! MMO P9 (mmo.md §4.3–§4.4): a character enters a zone room with a v2 ticket, plays, is saved
//! when the node drains (save and handoff), and enters again on a second node with the next
//! lease epoch, built from that handoff as `/enter` builds it. Fake ports stand in for Redis and
//! the save queue; the node, shards, sockets and saves are the real ones.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use rb_game_app::adapters::{NoopReplayStore, TicketJoinVerifier};
use rb_game_host::{
    CharacterSource, HandoffStore, HostConfig, MatchResultSink, MatchSpec, OpenRoom, PortError,
    Presence, Providers, RoomDirectory, Runtimes, SaveSink, ServerStatus, UidBlocks, ZoneProviders,
};
use rb_game_net::{SessionConfig, WsConfig};
use rb_game_room::{MatchResult, RoomDefaults};
use rb_game_shard::ShardConfig;
use rb_game_ticket::directory::{WORLD_SEED, ZoneSpecDto};
use rb_game_ticket::mmo::{
    BAR_SIZE, CharacterDto, CharacterSaveDto, CharacterSavePairDto, CharacterStateDto,
    FILL_AT_LOAD, JourneyDto, LookDto, SaveReason, TallyDto,
};
use rb_game_ticket::{
    JoinClaims, TICKET_EXPIRY_MS, TicketSigner, TicketVerifier, ZONE_SLOT, ZoneClaims,
};
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::zone::{ZONE_PROTO_VERSION, ZoneWelcome, zone_fingerprint};
use rb_sim_netcode::{
    Hello, InputFrame, MatchId, MsgTag, Reject, decode_control, encode_control, encode_input,
    peek_tag,
};
use rb_sim_world::zone::terrain::ZoneTerrain;
use tokio_tungstenite::tungstenite::Message;

const SERVER: &str = "zone-node";
const ZONE_MODE: u16 = 5;
const INSTANCE: [u8; 16] = [0x5A; 16];
const CHARACTER: &str = "00000000-0000-4000-8000-0000000000c1";
const USER: &str = "00000000-0000-4000-8000-0000000000a1";

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

fn free_addr() -> SocketAddr {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap()
}

fn content() -> &'static ContentDb {
    &bundle().db
}

fn bundle() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../../content/gen/content.bin"
        );
        let bytes = std::fs::read(path)
            .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
        Content::decode(&bytes).expect("valid content.bin")
    })
}

/// Open ground in `ow:0:0` with room to walk east (as the node builds that zone).
fn spawn() -> (f32, f32) {
    static AT: OnceLock<(f32, f32)> = OnceLock::new();
    *AT.get_or_init(|| {
        let t = ZoneTerrain::generate_overworld(WORLD_SEED, 0, 0);
        for r in 0..200 {
            for k in 0..8 {
                let x = (k as f32 - 4.0) * r as f32 * 0.5;
                let z = r as f32 * 0.5;
                if (-3..=12).all(|i| (-3..=3).all(|j| t.is_walkable(x + i as f32, z + j as f32))) {
                    return (x, z);
                }
            }
        }
        panic!("no open ground");
    })
}

fn uuid_bytes(s: &str) -> [u8; 16] {
    *uuid::Uuid::parse_str(s).unwrap().as_bytes()
}

/// What Redis and the save queue would hold, shared by both nodes.
#[derive(Default)]
struct Backend {
    /// `mmo:char:<id>:<epoch>`.
    chars: Mutex<HashMap<(String, u64), CharacterDto>>,
    saves: Mutex<Vec<CharacterSaveDto>>,
    /// `mmo:hand:<id>`.
    hand: Mutex<Option<CharacterSaveDto>>,
    /// `+<char>` online, `-<char>` offline, in order.
    presence: Mutex<Vec<String>>,
    uid: AtomicU64,
}

struct Fake(Arc<Backend>);

#[async_trait::async_trait]
impl CharacterSource for Fake {
    async fn load(&self, id: &[u8; 16], epoch: u64) -> Result<Option<CharacterDto>, PortError> {
        let id = uuid::Uuid::from_bytes(*id).to_string();
        Ok(self.0.chars.lock().unwrap().get(&(id, epoch)).cloned())
    }
}

#[async_trait::async_trait]
impl SaveSink for Fake {
    async fn save(&self, save: &CharacterSaveDto) -> Result<(), PortError> {
        self.0.saves.lock().unwrap().push(save.clone());
        Ok(())
    }

    async fn save_pair(&self, pair: &CharacterSavePairDto) -> Result<(), PortError> {
        let mut s = self.0.saves.lock().unwrap();
        s.push(pair.a.clone());
        s.push(pair.b.clone());
        Ok(())
    }
}

#[async_trait::async_trait]
impl HandoffStore for Fake {
    async fn put(&self, save: &CharacterSaveDto, _ttl: Duration) -> Result<(), PortError> {
        *self.0.hand.lock().unwrap() = Some(save.clone());
        Ok(())
    }
}

#[async_trait::async_trait]
impl Presence for Fake {
    async fn online(&self, c: &str, _u: &str, _ttl: Duration) -> Result<(), PortError> {
        let mut p = self.0.presence.lock().unwrap();
        // Refreshes repeat it; one entry per stay is enough here.
        if p.last().map(String::as_str) != Some(&format!("+{c}")) {
            p.push(format!("+{c}"));
        }
        Ok(())
    }
    async fn offline(&self, c: &str, _u: &str) -> Result<(), PortError> {
        self.0.presence.lock().unwrap().push(format!("-{c}"));
        Ok(())
    }
}

#[async_trait::async_trait]
impl UidBlocks for Fake {
    async fn take(&self) -> Result<u64, PortError> {
        Ok(self.0.uid.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// `game:match:<instance>` as `rb_mod_zones` writes it: the starting zone, channel 1.
struct ZoneDirectory;

#[async_trait::async_trait]
impl RoomDirectory for ZoneDirectory {
    async fn match_spec(&self, id: &MatchId) -> Result<Option<MatchSpec>, PortError> {
        Ok((id.0 == INSTANCE).then(|| MatchSpec {
            match_id: *id,
            mode: ZONE_MODE,
            seed: 42,
            server_id: SERVER.to_owned(),
            roster: Vec::new(),
            bots: 0,
            created_unix_ms: 0,
            zone: Some(ZoneSpecDto {
                zone_key: "ow:0:0".to_owned(),
                realm: 1,
                tier: 1,
                channel: 1,
                kind: 0,
                world_seed: WORLD_SEED,
            }),
        }))
    }
    async fn heartbeat(&self, _s: &ServerStatus, _ttl: Duration) -> Result<(), PortError> {
        Ok(())
    }
    async fn open_room(
        &self,
        _id: &MatchId,
        _room: Option<&OpenRoom>,
        _ttl: Duration,
    ) -> Result<(), PortError> {
        Ok(())
    }
}

struct NoResults;

#[async_trait::async_trait]
impl MatchResultSink for NoResults {
    async fn record(&self, _r: &MatchResult) -> Result<(), PortError> {
        Ok(())
    }
}

struct Node {
    ws: String,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Node {
    fn start(signer: &TicketSigner, backend: &Arc<Backend>) -> Self {
        let verifier = TicketVerifier::new(SERVER, &[(1, signer.public_key())]).unwrap();
        let ws_addr = free_addr();
        let admin = free_addr();
        let fake = || Arc::new(Fake(backend.clone()));
        let providers = Providers {
            verifier: Arc::new(TicketJoinVerifier(verifier)),
            directory: Arc::new(ZoneDirectory),
            results: Arc::new(NoResults),
            replays: Arc::new(NoopReplayStore),
            unix_ms: Arc::new(unix_ms),
            zones: Some(ZoneProviders {
                characters: fake(),
                saves: fake(),
                handoff: fake(),
                presence: fake(),
                uids: fake(),
                content: content(),
                content_hash: bundle().hash,
                afk_xp: false,
                social: None,
            }),
        };
        let cfg = HostConfig {
            server_id: SERVER.to_owned(),
            region: "local".to_owned(),
            public_url: format!("ws://{ws_addr}/play"),
            ws: WsConfig::new(ws_addr),
            session: SessionConfig::default(),
            admin_bind: admin,
            shards: vec![ShardConfig::new(0)],
            modes: rb_game_app::modes::MODES,
            room_defaults: RoomDefaults::default(),
            drain_grace: Duration::from_secs(3),
        };
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .unwrap();
            let h = rt.handle().clone();
            rt.block_on(rb_game_host::run(
                cfg,
                providers,
                Runtimes {
                    io: h.clone(),
                    side: h,
                },
                async {
                    let _ = stop_rx.await;
                },
            ))
            .unwrap();
        });
        let until = Instant::now() + Duration::from_secs(10);
        while std::net::TcpStream::connect(admin).is_err() {
            assert!(Instant::now() < until, "node did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        Self {
            ws: format!("ws://{ws_addr}/play"),
            stop: Some(stop_tx),
            thread: Some(thread),
        }
    }

    /// Drains the node (every avatar gets its `Drain` save) and waits until it stopped.
    fn stop(&mut self) {
        if let Some(s) = self.stop.take() {
            let _ = s.send(());
        }
        if let Some(t) = self.thread.take() {
            t.join().unwrap();
        }
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The ticket `/enter` mints (M12): v2, slot `ZONE_SLOT`, the character and its lease.
fn zone_ticket(signer: &TicketSigner, epoch: u64) -> Vec<u8> {
    let claims = JoinClaims {
        match_id: INSTANCE,
        user_id: uuid_bytes(USER),
        slot: ZONE_SLOT,
        exp_unix_ms: unix_ms() + TICKET_EXPIRY_MS,
        zone: Some(ZoneClaims {
            character_id: uuid_bytes(CHARACTER),
            lease_epoch: epoch,
        }),
    };
    signer.sign(&claims, SERVER, epoch)
}

fn hello(ticket: &[u8]) -> Bytes {
    let mut buf = vec![0u8; MsgTag::Hello.max_size()];
    let n = encode_control(
        &Hello {
            proto: ZONE_PROTO_VERSION,
            fingerprint: zone_fingerprint(bundle().hash),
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

/// A level 3 character of the first class in the starting zone.
fn new_character(epoch: u64) -> CharacterDto {
    let class = content().classes.get(0).expect("a class").key.clone();
    CharacterDto {
        character_id: CHARACTER.to_owned(),
        user_id: USER.to_owned(),
        name: "Wren".to_owned(),
        class,
        look: LookDto::default(),
        realm: 1,
        account_max_level: 3,
        lease_epoch: epoch,
        state: CharacterStateDto {
            level: 3,
            xp: 17,
            gold: 1234,
            skill_ranks: BTreeMap::new(),
            bonus_points: 0,
            // Every point of two levels, unspent.
            stat_points: 10,
            attributes: BTreeMap::new(),
            mastery_level: 0,
            mastery_xp: 0,
            mastery_board: BTreeMap::new(),
            loadouts: Vec::new(),
            world_tier: 1,
            rested_xp: 0,
            rest: Default::default(),
            bar: vec![None; BAR_SIZE],
            materials: BTreeMap::new(),
            gems: BTreeMap::new(),
            potions: 3,
            potion_tier: 1,
            journey: JourneyDto::default(),
            flags: Vec::new(),
            tally: TallyDto::default(),
            faction: None,
            pk_mode: 0,
            pk_points: 0,
            pk_decay_s: 0,
            zone_key: "ow:0:0".to_owned(),
            pos_x: spawn().0,
            pos_z: spawn().1,
            hp: FILL_AT_LOAD,
            resource: -1,
            played_s: 100,
        },
        items: Vec::new(),
        stash: Vec::new(),
        quests: Vec::new(),
        done_quests: Vec::new(),
        vendettas: Vec::new(),
        party_id: None,
        guild_id: None,
        mail: Vec::new(),
    }
}

/// `/enter` with a handoff (M18): the next lease of the character, with the handed-off state.
fn reentered(prev: &CharacterDto, hand: &CharacterSaveDto) -> CharacterDto {
    let mut c = prev.clone();
    c.lease_epoch = hand.epoch + 1;
    c.state = hand.state.clone();
    c.items = hand.items.clone();
    c.stash = hand.stash.clone();
    c
}

type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Joins with `ticket`, waits until the avatar is in the world (presence online) and the
/// `ZoneWelcome`, then holds the stick to `move_x` for `ms`, tagging inputs from the welcome's
/// tick (the room applies each frame at its tick). The socket comes back open: the node's drain
/// saves the avatar.
async fn play(url: &str, ticket: &[u8], backend: &Backend, move_x: i16, ms: u64) -> Ws {
    let mut ws = tokio_tungstenite::connect_async(url).await.unwrap().0;
    ws.send(Message::Binary(hello(ticket))).await.unwrap();
    let online = format!("+{CHARACTER}");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    let mut welcome_tick = None;
    let mut entered = false;
    while !entered || welcome_tick.is_none() {
        entered |= {
            let mut p = backend.presence.lock().unwrap();
            let at = p.iter().position(|e| *e == online);
            at.map(|i| p.remove(i)).is_some()
        };
        assert!(
            tokio::time::Instant::now() < deadline,
            "never entered the world"
        );
        if let Ok(Some(m)) = tokio::time::timeout(Duration::from_millis(20), ws.next()).await {
            match m.unwrap() {
                Message::Binary(b) if peek_tag(&b) == Ok(MsgTag::Reject) => {
                    panic!("rejected: {:?}", decode_control::<Reject>(&b));
                }
                Message::Binary(b) if peek_tag(&b) == Ok(MsgTag::ZoneWelcome) => {
                    welcome_tick = Some(decode_control::<ZoneWelcome>(&b).unwrap().server_tick);
                }
                Message::Close(c) => panic!("closed before entering: {c:?}"),
                _ => {}
            }
        }
    }
    let frame = InputFrame {
        buttons: 0,
        move_x,
        move_y: 0,
        aim: 0,
    };
    let mut buf = [0u8; 64];
    let until = tokio::time::Instant::now() + Duration::from_millis(ms);
    // Two ticks of lead, so the first frames arrive before their ticks.
    let mut tick = welcome_tick.unwrap_or(0) + 2;
    while tokio::time::Instant::now() < until {
        let n = encode_input(&mut buf, tick, 0, &[frame]).unwrap();
        ws.send(Message::Binary(Bytes::copy_from_slice(&buf[..n])))
            .await
            .unwrap();
        tick += 1;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    ws
}

fn wait_for<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(v) = f() {
            return v;
        }
        assert!(Instant::now() < until, "{what} did not happen");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn last_save(b: &Backend, epoch: u64) -> Option<CharacterSaveDto> {
    b.saves
        .lock()
        .unwrap()
        .iter()
        .rev()
        .find(|s| s.epoch == epoch)
        .cloned()
}

/// Enter → play → drain save and handoff → enter again (next epoch, from the handoff) → save.
#[test]
fn enter_play_save_reenter() {
    let signer = TicketSigner::from_seed(1, &[9u8; 32]);
    let backend = Arc::new(Backend::default());
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();

    // Lease 1 on node A.
    let first = new_character(1);
    backend
        .chars
        .lock()
        .unwrap()
        .insert((CHARACTER.to_owned(), 1), first.clone());
    let mut a = Node::start(&signer, &backend);
    let ws = rt.block_on(play(
        &a.ws,
        &zone_ticket(&signer, 1),
        &backend,
        i16::MAX,
        1500,
    ));
    a.stop();
    drop(ws);

    let s1 = last_save(&backend, 1).expect("a save of lease 1");
    assert_eq!(s1.reason, SaveReason::Drain);
    assert!(s1.seq >= 1);
    let hand = backend
        .hand
        .lock()
        .unwrap()
        .clone()
        .expect("a handoff at drain");
    assert_eq!(hand, s1, "the handoff is the last save");
    assert_eq!(s1.state.gold, 1234);
    assert_eq!(s1.state.level, 3);
    // Walking may earn xp (a discovery, P7); it is never lost.
    assert!(s1.state.xp >= 17);
    assert_eq!(s1.state.potions, 3);
    assert_eq!(s1.state.zone_key, "ow:0:0");
    assert!(s1.state.played_s >= 100);
    assert!(s1.state.hp > 0, "saved alive with its life");
    assert!(
        s1.state.pos_x > first.state.pos_x + 1.0,
        "played: walked east from {} to {}",
        first.state.pos_x,
        s1.state.pos_x
    );
    assert!(
        backend
            .presence
            .lock()
            .unwrap()
            .contains(&format!("-{CHARACTER}")),
        "offline after the drain"
    );

    // Lease 2 on node B, built from the handoff as `/enter` builds it.
    let second = reentered(&first, &hand);
    assert_eq!(second.lease_epoch, 2);
    backend
        .chars
        .lock()
        .unwrap()
        .insert((CHARACTER.to_owned(), 2), second);
    let mut b = Node::start(&signer, &backend);
    let ws = rt.block_on(play(&b.ws, &zone_ticket(&signer, 2), &backend, 0, 300));
    b.stop();
    drop(ws);

    let s2 = wait_for("a save of lease 2", || last_save(&backend, 2));
    assert_eq!(s2.reason, SaveReason::Drain);
    assert_eq!(s2.seq, 1, "seq restarts with the lease");
    assert_eq!(s2.state.gold, s1.state.gold);
    assert_eq!(s2.state.level, s1.state.level);
    assert_eq!(s2.state.xp, s1.state.xp);
    assert_eq!(s2.state.potions, s1.state.potions);
    assert_eq!(
        (s2.state.pos_x, s2.state.pos_z),
        (s1.state.pos_x, s1.state.pos_z),
        "back where it was saved"
    );
    assert!(s2.state.played_s >= s1.state.played_s);
    assert!(backend.saves.lock().unwrap().iter().all(|s| s.epoch <= 2));
}
