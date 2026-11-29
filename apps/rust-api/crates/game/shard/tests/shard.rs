//! T4 (server.md §10): a real shard thread with real rooms and in-memory outboxes: deadline
//! order and phase stagger, catch-up ≤ 3 then the epoch shift (`ticks_dropped`), `catch_unwind`
//! isolating one room, effects retried when the effect queue is full, the metrics ping-pong,
//! and a loop that neither allocates nor frees (D1).
//!
//! The tests wait for what they assert (with a generous timeout) instead of sleeping a fixed time,
//! and bound counts by the clock's real elapsed time: a loaded machine only makes them slower.
//! Tick lateness is a measurement of an idle machine, so that test is ignored by default.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::type_complexity)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use crossbeam_channel::{Receiver, Sender, TrySendError, bounded};
use rb_game_room::{
    Fault, JoinRequest, ModeSpec, Outbox, OutboxError, Room, RoomConfig, RoomDefaults, RoomEffect,
    RoomJoinError, RoomKind,
};
use rb_game_shard::{
    Effect, MetricsPipe, ShardConfig, ShardCtl, ShardMetrics, TickClock, build_shard, spawn_shard,
};
use rb_sim_netcode::{
    Inbound, MatchId, MsgTag, NetMode, RelayReader, SessionId, TickTimeline, peek_tag,
};
use rb_sim_world::WorldConfig;

static ARENA8: ModeSpec = ModeSpec {
    id: 1,
    name: "arena8",
    kind: RoomKind::Match,
    net: NetMode::Relay,
    world: WorldConfig {
        seed: 0,
        tick_hz: 60,
        deco_count: 0,
        projectile_cap: rb_sim_contract::PROJECTILE_CAP,
        bot_mask: 0,
        connected_mask: 0,
    },
    slots: 8,
    match_ticks: 60 * 60 * 5,
    byte_budget: 0,
    view_radius_cells: 0,
    open: false,
};

/// A writer: (clock µs, newest relay tick) per relay frame; the frame itself is dropped at once,
/// as a socket writer would.
#[derive(Clone)]
struct Probe {
    clock: TickClock,
    room: u8,
    log: Arc<Mutex<Vec<(u64, u8, u32)>>>,
    /// Panic in `try_send` once set (a bug in a room's publish path).
    panic: Arc<AtomicBool>,
}

impl Outbox for Probe {
    fn try_send(&mut self, frame: Bytes) -> Result<(), OutboxError> {
        assert!(
            !self.panic.load(Ordering::Relaxed),
            "injected panic in room {}",
            self.room
        );
        if peek_tag(&frame) == Ok(MsgTag::Relay)
            && let Ok((h, _)) = RelayReader::new(&frame)
        {
            self.log
                .lock()
                .unwrap()
                .push((self.clock.now_us(), self.room, h.newest_tick));
        }
        Ok(())
    }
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

    /// A room whose tick 1 is due at `epoch_us`, with one player on `outbox`.
    fn room(&mut self, id: u8, epoch_us: u64, outbox: Box<dyn Outbox>) -> Box<Room> {
        let d = RoomDefaults::default();
        let cfg = RoomConfig::new(MatchId([id; 16]), &ARENA8, u64::from(id), [None; 8], &d);
        let tl = Arc::new(TickTimeline::new(epoch_us, 60));
        let mut room = Box::new(Room::new(cfg, tl).unwrap());
        let (tx, rx) = rtrb::RingBuffer::new(256);
        self.producers.push(tx);
        let join = room.join(JoinRequest {
            slot: 0,
            session: SessionId(u64::from(id)),
            user_id: [id; 16],
            resume_tick: None,
            input: rx,
            outbox,
        });
        assert!(join.is_ok());
        room
    }

    fn probe(&self, room: u8, log: &Arc<Mutex<Vec<(u64, u8, u32)>>>) -> (Probe, Arc<AtomicBool>) {
        let panic = Arc::new(AtomicBool::new(false));
        let p = Probe {
            clock: self.clock,
            room,
            log: log.clone(),
            panic: panic.clone(),
        };
        (p, panic)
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

fn cfg(max_rooms: u16) -> ShardConfig {
    ShardConfig {
        max_rooms,
        metrics_period_ms: 200,
        ..ShardConfig::new(0)
    }
}

fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Polls `done` until it holds. The timeout only bounds a hang.
fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
    let until = Instant::now() + Duration::from_secs(30);
    while !done() {
        assert!(Instant::now() < until, "timed out waiting for {what}");
        sleep_ms(2);
    }
}

/// Ticks of a 60 Hz room due in `us`.
fn due(us: u64) -> u64 {
    us * 60 / 1_000_000
}

/// Four rooms staggered by a quarter tick, run until each sent `ticks` relay frames: the first
/// tick's time, the metric tick count and the frame log.
fn run_staggered(ticks: usize) -> (u64, u64, Vec<(u64, u8, u32)>) {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let log = Arc::new(Mutex::new(Vec::new()));
    let start = rig.clock.now_us() + 50_000;
    let mut rooms = Vec::new();
    for r in 0..4u8 {
        let (p, _) = rig.probe(r, &log);
        rooms.push(rig.room(r + 1, start + u64::from(r) * 16_667 / 4, Box::new(p)));
    }
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    for room in rooms {
        h.ctl.send(ShardCtl::Adopt(room)).unwrap();
    }
    let mut counted = 0u64;
    wait_for("every room's frames", || {
        counted += rig.metrics().iter().map(|c| c.ticks).sum::<u64>();
        let log = log.lock().unwrap();
        (0..4).all(|r| log.iter().filter(|e| e.1 == r).count() >= ticks)
    });
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();
    counted += rig.metrics().iter().map(|c| c.ticks).sum::<u64>();
    let log = log.lock().unwrap().clone();
    (start, counted, log)
}

/// When tick `tick` of staggered room `r` is due (before any epoch shift, which only delays it).
fn staggered_deadline(start: u64, r: u8, tick: u32) -> u64 {
    start + u64::from(r) * 16_667 / 4 + u64::from(tick) * 1_000_000 / 60
}

#[test]
fn rooms_tick_on_their_deadlines_in_phase_order() {
    let (start, counted, log) = run_staggered(60);
    // No tick goes out before its deadline, so no room runs ahead of its phase.
    for &(at, r, tick) in &log {
        let deadline = staggered_deadline(start, r, tick);
        assert!(
            at + 200 >= deadline,
            "room {r} tick {tick} sent {} µs early",
            deadline - at
        );
    }
    // Each room's ticks go out in order.
    for r in 0..4 {
        let ticks: Vec<u32> = log.iter().filter(|e| e.1 == r).map(|e| e.2).collect();
        assert!(ticks.windows(2).all(|w| w[1] > w[0]), "room {r}: {ticks:?}");
    }
    assert!(counted >= 4 * 60, "{counted} ticks counted");
}

#[test]
#[ignore = "a measurement: run alone on an idle machine (cargo test -- --ignored)"]
fn tick_lateness_and_phase_order_on_an_idle_machine() {
    let (start, _, log) = run_staggered(66);
    let mut late: Vec<u64> = log
        .iter()
        .map(|&(at, r, tick)| at.saturating_sub(staggered_deadline(start, r, tick)))
        .collect();
    late.sort_unstable();
    let p99 = late[late.len() * 99 / 100];
    eprintln!(
        "deadline lateness: p50 {} µs, p99 {} µs, max {} µs over {} frames",
        late[late.len() / 2],
        p99,
        late[late.len() - 1],
        late.len()
    );
    assert!(p99 < 5_000, "p99 lateness {p99} µs");
    // The rooms take turns 0, 1, 2, 3, 0, …
    let order: Vec<u8> = log.iter().map(|e| e.1).collect();
    let turns = order.windows(2).filter(|w| w[1] == (w[0] + 1) % 4).count();
    assert!(
        turns * 100 >= (order.len() - 1) * 95,
        "{turns} of {} in phase order",
        order.len() - 1
    );
}

#[test]
fn a_room_far_behind_catches_up_three_ticks_then_shifts() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let log = Arc::new(Mutex::new(Vec::new()));
    let (p, _) = rig.probe(0, &log);
    let now = rig.clock.now_us();
    // Tick 1 was due 1 s ago: 60 ticks behind.
    let room = rig.room(1, now - 1_000_000, Box::new(p));
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    h.ctl.send(ShardCtl::Adopt(room)).unwrap();
    let mut c = Vec::new();
    wait_for("30 ticks", || {
        c.extend(rig.metrics());
        c.iter().map(|c| c.ticks).sum::<u64>() >= 30
    });
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();
    let elapsed = rig.clock.now_us() - now;
    c.extend(rig.metrics());
    let dropped: u64 = c.iter().map(|c| c.ticks_dropped).sum();
    let ticks: u64 = c.iter().map(|c| c.ticks).sum();
    eprintln!("catch-up: ticks {ticks}, dropped {dropped} in {elapsed} µs");
    // The second behind is skipped, not run: only 3 of it are caught up.
    assert!(dropped >= 55, "dropped {dropped}");
    assert!(
        ticks + dropped <= due(1_000_000 + elapsed) + 1,
        "ticks {ticks} + dropped {dropped}"
    );
    let log = log.lock().unwrap();
    // The first publish runs up to 3 ticks back to back; the relay frames carry them in order.
    assert!(log.windows(2).all(|w| w[1].2 > w[0].2));
}

#[test]
fn a_panicking_room_is_isolated() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let log = Arc::new(Mutex::new(Vec::new()));
    let start = rig.clock.now_us() + 20_000;
    let (pa, panic_a) = rig.probe(0, &log);
    let (pb, _) = rig.probe(1, &log);
    let a = rig.room(1, start, Box::new(pa));
    let b = rig.room(2, start + 8_000, Box::new(pb));
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    h.ctl.send(ShardCtl::Adopt(a)).unwrap();
    h.ctl.send(ShardCtl::Adopt(b)).unwrap();
    let frames = |room: u8| log.lock().unwrap().iter().filter(|e| e.1 == room).count();
    wait_for("both rooms ticking", || frames(0) > 5 && frames(1) > 5);
    panic_a.store(true, Ordering::Relaxed);
    wait_for("room a to be removed", || {
        h.rooms.load(Ordering::Relaxed) == 1
    });
    let at_panic = frames(1);
    wait_for("room b to keep ticking", || frames(1) > at_panic + 25);
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();

    let effects = rig.drain_effects();
    let failed: Vec<_> = effects
        .iter()
        .filter_map(|e| match e {
            Effect::RoomFailed {
                match_id,
                tick,
                panic,
                ..
            } => Some((*match_id, *tick, panic.downcast_ref::<String>().cloned())),
            _ => None,
        })
        .collect();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].0, MatchId([1; 16]));
    assert!(
        failed[0]
            .2
            .as_deref()
            .unwrap_or("")
            .contains("injected panic"),
        "{:?}",
        failed[0].2
    );
    // The failed room's session came back to the side runtime.
    assert!(effects.iter().any(|e| matches!(e, Effect::DropSession(_))));
    let panics: u64 = rig.metrics().iter().map(|c| c.panics).sum();
    assert_eq!(panics, 1);
}

/// Takes every frame but a kick, which it panics on.
struct NoKicks;

impl Outbox for NoKicks {
    fn try_send(&mut self, frame: Bytes) -> Result<(), OutboxError> {
        assert!(
            peek_tag(&frame) != Ok(MsgTag::Kick),
            "injected panic on a kick"
        );
        Ok(())
    }
}

#[test]
fn a_panic_in_a_join_fails_that_room_alone() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let log = Arc::new(Mutex::new(Vec::new()));
    let start = rig.clock.now_us() + 20_000;
    let a = rig.room(1, start, Box::new(NoKicks));
    let (pb, _) = rig.probe(1, &log);
    let b = rig.room(2, start + 8_000, Box::new(pb));
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    h.ctl.send(ShardCtl::Adopt(a)).unwrap();
    h.ctl.send(ShardCtl::Adopt(b)).unwrap();
    let frames = || log.lock().unwrap().len();
    wait_for("room b ticking", || frames() > 5);
    // A new session on room a's slot kicks the one there.
    let (tx, input) = rtrb::RingBuffer::new(8);
    rig.producers.push(tx);
    h.ctl
        .send(ShardCtl::Join {
            match_id: MatchId([1; 16]),
            req: JoinRequest {
                slot: 0,
                session: SessionId(99),
                user_id: [1; 16],
                resume_tick: None,
                input,
                outbox: Box::new(NoKicks),
            },
        })
        .unwrap();
    wait_for("room a to be removed", || {
        h.rooms.load(Ordering::Relaxed) == 1
    });
    let at_panic = frames();
    wait_for("room b to keep ticking", || frames() > at_panic + 25);
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();
    let effects = rig.drain_effects();
    assert!(effects.iter().any(
        |e| matches!(e, Effect::RoomFailed { match_id, .. } if *match_id == MatchId([1; 16]))
    ));
    let panics: u64 = rig.metrics().iter().map(|c| c.panics).sum();
    assert_eq!(panics, 1);
}

/// A match room (1) with `fault` armed beside a healthy one (2), `trigger`ed once both are with
/// the shard: only room 1 fails, and room 2 keeps ticking. Returns the shard's effects.
fn a_faulty_match_room_fails_alone(
    fault: Fault,
    trigger: impl FnOnce(&mut Rig, &Sender<ShardCtl>),
) -> Vec<Effect> {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let log = Arc::new(Mutex::new(Vec::new()));
    let start = rig.clock.now_us() + 20_000;
    let (pa, _) = rig.probe(0, &log);
    let (pb, _) = rig.probe(1, &log);
    let mut a = rig.room(1, start, Box::new(pa));
    a.arm_fault(fault);
    let b = rig.room(2, start + 8_000, Box::new(pb));
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    let frames = |room: u8| log.lock().unwrap().iter().filter(|e| e.1 == room).count();
    h.ctl.send(ShardCtl::Adopt(b)).unwrap();
    wait_for("room b ticking", || frames(1) > 5);
    h.ctl.send(ShardCtl::Adopt(a)).unwrap();
    trigger(&mut rig, &h.ctl);
    let mut effects = Vec::new();
    wait_for("room a to fail", || {
        effects.extend(rig.drain_effects());
        effects
            .iter()
            .any(|e| matches!(e, Effect::RoomFailed { .. }))
    });
    let at_panic = frames(1);
    wait_for("room b to keep ticking", || frames(1) > at_panic + 25);
    assert_eq!(h.rooms.load(Ordering::Relaxed), 1);
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();
    effects.extend(rig.drain_effects());

    let failed: Vec<_> = effects
        .iter()
        .filter_map(|e| match e {
            Effect::RoomFailed { match_id, .. } => Some(*match_id),
            _ => None,
        })
        .collect();
    assert_eq!(failed, [MatchId([1; 16])]);
    // The healthy room ended with the shutdown, not with the panic.
    assert!(effects.iter().any(
        |e| matches!(e, Effect::RoomClosed { room, .. } if room.match_id() == MatchId([2; 16]))
    ));
    let panics: u64 = rig.metrics().iter().map(|c| c.panics).sum();
    assert_eq!(panics, 1);
    effects
}

#[test]
fn a_panic_in_a_leave_fails_that_match_room_alone() {
    let effects = a_faulty_match_room_fails_alone(Fault::Leave, |_, ctl| {
        ctl.send(ShardCtl::Leave {
            match_id: MatchId([1; 16]),
            slot: 0,
            session: SessionId(1),
        })
        .unwrap();
    });
    // The session the leave let go still reaches the side runtime.
    assert!(effects.iter().any(|e| matches!(e, Effect::DropSession(_))));
}

#[test]
fn a_panic_in_an_adoption_fails_the_new_match_room_alone() {
    let effects = a_faulty_match_room_fails_alone(Fault::Adopt, |rig, ctl| {
        let (tx, input) = rtrb::RingBuffer::new(8);
        rig.producers.push(tx);
        ctl.send(ShardCtl::Join {
            match_id: MatchId([1; 16]),
            req: JoinRequest {
                slot: 1,
                session: SessionId(99),
                user_id: [9; 16],
                resume_tick: None,
                input,
                outbox: Box::new(NoKicks),
            },
        })
        .unwrap();
    });
    assert!(effects.iter().all(
        |e| !matches!(e, Effect::RoomStarted { match_id, .. } if *match_id == MatchId([1; 16]))
    ));
    // The join sent after it finds no room.
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::JoinFailed {
            why: RoomJoinError::Closed,
            ..
        }
    )));
}

#[test]
fn effects_wait_in_the_retry_array_while_the_queue_is_full() {
    let (mut rig, etx, pipe) = Rig::new(2);
    let log = Arc::new(Mutex::new(Vec::new()));
    let start = rig.clock.now_us() + 20_000;
    let h = spawn_shard(cfg(16), rig.clock, etx, pipe).unwrap();
    for r in 0..12u8 {
        let (p, _) = rig.probe(r, &log);
        let room = rig.room(r + 1, start, Box::new(p));
        h.ctl.send(ShardCtl::Adopt(room)).unwrap();
    }
    // Nobody reads until the queue is full: 12 RoomStarted + room effects (Started,
    // PlayerConnected) back up.
    wait_for("a full effect queue", || {
        h.rooms.load(Ordering::Relaxed) == 12 && rig.effects.is_full()
    });
    let mut got = Vec::new();
    wait_for("every start and connect", || {
        got.extend(rig.effects.try_iter());
        let started = got
            .iter()
            .filter(|e| matches!(e, Effect::RoomStarted { .. }))
            .count();
        let connected = got
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Effect::Room {
                        effect: RoomEffect::PlayerConnected(0),
                        ..
                    }
                )
            })
            .count();
        started >= 12 && connected >= 12
    });
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    let started = got
        .iter()
        .filter(|e| matches!(e, Effect::RoomStarted { .. }))
        .count();
    let connected = got
        .iter()
        .filter(|e| {
            matches!(
                e,
                Effect::Room {
                    effect: RoomEffect::PlayerConnected(0),
                    ..
                }
            )
        })
        .count();
    assert_eq!((started, connected), (12, 12));
    drop(got);
    while rig.effects.recv_timeout(Duration::from_millis(500)).is_ok() {}
    h.thread.join().unwrap();
}

#[test]
fn metric_sets_ping_pong_and_count_ticks() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let log = Arc::new(Mutex::new(Vec::new()));
    let (p, _) = rig.probe(0, &log);
    let epoch = rig.clock.now_us() + 10_000;
    let room = rig.room(1, epoch, Box::new(p));
    let h = spawn_shard(cfg(8), rig.clock, etx, pipe).unwrap();
    h.ctl.send(ShardCtl::Adopt(room)).unwrap();
    let mut sets = Vec::new();
    wait_for("5 metric sets with the room", || {
        sets.extend(rig.metrics());
        sets.iter().filter(|c| c.rooms == 1).count() >= 5
    });
    h.ctl.send(ShardCtl::Shutdown).unwrap();
    h.thread.join().unwrap();
    let elapsed = rig.clock.now_us().saturating_sub(epoch);
    sets.extend(rig.metrics());
    // Each set counts its own period, not a running total: together they hold no more than
    // the ticks due.
    let ticks: u64 = sets.iter().map(|c| c.ticks).sum();
    assert!(ticks > 0 && ticks <= due(elapsed) + 1, "{ticks} ticks");
    assert!(sets.iter().filter(|c| c.rooms == 1).all(|c| c.players == 1));
}

#[test]
fn drain_refuses_new_rooms_and_exits_when_empty() {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let log = Arc::new(Mutex::new(Vec::new()));
    let (shard, ctl, _) = build_shard(cfg(8), rig.clock, etx, pipe);
    let (p, _) = rig.probe(0, &log);
    let room = rig.room(1, rig.clock.now_us(), Box::new(p));
    // Both queued before the loop runs, so it reads the Adopt while draining. On a running
    // shard the Adopt would race with the exit of the empty draining loop.
    ctl.send(ShardCtl::Drain).unwrap();
    ctl.send(ShardCtl::Adopt(room)).unwrap();
    std::thread::spawn(move || shard.run()).join().unwrap();
    let e = rig.drain_effects();
    assert!(
        matches!(e[0], Effect::RoomClosed { .. }),
        "the room came back unadopted"
    );
    assert!(matches!(e.last(), Some(Effect::Stopped { shard: 0 })));
}

/// One shard loop run with eight rooms for at least `target` ticks, counted on the shard thread.
fn loop_allocs(target: u64) -> (allocation_counter::AllocationInfo, u64) {
    let (mut rig, etx, pipe) = Rig::new(1024);
    let start = rig.clock.now_us() + 20_000;
    let mut rooms = Vec::new();
    let mut writers = Vec::new();
    for r in 0..8u8 {
        let (tx, rx) = bounded::<Bytes>(256);
        writers.push(std::thread::spawn(move || rx.iter().count()));
        rooms.push(rig.room(
            r + 1,
            start + u64::from(r) * 2_000,
            Box::new(ChanOutbox(tx)),
        ));
    }
    let (shard, ctl, gauge) = build_shard(cfg(16), rig.clock, etx, pipe);
    let t = std::thread::spawn(move || allocation_counter::measure(|| shard.run()));
    for room in rooms {
        ctl.send(ShardCtl::Adopt(room)).unwrap();
    }
    let effects = rig.effects.clone();
    let reader = std::thread::spawn(move || {
        let mut n = 0;
        while let Ok(e) = effects.recv_timeout(Duration::from_secs(30)) {
            n += 1;
            if matches!(e, Effect::Stopped { .. }) {
                break;
            }
            drop(e); // rooms and sessions are freed here, on the side runtime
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
    assert!(reader.join().unwrap() >= 8 * 3);
    drop(rig.producers);
    let frames: usize = writers.into_iter().map(|w| w.join().unwrap()).sum();
    assert!(frames > 8 * 50);
    (info, ticks)
}

/// D1: the loop (adopt, step, publish, effects, metric swaps, shutdown) does not allocate per
/// tick. What the shard thread does allocate is a small set on its channel waits (crossbeam's
/// thread-local context and waker entries, ≈ 10 small blocks); what it frees is its own state
/// when the thread exits. Some of that set is made on the first contended wait, which a run may
/// or may not hit (seen: 2 blocks, 144 bytes, in either run), so the two runs may differ by a
/// few blocks. An allocation per tick or per metric swap would differ by far more.
#[test]
fn the_shard_loop_does_not_allocate_per_tick() {
    let (short, t1) = loop_allocs(480);
    let (long, t4) = loop_allocs(1_920);
    eprintln!("shard loop short ({t1} ticks): {short:?}");
    eprintln!("shard loop long ({t4} ticks): {long:?}");
    assert!(t4 > 2 * t1);
    assert!(
        long.count_total <= short.count_total + 4 && long.bytes_total <= short.bytes_total + 320,
        "allocations grow with run time: {short:?} then {long:?}"
    );
    assert!(
        long.count_total <= 24 && long.bytes_total <= 2_048,
        "{long:?}"
    );
}
