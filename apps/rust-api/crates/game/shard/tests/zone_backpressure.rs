//! Nothing of a save is lost, to a full effect queue or to a panic: `write_save` moves the
//! ledger, market, mail, gold, kill and cup rows into the record it fills, so that record must
//! reach the side runtime. Most tests use a queue of one effect and read it when they choose.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use bytes::Bytes;
use crossbeam_channel::{Receiver, Sender, bounded};
use rb_game_room::zone::{
    AvatarRecord, EntryPoint, SaveReason, SaveTicket, SocialCtl, TransferCtl, ZoneEffect, ZoneJoin,
    ZoneJoinError, ZoneRoom, ZoneRoomConfig,
};
use rb_game_room::{Fault, ModeSpec, Outbox, OutboxError, RoomKind};
use rb_game_shard::{
    Effect, MetricsPipe, SavePipe, ShardConfig, ShardCtl, ShardMetrics, TickClock, spawn_shard,
};
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::{
    Inbound, KickReason, MatchId, MsgTag, NetMode, SessionId, TickTimeline, peek_tag,
};
use rb_sim_rng::Pcg32;
use rb_sim_world::WorldConfig;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::ZoneConfig;
use rb_sim_world::zone::systems::economy::GoldReason;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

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

/// Longer than the 2 s a shutting down shard waits for a pooled record.
const STALL: Duration = Duration::from_millis(2_500);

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

struct Null;

impl Outbox for Null {
    fn try_send(&mut self, _: Bytes) -> Result<(), OutboxError> {
        Ok(())
    }
}

/// Panics on a frame tagged `on` once armed: a bug in a room's publish or abort path.
struct Breaking {
    on: MsgTag,
    armed: Arc<AtomicBool>,
}

impl Outbox for Breaking {
    fn try_send(&mut self, frame: Bytes) -> Result<(), OutboxError> {
        assert!(
            !(self.armed.load(Ordering::Relaxed) && peek_tag(&frame) == Ok(self.on)),
            "injected panic on {:?}",
            self.on
        );
        Ok(())
    }
}

fn blank() -> Box<AvatarRecord> {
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
        gold_flows: Default::default(),
    })
}

/// A character with one row of each kind that travels with one save only.
fn owing() -> Box<AvatarRecord> {
    let mut r = blank();
    r.craft_ledger_len = 1;
    r.market_len = 1;
    r.mail_claims_len = 1;
    r.cup_points = 7;
    r.gold_flows.add(GoldReason::ALL[0], 55);
    r
}

/// A record with rows the database acts on once: a save that overtakes it loses them.
fn carries_once(r: &AvatarRecord) -> bool {
    r.market_len > 0 || r.mail_claims_len > 0 || r.pk.kill_count > 0 || r.cup_points > 0
}

/// Of one lease's saves, in the order they went out: the one that took the once-only rows
/// requires nothing, and every later one requires it (the queue may run them out of order).
fn assert_ordered_after_once(saves: &[(SaveTicket, bool)]) {
    let (first, carries) = saves[0];
    assert!(carries, "the first save takes the joined record's rows");
    assert_eq!(first.requires_seq, 0);
    for (t, carries) in &saves[1..] {
        assert!(!carries, "the rows went out twice: seq {}", t.seq);
        assert_eq!(t.requires_seq, first.seq, "seq {}", t.seq);
    }
}

/// What the saves read so far carried, summed.
#[derive(Default, Debug, PartialEq, Eq)]
struct Rows {
    ledger: u32,
    market: u32,
    mail: u32,
    cup: u32,
    gold: u32,
}

impl Rows {
    const ONCE: Self = Self {
        ledger: 1,
        market: 1,
        mail: 1,
        cup: 7,
        gold: 1,
    };

    fn add(&mut self, r: &AvatarRecord) {
        self.ledger += u32::from(r.craft_ledger_len);
        self.market += u32::from(r.market_len);
        self.mail += u32::from(r.mail_claims_len);
        self.cup += r.cup_points;
        self.gold += u32::from(r.gold_flows != Default::default());
    }
}

struct Rig {
    effects: Receiver<Effect>,
    pool: Sender<Box<AvatarRecord>>,
    metrics: Receiver<Box<ShardMetrics>>,
    empty: Sender<Box<ShardMetrics>>,
    ctl: Sender<ShardCtl>,
    thread: std::thread::JoinHandle<()>,
    clock: TickClock,
    /// Kept so the rooms' input rings stay connected.
    inputs: Vec<rtrb::Producer<Inbound>>,
}

/// A zone room with [`owing`] joined, saving every 2 ticks, on an effect queue of one. The
/// `ZoneStarted` in it is not read yet.
fn rig(pooled: usize) -> Rig {
    let mut r = shard(1, pooled);
    r.room(9, owing(), Box::new(Null));
    r
}

/// A shard with no room yet.
fn shard(effect_cap: usize, pooled: usize) -> Rig {
    let clock = TickClock::new(Instant::now());
    let (etx, erx) = bounded(effect_cap);
    let (full_tx, full_rx) = bounded(8);
    let (empty_tx, empty_rx) = bounded(8);
    for i in 0..8 {
        empty_tx.send(Box::new(ShardMetrics::new(i))).unwrap();
    }
    let (pool_tx, pool_rx) = bounded(8);
    for _ in 0..pooled {
        pool_tx.send(blank()).unwrap();
    }
    let cfg = ShardConfig {
        metrics_period_ms: 50,
        saves: Some(SavePipe { empty: pool_rx }),
        ..ShardConfig::new(0)
    };
    let h = spawn_shard(cfg, clock, etx, MetricsPipe { full_tx, empty_rx }).unwrap();
    Rig {
        effects: erx,
        pool: pool_tx,
        metrics: full_rx,
        empty: empty_tx,
        ctl: h.ctl,
        thread: h.thread,
        clock,
        inputs: Vec::new(),
    }
}

impl Rig {
    /// A zone room named `id` with `character` joined on `outbox`.
    fn room(&mut self, id: u8, character: Box<AvatarRecord>, outbox: Box<dyn Outbox>) {
        let room = self.build(id);
        self.adopt(id, room, character, outbox);
    }

    /// [`Self::room`] that panics at `fault`.
    fn faulty(&mut self, id: u8, fault: Fault, character: Box<AvatarRecord>) {
        let mut room = self.build(id);
        room.arm_fault(fault);
        self.adopt(id, room, character, Box::new(Null));
    }

    fn adopt(
        &mut self,
        id: u8,
        room: Box<ZoneRoom>,
        character: Box<AvatarRecord>,
        outbox: Box<dyn Outbox>,
    ) {
        self.ctl.send(ShardCtl::AdoptZone(room)).unwrap();
        self.join(id, character, outbox);
    }

    fn build(&self, id: u8) -> Box<ZoneRoom> {
        let instance = MatchId([id; 16]);
        let mut zc = ZoneRoomConfig::new(
            instance,
            &ZONE,
            ZoneConfig::dungeon(3),
            ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -64, -64, 128, 128),
        );
        zc.save_every_ticks = 2;
        let tl = Arc::new(TickTimeline::new(self.clock.now_us(), 20));
        Box::new(ZoneRoom::new(zc, db(), tl).unwrap())
    }

    /// `character` joins room `id` on `outbox`.
    fn join(&mut self, id: u8, character: Box<AvatarRecord>, outbox: Box<dyn Outbox>) {
        let (tx, rx) = rtrb::RingBuffer::new(16);
        self.inputs.push(tx);
        self.ctl
            .send(ShardCtl::JoinZone {
                instance: MatchId([id; 16]),
                join: ZoneJoin {
                    session: SessionId(u64::from(id)),
                    character,
                    epoch: 6,
                    entry: EntryPoint::Saved,
                    input: rx,
                    outbox,
                },
            })
            .unwrap();
    }

    fn next(&self) -> Effect {
        self.effects.recv_timeout(Duration::from_secs(30)).unwrap()
    }

    /// Waits until the shard has run `n` more room ticks.
    fn ticks(&self, n: u64) {
        let mut seen = 0;
        while seen < n {
            let mut m = self.metrics.recv_timeout(Duration::from_secs(30)).unwrap();
            seen += m.c.ticks;
            m.reset();
            let _ = self.empty.try_send(m);
        }
    }

    /// Lets the room's `Entered` take the place of `ZoneStarted` in the queue, then leaves the
    /// queue full while saves fall due.
    fn stall_on_a_save(&self) {
        assert!(matches!(self.next(), Effect::ZoneStarted { .. }));
        self.ticks(20);
        assert!(self.effects.is_full());
    }

    /// Reads to `Stopped`. Returns the reasons of the saves seen and the room handed back.
    fn drain(&self, rows: &mut Rows) -> (Vec<SaveReason>, Box<ZoneRoom>) {
        let (mut reasons, mut room) = (Vec::new(), None);
        loop {
            match self.next() {
                Effect::ZoneSave { ticket, record, .. } => {
                    reasons.push(ticket.reason);
                    rows.add(&record);
                    // A shard that has stopped holds the other end no longer.
                    let _ = self.pool.try_send(record);
                }
                Effect::ZoneClosed { room: r, .. } => room = Some(r),
                Effect::Stopped { .. } => return (reasons, room.expect("the room came back")),
                _ => {}
            }
        }
    }
}

#[test]
fn every_save_after_one_with_once_only_rows_requires_it() {
    let r = rig(4);
    let mut seen = Vec::new();
    while seen.len() < 4 {
        if let Effect::ZoneSave { ticket, record, .. } = r.next() {
            seen.push((ticket, carries_once(&record)));
            let _ = r.pool.try_send(record);
        }
    }
    assert_ordered_after_once(&seen);
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    r.drain(&mut Rows::default());
    r.thread.join().unwrap();
}

#[test]
fn the_saves_of_a_panicked_room_keep_the_once_only_order() {
    // No pooled record, so every save is still in the room when it panics.
    let mut r = shard(1024, 0);
    let armed = Arc::new(AtomicBool::new(false));
    let outbox = Breaking {
        on: MsgTag::ZoneDelta,
        armed: armed.clone(),
    };
    r.room(9, owing(), Box::new(outbox));
    r.ticks(20);
    armed.store(true, Ordering::Relaxed);
    let mut room = loop {
        if let Effect::ZoneFailed { room, .. } = r.next() {
            break room;
        }
    };
    let mut seen = Vec::new();
    room.drain_committed(&mut blank(), |effect, record| {
        if let (ZoneEffect::Save(ticket), Some(record)) = (effect, record) {
            seen.push((ticket, carries_once(record)));
        }
    });
    assert!(seen.len() > 1, "periodic saves piled up: {}", seen.len());
    assert_ordered_after_once(&seen);
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    r.thread.join().unwrap();
}

#[test]
fn a_save_refused_by_a_full_queue_keeps_its_rows() {
    let r = rig(4);
    r.stall_on_a_save();
    let mut rows = Rows::default();
    let mut saves = 0;
    while saves < 3 {
        if let Effect::ZoneSave { record, .. } = r.next() {
            rows.add(&record);
            r.pool.send(record).unwrap();
            saves += 1;
            if saves == 1 {
                assert_eq!(rows, Rows::ONCE, "the refused save arrives whole");
            }
        }
    }
    assert_eq!(rows, Rows::ONCE, "and its rows go out once");
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    r.drain(&mut rows);
    r.thread.join().unwrap();
    assert_eq!(rows, Rows::ONCE);
}

#[test]
fn a_shutdown_on_a_stalled_queue_waits_for_it() {
    let r = rig(4);
    r.stall_on_a_save();
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    std::thread::sleep(STALL);
    let mut rows = Rows::default();
    let (reasons, room) = r.drain(&mut rows);
    r.thread.join().unwrap();
    assert!(reasons.contains(&SaveReason::Drain), "{reasons:?}");
    assert_eq!(rows, Rows::ONCE);
    assert!(room.peek_effect().is_none(), "nothing left in the room");
}

#[test]
fn a_shutdown_without_a_pooled_record_hands_the_saves_back_in_the_room() {
    let r = rig(0);
    r.stall_on_a_save();
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    let mut rows = Rows::default();
    let (reasons, mut room) = r.drain(&mut rows);
    r.thread.join().unwrap();
    assert!(reasons.is_empty(), "no record, no save: {reasons:?}");
    // As the host does with a room that comes back.
    let mut reasons = Vec::new();
    while let Some(&effect) = room.peek_effect() {
        if let ZoneEffect::Save(mut ticket) = effect {
            let mut record = blank();
            assert!(room.write_save(&mut ticket, &mut record));
            reasons.push(ticket.reason);
            rows.add(&record);
        }
        room.effect_sent();
    }
    assert!(reasons.contains(&SaveReason::Drain), "{reasons:?}");
    assert_eq!(rows, Rows::ONCE);
}

/// As the host does with a panicked room: what its completed steps queued, added to `rows`.
fn flush(room: &mut ZoneRoom, rows: &mut Rows) -> Vec<SaveReason> {
    let mut buf = blank();
    let mut reasons = Vec::new();
    room.drain_committed(&mut buf, |effect, record| {
        if let (ZoneEffect::Save(ticket), Some(record)) = (effect, record) {
            reasons.push(ticket.reason);
            rows.add(record);
        }
    });
    reasons
}

#[test]
fn a_room_that_panics_gives_out_what_its_completed_steps_queued() {
    // No pooled record: the rows are still in the room when it panics.
    let mut r = shard(1024, 0);
    let armed = Arc::new(AtomicBool::new(false));
    let outbox = Breaking {
        on: MsgTag::ZoneDelta,
        armed: armed.clone(),
    };
    r.room(9, owing(), Box::new(outbox));
    r.ticks(20);
    armed.store(true, Ordering::Relaxed);
    let mut room = loop {
        match r.next() {
            Effect::ZoneFailed { tick, room, .. } => {
                assert!(tick >= 20, "the tick of the panic: {tick}");
                break room;
            }
            Effect::ZoneSave { .. } => panic!("no record, no save"),
            _ => {}
        }
    };
    let mut rows = Rows::default();
    let reasons = flush(&mut room, &mut rows);
    // The periodic saves of completed steps, and no save made from the broken room.
    assert!(!reasons.is_empty());
    assert!(
        reasons.iter().all(|r| *r == SaveReason::Periodic),
        "{reasons:?}"
    );
    assert_eq!(rows, Rows::ONCE);
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    r.thread.join().unwrap();
}

#[test]
fn a_room_that_panics_in_abort_costs_no_other_room_its_saves() {
    let mut r = shard(1024, 4);
    let mut other = blank();
    other.character_id = [5; 16];
    r.room(1, other, Box::new(Null));
    // Added last, so shut down first.
    let outbox = Breaking {
        on: MsgTag::Kick,
        armed: Arc::new(AtomicBool::new(true)),
    };
    r.room(2, owing(), Box::new(outbox));
    r.ticks(10);
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    let (mut rows, mut failed, mut other_drained) = (Rows::default(), None, false);
    loop {
        match r.next() {
            Effect::ZoneSave { ticket, record, .. } => {
                if ticket.character_id == [5; 16] {
                    other_drained |= ticket.reason == SaveReason::Drain;
                } else {
                    rows.add(&record);
                }
                let _ = r.pool.try_send(record);
            }
            Effect::ZoneFailed { instance, room, .. } => failed = Some((instance, room)),
            Effect::Stopped { .. } => break,
            _ => {}
        }
    }
    r.thread.join().unwrap();
    assert!(other_drained, "the other room was saved");
    let (instance, mut room) = failed.expect("the broken room came back");
    assert_eq!(instance, MatchId([2; 16]));
    let reasons = flush(&mut room, &mut rows);
    assert!(!reasons.contains(&SaveReason::Drain), "{reasons:?}");
    // The rows went out with the periodic saves before the panic, and once.
    assert_eq!(rows, Rows::ONCE);
}

/// A room whose `trigger` runs into a panic in its outbox, beside a healthy one.
fn a_control_panic_fails_its_room_alone(trigger: impl FnOnce(&mut Rig)) {
    // Only a kick reaches the broken part, and only the trigger sends one.
    let outbox = Breaking {
        on: MsgTag::Kick,
        armed: Arc::new(AtomicBool::new(true)),
    };
    a_broken_room_fails_alone(|r| r.room(9, owing(), Box::new(outbox)), trigger);
}

/// A room (9, added by `broken`) whose `trigger` runs into a panic, beside a healthy one: the
/// shard lives, the broken room comes back failed with only what its completed steps queued, the
/// other drains as usual.
fn a_broken_room_fails_alone(broken: impl FnOnce(&mut Rig), trigger: impl FnOnce(&mut Rig)) {
    // No pooled record: what the completed steps queued is still in the rooms.
    let mut r = shard(1024, 0);
    let mut other = blank();
    other.character_id = [5; 16];
    r.room(1, other, Box::new(Null));
    broken(&mut r);
    r.ticks(20);
    trigger(&mut r);
    let mut room = loop {
        match r.next() {
            Effect::ZoneFailed {
                instance,
                tick,
                room,
                ..
            } => {
                assert_eq!(instance, MatchId([9; 16]));
                assert!(tick > 0);
                break room;
            }
            Effect::ZoneSave { .. } => panic!("no record, no save"),
            _ => {}
        }
    };
    let mut rows = Rows::default();
    let reasons = flush(&mut room, &mut rows);
    assert!(!reasons.is_empty());
    assert!(
        reasons.iter().all(|r| *r == SaveReason::Periodic),
        "{reasons:?}"
    );
    assert_eq!(rows, Rows::ONCE);

    // The shard still runs the other room.
    r.ticks(40);
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    let (_, other) = r.drain(&mut Rows::default());
    assert_eq!(other.instance_id(), MatchId([1; 16]));
    r.thread.join().unwrap();
}

#[test]
fn a_panic_in_a_join_fails_that_room_alone() {
    // The same lease again takes the avatar back and kicks the old session.
    a_control_panic_fails_its_room_alone(|r| r.join(9, owing(), Box::new(Null)));
}

#[test]
fn a_panic_in_a_social_message_fails_that_room_alone() {
    a_control_panic_fails_its_room_alone(|r| {
        r.ctl
            .send(ShardCtl::Social {
                instance: MatchId([9; 16]),
                msg: SocialCtl::Kick {
                    character_id: [3; 16],
                    max_epoch: 6,
                    reason: KickReason::Banned,
                },
            })
            .unwrap();
    });
}

#[test]
fn a_panic_in_a_leave_fails_that_room_alone() {
    a_broken_room_fails_alone(
        |r| r.faulty(9, Fault::Leave, owing()),
        |r| {
            r.ctl
                .send(ShardCtl::LeaveZone {
                    instance: MatchId([9; 16]),
                    session: SessionId(9),
                })
                .unwrap();
        },
    );
}

#[test]
fn a_panic_in_a_drain_fails_that_room_alone() {
    // No pooled record: what the completed steps queued is still in the rooms.
    let mut r = shard(1024, 0);
    // The broken room sits between two healthy ones: both must still be told to drain, though
    // its removal moves the last room into its place.
    let mut first = blank();
    first.character_id = [5; 16];
    r.room(1, first, Box::new(Null));
    r.faulty(9, Fault::Drain, owing());
    let mut last = blank();
    last.character_id = [6; 16];
    r.room(2, last, Box::new(Null));
    r.ticks(30);
    r.ctl.send(ShardCtl::Drain).unwrap();
    let mut room = loop {
        match r.next() {
            Effect::ZoneFailed { instance, room, .. } => {
                assert_eq!(instance, MatchId([9; 16]));
                break room;
            }
            Effect::ZoneSave { .. } => panic!("no record, no save"),
            _ => {}
        }
    };
    let mut rows = Rows::default();
    let reasons = flush(&mut room, &mut rows);
    assert!(
        !reasons.is_empty() && reasons.iter().all(|r| *r == SaveReason::Periodic),
        "{reasons:?}"
    );
    assert_eq!(rows, Rows::ONCE);

    r.ticks(20);
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    let mut healthy = Vec::new();
    loop {
        match r.next() {
            Effect::ZoneClosed { room, .. } => healthy.push(room),
            Effect::ZoneFailed { instance, .. } => panic!("{instance:?} failed too"),
            Effect::Stopped { .. } => break,
            _ => {}
        }
    }
    r.thread.join().unwrap();
    let mut ids: Vec<u8> = healthy.iter().map(|z| z.instance_id().0[0]).collect();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2]);
    assert!(healthy.iter().all(|z| z.draining()), "both were told");
}

#[test]
fn a_panic_in_an_adoption_fails_the_new_room_alone() {
    let mut r = shard(1024, 4);
    let mut other = blank();
    other.character_id = [5; 16];
    r.room(1, other, Box::new(Null));
    r.ticks(10);
    r.faulty(9, Fault::Adopt, owing());

    // The room comes back failed and was never announced; the join sent after it is refused.
    let (mut failed, mut refused) = (None, false);
    while failed.is_none() || !refused {
        match r.next() {
            Effect::ZoneFailed { instance, room, .. } => failed = Some((instance, room)),
            Effect::ZoneStarted { instance, .. } => {
                assert_eq!(instance, MatchId([1; 16]), "9 never started");
            }
            Effect::ZoneJoinFailed { instance, why, .. } => {
                assert_eq!(instance, MatchId([9; 16]));
                assert_eq!(why, ZoneJoinError::Closed);
                assert!(failed.is_some(), "the room failed first");
                refused = true;
            }
            Effect::ZoneSave { record, .. } => {
                let _ = r.pool.try_send(record);
            }
            _ => {}
        }
    }
    let (instance, mut room) = failed.unwrap();
    assert_eq!(instance, MatchId([9; 16]));
    // It never ran: there is nothing to write.
    let mut rows = Rows::default();
    assert!(flush(&mut room, &mut rows).is_empty());
    assert_eq!(rows, Rows::default());

    // The shard still runs the other room, and saves it.
    let mut saved = false;
    while !saved {
        if let Effect::ZoneSave { ticket, record, .. } = r.next() {
            assert_eq!(ticket.character_id, [5; 16]);
            saved = ticket.reason == SaveReason::Periodic;
            r.pool.send(record).unwrap();
        }
    }
    let mut panics = 0;
    let deadline = Instant::now() + Duration::from_secs(30);
    while panics == 0 && Instant::now() < deadline {
        let mut m = r.metrics.recv_timeout(Duration::from_secs(30)).unwrap();
        panics += m.c.panics;
        m.reset();
        let _ = r.empty.try_send(m);
    }
    assert_eq!(panics, 1);
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    let (reasons, other) = r.drain(&mut Rows::default());
    assert!(reasons.contains(&SaveReason::Drain), "{reasons:?}");
    assert_eq!(other.instance_id(), MatchId([1; 16]));
    r.thread.join().unwrap();
}

#[test]
fn a_panic_in_a_transfer_answer_fails_the_room_not_the_shard() {
    let mut r = shard(1024, 4);
    let outbox = Breaking {
        on: MsgTag::ZoneTransfer,
        armed: Arc::new(AtomicBool::new(true)),
    };
    r.room(9, owing(), Box::new(outbox));
    r.ticks(10);
    // The drain hands the avatar over: its `Handoff` save asks for a transfer token.
    r.ctl.send(ShardCtl::Drain).unwrap();
    loop {
        if let Effect::ZoneSave { ticket, record, .. } = r.next() {
            r.pool.send(record).unwrap();
            if ticket.reason == SaveReason::Handoff {
                break;
            }
        }
    }
    r.ctl
        .send(ShardCtl::Transfer {
            instance: MatchId([9; 16]),
            msg: TransferCtl::Ready {
                character_id: [3; 16],
                epoch: 6,
                token: [b'a'; 32],
                zone: [0; 32],
                zone_len: 0,
                kind: 0,
            },
        })
        .unwrap();
    let mut failed = false;
    loop {
        match r.next() {
            Effect::ZoneFailed { instance, .. } => failed = instance == MatchId([9; 16]),
            Effect::ZoneSave { record, .. } => {
                let _ = r.pool.try_send(record);
            }
            // The draining shard ends once the room is gone.
            Effect::Stopped { .. } => break,
            _ => {}
        }
    }
    assert!(failed);
    r.thread.join().unwrap();
}
