//! A zone room on a real shard thread (mmo.md M1, §4.4, MMO P9): `AdoptZone`, `JoinZone`,
//! saves in pooled records with a rising seq, a save deferred while the pool is empty, and the
//! `Drain` saves of a shutdown.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use bytes::Bytes;
use crossbeam_channel::{Receiver, Sender, bounded};
use rb_game_room::zone::{
    AvatarRecord, EntryPoint, SaveReason, ZoneEffect, ZoneJoin, ZoneRoom, ZoneRoomConfig,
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
    })
}

struct Rig {
    effects: Receiver<Effect>,
    pool: Sender<Box<AvatarRecord>>,
    full_rx: Receiver<Box<ShardMetrics>>,
    ctl: Sender<ShardCtl>,
    thread: std::thread::JoinHandle<()>,
    _input: rtrb::Producer<Inbound>,
}

fn rig(pooled: usize) -> Rig {
    let clock = TickClock::new(Instant::now());
    let (etx, erx) = bounded(1024);
    let (full_tx, full_rx) = bounded(8);
    let (empty_tx, empty_rx) = bounded(8);
    for i in 0..8 {
        empty_tx.send(Box::new(ShardMetrics::new(i))).unwrap();
    }
    let (pool_tx, pool_rx) = bounded(8);
    for _ in 0..pooled {
        pool_tx.send(record()).unwrap();
    }
    let cfg = ShardConfig {
        metrics_period_ms: 100,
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
                character: record(),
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
        full_rx,
        ctl: h.ctl,
        thread: h.thread,
        _input: tx,
    }
}

/// The next `n` saves; each record goes back to the pool. The timeout only bounds a hang.
fn saves(r: &Rig, n: usize) -> Vec<(SaveReason, u64, u64)> {
    let until = Instant::now() + Duration::from_secs(30);
    let mut out = Vec::new();
    while out.len() < n {
        assert!(Instant::now() < until, "timed out with saves {out:?}");
        if let Ok(e) = r.effects.recv_timeout(Duration::from_millis(10))
            && let Effect::ZoneSave { ticket, record, .. } = e
        {
            assert_eq!(record.character_id, [3; 16]);
            out.push((ticket.reason, ticket.seq, record.epoch));
            r.pool.send(record).unwrap();
        }
    }
    out
}

#[test]
fn a_zone_room_saves_through_the_pool_and_drains_at_shutdown() {
    let r = rig(1);
    let s = saves(&r, 3);
    for (k, (reason, seq, epoch)) in s.iter().enumerate() {
        assert_eq!(*reason, SaveReason::Periodic);
        assert_eq!(*seq, k as u64 + 1);
        assert_eq!(*epoch, 6);
    }
    // Shut down with a periodic save unread: it holds the only pooled record.
    let until = Instant::now() + Duration::from_secs(30);
    while r.effects.is_empty() {
        assert!(Instant::now() < until, "no further save");
        std::thread::sleep(Duration::from_millis(2));
    }
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    // Read while the shard stops, as the host does: the Drain save waits for the record.
    let (mut drained, mut closed, mut handed_back) = (false, false, false);
    loop {
        match r.effects.recv_timeout(Duration::from_secs(30)).unwrap() {
            Effect::ZoneSave { ticket, record, .. } => {
                drained |= ticket.reason == SaveReason::Drain;
                // The last one finds no shard left to take it.
                let _ = r.pool.try_send(record);
            }
            Effect::Zone {
                effect: ZoneEffect::Closed,
                ..
            } => closed = true,
            Effect::ZoneClosed { .. } => handed_back = true,
            Effect::Stopped { .. } => break,
            _ => {}
        }
    }
    r.thread.join().unwrap();
    assert!(drained, "a Drain save at shutdown");
    assert!(closed && handed_back, "the room closed and came back");
    assert!(r.effects.is_empty(), "Stopped is the last effect");
}

#[test]
fn an_empty_pool_defers_saves_until_a_record_comes_back() {
    let r = rig(0);
    // Wait for a deferral, handing each metric set's count over as it arrives.
    let deferred = std::iter::from_fn(|| r.full_rx.recv_timeout(Duration::from_secs(30)).ok())
        .any(|m| m.c.zone_save_deferred > 0);
    assert!(deferred);
    assert!(
        !r.effects
            .try_iter()
            .any(|e| matches!(e, Effect::ZoneSave { .. }))
    );
    r.pool.send(record()).unwrap();
    let s = saves(&r, 1);
    assert_eq!(s[0].1, 1, "the deferred save keeps its seq");
    r.ctl.send(ShardCtl::Shutdown).unwrap();
    r.thread.join().unwrap();
}
