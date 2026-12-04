//! The own hero over a real link (`docs/specs/mmo.md` §9.3): a `ZoneRoom` and a `ZoneClient` with
//! the latency and jitter of a TCP-like link between them, and a player who runs, presses Space
//! once a cooldown or mashes it. It counts what the player sees: corrections, the largest one,
//! and the distance the drawn hero went backwards.
//!
//! `OWN_HERO_SECONDS=60 cargo test --release -p rb_game_room --test own_hero -- --nocapture` prints
//! the table of docs/performance.md; `OWN_HERO=<text>` keeps the rows whose link and play have it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};

use bytes::Bytes;
use rb_game_room::zone::{AvatarRecord, EntryPoint, ZoneJoin, ZoneRoom, ZoneRoomConfig};
use rb_game_room::{ModeSpec, Outbox, OutboxError, SessionId};
use rb_sim_content::common::Rarity;
use rb_sim_content::ids::{ClassId, ItemBaseId};
use rb_sim_content::{Content, ContentDb};
use rb_sim_netcode::zone::{Action, ActionOp, TerrainKey, ZoneClient};
use rb_sim_netcode::{
    Inbound, InputFrame, MatchId, MsgTag, NetMode, Ping, Pong, TickTimeline, decode_control,
    decode_input, encode_control, peek_tag,
};
use rb_sim_rng::Pcg32;
use rb_sim_world::rpg::build::CharacterSheet;
use rb_sim_world::rpg::inventory::EquipSlot;
use rb_sim_world::rpg::items::mount_item;
use rb_sim_world::zone::terrain::{DEFAULT_WORLD_SEED, ZoneTerrain};
use rb_sim_world::zone::{ZoneConfig, ZoneEventKind};

const DT_US: u64 = 50_000;
/// The step of the run. The client wakes on its own deadlines, as the worker of `packages/engine`
/// does, each up to `TIMER_US` late.
const STEP_US: u64 = 1_000;
const T0: u64 = 1_000_000;
const TIMER_US: u32 = 4_000;
/// A step of the drawn hero this much longer or shorter than its walk's is a stutter.
const UNEVEN: f32 = 0.2;
const HASH: u64 = 0x5eed;
/// One leg of the walk back and forth.
const LEG_US: u64 = 1_500_000;
/// One leg of the straight run (a hero on foot runs 108 units in it).
const STRAIGHT_US: u64 = 20_000_000;
/// Radians a second of the circle.
const CIRCLE_RATE: f32 = 2.0;

static MODE: ModeSpec = ModeSpec {
    id: 5,
    name: "zone",
    net: NetMode::StateSync,
    tick_hz: 20,
    slots: 1,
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

/// The whole zone (0, 0), as the client generates it.
fn terrain() -> ZoneTerrain {
    static T: OnceLock<ZoneTerrain> = OnceLock::new();
    T.get_or_init(|| ZoneTerrain::generate_overworld(DEFAULT_WORLD_SEED, 0, 0))
        .clone()
}

/// The middle of open ground 32 wide and 8 deep.
fn spawn() -> (f32, f32) {
    static AT: OnceLock<(f32, f32)> = OnceLock::new();
    *AT.get_or_init(|| {
        let t = terrain();
        for r in 0..400 {
            for k in 0..8 {
                let x = (k as f32 - 4.0) * r as f32 * 0.5;
                let z = r as f32 * 0.5;
                let open = |i: i32, j: i32| t.is_walkable(x + i as f32, z + j as f32);
                if (-16..=16).all(|i| (-4..=4).all(|j| open(i, j))) {
                    return (x, z);
                }
            }
        }
        panic!("no open ground");
    })
}

/// One end of open ground as long as the straight run (`LONG`), and 6 deep.
const LONG: i32 = 116;
fn long_spawn() -> (f32, f32) {
    static AT: OnceLock<(f32, f32)> = OnceLock::new();
    *AT.get_or_init(|| {
        let t = terrain();
        for z in (-400..400).step_by(2) {
            let mut run = 0;
            for x in -440..440 {
                let open = (-3..=3).all(|j| t.is_walkable(x as f32, (z + j) as f32));
                run = if open { run + 1 } else { 0 };
                if run == LONG {
                    return ((x - LONG + 4) as f32, z as f32);
                }
            }
        }
        panic!("no long ground");
    })
}

fn record(ride: bool, (x, z): (f32, f32)) -> Box<AvatarRecord> {
    let cid = ClassId(db().classes.find("warrior").unwrap_or(0) as u16);
    let mut rng = Pcg32::new(1, 1);
    let mut uid = 1;
    let mut sheet = CharacterSheet::new_starter(db(), cid, &mut rng, &mut uid);
    if ride {
        sheet.level = 30;
        let steed = ItemBaseId(db().item_bases.find("paper_steed").unwrap() as u16);
        let steed = mount_item(900, steed, Rarity::Unique, 30);
        sheet.inventory.equipment.set(EquipSlot::Mount, Some(steed));
    }
    Box::new(AvatarRecord {
        character_id: [1; 16],
        user_id: [101; 16],
        epoch: 6,
        sheet,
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

#[derive(Clone, Copy, Debug, PartialEq)]
enum Who {
    Link,
    Client,
    /// The shard is late by the whole time and moves its timeline (`docs/specs/server.md` D5).
    Server,
}

/// A link that goes quiet both ways, as a phone's does (a lost segment sent again, a cell change), or
/// a client that does not wake: what was sent meanwhile comes in one piece at the end.
#[derive(Clone, Copy, Debug)]
struct Quiet {
    /// The first one this long after the welcome, then one every `every_us`.
    from_us: u64,
    every_us: u64,
    for_us: u64,
    /// What is quiet: the link, the client's thread or the server's.
    who: Who,
}

impl Quiet {
    /// The end of the quiet time that `at` (since the welcome) is in.
    fn until(&self, at: u64) -> Option<u64> {
        let k = at.checked_sub(self.from_us)? % self.every_us;
        (k < self.for_us).then(|| at + self.for_us - k)
    }
}

#[derive(Clone, Copy, Debug)]
struct Link {
    name: &'static str,
    /// One way, without jitter.
    base_us: u64,
    /// Uniform extra delay of each message, each way.
    jitter_us: u64,
    /// Mean time between lost segments, each holding the stream 200 ms (0: none).
    loss_every_us: u64,
    /// The client wakes only this often (a busy or throttled timer; 0: on its deadlines).
    timer_us: u64,
    quiet: Option<Quiet>,
}

/// One direction of the link: ordered, each message late by `base + jitter`.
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

    fn send(&mut self, at: u64, msg: &[u8]) {
        let jitter = u64::from(self.rng.below(self.link.jitter_us as u32 + 1));
        let every = self.link.loss_every_us / DT_US;
        let hold = if every > 0 && self.rng.below(every as u32) == 0 {
            200_000
        } else {
            0
        };
        let mut due = at + self.link.base_us + jitter + hold;
        let quiet = self.link.quiet.filter(|q| q.who != Who::Server);
        if let Some(end) = quiet.and_then(|q| q.until(due - T0)) {
            due = T0 + end;
        }
        self.last = due.max(self.last);
        self.queue.push_back((self.last, msg.to_vec()));
    }

    fn recv(&mut self, now: u64) -> Option<(u64, Vec<u8>)> {
        if self.queue.front()?.0 > now {
            return None;
        }
        self.queue.pop_front()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Walk {
    Stand,
    /// Back and forth, a leg of `LEG_US` each way.
    Legs,
    /// Back and forth over a long straight, `STRAIGHT_US` each way.
    Straight,
    /// Round in a circle, the stick turning all the time.
    Circle,
}

#[derive(Clone, Copy, Debug)]
struct Play {
    name: &'static str,
    walk: Walk,
    /// On a mount (a unique one, the fastest).
    ride: bool,
    /// Space is pressed this often (0: never).
    press_us: u64,
}

#[derive(Debug, Default)]
struct Score {
    /// Ticks on which a runner's drawn step was not its walk's (`UNEVEN` of it off).
    uneven: u32,
    corrections: u32,
    max_error: f32,
    /// Units the drawn hero went against its walk or its roll.
    back: f32,
    presses: u32,
    rolls: u32,
    refused: u32,
    /// Ticks the room ran without their input.
    late: u32,
    /// The longest a straight runner was drawn in place.
    stand_ms: u32,
    /// The most a drawn step of a straight run was longer than its time asks.
    leap: f32,
    /// The lead the room measured last, in ms.
    lead_ms: i32,
    seconds: f32,
}

impl Score {
    fn per_10s(&self, v: f32) -> f32 {
        v * 10.0 / self.seconds
    }
}

fn run(link: Link, play: Play, seconds: u64) -> Score {
    let t0 = T0;
    let mut cfg = ZoneRoomConfig::new(
        MatchId([1; 16]),
        &MODE,
        ZoneConfig {
            max_avatars: 1,
            ..ZoneConfig::overworld(7)
        },
        terrain(),
    );
    cfg.state.epoch = 4;
    cfg.content_hash = HASH;
    let timeline = Arc::new(TickTimeline::new(t0, 20));
    let mut room = ZoneRoom::new(cfg, db(), timeline.clone()).unwrap();
    let (mut tx, rx) = rtrb::RingBuffer::new(64);
    let out = Out::default();
    room.join(ZoneJoin {
        session: SessionId(1),
        character: record(
            play.ride,
            if play.walk == Walk::Straight {
                long_spawn()
            } else {
                spawn()
            },
        ),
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
    let mut up = Pipe::new(link, 3);
    let mut down = Pipe::new(link, 5);
    let mut now = t0;
    let mut wake = 0;
    let mut timer = Pcg32::new(11, 7);
    c.hello(b"t", now);
    c.clear_outgoing();
    let mut tick = 1u64;
    let mut score = Score::default();
    let warm = t0 + 5_000_000;
    let end = warm + seconds * 1_000_000;
    let mut next_press = if play.press_us > 0 { warm } else { u64::MAX };
    let mut last: Option<(f32, f32)> = None;
    let mut before = 0;
    let mut seen = 0;
    let mut last_tick = 0;
    let mut rolled = 1.0f32;
    let mut last_at = 0;
    let mut stand = 0;
    while now < end {
        now += STEP_US;
        // The server: what arrived, in order, and the ticks that are due.
        loop {
            let mut tick_at = timeline.deadline_us(tick as u32);
            let late = link.quiet.filter(|q| q.who == Who::Server);
            if let Some(end) = late.and_then(|q| q.until(tick_at - t0)) {
                // It wakes at `end`: the slots it missed are skipped.
                timeline.shift((end + t0 - tick_at).div_ceil(DT_US) as u32);
                tick_at = timeline.deadline_us(tick as u32);
            }
            let msg_at = up.queue.front().map_or(u64::MAX, |m| m.0);
            if msg_at.min(tick_at) > now {
                break;
            }
            if msg_at <= tick_at {
                let (at, msg) = up.recv(now).unwrap();
                match peek_tag(&msg).unwrap() {
                    MsgTag::Input => {
                        let _ = tx.push(Inbound::Input(decode_input(&msg, at).unwrap()));
                    }
                    MsgTag::Action => {
                        let a: Action = decode_control(&msg).unwrap();
                        let _ = tx.push(Inbound::Action(a));
                    }
                    MsgTag::Ping => {
                        let p: Ping = decode_control(&msg).unwrap();
                        let mut b = vec![0u8; MsgTag::Pong.max_size()];
                        let pong = Pong {
                            client_us: p.client_us,
                            server_tick_q8: timeline.tick_q8_at(at),
                        };
                        let n = encode_control(&pong, &mut b).unwrap();
                        down.send(at, &b[..n]);
                    }
                    _ => {}
                }
            } else {
                let rep = room.step(tick_at, 1_000);
                room.publish();
                let rejects: u32 = room.take_rejects().iter().copied().sum();
                if tick_at >= warm {
                    let events = room.world().events().iter();
                    score.rolls += events.filter(|e| e.kind == ZoneEventKind::Evade).count() as u32;
                    score.refused += rejects;
                    score.late += u32::from(rep.inputs_missing);
                }
                for f in out.0.lock().unwrap().drain(..) {
                    down.send(tick_at, &f);
                }
                tick += 1;
            }
        }
        // The client.
        let asleep = link
            .quiet
            .filter(|q| q.who == Who::Client)
            .and_then(|q| q.until(now - t0));
        if asleep.is_some() {
            continue;
        }
        while let Some((at, msg)) = down.recv(now) {
            c.on_message(&msg, at).unwrap();
        }
        if now < wake {
            continue;
        }
        let leg = if play.walk == Walk::Straight {
            STRAIGHT_US
        } else {
            LEG_US
        };
        let side = if ((now - t0) / leg).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        if now >= next_press {
            // An uneven hand: up to 40 ms off the beat.
            next_press += play.press_us + (now / 7 % 5) * 10_000;
            score.presses += 1;
            if !c.predictor().dashing() {
                rolled = side;
            }
            c.send_action(ActionOp::Evade {
                dir_x: side,
                dir_z: 0.0,
                tick: 0,
            });
        }
        let (mx, mz) = match play.walk {
            Walk::Stand => (0.0, 0.0),
            Walk::Legs | Walk::Straight => (side, 0.0),
            Walk::Circle => {
                let a = (now - t0) as f32 / 1e6 * CIRCLE_RATE;
                (a.cos(), a.sin())
            }
        };
        let input = InputFrame {
            move_x: (mx * 32767.0) as i16,
            move_y: (mz * 32767.0) as i16,
            ..InputFrame::default()
        };
        c.advance(now, input);
        wake = match now.checked_div(link.timer_us) {
            Some(n) => (n + 1) * link.timer_us,
            None => c.next_wakeup_us() + u64::from(timer.below(TIMER_US)),
        };
        let mut o = c.outgoing();
        while o.len() >= 2 {
            let n = usize::from(u16::from_le_bytes([o[0], o[1]]));
            up.send(now, &o[2..2 + n]);
            o = &o[2 + n..];
        }
        c.clear_outgoing();
        c.sample();
        c.clear_events();
        let (x, z, _) = c.predictor().drawn();
        if now < warm {
            before = c.stats().corrections;
            continue;
        }
        score.corrections += c.stats().corrections - before;
        before = c.stats().corrections;
        if c.stats().server_tick != seen {
            seen = c.stats().server_tick;
            score.max_error = score.max_error.max(c.stats().correction);
        }
        if let Some(lx) = last {
            // Against the walk, not just after a turn (the hero still comes round there), or
            // against the last roll.
            let (dx, dz) = (x - lx.0, z - lx.1);
            let along = match play.walk {
                Walk::Stand => dx * rolled,
                Walk::Legs | Walk::Straight => dx * side,
                Walk::Circle => dx * mx + dz * mz,
            };
            let turning =
                matches!(play.walk, Walk::Legs | Walk::Straight) && (now - t0) % leg < 250_000;
            if along < -0.02 && !turning {
                score.back -= along;
            }
            if play.walk != Walk::Stand && play.press_us == 0 && !turning {
                let step = c.owner().move_speed * DT_US as f32 / 1e6;
                let ran = c.stats().input_tick - last_tick;
                let moved = (dx * dx + dz * dz).sqrt();
                let off = (moved - step * ran as f32).abs();
                score.uneven += u32::from(off > UNEVEN * step);
            }
        }
        // A runner that the page draws in place while the time goes on. A client that slept draws no frame
        // meanwhile: its first one counts from when it woke.
        if let Some(lx) = last
            && play.walk == Walk::Straight
        {
            let want = c.owner().move_speed * (now - last_at) as f32 / 1e6;
            let moved = (x - lx.0).hypot(z - lx.1);
            if moved < want / 4.0 {
                stand += now - last_at;
                score.stand_ms = score.stand_ms.max((stand / 1000) as u32);
            } else {
                stand = 0;
            }
            score.leap = score.leap.max(moved - want);
        }
        last_at = now;
        last = Some((x, z));
        last_tick = c.stats().input_tick;
    }
    score.lead_ms = c.stats().lead_us / 1000;
    score.seconds = (end - warm) as f32 / 1e6;
    score
}

const LINKS: [Link; 5] = [
    Link {
        name: "0 ms, 60 Hz timer",
        base_us: 0,
        jitter_us: 2_000,
        loss_every_us: 0,
        timer_us: 16_667,
        quiet: None,
    },
    Link {
        name: "0 ms",
        base_us: 0,
        jitter_us: 2_000,
        loss_every_us: 0,
        timer_us: 0,
        quiet: None,
    },
    Link {
        name: "80 ms + 0-30",
        base_us: 40_000,
        jitter_us: 30_000,
        loss_every_us: 0,
        timer_us: 0,
        quiet: None,
    },
    Link {
        name: "150 ms + 0-60",
        base_us: 75_000,
        jitter_us: 60_000,
        loss_every_us: 0,
        timer_us: 0,
        quiet: None,
    },
    Link {
        name: "80 ms + 0-30, lossy",
        base_us: 40_000,
        jitter_us: 30_000,
        loss_every_us: 5_000_000,
        timer_us: 0,
        quiet: None,
    },
];

const PLAYS: [Play; 7] = [
    Play {
        name: "running back and forth",
        walk: Walk::Legs,
        ride: false,
        press_us: 0,
    },
    Play {
        name: "running in a circle",
        walk: Walk::Circle,
        ride: false,
        press_us: 0,
    },
    Play {
        name: "riding in a circle",
        walk: Walk::Circle,
        ride: true,
        press_us: 0,
    },
    Play {
        name: "standing, Space once a cooldown",
        walk: Walk::Stand,
        ride: false,
        press_us: 4300000,
    },
    Play {
        name: "standing, mashing Space",
        walk: Walk::Stand,
        ride: false,
        press_us: 150000,
    },
    Play {
        name: "running, Space once a cooldown",
        walk: Walk::Legs,
        ride: false,
        press_us: 4300000,
    },
    Play {
        name: "running, mashing Space",
        walk: Walk::Legs,
        ride: false,
        press_us: 150000,
    },
];

#[test]
fn the_own_hero_does_not_rubber_band() {
    println!(
        "| round trip + jitter | play | presses | rolls | refused | ticks without input | \
         uneven steps / 10 s | corrections / 10 s | largest error | backwards / 10 s |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    let only = std::env::var("OWN_HERO").unwrap_or_default();
    let seconds = std::env::var("OWN_HERO_SECONDS").map_or(15, |s| s.parse().unwrap());
    for link in LINKS {
        for play in PLAYS {
            if !format!("{} {}", link.name, play.name).contains(&only) {
                continue;
            }
            let s = run(link, play, seconds);
            println!(
                "| {} | {} | {} | {} | {} | {} | {:.1} | {:.1} | {:.2} | {:.2} |",
                link.name,
                play.name,
                s.presses,
                s.rolls,
                s.refused,
                s.late,
                s.per_10s(s.uneven as f32),
                s.per_10s(s.corrections as f32),
                s.max_error,
                s.per_10s(s.back),
            );
            let what = format!("{link:?} {play:?}: {s:?}");
            assert_eq!(
                s.refused, 0,
                "a press the server refuses is not sent: {what}"
            );
            assert!(s.per_10s(s.corrections as f32) <= 4.0, "{what}");
            assert!(s.per_10s(s.back) <= 0.2, "{what}");
            if play.press_us > 0 {
                // A 4 s cooldown: mashing rolls on its every end.
                assert!(s.rolls as u64 >= seconds / 5, "{what}");
            }
            assert!(s.rolls as u64 <= seconds / 4 + 1, "{what}");
        }
    }
}

/// One leg on foot on a phone's link, with one or more quiet moments. The room or the link being
/// late is not the hero's: it runs on.
#[test]
fn a_long_straight_run_does_not_stop() {
    let play = Play {
        name: "running straight",
        walk: Walk::Straight,
        ride: false,
        press_us: 0,
    };
    println!(
        "| quiet | for ms | when | longest stand ms | longest leap | corrections | largest error |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- |");
    for (who, what) in [
        (Who::Link, "the link"),
        (Who::Client, "the client's thread"),
        (Who::Server, "the server's thread"),
    ] {
        for ms in [250, 700, 1000] {
            for (from, every, when) in [
                (3_000, 600_000, "once, 3 s after the welcome"),
                (9_000, 600_000, "once, after 9 s"),
                (6_000, 4_000, "every 4 s"),
            ] {
                let link = Link {
                    name: "phone",
                    base_us: 40_000,
                    jitter_us: 30_000,
                    loss_every_us: 0,
                    timer_us: 0,
                    quiet: Some(Quiet {
                        from_us: from * 1000,
                        every_us: every * 1000,
                        for_us: ms * 1000,
                        who,
                    }),
                };
                // One leg: a turn would meet a quiet link.
                let s = run(link, play, 15);
                println!(
                    "| {what} | {ms} | {when} | {} | {:.2} | {} | {:.2} |",
                    s.stand_ms, s.leap, s.corrections, s.max_error
                );
                // A server this late all the time runs out of what the clock may keep.
                if who == Who::Server && every < 600_000 && ms > 700 {
                    continue;
                }
                let what = format!("{link:?}: {s:?}");
                assert!(s.stand_ms <= 60, "{what}");
                assert!(s.leap <= 1.2, "{what}");
            }
        }
    }
}

/// After a late server the clock is too early by what the server skipped. A hero that stands takes
/// it back at once; one that runs does over a while, at a pace nobody sees.
#[test]
fn an_early_clock_comes_back() {
    let link = |from_us| Link {
        name: "phone",
        base_us: 40_000,
        jitter_us: 30_000,
        loss_every_us: 0,
        timer_us: 0,
        quiet: Some(Quiet {
            from_us,
            every_us: 600_000_000,
            for_us: 700_000,
            who: Who::Server,
        }),
    };
    for (walk, after, most) in [
        (Walk::Stand, 5, 150),
        (Walk::Legs, 5, 650),
        (Walk::Legs, 16, 150),
    ] {
        let play = Play {
            name: "",
            walk,
            ride: false,
            press_us: 0,
        };
        let s = run(link((25 - after) * 1_000_000), play, 20);
        println!(
            "{walk:?}, {after} s after a server 700 ms late: a lead of {} ms",
            s.lead_ms
        );
        assert!(s.lead_ms <= most, "{walk:?} after {after} s: {s:?}");
    }
}
