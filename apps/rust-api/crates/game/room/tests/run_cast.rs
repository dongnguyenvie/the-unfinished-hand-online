//! Casting while running over a real link (`docs/specs/mmo.md` §9.3, issue #403): a `ZoneRoom`, an archer who
//! runs in a circle and holds the basic attack, and somebody who watches. Both links are late and lose segments.
//! It counts what each of the two sees of the archer.
//!
//! `cargo test --release -p rb_game_room --test run_cast -- --nocapture` prints the table of
//! docs/performance.md. The play without a shot is the baseline of the link alone.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};

use bytes::Bytes;
use rb_game_room::zone::{AvatarRecord, EntryPoint, ZoneJoin, ZoneRoom, ZoneRoomConfig};
use rb_game_room::{ModeSpec, Outbox, OutboxError, SessionId};
use rb_sim_content::combat::SkillDef;
use rb_sim_content::ids::ClassId;
use rb_sim_content::{Content, ContentDb, Table};
use rb_sim_netcode::zone::{Action, ActionOp, TerrainKey, ZoneClient, avatar_wire, zflags};
use rb_sim_netcode::{
    Inbound, InputFrame, MatchId, MsgTag, NetMode, Ping, Pong, TickTimeline, decode_control,
    decode_input, encode_control, peek_tag,
};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneConfig, ZoneEventKind};

const STEP_US: u64 = 1_000;
const T0: u64 = 1_000_000;
const WARM_US: u64 = 5_000_000;
const SECONDS: u64 = 60;
const HASH: u64 = 0x5eed;
/// Radians a second of the circle.
const CIRCLE_RATE: f32 = 1.2;
/// The attack button, held: a cast command this often.
const HELD: u64 = 150_000;
/// Tapped: each shot starts and ends alone.
const TAPPED: u64 = 1_130_000;

static MODE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    net: NetMode::StateSync,
    tick_hz: 20,
    slots: 2,
    byte_budget: 800,
    view_radius_cells: 8,
};

/// The shipped content with `cast_run` on the archer's basic attack.
fn db(share: Option<f32>) -> &'static ContentDb {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    let db = &CONTENT
        .get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../../../content/gen/content.bin"
            );
            Content::decode(&std::fs::read(path).unwrap()).unwrap()
        })
        .db;
    let mut new = db.clone();
    let mut rows: Vec<SkillDef> = db.skills.rows().to_vec();
    rows[db.skills.find("quickshot").unwrap()].cast_run = share;
    new.skills = Table::new(rows);
    Box::leak(Box::new(new))
}

fn terrain() -> ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0))
        .clone()
}

/// The middle of open ground 28 wide and deep.
fn spawn() -> (f32, f32) {
    static AT: OnceLock<(f32, f32)> = OnceLock::new();
    *AT.get_or_init(|| {
        let t = terrain();
        let open = |x: i32, z: i32| {
            (-14..=14).all(|i| (-14..=14).all(|j| t.is_walkable((x + i) as f32, (z + j) as f32)))
        };
        (-100..100)
            .flat_map(|x| (-100..100).map(move |z| (x * 4, z * 4)))
            .find(|&(x, z)| open(x, z))
            .map(|(x, z)| (x as f32, z as f32))
            .expect("open ground")
    })
}

fn record(db: &'static ContentDb, n: u8, (x, z): (f32, f32)) -> Box<AvatarRecord> {
    let cid = ClassId(db.classes.find("strider").unwrap() as u16);
    let mut uid = 1;
    Box::new(AvatarRecord {
        character_id: [n; 16],
        user_id: [100 + n; 16],
        epoch: 6,
        sheet: CharacterSheet::new_starter(db, cid, &mut Pcg32::new(1, 1), &mut uid),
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

#[derive(Clone, Default)]
struct Out(Arc<Mutex<Vec<Bytes>>>);

impl Outbox for Out {
    fn try_send(&mut self, frame: Bytes) -> Result<(), OutboxError> {
        self.0.lock().unwrap().push(frame);
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
struct Link {
    name: &'static str,
    /// One way, without jitter.
    base_us: u64,
    jitter_us: u64,
    /// One segment in so many is lost: it and what follows come 200 ms later (0: none).
    lost_in: u32,
}

/// One direction of a link: ordered.
struct Pipe {
    link: Link,
    rng: Pcg32,
    last: u64,
    queue: VecDeque<(u64, Vec<u8>)>,
}

impl Pipe {
    fn new(link: Link, seed: u64) -> Self {
        Self {
            link,
            rng: Pcg32::new(seed, 7),
            last: 0,
            queue: VecDeque::new(),
        }
    }

    /// What is sent at once goes in one segment.
    fn send(&mut self, at: u64, msgs: &[Vec<u8>]) {
        if msgs.is_empty() {
            return;
        }
        let l = self.link;
        let mut due = at + l.base_us + u64::from(self.rng.below(l.jitter_us as u32 + 1));
        if l.lost_in > 0 && self.rng.below(l.lost_in) == 0 {
            due += 200_000;
        }
        self.last = due.max(self.last);
        self.queue
            .extend(msgs.iter().map(|m| (self.last, m.clone())));
    }

    fn recv(&mut self, now: u64) -> Option<(u64, Vec<u8>)> {
        self.queue.pop_front_if(|m| m.0 <= now)
    }
}

/// A player: the client, its link and the room's end of it.
struct Player {
    c: ZoneClient,
    up: Pipe,
    down: Pipe,
    tx: rtrb::Producer<Inbound>,
    out: Out,
}

impl Player {
    fn join(room: &mut ZoneRoom, db: &'static ContentDb, n: u8, link: Link) -> Self {
        let (tx, rx) = rtrb::RingBuffer::new(64);
        let out = Out::default();
        let at = spawn();
        room.join(ZoneJoin {
            session: SessionId(u64::from(n)),
            character: record(db, n, (at.0 + f32::from(n - 1), at.1)),
            epoch: 6,
            entry: EntryPoint::Saved,
            input: rx,
            outbox: Box::new(out.clone()),
        })
        .map_err(|(e, _)| e)
        .unwrap();
        let mut c = ZoneClient::new(HASH);
        c.preload_terrain(
            DEFAULT_WORLD_SEED,
            TerrainKey::Overworld { zx: 0, zz: 0 },
            Box::new(terrain()),
        );
        c.hello(b"t", T0);
        c.clear_outgoing();
        Self {
            c,
            up: Pipe::new(link, 2 * u64::from(n) + 1),
            down: Pipe::new(link, 2 * u64::from(n) + 2),
            tx,
            out,
        }
    }

    /// The room takes what arrived up to `to`.
    fn arrive(&mut self, to: u64, timeline: &TickTimeline) {
        while let Some((at, msg)) = self.up.recv(to) {
            match peek_tag(&msg).unwrap() {
                MsgTag::Input => {
                    let _ = self
                        .tx
                        .push(Inbound::Input(decode_input(&msg, at).unwrap()));
                }
                MsgTag::Action => {
                    let a: Action = decode_control(&msg).unwrap();
                    let _ = self.tx.push(Inbound::Action(a));
                }
                MsgTag::Ping => {
                    let p: Ping = decode_control(&msg).unwrap();
                    let mut b = vec![0u8; MsgTag::Pong.max_size()];
                    let pong = Pong {
                        client_us: p.client_us,
                        server_tick_q8: timeline.tick_q8_at(at),
                    };
                    let n = encode_control(&pong, &mut b).unwrap();
                    b.truncate(n);
                    self.down.send(at, &[b]);
                }
                _ => {}
            }
        }
    }

    fn publish(&mut self, at: u64) {
        let frames: Vec<Vec<u8>> = self
            .out
            .0
            .lock()
            .unwrap()
            .drain(..)
            .map(|f| f.to_vec())
            .collect();
        self.down.send(at, &frames);
    }

    fn read(&mut self, now: u64) {
        while let Some((at, msg)) = self.down.recv(now) {
            self.c.on_message(&msg, at).unwrap();
        }
    }

    fn write(&mut self, now: u64) {
        let mut o = self.c.outgoing();
        let mut msgs = Vec::new();
        while o.len() >= 2 {
            let n = usize::from(u16::from_le_bytes([o[0], o[1]]));
            msgs.push(o[2..2 + n].to_vec());
            o = &o[2 + n..];
        }
        self.c.clear_outgoing();
        self.up.send(now, &msgs);
    }
}

#[derive(Debug, Default)]
struct Score {
    shots: u32,
    /// The server's mean speed as a share of the run's.
    pace: f32,
    corrections: u32,
    max_error: f32,
    /// Units the drawn hero went against its walk.
    back: f32,
    /// The shortest and the longest drawn step of a tick, as a share of a run step.
    steps: (f32, f32),
    /// Ticks in which the drawn own hero faced what it shot at, of those it shot in.
    facing: f32,
    /// What the watcher sees: units against the walk, and the largest distance between the archer drawn
    /// and where the server had it at that time.
    seen_back: f32,
    seen_error: f32,
}

fn run(link: Link, share: Option<f32>, press_us: u64) -> Score {
    let db = db(share);
    let mut cfg = ZoneRoomConfig::new(
        MatchId([1; 16]),
        &MODE,
        ZoneConfig {
            max_avatars: 2,
            spawning: false,
            ..ZoneConfig::overworld(7)
        },
        terrain(),
    );
    cfg.state.epoch = 4;
    cfg.content_hash = HASH;
    let timeline = Arc::new(TickTimeline::new(T0, 20));
    let mut room = ZoneRoom::new(cfg, db, timeline.clone()).unwrap();
    let mut archer = Player::join(&mut room, db, 1, link);
    let mut watcher = Player::join(&mut room, db, 2, link);

    let mut s = Score {
        steps: (9.0, 0.0),
        ..Score::default()
    };
    let (mut now, mut tick) = (T0, 1u32);
    let warm = T0 + WARM_US;
    let end = warm + SECONDS * 1_000_000;
    let mut press = warm;
    // Where the server had the archer, by tick.
    let mut truth = vec![(0.0f32, 0.0f32); 1];
    let mut before = 0;
    let (mut own, mut own_tick) = (None::<(f32, f32)>, 0);
    let mut seen = None::<(f32, f32)>;
    let (mut faced, mut shot) = (0u32, 0u32);
    let (mut paced, mut paces) = (0.0f32, 0u32);
    while now < end {
        now += STEP_US;
        let tick_at = timeline.deadline_us(tick);
        if tick_at <= now {
            archer.arrive(tick_at, &timeline);
            watcher.arrive(tick_at, &timeline);
            room.step(tick_at, 1_000);
            room.publish();
            let w = room.world();
            let mv = &w.avatars().mv[0];
            if tick_at >= warm {
                let shots = w.events().iter();
                s.shots += shots.filter(|e| e.kind == ZoneEventKind::SkillCast).count() as u32;
                let (x, z) = truth[truth.len() - 1];
                paced += (mv.x - x).hypot(mv.z - z) / (mv.speed * 0.05);
                paces += 1;
            }
            truth.push((mv.x, mv.z));
            archer.publish(tick_at);
            watcher.publish(tick_at);
            tick += 1;
        }

        archer.read(now);
        watcher.read(now);
        let a = (now - T0) as f32 / 1e6 * CIRCLE_RATE;
        let (mx, mz) = (a.cos(), a.sin());
        if archer.c.next_wakeup_us() <= now {
            let drawn = archer.c.predictor().drawn();
            if press_us > 0 && now >= press {
                press += press_us;
                // At a point to its left, across its way.
                archer.c.send_action(ActionOp::Cast {
                    slot: 0,
                    target: None,
                    point: Some((drawn.0 - mz * 8.0, drawn.1 + mx * 8.0)),
                });
            }
            archer.c.advance(
                now,
                InputFrame {
                    move_x: (mx * 32767.0) as i16,
                    move_y: (mz * 32767.0) as i16,
                    ..InputFrame::default()
                },
            );
            archer.write(now);
            archer.c.sample();
            archer.c.clear_events();
            let st = *archer.c.stats();
            let (x, z, yaw) = archer.c.predictor().drawn();
            if now >= warm {
                s.corrections += st.corrections - before;
                s.max_error = s.max_error.max(st.correction);
                let ran = st.input_tick - own_tick;
                if let Some((lx, lz)) = own
                    && ran > 0
                {
                    let (dx, dz) = (x - lx, z - lz);
                    s.back += (-(dx * mx + dz * mz) - 0.02).max(0.0);
                    let step = archer.c.owner().move_speed * 0.05 * ran as f32;
                    let d = dx.hypot(dz) / step;
                    s.steps = (s.steps.0.min(d), s.steps.1.max(d));
                }
                if archer.c.predictor().state().lock_yaw {
                    shot += 1;
                    // `yaw_from_dir` of (-mz, mx).
                    let off = yaw - mz.atan2(mx);
                    faced += u32::from(off.cos() > 0.75);
                }
            }
            before = st.corrections;
            own = Some((x, z));
            own_tick = st.input_tick;
        }
        if watcher.c.next_wakeup_us() <= now {
            watcher.c.advance(now, InputFrame::default());
            watcher.write(now);
            let at = watcher.c.render_tick_q8() as f32 / 256.0;
            let view = watcher.c.sample().iter().find(|v| v.id == avatar_wire(0));
            let view = view.map(|v| (v.x, v.z, v.flags));
            watcher.c.clear_events();
            if let Some((x, z, flags)) = view
                && now >= warm
            {
                assert_eq!(flags & zflags::HELD, 0);
                if let Some((lx, lz)) = seen {
                    // Its walk is drawn late, so along the way between the two ticks it is drawn at.
                    let (i, f) = (at as usize, at.fract());
                    if i + 1 < truth.len() {
                        let (p, q) = (truth[i], truth[i + 1]);
                        let way = ((q.0 - p.0), (q.1 - p.1));
                        let l = way.0.hypot(way.1).max(1e-3);
                        let along = ((x - lx) * way.0 + (z - lz) * way.1) / l;
                        s.seen_back += (-along - 0.02).max(0.0);
                        let (tx, tz) = (p.0 + way.0 * f, p.1 + way.1 * f);
                        s.seen_error = s.seen_error.max((x - tx).hypot(z - tz));
                    }
                }
                seen = Some((x, z));
            }
        }
    }
    s.pace = paced / paces as f32;
    s.facing = faced as f32 / shot.max(1) as f32;
    s
}

const LINKS: [Link; 3] = [
    Link {
        name: "0 ms",
        base_us: 0,
        jitter_us: 2_000,
        lost_in: 0,
    },
    Link {
        name: "150 ms + 0-30",
        base_us: 75_000,
        jitter_us: 15_000,
        lost_in: 0,
    },
    Link {
        name: "150 ms + 0-30, 2 % lost",
        base_us: 75_000,
        jitter_us: 15_000,
        lost_in: 50,
    },
];

#[test]
fn an_archer_shoots_on_the_run_without_rubber_banding() {
    println!(
        "| round trip + jitter | play | shots | server's pace | corrections / min | largest error | backwards | \
         drawn step, of a run step | faces its aim | seen: backwards | seen: largest error |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for link in LINKS {
        let mut base = Score::default();
        for (name, share, press_us) in [
            ("no shot", None, 0),
            ("held, as every skill today (20 %)", None, HELD),
            ("held, `cast_run` 0.85", Some(0.85), HELD),
            ("held, `cast_run` 1", Some(1.0), HELD),
            ("tapped, as every skill today (20 %)", None, TAPPED),
            ("tapped, `cast_run` 0.85", Some(0.85), TAPPED),
            ("tapped, `cast_run` 1", Some(1.0), TAPPED),
        ] {
            let s = run(link, share, press_us);
            println!(
                "| {} | {name} | {} | {:.2} | {} | {:.2} | {:.2} | {:.2} to {:.2} | {:.0} % | {:.2} | {:.2} |",
                link.name,
                s.shots,
                s.pace,
                s.corrections,
                s.max_error,
                s.back,
                s.steps.0,
                s.steps.1,
                s.facing * 100.0,
                s.seen_back,
                s.seen_error,
            );
            if press_us == 0 {
                base = s;
                continue;
            }
            let Some(share) = share else {
                continue;
            };
            let what = format!("{link:?} {name}: {s:?}, without a shot {base:?}");
            assert!(s.shots as u64 >= SECONDS * 4 / 5, "{what}");
            assert!(s.pace >= share - 0.01, "{what}");
            assert!(s.corrections <= base.corrections + 2, "{what}");
            assert!(s.max_error <= base.max_error + 0.5, "{what}");
            assert!(s.back <= base.back + 0.02, "{what}");
            assert!(s.seen_back <= base.seen_back + 0.02, "{what}");
            assert!(s.seen_error <= base.seen_error + 0.1, "{what}");
        }
    }
}
