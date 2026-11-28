//! A full overworld channel (mmo T2, mmo.md §0, §10): 100 avatars of every class that wander,
//! cast at what is near and chat, in one view, with the ambient spawner on. Step and publish
//! allocate nothing, and the encoder keeps every client inside its byte budget.
//!
//! `cargo test -p rb_game_room --release --test zone_crowd -- --nocapture` also prints the step
//! and publish times per tick (the numbers in `docs/performance.md`, "MMO T2").
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use allocation_counter::measure;
use bytes::Bytes;
use rb_game_room::zone::{
    AvatarRecord, EntryPoint, InlineStr, LocalChat, SocialCtl, ZoneEffect, ZoneJoin, ZoneRoom,
    ZoneRoomConfig,
};
use rb_game_room::{ModeSpec, Outbox, OutboxError, RoomKind, SessionId};
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::zone::{Action, ActionOp};
use rb_sim_netcode::{
    ChatChannel, Inbound, InputFrame, InputPacket, MatchId, NetMode, TickTimeline,
};
use rb_sim_rng::Pcg32;
use rb_sim_world::WorldConfig;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::ZoneConfig;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};

const AVATARS: usize = 100;
const CLASSES: [&str; 5] = ["warden", "emberwright", "strider", "cyborg", "tamer"];

/// The server's zone mode (`crates/game/app/src/modes.rs`, id 5).
static MODE: ModeSpec = ModeSpec {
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
    slots: 120,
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

fn terrain() -> ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| {
        ZoneTerrain::generate_overworld_rect(DEFAULT_WORLD_SEED, 0, 0, -128, -128, 256, 256)
    })
    .clone()
}

/// `n` walkable points, 3 m apart, as close to the origin as the ground allows: one crowd that
/// sees itself whole.
fn spots(n: usize) -> Vec<(f32, f32)> {
    let t = terrain();
    let mut out = Vec::with_capacity(n);
    for ring in 0..60_i32 {
        for i in -ring..=ring {
            for j in -ring..=ring {
                if i.abs().max(j.abs()) != ring || out.len() == n {
                    continue;
                }
                let (x, z) = (i as f32 * 3.0, j as f32 * 3.0);
                if (-1..=1).all(|a| (-1..=1).all(|b| t.is_walkable(x + a as f32, z + b as f32))) {
                    out.push((x, z));
                }
            }
        }
    }
    assert_eq!(out.len(), n, "not enough open ground");
    out
}

fn record(i: usize, (x, z): (f32, f32)) -> Box<AvatarRecord> {
    let class = CLASSES[i % CLASSES.len()];
    let cid = ClassId(db().classes.find(class).unwrap_or(0) as u16);
    let mut rng = Pcg32::new(i as u64, 1);
    let mut uid = 1;
    let mut id = [0u8; 16];
    id[..8].copy_from_slice(&(i as u64 + 1).to_le_bytes());
    let mut user = id;
    user[15] = 1;
    Box::new(AvatarRecord {
        character_id: id,
        user_id: user,
        epoch: 1,
        sheet: CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid),
        xp: 7,
        x,
        z,
        hp: 0.0,
        resource: -1.0,
        played_s: 100,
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
        name: [b'b'; rb_sim_netcode::zone::NAME_MAX],
        name_len: 6,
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

/// What the socket writers saw: bytes per client and per message tag, and the frames a client
/// was sent in the current tick and at most in one tick.
struct Seen {
    bytes: [AtomicU64; AVATARS],
    tags: [AtomicU64; 256],
    tick_frames: [AtomicU32; AVATARS],
    max_frames: AtomicU32,
}

impl Seen {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            bytes: std::array::from_fn(|_| AtomicU64::new(0)),
            tags: std::array::from_fn(|_| AtomicU64::new(0)),
            tick_frames: std::array::from_fn(|_| AtomicU32::new(0)),
            max_frames: AtomicU32::new(0),
        })
    }

    /// A writer that drains once a tick: the outbox must hold a whole tick's frames.
    fn next_tick(&self) {
        for f in &self.tick_frames {
            self.max_frames
                .fetch_max(f.swap(0, Ordering::Relaxed), Ordering::Relaxed);
        }
    }
}

/// A socket writer: counts the frame and drops it (a kept frame would pin the room's arena).
struct Count(usize, Arc<Seen>);

impl Outbox for Count {
    fn try_send(&mut self, frame: Bytes) -> Result<(), OutboxError> {
        let n = frame.len() as u64;
        self.1.bytes[self.0].fetch_add(n, Ordering::Relaxed);
        self.1.tags[usize::from(frame[0])].fetch_add(n, Ordering::Relaxed);
        self.1.tick_frames[self.0].fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
}

/// One bot's inputs for tick `tick`: a stick that turns every few seconds, a cast at a point in
/// front every 1.2 s for the fighters, an evade now and then.
fn drive(tx: &mut rtrb::Producer<Inbound>, rng: &mut Pcg32, i: usize, tick: u32, seq: &mut u16) {
    let mut frames = [InputFrame::default(); 8];
    let phase = (tick / 60 + i as u32) % 8;
    let (dx, dz) = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ][phase as usize];
    frames[0].move_x = dx * 20_000;
    frames[0].move_y = dz * 20_000;
    let _ = tx.push(Inbound::Input(InputPacket {
        newest_tick: tick,
        ack_tick: tick.saturating_sub(2),
        count: 1,
        frames,
        recv_us: 0,
    }));
    if i.is_multiple_of(2) && (tick + i as u32).is_multiple_of(24) {
        *seq = seq.wrapping_add(1);
        let _ = tx.push(Inbound::Action(Action {
            seq: *seq,
            op: ActionOp::Cast {
                slot: 0,
                target: None,
                point: Some((dx as f32 * 4.0, dz as f32 * 4.0)),
            },
        }));
    }
    if rng.next_u32().is_multiple_of(400) {
        *seq = seq.wrapping_add(1);
        let _ = tx.push(Inbound::Action(Action {
            seq: *seq,
            op: ActionOp::Evade {
                dir_x: dz as f32,
                dir_z: dx as f32,
            },
        }));
    }
}

#[test]
// The test times step and publish itself (the room never reads the clock).
#[allow(clippy::disallowed_methods)]
fn a_hundred_avatars_step_and_publish_without_allocating() {
    let mut cfg = ZoneRoomConfig::new(
        MatchId([2; 16]),
        &MODE,
        ZoneConfig::overworld(11),
        terrain(),
    );
    cfg.save_every_ticks = 200;
    cfg.state.epoch = 1;
    let mut r = ZoneRoom::new(cfg, db(), Arc::new(TickTimeline::new(0, 20))).unwrap();
    let seen = Seen::new();
    let mut bots = Vec::with_capacity(AVATARS);
    for (i, at) in spots(AVATARS).into_iter().enumerate() {
        let (tx, rx) = rtrb::RingBuffer::new(64);
        let j = ZoneJoin {
            session: SessionId(i as u64 + 1),
            character: record(i, at),
            epoch: 1,
            entry: EntryPoint::Saved,
            input: rx,
            outbox: Box::new(Count(i, seen.clone())),
        };
        r.join(j).map_err(|(e, _)| e).unwrap();
        bots.push((tx, Pcg32::new(i as u64, 9), 0_u16));
    }
    let mut pooled = *record(0, (0.0, 0.0));
    let chat = |i: usize, n: u32| {
        let mut id = [0u8; 16];
        id[..8].copy_from_slice(&(i as u64 + 1).to_le_bytes());
        SocialCtl::Chat(LocalChat {
            channel: if n.is_multiple_of(10) {
                ChatChannel::Yell
            } else {
                ChatChannel::Say
            },
            from_character: id,
            from: InlineStr::new("bbbbbb"),
            guild_tag: InlineStr::new(""),
            text: InlineStr::new("load line, a sentence of chat"),
        })
    };
    const TICKS: usize = 200;
    let mut step_us = Vec::with_capacity(TICKS);
    let mut publish_us = Vec::with_capacity(TICKS);
    let mut publish_bytes_max = 0_u32;
    let mut tick_loop = |r: &mut ZoneRoom, n: usize, timed: bool| {
        for _ in 0..n {
            let tick = r.tick() + 1;
            for (i, (tx, rng, seq)) in bots.iter_mut().enumerate() {
                drive(tx, rng, i, tick, seq);
            }
            // About one line a second from 100 bots that chat every 30 s... times three.
            if tick.is_multiple_of(7) {
                r.social(&chat(tick as usize % AVATARS, tick));
            }
            let t0 = Instant::now();
            r.step(u64::from(tick) * 50_000, 1_000 + u64::from(tick) * 50);
            let t1 = Instant::now();
            let p = r.publish();
            let t2 = Instant::now();
            seen.next_tick();
            while let Some(e) = r.peek_effect().copied() {
                if let ZoneEffect::Save(mut t) = e {
                    r.write_save(&mut t, &mut pooled);
                }
                r.effect_sent();
            }
            if timed {
                step_us.push((t1 - t0).as_micros() as u32);
                publish_us.push((t2 - t1).as_micros() as u32);
                publish_bytes_max = publish_bytes_max.max(p.bytes);
            }
        }
    };
    // Warm up: welcomes, the spawner fills, every pool and the arena reach their size.
    tick_loop(&mut r, 200, false);
    let warm: Vec<u64> = seen
        .bytes
        .iter()
        .map(|b| b.swap(0, Ordering::Relaxed))
        .collect();
    assert!(warm.iter().all(|&b| b > 0), "every client was streamed");
    for t in &seen.tags {
        t.store(0, Ordering::Relaxed);
    }
    let join_frames = seen.max_frames.swap(0, Ordering::Relaxed);
    let info = measure(|| tick_loop(&mut r, TICKS, true));
    assert_eq!(info.count_total, 0, "{info:?}");

    let per: Vec<u64> = seen
        .bytes
        .iter()
        .map(|b| b.load(Ordering::Relaxed))
        .collect();
    let max_per_tick = *per.iter().max().unwrap() as f64 / TICKS as f64;
    let mean_per_tick = per.iter().sum::<u64>() as f64 / (TICKS * AVATARS) as f64;
    // mmo.md §0: 800 B a client a tick (16 KB/s at 20 Hz), everything the client is sent.
    assert!(max_per_tick <= 800.0, "{max_per_tick:.0} B/tick");
    // `OwnerState` goes on change only (§9.1). A ready skill's "ready tick" used to be the
    // current tick, which resent the bar and the vitals every tick: 92 B a client a tick.
    let owner = seen.tags[0x46].load(Ordering::Relaxed) as f64;
    let owner_per_tick = owner / (TICKS * AVATARS) as f64;
    assert!(
        owner_per_tick < 8.0,
        "OwnerState {owner_per_tick:.1} B/client/tick"
    );
    // Bytes a client a tick by message tag (`MsgTag`): the delta is held to the byte budget,
    // the owner's own state and the events ride beside it.
    let by_tag: Vec<String> = seen
        .tags
        .iter()
        .enumerate()
        .filter_map(|(tag, b)| {
            let b = b.load(Ordering::Relaxed);
            (b > 0).then(|| format!("{tag:#04x} {:.1}", b as f64 / (TICKS * AVATARS) as f64))
        })
        .collect();
    eprintln!("zone_crowd: B/client/tick by tag: {}", by_tag.join(", "));
    let steady_frames = seen.max_frames.load(Ordering::Relaxed);
    eprintln!(
        "zone_crowd: frames a client a tick at most: {join_frames} (joining), {steady_frames} (steady)"
    );
    // The host gives a zone session an outbox of 16 frames (`rb_game_net::ZONE_OUTBOX_DEPTH`):
    // one tick's frames must fit in half of it, so a writer one tick behind drops nothing.
    assert!(
        join_frames.max(steady_frames) <= 8,
        "{join_frames} / {steady_frames} frames a tick"
    );
    let q = |v: &mut Vec<u32>, p: f64| {
        v.sort_unstable();
        v[((v.len() - 1) as f64 * p) as usize]
    };
    eprintln!(
        "zone_crowd: {AVATARS} avatars, {} monsters; step p50 {} us p99 {} us, publish p50 {} us \
         p99 {} us; per client {mean_per_tick:.0} B/tick mean, {max_per_tick:.0} max, {publish_bytes_max} B a publish at most",
        r.world().monster_count(),
        q(&mut step_us, 0.5),
        q(&mut step_us, 0.99),
        q(&mut publish_us, 0.5),
        q(&mut publish_us, 0.99),
    );
}
