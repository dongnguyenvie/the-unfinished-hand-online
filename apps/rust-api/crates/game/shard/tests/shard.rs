//! T4 (server.md §10): a real shard thread with real zone rooms and in-memory outboxes:
//! catch-up ≤ 3 then the epoch shift (`ticks_dropped`), the metrics ping-pong, `Drain`, and a
//! loop that neither allocates nor frees (D1). Saves and panics: zone.rs, zone_backpressure.rs.
//!
//! The tests wait for what they assert (with a generous timeout) instead of sleeping a fixed time,
//! and bound counts by the clock's real elapsed time: a loaded machine only makes them slower.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use bytes::Bytes;
use crossbeam_channel::{Receiver, Sender, TrySendError, bounded};
use rb_game_room::zone::{AvatarRecord, EntryPoint, ZoneJoin, ZoneRoom, ZoneRoomConfig};
use rb_game_room::{ModeSpec, Outbox, OutboxError};
use rb_game_shard::{
    Effect, MetricsPipe, ShardConfig, ShardCtl, ShardMetrics, TickClock, build_shard, spawn_shard,
};
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::{Inbound, MatchId, NetMode, SessionId, TickTimeline};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::ZoneConfig;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

const HZ: u32 = 20;

static ZONE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    net: NetMode::StateSync,
    tick_hz: HZ,
    slots: 4,
    byte_budget: 800,
    view_radius_cells: 8,
};

fn db() -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            let bytes = std::fs::read(path)
                .expect("content/gen/content.bin missing; run `pnpm generate:content` first");
            Content::decode(&bytes).expect("valid content.bin")
        })
        .db
}

fn record() -> Box<AvatarRecord> {
    let mut rng = Pcg32::new(1, 1);
    let mut uid = 1;
    Box::new(AvatarRecord {
        character_id: [3; 16],
        user_id: [4; 16],
        epoch: 6,
        sheet: CharacterSheet::new_starter(db(), ClassId(0), &mut rng, &mut uid),
        xp: 0,
        x: 0.0,
        z: 0.0,
        hp: 0.0,
        resource: -1.0,
        played_s: 0,
        kills: 0,
        deaths: 0,
        party: 0,
        potions: 2,
        potion_tier: 0,
        goods: rb_sim_world::zone::systems::vendors::Goods::new(),
        journey: rb_sim_world::zone::systems::discover::Journey::new(),
        satchel: None,
        progress: Default::default(),
        quests: rb_sim_world::zone::systems::quests::QuestLog::new(),
        name: [0; rb_sim_netcode::zone::NAME_MAX],
        name_len: 0,
        look: 0,
        craft: Default::default(),
        craft_ledger: [Default::default(); rb_sim_world::zone::MAX_CRAFT_LEDGER],
        craft_ledger_len: 0,
        gold_flows: Default::default(),
        loot_takes: Default::default(),
        mailbox: rb_sim_world::zone::systems::mail::Mailbox::EMPTY,
        market_open: 0,
        market: [Default::default(); rb_sim_world::zone::systems::market::MAX_MARKET_PENDING],
        market_len: 0,
        mail_claims: [Default::default(); rb_sim_world::zone::systems::mail::MAX_MAIL_PENDING],
        mail_claims_len: 0,
        ways: 0,
        pk: Default::default(),
        cup_points: 0,
        pets: rb_sim_world::zone::systems::pets::PetSave::EMPTY,
        companion: Default::default(),
        book: Default::default(),
    })
}

/// An outbox that never allocates: a bounded channel drained by a writer thread.
struct ChanOutbox(Sender<Bytes>);

impl Outbox for ChanOutbox {
    fn try_send(&mut self, frame: Bytes) -> Result<(), OutboxError> {
        match self.0.try_send(frame) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(OutboxError::Full),
            Err(TrySendError::Disconnected(_)) => Err(OutboxError::Closed),
        }
    }
}

struct Rig {
    clock: TickClock,
    effects: Receiver<Effect>,
    full_rx: Receiver<Box<ShardMetrics>>,
    empty_tx: Sender<Box<ShardMetrics>>,
    /// Kept so the rooms' input rings stay connected.
    producers: Vec<rtrb::Producer<Inbound>>,
}

impl Rig {
    fn new(effect_cap: usize) -> (Self, Sender<Effect>, MetricsPipe) {
        let clock = TickClock::new(Instant::now() - Duration::from_secs(10));
        let (etx, erx) = bounded(effect_cap);
        let (full_tx, full_rx) = bounded(2);
        let (empty_tx, empty_rx) = bounded(2);
        for i in 0..2 {
            empty_tx.send(Box::new(ShardMetrics::new(i))).unwrap();
        }
        let rig = Self {
            clock,
            effects: erx,
            full_rx,
            empty_tx,
            producers: Vec::new(),
        };
        (rig, etx, MetricsPipe { full_tx, empty_rx })
    }

    /// A zone room whose tick 1 is due at `epoch_us`, with one avatar on `outbox`. No periodic
    /// save comes due in a test.
    fn room(&mut self, id: u8, epoch_us: u64, outbox: Box<dyn Outbox>) -> Box<ZoneRoom> {
        let mut zc = ZoneRoomConfig::new(
            MatchId([id; 16]),
            &ZONE,
            ZoneConfig::dungeon(3),
            ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -64, -64, 128, 128),
        );
        zc.save_every_ticks = u32::MAX;
        let tl = Arc::new(TickTimeline::new(epoch_us, HZ as u16));
        let mut room = Box::new(ZoneRoom::new(zc, db(), tl).unwrap());
        let (tx, rx) = rtrb::RingBuffer::new(256);
        self.producers.push(tx);
        let mut character = record();
        character.character_id = [id; 16];
        let join = room.join(ZoneJoin {
            session: SessionId(u64::from(id)),
            character,
            epoch: 6,
            entry: EntryPoint::Saved,
            input: rx,
            outbox,
        });
        assert!(join.is_ok());
        room
    }

    /// Takes the metric sets the shard sent (and sends each back cleared).
    fn metrics(&self) -> Vec<rb_game_shard::Counters> {
        let mut out = Vec::new();
        while let Ok(mut m) = self.full_rx.try_recv() {
            out.push(m.c);
            m.reset();
            let _ = self.empty_tx.try_send(m);
        }
        out
    }

    fn drain_effects(&self) -> Vec<Effect> {
        self.effects.try_iter().collect()
    }
}

/// A writer thread that drops every frame, as a socket writer would.
fn writer() -> (Box<dyn Outbox>, std::thread::JoinHandle<usize>) {
    let (tx, rx) = bounded::<Bytes>(256);
    (
        Box::new(ChanOutbox(tx)),
        std::thread::spawn(move || rx.iter().count()),
    )
}

fn cfg(max_rooms: u16) -> ShardConfig {
    ShardConfig {
        max_rooms,
        max_zones: max_rooms,
        metrics_period_ms: 200,
        ..ShardConfig::new(0)
    }
}

fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Polls `done` until it holds. The timeout only bounds a hang.
fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(60);
    while !done() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        sleep_ms(2);
    }
}

/// Ticks of a `HZ` room due in `us`.
fn due(us: u64) -> u64 {
    us * u64::from(HZ) / 1_000_000
}

#[test]
fn a_room_far_behind_catches_up_three_ticks_then_shifts() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let (out, _w) = writer();
    let now = rig.clock.now_us();
    // Tick 1 was due 2 s ago: 40 ticks behind.
    let room = rig.room(1, now - 2_000_000, out);
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    h.ctl.send(ShardCtl::AdoptZone(room)).unwrap();
    let mut c = Vec::new();
    wait_for("10 ticks", || {
        c.extend(rig.metrics());
        c.iter().map(|c| c.ticks).sum::<u64>() >= 10
    });
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();
    let elapsed = rig.clock.now_us() - now;
    c.extend(rig.metrics());
    let dropped: u64 = c.iter().map(|c| c.ticks_dropped).sum();
    let ticks: u64 = c.iter().map(|c| c.ticks).sum();
    eprintln!("catch-up: ticks {ticks}, dropped {dropped} in {elapsed} µs");
    // The time behind is skipped, not run: only 3 of it are caught up.
    assert!(dropped >= 35, "dropped {dropped}");
    assert!(
        ticks + dropped <= due(2_000_000 + elapsed) + 1,
        "ticks {ticks} + dropped {dropped}"
    );
}

#[test]
fn metric_sets_ping_pong_and_count_ticks() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let (out, _w) = writer();
    let room = rig.room(1, rig.clock.now_us(), out);
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    h.ctl.send(ShardCtl::AdoptZone(room)).unwrap();
    let mut sets = Vec::new();
    wait_for("three metric sets", || {
        sets.extend(rig.metrics());
        sets.len() >= 3
    });
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();
    // Two sets travel back and forth: more than two arrived, so the cleared ones came back.
    assert!(sets.iter().map(|c| c.ticks).sum::<u64>() > 0);
    assert!(
        sets.iter()
            .any(|c| c.rooms == 1 && c.zone_rooms == 1 && c.players == 1)
    );
}

#[test]
fn drain_refuses_new_rooms_and_exits_when_empty() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let (shard, ctl, _) = build_shard(cfg(8), rig.clock, etx, pipe);
    let (out, _w) = writer();
    let room = rig.room(1, rig.clock.now_us(), out);
    // Both queued before the loop runs, so it reads the AdoptZone while draining. On a running
    // shard the AdoptZone would race with the exit of the empty draining loop.
    ctl.send(ShardCtl::Drain).unwrap();
    ctl.send(ShardCtl::AdoptZone(room)).unwrap();
    std::thread::spawn(move || shard.run()).join().unwrap();
    let e = rig.drain_effects();
    assert!(
        matches!(e[0], Effect::ZoneClosed { .. }),
        "the room came back unadopted"
    );
    assert!(matches!(e.last(), Some(Effect::Stopped { shard: 0 })));
}

/// One shard loop run with eight zone rooms for at least `target` ticks, counted on the shard
/// thread.
fn loop_allocs(target: u64) -> (allocation_counter::AllocationInfo, u64) {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let start = rig.clock.now_us() + 20_000;
    let mut rooms = Vec::new();
    let mut writers = Vec::new();
    for r in 0..8u8 {
        let (out, w) = writer();
        writers.push(w);
        rooms.push(rig.room(r + 1, start + u64::from(r) * 6_000, out));
    }
    let (shard, ctl, gauge) = build_shard(cfg(16), rig.clock, etx, pipe);
    let t = std::thread::spawn(move || allocation_counter::measure(|| shard.run()));
    for room in rooms {
        ctl.send(ShardCtl::AdoptZone(room)).unwrap();
    }
    let effects = rig.effects.clone();
    let reader = std::thread::spawn(move || {
        let mut n = 0;
        while let Ok(e) = effects.recv_timeout(Duration::from_secs(60)) {
            n += 1;
            if matches!(e, Effect::Stopped { .. }) {
                break;
            }
            drop(e); // rooms, sessions and records are freed here, on the side runtime
        }
        n
    });
    let mut ticks = 0;
    wait_for("the ticks", || {
        sleep_ms(100);
        ticks += rig.metrics().iter().map(|c| c.ticks).sum::<u64>();
        ticks >= target
    });
    assert_eq!(gauge.load(Ordering::Relaxed), 8);
    ctl.send(ShardCtl::Shutdown).unwrap();
    let info = t.join().unwrap();
    assert!(reader.join().unwrap() >= 8 * 2);
    drop(rig.producers);
    let frames: usize = writers.into_iter().map(|w| w.join().unwrap()).sum();
    assert!(frames > 8 * 20);
    (info, ticks)
}

/// D1: the loop (adopt, step, publish, effects, metric swaps, shutdown) does not allocate per
/// tick. What the shard thread does allocate is a small set on its channel waits (crossbeam's
/// thread-local context and waker entries, ≈ 10 small blocks); what it frees is its own state
/// when the thread exits. Some of that set is made on the first contended wait, which a run may
/// or may not hit, so the two runs may differ by a few blocks. An allocation per tick or per
/// metric swap would differ by far more.
#[test]
fn the_shard_loop_does_not_allocate_per_tick() {
    let (short, t1) = loop_allocs(160);
    let (long, t4) = loop_allocs(640);
    eprintln!("shard loop short ({t1} ticks): {short:?}");
    eprintln!("shard loop long ({t4} ticks): {long:?}");
    assert!(t4 > 2 * t1);
    assert!(
        long.count_total <= short.count_total + 4 && long.bytes_total <= short.bytes_total + 320,
        "allocations grow with run time: {short:?} then {long:?}"
    );
}
