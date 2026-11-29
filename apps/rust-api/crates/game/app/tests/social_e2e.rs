//! MMO P14 (mmo.md §11, M11): the social bus on a real node (shards, sockets, saves) with the
//! real pubsub adapter over the in-memory driver. Two characters in one zone room:
//! whispers (bus and `ChatSend`), party and guild fan-out learned from `PartyChanged` /
//! `GuildChanged`, local say, the mute check, the `chat.log` batch, and kicks (replaced and
//! banned) that save, write the handoff and only then clear presence (the P20 kick window).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use rb_game_app::adapters::{NoopReplayStore, PubSubSocial, TicketJoinVerifier};
use rb_game_host::{
    CharacterSource, ChatLog, ChatLogLine, HandoffStore, HostConfig, MatchResultSink, MatchSpec,
    Mutes, OpenRoom, PortError, Presence, Providers, RoomDirectory, Runtimes, SaveSink,
    ServerStatus, SocialProviders, UidBlocks, ZoneProviders,
};
use rb_game_net::{SessionConfig, WsConfig};
use rb_game_room::{MatchResult, RoomDefaults};
use rb_game_shard::ShardConfig;
use rb_game_ticket::ZoneClaims;
use rb_game_ticket::directory::{WORLD_SEED, ZoneSpecDto};
use rb_game_ticket::mmo::{
    BAR_SIZE, CharacterDto, CharacterSaveDto, CharacterSavePairDto, CharacterStateDto, ChatBusDto,
    FILL_AT_LOAD, JourneyDto, LookDto, SaveReason, TallyDto, TransferDto, kick_channel,
    party_channel, whisper_channel,
};
use rb_game_ticket::{JoinClaims, TICKET_EXPIRY_MS, TicketSigner, TicketVerifier, ZONE_SLOT};
use rb_infra_pubsub::PubSub;
use rb_infra_pubsub::memory::MemoryPubSub;
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::zone::{ZONE_PROTO_VERSION, zone_fingerprint};
use rb_sim_netcode::{
    Chat, ChatChannel, ChatSend, Hello, Kick, KickReason, MatchId, MsgTag, Reject, decode_control,
    encode_control, peek_tag,
};
use rb_sim_world::zone::terrain::ZoneTerrain;
use tokio_tungstenite::tungstenite::Message;

const SERVER: &str = "social-node";
const ZONE_MODE: u16 = 5;
const INSTANCE: [u8; 16] = [0x5B; 16];
const C1: &str = "00000000-0000-4000-8000-0000000000c1";
const C2: &str = "00000000-0000-4000-8000-0000000000c2";
const U1: &str = "00000000-0000-4000-8000-0000000000a1";
const U2: &str = "00000000-0000-4000-8000-0000000000a2";
const PARTY: &str = "00000000-0000-4000-8000-0000000000f1";
const GUILD: &str = "00000000-0000-4000-8000-0000000000f2";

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

fn content() -> &'static ContentDb {
    &bundle().db
}

/// Open ground in `ow:0:0` (as the node builds that zone).
fn spawn() -> (f32, f32) {
    static AT: OnceLock<(f32, f32)> = OnceLock::new();
    *AT.get_or_init(|| {
        let t = ZoneTerrain::generate_overworld(WORLD_SEED, 0, 0);
        for r in 0..200 {
            for k in 0..8 {
                let x = (k as f32 - 4.0) * r as f32 * 0.5;
                let z = r as f32 * 0.5;
                if (-3..=3).all(|i| (-3..=3).all(|j| t.is_walkable(x + i as f32, z + j as f32))) {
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

/// What Redis and the queue would hold.
#[derive(Default)]
struct Backend {
    chars: Mutex<HashMap<(String, u64), CharacterDto>>,
    saves: Mutex<Vec<CharacterSaveDto>>,
    /// `hand <char>`, `+<char>` online and `-<char>` offline, in order.
    events: Mutex<Vec<String>>,
    hand: Mutex<HashMap<String, CharacterSaveDto>>,
    muted: Mutex<HashSet<String>>,
    log: Mutex<Vec<ChatLogLine>>,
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
        // A slow cache: presence must still wait for this.
        tokio::time::sleep(Duration::from_millis(300)).await;
        self.0
            .hand
            .lock()
            .unwrap()
            .insert(save.character_id.clone(), save.clone());
        self.0
            .events
            .lock()
            .unwrap()
            .push(format!("hand {}", save.character_id));
        Ok(())
    }

    async fn put_transfer(
        &self,
        token: &str,
        transfer: &TransferDto,
        _ttl: Duration,
    ) -> Result<(), PortError> {
        let _ = (token, transfer);
        Ok(())
    }
}

#[async_trait::async_trait]
impl Presence for Fake {
    async fn online(&self, c: &str, _u: &str, _ttl: Duration) -> Result<(), PortError> {
        let mut p = self.0.events.lock().unwrap();
        if !p.contains(&format!("+{c}")) {
            p.push(format!("+{c}"));
        }
        Ok(())
    }
    async fn offline(&self, c: &str, _u: &str) -> Result<(), PortError> {
        self.0.events.lock().unwrap().push(format!("-{c}"));
        Ok(())
    }
}

#[async_trait::async_trait]
impl UidBlocks for Fake {
    async fn take(&self, _: MatchId) -> Result<u64, PortError> {
        Ok(self.0.uid.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

#[async_trait::async_trait]
impl Mutes for Fake {
    async fn muted(&self, user_id: &str) -> Result<bool, PortError> {
        Ok(self.0.muted.lock().unwrap().contains(user_id))
    }
}

#[async_trait::async_trait]
impl ChatLog for Fake {
    async fn append(&self, lines: &[ChatLogLine]) -> Result<(), PortError> {
        self.0.log.lock().unwrap().extend_from_slice(lines);
        Ok(())
    }
}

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
                key_affixes: Vec::new(),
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
    fn start(signer: &TicketSigner, backend: &Arc<Backend>, bus: Arc<dyn PubSub>) -> Self {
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
                social: Some(SocialProviders {
                    bus: Arc::new(PubSubSocial(bus)),
                    mutes: fake(),
                    log: fake(),
                }),
            }),
        };
        let cfg = HostConfig {
            server_id: SERVER.to_owned(),
            region: "local".to_owned(),
            public_url: format!("ws://{ws_addr}/play"),
            ws: WsConfig::new(ws_addr),
            session: SessionConfig {
                idle_timeout: Duration::from_secs(60),
                // Room for the test's lines without waiting for the bucket.
                chat_rate: (20, 20),
                ..SessionConfig::default()
            },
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
}

impl Drop for Node {
    fn drop(&mut self) {
        if let Some(s) = self.stop.take() {
            let _ = s.send(());
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn ticket(signer: &TicketSigner, character: &str, user: &str, epoch: u64) -> Vec<u8> {
    let claims = JoinClaims {
        match_id: INSTANCE,
        user_id: uuid_bytes(user),
        slot: ZONE_SLOT,
        exp_unix_ms: unix_ms() + TICKET_EXPIRY_MS,
        zone: Some(ZoneClaims {
            character_id: uuid_bytes(character),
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

fn character(id: &str, user: &str, name: &str, epoch: u64) -> CharacterDto {
    let class = content().classes.get(0).expect("a class").key.clone();
    CharacterDto {
        character_id: id.to_owned(),
        user_id: user.to_owned(),
        name: name.to_owned(),
        class,
        look: LookDto::default(),
        realm: 1,
        account_max_level: 3,
        lease_epoch: epoch,
        state: CharacterStateDto {
            level: 3,
            xp: 17,
            gold: 50,
            skill_ranks: BTreeMap::new(),
            bonus_points: 0,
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
        guild_house: None,
        reputation: 0,
        guild_rank: 0,
        mail: Vec::new(),
        market_open: 0,
        entry: None,
    }
}

type Ws =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Joins and waits until the avatar is in the world (presence online).
async fn enter(url: &str, ticket: &[u8], backend: &Backend, character: &str) -> Ws {
    let mut ws = tokio_tungstenite::connect_async(url).await.unwrap().0;
    ws.send(Message::Binary(hello(ticket))).await.unwrap();
    let online = format!("+{character}");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    while !backend.events.lock().unwrap().contains(&online) {
        assert!(tokio::time::Instant::now() < deadline, "never entered");
        if let Ok(Some(m)) = tokio::time::timeout(Duration::from_millis(20), ws.next()).await {
            match m.unwrap() {
                Message::Binary(b) if peek_tag(&b) == Ok(MsgTag::Reject) => {
                    panic!("rejected: {:?}", decode_control::<Reject>(&b));
                }
                Message::Close(c) => panic!("closed before entering: {c:?}"),
                _ => {}
            }
        }
    }
    ws
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Line {
    channel: ChatChannel,
    from_character: [u8; 16],
    from: String,
    guild_tag: String,
    text: String,
}

/// The next chat line within `ms`, skipping other frames.
async fn next_line(ws: &mut Ws, ms: u64) -> Option<Line> {
    let until = tokio::time::Instant::now() + Duration::from_millis(ms);
    loop {
        let left = until.saturating_duration_since(tokio::time::Instant::now());
        let m = tokio::time::timeout(left, ws.next()).await.ok()??.ok()?;
        if let Message::Binary(b) = m
            && peek_tag(&b) == Ok(MsgTag::Chat)
        {
            let c: Chat<'_> = decode_control(&b).unwrap();
            return Some(Line {
                channel: c.channel,
                from_character: c.from_character,
                from: c.from.to_owned(),
                guild_tag: c.guild_tag.to_owned(),
                text: c.text.to_owned(),
            });
        }
    }
}

async fn say(ws: &mut Ws, channel: ChatChannel, target: Option<&str>, text: &str) {
    let mut buf = vec![0u8; MsgTag::ChatSend.max_size()];
    let n = encode_control(
        &ChatSend {
            channel,
            target: target.map(uuid_bytes),
            text,
        },
        &mut buf,
    )
    .unwrap();
    buf.truncate(n);
    ws.send(Message::Binary(Bytes::from(buf))).await.unwrap();
}

async fn publish_json(bus: &dyn PubSub, topic: &str, v: serde_json::Value) {
    bus.publish(topic, &serde_json::to_vec(&v).unwrap())
        .await
        .unwrap();
}

/// `PartyChanged` as `rb_mod_social` publishes it (on the party and each member's whisper).
async fn party_changed(bus: &dyn PubSub, version: i64, members: &[&str]) {
    let v = serde_json::json!({
        "id": PARTY, "version": version, "kind": 0, "lootRule": 0, "leader": members[0],
        "members": members.iter().enumerate()
            .map(|(i, c)| serde_json::json!({"characterId": c, "slot": i}))
            .collect::<Vec<_>>(),
    });
    publish_json(bus, &party_channel(PARTY), v.clone()).await;
    for c in members {
        publish_json(bus, &whisper_channel(c), v.clone()).await;
    }
}

fn setup() -> (TicketSigner, Arc<Backend>, Arc<MemoryPubSub>) {
    let signer = TicketSigner::from_seed(1, &[7u8; 32]);
    let backend = Arc::new(Backend::default());
    {
        let mut chars = backend.chars.lock().unwrap();
        chars.insert((C1.to_owned(), 1), character(C1, U1, "Wren", 1));
        chars.insert((C2.to_owned(), 1), character(C2, U2, "Bram", 1));
    }
    (signer, backend, Arc::new(MemoryPubSub::new(0)))
}

/// Whispers, party and guild fan-out, say, mute and the chat log.
#[test]
fn chat_reaches_the_right_sessions() {
    let (signer, backend, bus) = setup();
    let node = Node::start(&signer, &backend, bus.clone());
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let mut a = enter(&node.ws, &ticket(&signer, C1, U1, 1), &backend, C1).await;
        let mut b = enter(&node.ws, &ticket(&signer, C2, U2, 1), &backend, C2).await;
        let (c1, c2) = (uuid_bytes(C1), uuid_bytes(C2));

        // A whisper from the bus (another node) reaches its target only.
        let w = ChatBusDto {
            channel: "whisper".into(),
            from_character: "00000000-0000-4000-8000-0000000000c9".into(),
            from: "Far".into(),
            guild_tag: String::new(),
            text: "psst".into(),
            to: Some(C1.into()),
        };
        bus.publish(&whisper_channel(C1), &serde_json::to_vec(&w).unwrap())
            .await
            .unwrap();
        let got = next_line(&mut a, 2000).await.expect("a whisper for c1");
        assert_eq!(
            (got.channel, got.text.as_str(), got.from.as_str()),
            (ChatChannel::Whisper, "psst", "Far")
        );
        assert_eq!(next_line(&mut b, 300).await, None, "not for c2");

        // `ChatSend` whisper c2 → c1, through the bus.
        say(&mut b, ChatChannel::Whisper, Some(C1), "  hello\u{7} wren ").await;
        let got = next_line(&mut a, 2000).await.expect("c2's whisper");
        assert_eq!(
            got,
            Line {
                channel: ChatChannel::Whisper,
                from_character: c2,
                from: "Bram".into(),
                guild_tag: String::new(),
                text: "hello wren".into(),
            },
            "cleaned and signed by the node"
        );

        // Party: learned from `PartyChanged`, then party chat reaches both members.
        party_changed(&*bus, 1, &[C1, C2]).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        say(&mut a, ChatChannel::Party, None, "pull?").await;
        for ws in [&mut a, &mut b] {
            let got = next_line(ws, 2000).await.expect("party chat");
            assert_eq!(
                (got.channel, got.from_character, got.text.as_str()),
                (ChatChannel::Party, c1, "pull?")
            );
        }
        // c2 leaves (version 2); an older version changes nothing.
        party_changed(&*bus, 2, &[C1]).await;
        party_changed(&*bus, 1, &[C1, C2]).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        say(&mut a, ChatChannel::Party, None, "solo").await;
        assert_eq!(
            next_line(&mut a, 2000).await.map(|l| l.text),
            Some("solo".into())
        );
        assert_eq!(next_line(&mut b, 300).await, None, "c2 left the party");
        // Without a party, party chat goes nowhere.
        say(&mut b, ChatChannel::Party, None, "anyone?").await;
        assert_eq!(next_line(&mut b, 300).await, None);

        // Guild: learned from `GuildChanged` on the joiner's whisper channel; its tag signs lines.
        let g = serde_json::json!({"id": GUILD, "version": 1, "name": "Inkwell", "tag": "INK",
            "faction": null, "leader": C2, "members": [{"characterId": C2, "rank": 0}]});
        publish_json(&*bus, &whisper_channel(C2), g).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        say(&mut b, ChatChannel::Guild, None, "guild up").await;
        let got = next_line(&mut b, 2000).await.expect("guild chat");
        assert_eq!(
            (got.channel, got.guild_tag.as_str(), got.text.as_str()),
            (ChatChannel::Guild, "INK", "guild up")
        );
        assert_eq!(next_line(&mut a, 300).await, None, "c1 is not in the guild");

        // Say: room-local, both stand at the spawn.
        say(&mut a, ChatChannel::Say, None, "hi all").await;
        for ws in [&mut a, &mut b] {
            let got = next_line(ws, 2000).await.expect("a say");
            assert_eq!(
                (got.channel, got.from.as_str(), got.text.as_str()),
                (ChatChannel::Say, "Wren", "hi all")
            );
        }
        // Clients may not send system lines; a muted user says nothing.
        say(&mut a, ChatChannel::System, None, "fake news").await;
        backend.muted.lock().unwrap().insert(U2.to_owned());
        say(&mut b, ChatChannel::Say, None, "muted").await;
        assert_eq!(next_line(&mut a, 400).await, None);

        // The chat.log batch (every 2 s) has every accepted line.
        let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
        loop {
            let texts: Vec<String> = backend
                .log
                .lock()
                .unwrap()
                .iter()
                .map(|l| l.text.clone())
                .collect();
            if texts.len() >= 5 {
                assert_eq!(texts, ["hello wren", "pull?", "solo", "guild up", "hi all"]);
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "chat.log: {texts:?}"
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let log = backend.log.lock().unwrap().clone();
        assert_eq!(log[0].scope, C1, "a whisper is logged under its target");
        assert_eq!(log[1].scope, PARTY);
    });
}

/// `mmo:kick:<c>` (`/enter` elsewhere, or a ban): the session is kicked, the avatar saved with
/// a `Leave` save, the handoff written, and only then presence cleared; the other character
/// plays on.
#[test]
fn a_kick_saves_and_hands_off_before_presence_clears() {
    let (signer, backend, bus) = setup();
    let node = Node::start(&signer, &backend, bus.clone());
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let mut a = enter(&node.ws, &ticket(&signer, C1, U1, 1), &backend, C1).await;
        let mut b = enter(&node.ws, &ticket(&signer, C2, U2, 1), &backend, C2).await;
        // Presence named the node only once the kick channel was live: publish right away.
        bus.publish(&kick_channel(C1), b"replaced").await.unwrap();
        let kick = next_kick(&mut a).await;
        assert_eq!(kick, Some(KickReason::Replaced));
        let offline = format!("-{C1}");
        let deadline = Instant::now() + Duration::from_secs(10);
        while !backend.events.lock().unwrap().contains(&offline) {
            assert!(Instant::now() < deadline, "never offline");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let events = backend.events.lock().unwrap().clone();
        let hand = events
            .iter()
            .position(|e| *e == format!("hand {C1}"))
            .expect("a handoff");
        let off = events.iter().position(|e| *e == offline).unwrap();
        assert!(
            hand < off,
            "the handoff is written before presence clears: {events:?}"
        );
        let save = backend
            .saves
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|s| s.character_id == C1)
            .cloned()
            .expect("a save of c1");
        assert_eq!(save.reason, SaveReason::Leave);
        assert_eq!(save.epoch, 1);
        assert_eq!(backend.hand.lock().unwrap().get(C1), Some(&save));

        // A ban (`KickNotice`) kicks with `Banned`.
        let ban = serde_json::json!({"characterId": C2, "reason": "spam"});
        publish_json(&*bus, &kick_channel(C2), ban).await;
        assert_eq!(next_kick(&mut b).await, Some(KickReason::Banned));
    });
}

async fn next_kick(ws: &mut Ws) -> Option<KickReason> {
    let until = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let left = until.saturating_duration_since(tokio::time::Instant::now());
        let m = tokio::time::timeout(left, ws.next()).await.ok()??.ok()?;
        if let Message::Binary(b) = m
            && peek_tag(&b) == Ok(MsgTag::Kick)
        {
            return Some(decode_control::<Kick>(&b).unwrap().reason);
        }
    }
}
