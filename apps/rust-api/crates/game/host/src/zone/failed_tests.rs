//! `Effect::ZoneFailed` on the side runtime: what a panicked room's completed steps queued is
//! written, nothing else of it is, the node forgets the room, and the log says which room and
//! tick. The room here is real; it is handed over as the shard hands over a panicked one.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use bytes::Bytes;
use rb_game_room::zone::{AvatarRecord, EntryPoint, ZoneJoin, ZoneRoom, ZoneRoomConfig};
use rb_game_room::{MatchResult, ModeSpec, Outbox, OutboxError, RoomDefaults, RoomKind};
use rb_game_shard::{Effect, TickClock};
use rb_game_ticket::JoinClaims;
use rb_game_ticket::directory::ZoneInstanceDto;
use rb_game_ticket::mmo::{
    BAR_SIZE, CharacterDto, CharacterSaveDto, CharacterSavePairDto, CharacterStateDto,
    FILL_AT_LOAD, JourneyDto, LookDto, SaveReason, TallyDto, TransferDto,
};
use rb_sim_content::Content;
use rb_sim_netcode::{MatchId, NetMode, RejectCode, SessionId, TickTimeline};
use rb_sim_world::WorldConfig;
use rb_sim_world::zone::ZoneConfig;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

use super::ZoneBook;
use super::effects::handle;
use crate::drain::Draining;
use crate::metrics::HostMetrics;
use crate::open_rooms::OpenRooms;
use crate::ports::{
    CharacterSource, HandoffStore, JoinVerifier, MatchResultSink, MatchSpec, OpenRoom, PortError,
    Presence, Providers, ReplayStore, RoomDirectory, SaveSink, ServerStatus, UidBlocks,
    ZoneProviders,
};
use crate::router::RoomRouter;
use crate::social::SocialHub;
use crate::state::HostState;

static ZONE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    kind: RoomKind::Zone,
    net: NetMode::StateSync,
    world: WorldConfig {
        seed: 0,
        tick_hz: 20,
        deco_count: 0,
        projectile_cap: 256,
        bot_mask: 0,
        connected_mask: 0,
    },
    slots: 4,
    match_ticks: 0,
    byte_budget: 800,
    view_radius_cells: 8,
    open: false,
};

const INSTANCE: MatchId = MatchId([0xAB; 16]);
const EPOCH: u64 = 6;
const CHARACTERS: [u8; 2] = [1, 2];

fn content() -> &'static Content {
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

fn uuid(id: [u8; 16]) -> String {
    uuid::Uuid::from_bytes(id).hyphenated().to_string()
}

/// What the node wrote out.
#[derive(Default)]
struct Backend {
    saves: Mutex<Vec<CharacterSaveDto>>,
    /// `game:zone:<id>` deletes.
    deleted: Mutex<Vec<MatchId>>,
    offline: Mutex<Vec<String>>,
}

struct Fake(Arc<Backend>);

#[async_trait]
impl SaveSink for Fake {
    async fn save(&self, save: &CharacterSaveDto) -> Result<(), PortError> {
        self.0.saves.lock().unwrap().push(save.clone());
        Ok(())
    }
    async fn save_pair(&self, pair: &CharacterSavePairDto) -> Result<(), PortError> {
        let mut saves = self.0.saves.lock().unwrap();
        saves.push(pair.a.clone());
        saves.push(pair.b.clone());
        Ok(())
    }
}

#[async_trait]
impl Presence for Fake {
    async fn online(&self, _: &str, _: &str, _: Duration) -> Result<(), PortError> {
        Ok(())
    }
    async fn offline(&self, character: &str, _: &str) -> Result<(), PortError> {
        self.0.offline.lock().unwrap().push(character.to_owned());
        Ok(())
    }
}

#[async_trait]
impl RoomDirectory for Fake {
    async fn match_spec(&self, _: &MatchId) -> Result<Option<MatchSpec>, PortError> {
        Ok(None)
    }
    async fn heartbeat(&self, _: &ServerStatus, _: Duration) -> Result<(), PortError> {
        Ok(())
    }
    async fn open_room(
        &self,
        _: &MatchId,
        _: Option<&OpenRoom>,
        _: Duration,
    ) -> Result<(), PortError> {
        Ok(())
    }
    async fn zone_instance(
        &self,
        id: &MatchId,
        load: Option<&ZoneInstanceDto>,
        _: Duration,
    ) -> Result<(), PortError> {
        if load.is_none() {
            self.0.deleted.lock().unwrap().push(*id);
        }
        Ok(())
    }
}

#[async_trait]
impl HandoffStore for Fake {
    async fn put(&self, _: &CharacterSaveDto, _: Duration) -> Result<(), PortError> {
        Ok(())
    }
    async fn put_transfer(&self, _: &str, _: &TransferDto, _: Duration) -> Result<(), PortError> {
        Ok(())
    }
}

#[async_trait]
impl CharacterSource for Fake {
    async fn load(&self, _: &[u8; 16], _: u64) -> Result<Option<CharacterDto>, PortError> {
        Ok(None)
    }
}

#[async_trait]
impl UidBlocks for Fake {
    async fn take(&self, _: MatchId) -> Result<u64, PortError> {
        Ok(1)
    }
}

#[async_trait]
impl MatchResultSink for Fake {
    async fn record(&self, _: &MatchResult) -> Result<(), PortError> {
        Ok(())
    }
}

#[async_trait]
impl ReplayStore for Fake {
    async fn append(&self, _: &MatchId, _: Bytes) -> Result<(), PortError> {
        Ok(())
    }
    async fn finish(&self, _: &MatchId) -> Result<(), PortError> {
        Ok(())
    }
}

impl JoinVerifier for Fake {
    fn verify(&self, _: &[u8], _: u64) -> Result<JoinClaims, RejectCode> {
        Err(RejectCode::BadTicket)
    }
}

/// A node with no shards: only the side runtime's state.
fn host(backend: &Arc<Backend>) -> Arc<HostState> {
    let fake = || Arc::new(Fake(backend.clone()));
    Arc::new(HostState {
        server_id: "test-node".to_owned(),
        region: "local".to_owned(),
        public_url: "ws://unused/play".to_owned(),
        modes: &[],
        room_defaults: RoomDefaults::default(),
        providers: Providers {
            verifier: fake(),
            directory: fake(),
            results: fake(),
            replays: fake(),
            unix_ms: Arc::new(|| 1_000),
            zones: Some(ZoneProviders {
                characters: fake(),
                saves: fake(),
                handoff: fake(),
                presence: fake(),
                uids: fake(),
                content: &content().db,
                content_hash: content().hash,
                afk_xp: false,
                social: None,
            }),
        },
        router: RoomRouter::default(),
        shards: Vec::new(),
        draining: Draining::default(),
        next_session: AtomicU64::new(1),
        metrics: HostMetrics::new(1),
        clock: TickClock::new(Instant::now()),
        side: tokio::runtime::Handle::current(),
        directory_ok: AtomicBool::new(true),
        open_rooms: OpenRooms::new().0,
        zones: ZoneBook::default(),
        social: SocialHub::default(),
        save_pool: None,
    })
}

fn character(id: u8) -> CharacterDto {
    CharacterDto {
        character_id: uuid([id; 16]),
        user_id: uuid([id + 100; 16]),
        name: "Wren".to_owned(),
        class: content().db.classes.get(0).expect("a class").key.clone(),
        look: LookDto::default(),
        realm: 1,
        account_max_level: 1,
        lease_epoch: EPOCH,
        state: CharacterStateDto {
            level: 1,
            xp: 0,
            gold: 0,
            skill_ranks: BTreeMap::new(),
            bonus_points: 0,
            stat_points: 0,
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
            potions: 0,
            potion_tier: 0,
            journey: JourneyDto::default(),
            flags: Vec::new(),
            tally: TallyDto::default(),
            faction: None,
            pk_mode: 0,
            pk_points: 0,
            pk_decay_s: 0,
            zone_key: "ow:0:0".to_owned(),
            pos_x: 0.0,
            pos_z: 0.0,
            hp: FILL_AT_LOAD,
            resource: -1,
            played_s: 0,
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

struct Null;

impl Outbox for Null {
    fn try_send(&mut self, _: Bytes) -> Result<(), OutboxError> {
        Ok(())
    }
}

/// An empty room that saves every 2 ticks, as the node would know it.
fn room(host: &HostState) -> ZoneRoom {
    let mut cfg = ZoneRoomConfig::new(
        INSTANCE,
        &ZONE,
        ZoneConfig::dungeon(3),
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -64, -64, 128, 128),
    );
    cfg.save_every_ticks = 2;
    host.zones.opened(INSTANCE, 0, "ow:0:0".to_owned(), 1, 4);
    ZoneRoom::new(cfg, &content().db, Arc::new(TickTimeline::new(0, 20))).unwrap()
}

/// Both characters in the room and online; the first owes 7 cup points.
fn join_both(
    host: &HostState,
    room: &mut ZoneRoom,
) -> Vec<rtrb::Producer<rb_sim_netcode::Inbound>> {
    CHARACTERS
        .map(|id| {
            let key = ([id; 16], EPOCH);
            host.zones.loaded(key, Arc::new(character(id)), INSTANCE);
            assert!(host.zones.entered(&key).is_some());
            let mut record = Box::new(AvatarRecord::blank());
            record.character_id = [id; 16];
            record.user_id = [id + 100; 16];
            record.epoch = EPOCH;
            record.cup_points = if id == 1 { 7 } else { 0 };
            let (tx, input) = rtrb::RingBuffer::new(8);
            room.join(ZoneJoin {
                session: SessionId(u64::from(id)),
                character: record,
                epoch: EPOCH,
                entry: EntryPoint::Saved,
                input,
                outbox: Box::new(Null),
            })
            .map_err(|(e, _)| e)
            .unwrap();
            tx
        })
        .into()
}

/// The log of the test's thread, as the node would write it.
#[derive(Clone, Default)]
struct Logs(Arc<Mutex<Vec<u8>>>);

impl Write for Logs {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Logs {
    fn capture(&self) -> tracing::subscriber::DefaultGuard {
        let logs = self.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || logs.clone())
            .with_ansi(false)
            .with_max_level(tracing::Level::INFO)
            .finish();
        tracing::subscriber::set_default(subscriber)
    }

    /// The one line holding `message`.
    fn line(&self, message: &str) -> String {
        let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        let mut found = text.lines().filter(|l| l.contains(message));
        let line = found
            .next()
            .unwrap_or_else(|| panic!("no `{message}` in:\n{text}"));
        assert!(found.next().is_none(), "`{message}` twice in:\n{text}");
        line.to_owned()
    }

    fn lacks(&self, message: &str) {
        let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        assert!(!text.contains(message), "`{message}` in:\n{text}");
    }
}

/// Waits for the tasks the handler spawned.
async fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

fn failed(room: ZoneRoom, tick: u32, panic: Box<dyn std::any::Any + Send>) -> Effect {
    Effect::ZoneFailed {
        shard: 3,
        instance: INSTANCE,
        tick,
        room: Box::new(room),
        panic,
    }
}

#[tokio::test]
async fn a_failed_room_writes_what_completed_steps_queued_and_is_forgotten() {
    let backend = Arc::new(Backend::default());
    let host = host(&backend);
    let mut room = room(&host);
    let _inputs = join_both(&host, &mut room);
    // Nothing forwards: the periodic saves of the completed steps stay queued.
    for _ in 0..6 {
        room.step(0, 1_000);
    }
    // What a failing call queues comes after them: here a `Drain` save of each, from the abort.
    room.abort();

    let logs = Logs::default();
    let guard = logs.capture();
    assert!(handle(&host, failed(room, 42, Box::new("boom: injected"))).is_none());
    until("the saves", || host.zones.saves_in_flight() == 0).await;
    until("the room's delete", || {
        !backend.deleted.lock().unwrap().is_empty()
    })
    .await;
    until("presence", || backend.offline.lock().unwrap().len() == 2).await;
    drop(guard);

    let saves = backend.saves.lock().unwrap().clone();
    assert!(!saves.is_empty());
    assert!(
        saves.iter().all(|s| s.reason == SaveReason::Periodic),
        "nothing of the abort: {:?}",
        saves.iter().map(|s| s.reason).collect::<Vec<_>>()
    );
    for id in CHARACTERS {
        let of: Vec<_> = saves
            .iter()
            .filter(|s| s.character_id == uuid([id; 16]))
            .collect();
        assert!(!of.is_empty(), "character {id}");
        // The once-only rows went out, and once.
        let cup: u32 = of.iter().map(|s| s.cup_points).sum();
        assert_eq!(cup, if id == 1 { 7 } else { 0 });
    }
    assert_eq!(*backend.deleted.lock().unwrap(), [INSTANCE]);
    assert!(
        CHARACTERS
            .iter()
            .all(|&id| host.zones.base(&([id; 16], EPOCH)).is_none())
    );
    assert!(
        host.zones.zone_key(INSTANCE).is_none(),
        "the instance is gone"
    );

    let room_id = format!("room={}", uuid(INSTANCE.0));
    let panicked = logs.line("zone room panicked");
    for part in [
        "ERROR",
        &room_id,
        "tick=42",
        "shard=3",
        "panic=boom: injected",
    ] {
        assert!(panicked.contains(part), "`{part}` missing: {panicked}");
    }
    let flushed = logs.line("panicked room flushed: its characters keep their last save");
    let saved = format!("saved={}", saves.len());
    for part in ["WARN", &room_id, "tick=42", &saved, "dropped=2"] {
        assert!(flushed.contains(part), "`{part}` missing: {flushed}");
    }
    // Built before the node forgot the characters.
    logs.lacks("save of a character not loaded here");
}

#[tokio::test]
async fn a_failed_room_that_owes_nothing_is_still_logged_and_closed() {
    let backend = Arc::new(Backend::default());
    let host = host(&backend);
    let room = room(&host);

    let logs = Logs::default();
    let guard = logs.capture();
    assert!(handle(&host, failed(room, 0, Box::new(7_u32))).is_none());
    until("the room's delete", || {
        !backend.deleted.lock().unwrap().is_empty()
    })
    .await;
    drop(guard);

    assert!(backend.saves.lock().unwrap().is_empty());
    assert!(host.zones.zone_key(INSTANCE).is_none());
    assert!(
        logs.line("zone room panicked")
            .contains("panic=non-string panic")
    );
    let flushed = logs.line("panicked room flushed");
    assert!(
        flushed.contains("saved=0") && flushed.contains("dropped=0"),
        "{flushed}"
    );
}

/// Not a failed room: the shard pick honours each shard's `max_zones` (`GAME_ZONES_PER_SHARD`),
/// and a node whose shards are all at it answers no shard (`Busy`). It needs a whole host
/// state, which this file builds.
#[tokio::test]
async fn zone_rooms_go_to_shards_below_their_zone_cap() {
    use std::sync::atomic::AtomicU32;

    use crate::state::ShardRef;

    let backend = Arc::new(Backend::default());
    let mut host = host(&backend);
    let state = Arc::get_mut(&mut host).expect("only owner");
    let (ctl, _rx) = crossbeam_channel::bounded(4);
    for max_zones in [1, 2] {
        state.shards.push(ShardRef {
            ctl: ctl.clone(),
            rooms: Arc::new(AtomicU32::new(0)),
            max_rooms: 40,
            max_zones,
        });
    }
    let open = |host: &HostState, n: u8, shard: u16| {
        host.zones
            .opened(MatchId([n; 16]), shard, "ow:0:0".to_owned(), 1, 120);
        host.shards[usize::from(shard)]
            .rooms
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    };
    assert_eq!(host.pick_zone_shard().map(|(s, _)| s), Some(0));
    open(&host, 1, 0);
    assert_eq!(
        host.pick_zone_shard().map(|(s, _)| s),
        Some(1),
        "shard 0 is at 1"
    );
    open(&host, 2, 1);
    assert_eq!(
        host.pick_zone_shard().map(|(s, _)| s),
        Some(1),
        "shard 1 takes 2"
    );
    open(&host, 3, 1);
    assert!(host.pick_zone_shard().is_none(), "every shard at its cap");
    assert!(host.pick_shard().is_some(), "match rooms still fit");
}
