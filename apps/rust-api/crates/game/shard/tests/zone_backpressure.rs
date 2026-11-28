//! A full effect queue loses nothing of a save: `write_save` moves the ledger, market, mail,
//! gold, kill and cup rows into the record it fills, so that record must reach the side runtime.
//! The queue here holds one effect and the tests read it when they choose.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use bytes::Bytes;
use crossbeam_channel::{Receiver, Sender, bounded};
use rb_game_room::zone::{
    AvatarRecord, EntryPoint, SaveReason, ZoneJoin, ZoneRoom, ZoneRoomConfig,
};
use rb_game_room::{ModeSpec, Outbox, OutboxError, RoomKind};
use rb_game_shard::{
    Effect, MetricsPipe, SavePipe, ShardConfig, ShardCtl, ShardMetrics, TickClock, spawn_shard,
};
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::{Inbound, MatchId, NetMode, SessionId, TickTimeline};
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
        self.cup += u32::from(r.cup_points);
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
    _input: rtrb::Producer<Inbound>,
}

/// A zone room with [`owing`] joined, saving every 2 ticks, on an effect queue of one. The
/// `ZoneStarted` in it is not read yet.
fn rig(pooled: usize) -> Rig {
    let clock = TickClock::new(Instant::now());
    let (etx, erx) = bounded(1);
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
    let mut zc = ZoneRoomConfig::new(
        MatchId([9; 16]),
        &ZONE,
        ZoneConfig::dungeon(3),
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -64, -64, 128, 128),
    );
    zc.save_every_ticks = 2;
    let tl = Arc::new(TickTimeline::new(clock.now_us(), 20));
    let room = Box::new(ZoneRoom::new(zc, db(), tl).unwrap());
    h.ctl.send(ShardCtl::AdoptZone(room)).unwrap();
    let (tx, rx) = rtrb::RingBuffer::new(16);
    h.ctl
        .send(ShardCtl::JoinZone {
            instance: MatchId([9; 16]),
            join: ZoneJoin {
                session: SessionId(1),
                character: owing(),
                epoch: 6,
                entry: EntryPoint::Saved,
                input: rx,
                outbox: Box::new(Null),
            },
        })
        .unwrap();
    Rig {
        effects: erx,
        pool: pool_tx,
        metrics: full_rx,
        empty: empty_tx,
        ctl: h.ctl,
        thread: h.thread,
        _input: tx,
    }
}

impl Rig {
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
        if let rb_game_room::zone::ZoneEffect::Save(ticket) = effect {
            let mut record = blank();
            assert!(room.write_save(&ticket, &mut record));
            reasons.push(ticket.reason);
            rows.add(&record);
        }
        room.effect_sent();
    }
    assert!(reasons.contains(&SaveReason::Drain), "{reasons:?}");
    assert_eq!(rows, Rows::ONCE);
}
