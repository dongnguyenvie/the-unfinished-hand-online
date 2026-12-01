//! Remote entities under network jitter (`docs/specs/mmo.md` §9.3, docs/performance.md "Remote
//! entities under jitter"): a scripted server sends `ZoneDelta`s of monsters walking known paths
//! through a TCP-like link (ordered, each message `BASE_US` + random jitter late, sometimes a
//! retransmit holding the stream 200–400 ms), and a real `ZoneClient` draws them at 60 frames a
//! second. Per frame and entity it measures what a player sees: the drawn position against the
//! true one at the render tick, frames with no movement while the monster walks (stalls), and
//! frame-to-frame moves far off the true move (snaps).
//!
//! `cargo test -p rb_sim_netcode --test zone_jitter -- --nocapture` prints the table.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::VecDeque;

use rb_sim_netcode::zone::{
    TerrainKey, ZDeltaWriter, ZEntity, ZKind, ZONE_DELTA_MAX, ZONE_PROTO_VERSION, ZoneClient,
    ZoneClientState, ZoneQuant, ZoneWelcome, monster_wire,
};
use rb_sim_netcode::{
    DeltaHeader, InputFrame, MsgTag, Ping, Pong, decode_control, encode_control, peek_tag,
};
use rb_sim_rng::Pcg32;

const DT_US: u64 = 50_000;
const FRAME_US: u64 = 16_667;
/// One-way latency without jitter.
const BASE_US: u64 = 40_000;
const ENTITIES: u16 = 8;
const SPEED: f32 = 5.0;
/// A heading lasts this long; every fourth segment the monster stands.
const SEGMENT_S: f32 = 2.0;
const HASH: u64 = 0x5eed;
const ORIGIN: (i32, i32) = (-512, -512);
const START: [f32; 2] = [0.0, 0.0];

/// Unit headings (no trig in the sim crates).
const HEADINGS: [[f32; 2]; 8] = [
    [1.0, 0.0],
    [0.6, 0.8],
    [-0.8, 0.6],
    [0.0, -1.0],
    [-0.6, -0.8],
    [0.8, -0.6],
    [-1.0, 0.0],
    [0.0, 1.0],
];

/// Where monster `i` truly is at `t` seconds of server time.
fn truth(i: u16, t: f32) -> [f32; 2] {
    let mut p = [START[0] + f32::from(i) * 6.0, START[1]];
    let mut left = t.max(0.0);
    let mut k = 0u32;
    while left > 0.0 {
        let run = left.min(SEGMENT_S);
        if k % 4 != 3 {
            let h = HEADINGS[((u32::from(i) * 3 + k * 5) % 8) as usize];
            p[0] += h[0] * SPEED * run;
            p[1] += h[1] * SPEED * run;
        }
        left -= run;
        k += 1;
    }
    p
}

fn record(q: &ZoneQuant, i: u16, tick: u32) -> ZEntity {
    let t = tick as f32 * (DT_US as f32 / 1e6);
    let p = truth(i, t);
    let p0 = truth(i, t - DT_US as f32 / 1e6);
    let dt = DT_US as f32 / 1e6;
    ZEntity {
        id: monster_wire(i),
        generation: 1,
        kind: ZKind::Monster as u8,
        x: q.pos(p[0], 0),
        y: q.pos(p[1], 1),
        vx: q.vel((p[0] - p0[0]) / dt),
        vy: q.vel((p[1] - p0[1]) / dt),
        yaw: 0,
        hp: 255,
        flags: 0,
        action: 0,
        action_t: 0,
        status: 0,
    }
}

#[derive(Clone, Copy, Debug)]
struct Net {
    name: &'static str,
    /// Uniform extra delay per message, 0..jitter.
    jitter_us: u64,
    /// Mean time between retransmit holds (0: none).
    gap_every_us: u64,
}

#[derive(Default, Debug)]
struct Score {
    frames: u64,
    moving: u64,
    stalls: u64,
    snaps: u64,
    err_sum: f64,
    errs: Vec<f32>,
    delay_sum: f64,
    seconds: f64,
}

impl Score {
    fn err_p(&mut self, p: f32) -> f32 {
        self.errs.sort_by(f32::total_cmp);
        let i = ((self.errs.len() as f32 - 1.0) * p) as usize;
        self.errs.get(i).copied().unwrap_or(0.0)
    }
}

/// The server side and the link: deltas every tick, Pongs to Pings, all on one ordered stream.
fn run(net: Net, seconds: u64, seed: u64) -> Score {
    let mut rng = Pcg32::new(seed, 7);
    let q = ZoneQuant::new(ORIGIN);
    let mut c = ZoneClient::new(HASH);
    let t0: u64 = 1_000_000;
    let mut now = t0;
    c.hello(b"t", now);
    c.clear_outgoing();
    let w = ZoneWelcome {
        proto: ZONE_PROTO_VERSION,
        session: 1,
        instance: 1,
        mode: 5,
        channel: 0,
        own_id: 0,
        own_gen: 0,
        world_seed: 7,
        terrain: TerrainKey::Overworld { zx: 0, zz: 0 },
        origin: ORIGIN,
        tick_hz: 20,
        server_tick: 0,
        unix_ms: 0,
        input_redundancy: 2,
        content_hash: HASH,
    };
    let mut b = vec![0; MsgTag::ZoneWelcome.max_size()];
    let n = encode_control(&w, &mut b).unwrap();
    c.on_message(&b[..n], now).unwrap();
    assert_eq!(c.state(), &ZoneClientState::Running);

    // Server clock: tick k is at t0 + k * DT (the client's clock agrees; the link does not).
    let mut next_tick = 1u32;
    let mut held: Vec<ZEntity> = Vec::new();
    let mut pongs: VecDeque<(u64, u32)> = VecDeque::new();
    let mut wire: VecDeque<(u64, Vec<u8>)> = VecDeque::new();
    let mut last_arrival = 0u64;
    let mut hold_until = 0u64;
    let mut buf = vec![0u8; ZONE_DELTA_MAX];
    let end = t0 + seconds * 1_000_000;
    let warm = t0 + 3_000_000;
    let mut score = Score::default();
    let mut prev: Vec<Option<([f32; 2], [f32; 2])>> = vec![None; usize::from(ENTITIES)];
    let mut send = |at: u64, msg: Vec<u8>, rng: &mut Pcg32, wire: &mut VecDeque<(u64, Vec<u8>)>| {
        if net.gap_every_us > 0
            && at >= hold_until
            && rng.below((net.gap_every_us / DT_US) as u32) == 0
        {
            // A lost segment: the stream holds until the retransmit.
            hold_until = at + 200_000 + u64::from(rng.below(200_001));
        }
        let jitter = if net.jitter_us > 0 {
            u64::from(rng.below(net.jitter_us as u32 + 1))
        } else {
            0
        };
        let a = (at + BASE_US + jitter).max(last_arrival).max(hold_until);
        last_arrival = a;
        wire.push_back((a, msg));
    };
    while now < end {
        now += FRAME_US;
        // Everything the server sends up to `now`, in send order.
        loop {
            let tick_at = t0 + u64::from(next_tick) * DT_US;
            let pong_at = pongs.front().map_or(u64::MAX, |p| p.0);
            if tick_at.min(pong_at) > now {
                break;
            }
            if pong_at < tick_at {
                let (at, client_us) = pongs.pop_front().unwrap();
                let pong = Pong {
                    client_us,
                    server_tick_q8: ((at - t0) * 256 / DT_US) as u32,
                };
                let mut b = vec![0u8; MsgTag::Pong.max_size()];
                let n = encode_control(&pong, &mut b).unwrap();
                b.truncate(n);
                send(at, b, &mut rng, &mut wire);
            } else {
                let h = DeltaHeader {
                    tick: next_tick,
                    ack_input_tick: 0,
                    lead_100us: 0,
                    own_id: 0,
                    count: 0,
                };
                let mut wr = ZDeltaWriter::new(&mut buf, &h, ZONE_DELTA_MAX as u32);
                let cur: Vec<ZEntity> = (0..ENTITIES).map(|i| record(&q, i, next_tick)).collect();
                for e in &cur {
                    wr.entity(e, held.iter().find(|b| b.id == e.id));
                }
                let n = wr.finish().unwrap();
                held = cur;
                send(tick_at, buf[..n].to_vec(), &mut rng, &mut wire);
                next_tick += 1;
            }
        }
        // Arrivals, each at its own time.
        while wire.front().is_some_and(|m| m.0 <= now) {
            let (at, msg) = wire.pop_front().unwrap();
            c.on_message(&msg, at).unwrap();
        }
        c.advance(now, InputFrame::default());
        // Pings out: the server gets them one way later.
        let mut out = c.outgoing();
        while out.len() >= 2 {
            let n = usize::from(u16::from_le_bytes([out[0], out[1]]));
            let msg = &out[2..2 + n];
            out = &out[2 + n..];
            if peek_tag(msg) == Ok(MsgTag::Ping) {
                let p: Ping = decode_control(msg).unwrap();
                pongs.push_back((now + BASE_US, p.client_us));
            }
        }
        c.clear_outgoing();
        let render = f64::from(c.stats().render_q8) / 256.0;
        let views = c.sample();
        if now < warm {
            for v in views {
                if let Some(i) = (0..ENTITIES).find(|&i| monster_wire(i) == v.id) {
                    let t = (render * DT_US as f64 / 1e6) as f32;
                    prev[usize::from(i)] = Some(([v.x, v.z], truth(i, t)));
                }
            }
            continue;
        }
        let server_ticks = (now - t0) as f64 / DT_US as f64;
        score.delay_sum += (server_ticks - render) * DT_US as f64 / 1000.0;
        score.frames += 1;
        for v in views {
            let Some(i) = (0..ENTITIES).find(|&i| monster_wire(i) == v.id) else {
                continue;
            };
            let t = (render * DT_US as f64 / 1e6) as f32;
            let tp = truth(i, t);
            let (dx, dz) = (v.x - tp[0], v.z - tp[1]);
            let err = (dx * dx + dz * dz).sqrt();
            score.err_sum += f64::from(err);
            score.errs.push(err);
            if let Some((pd, pt)) = prev[usize::from(i)] {
                let (mx, mz) = (v.x - pd[0], v.z - pd[1]);
                let (tx, tz) = (tp[0] - pt[0], tp[1] - pt[1]);
                let drawn = (mx * mx + mz * mz).sqrt();
                let real = (tx * tx + tz * tz).sqrt();
                // A walker covers 0.083 a frame.
                if real > 0.04 {
                    score.moving += 1;
                    if drawn < 0.004 {
                        score.stalls += 1;
                    }
                }
                let (ex, ez) = (mx - tx, mz - tz);
                if (ex * ex + ez * ez).sqrt() > 0.25 {
                    score.snaps += 1;
                }
            }
            prev[usize::from(i)] = Some(([v.x, v.z], tp));
        }
    }
    score.seconds = (end - warm) as f64 / 1e6;
    score
}

const NETS: [Net; 4] = [
    Net {
        name: "clean (0–5 ms)",
        jitter_us: 5_000,
        gap_every_us: 0,
    },
    Net {
        name: "jitter 0–150 ms",
        jitter_us: 150_000,
        gap_every_us: 0,
    },
    Net {
        name: "0–30 ms + 200–400 ms gaps / 5 s",
        jitter_us: 30_000,
        gap_every_us: 5_000_000,
    },
    Net {
        name: "0–150 ms + gaps / 5 s",
        jitter_us: 150_000,
        gap_every_us: 5_000_000,
    },
];

struct Row {
    name: &'static str,
    err_mean: f64,
    err_p99: f32,
    err_max: f32,
    stall_pct: f64,
    snaps_per_min: f64,
    delay_ms: f64,
}

fn measure(net: Net) -> Row {
    let mut s = run(net, 60, 52);
    let n = s.errs.len().max(1) as f64;
    Row {
        name: net.name,
        err_mean: s.err_sum / n,
        err_p99: s.err_p(0.99),
        err_max: s.err_p(1.0),
        stall_pct: 100.0 * s.stalls as f64 / s.moving.max(1) as f64,
        snaps_per_min: s.snaps as f64 * 60.0 / s.seconds / f64::from(ENTITIES),
        delay_ms: s.delay_sum / s.frames.max(1) as f64,
    }
}

#[test]
fn remote_entities_stay_smooth_under_jitter() {
    println!(
        "| link | error mean / p99 / max (units) | stalled frames % | snaps / min / entity | render delay ms |"
    );
    println!("|---|---|---|---|---|");
    let mut rows = Vec::new();
    for net in NETS {
        let r = measure(net);
        println!(
            "| {} | {:.3} / {:.3} / {:.3} | {:.2} | {:.2} | {:.0} |",
            r.name, r.err_mean, r.err_p99, r.err_max, r.stall_pct, r.snaps_per_min, r.delay_ms
        );
        rows.push(r);
    }
    // Clean link: no stall, no snap, and no more delay than the old fixed 2 ticks + half RTT.
    let clean = &rows[0];
    assert!(clean.stall_pct < 0.1, "clean stalls {}", clean.stall_pct);
    assert!(
        clean.snaps_per_min < 0.5,
        "clean snaps {}",
        clean.snaps_per_min
    );
    assert!(clean.delay_ms < 150.0, "clean delay {}", clean.delay_ms);
    // Jitter and gaps: stalls and snaps stay rare.
    for r in &rows[1..] {
        assert!(r.stall_pct < 1.0, "{}: stalls {}", r.name, r.stall_pct);
        assert!(
            r.snaps_per_min < 2.0,
            "{}: snaps {}",
            r.name,
            r.snaps_per_min
        );
        assert!(r.delay_ms < 300.0, "{}: delay {}", r.name, r.delay_ms);
    }
}

/// One monster on a `ZReplica`: records by tick, sent as deltas against the one before.
struct Lane {
    r: rb_sim_netcode::zone::ZReplica,
    q: ZoneQuant,
    prev: Option<ZEntity>,
    buf: Vec<u8>,
}

impl Lane {
    fn new() -> Self {
        let mut r = rb_sim_netcode::zone::ZReplica::new();
        r.reset(ORIGIN);
        r.set_tick_hz(20);
        Self {
            r,
            q: ZoneQuant::new(ORIGIN),
            prev: None,
            buf: vec![0u8; ZONE_DELTA_MAX],
        }
    }

    /// Tick `tick`: the monster at `x`, walking `vx` units/s, with `flags` and `action`.
    fn send(&mut self, tick: u32, x: f32, vx: f32, flags: u16, action: u8) {
        let e = ZEntity {
            id: monster_wire(0),
            generation: 1,
            kind: ZKind::Monster as u8,
            x: self.q.pos(x, 0),
            y: self.q.pos(0.0, 1),
            vx: self.q.vel(vx),
            vy: 0,
            yaw: 0,
            hp: 255,
            flags,
            action,
            action_t: 0,
            status: 0,
        };
        let h = DeltaHeader {
            tick,
            ack_input_tick: 0,
            lead_100us: 0,
            own_id: 0,
            count: 0,
        };
        let mut wr = ZDeltaWriter::new(&mut self.buf, &h, ZONE_DELTA_MAX as u32);
        wr.entity(&e, self.prev.as_ref());
        let n = wr.finish().unwrap();
        self.r.apply_delta(&self.buf[..n]).unwrap();
        self.prev = Some(e);
    }

    fn x(&mut self, render: f64) -> f32 {
        self.r.sample(render)[0].x
    }
}

/// x of a 5 units/s walker at `tick`.
fn walk(tick: u32) -> f32 {
    tick as f32 * SPEED * 0.05
}

#[test]
fn a_late_snapshot_is_bridged_then_held_then_blended_back() {
    let mut l = Lane::new();
    for t in 1..=10 {
        l.send(t, walk(t), SPEED, 0, 0);
    }
    assert!((l.x(9.5) - walk(9) - 0.125).abs() < 0.02);
    // 100 ms past the newest frame: on along the velocity.
    let x = l.x(12.0);
    assert!((x - walk(12)).abs() < 0.03, "{x} vs {}", walk(12));
    // Past the cap: held at 200 ms.
    let held = l.x(16.0);
    assert!((held - (walk(10) + SPEED * 0.2)).abs() < 0.03, "{held}");
    assert!((l.x(17.0) - held).abs() < 1e-4);
    // The late frames come: no jump at the next frame, then back on the true path.
    for t in 11..=30 {
        l.send(t, walk(t), SPEED, 0, 0);
    }
    let mut last = l.x(17.0);
    assert!((last - held).abs() < 0.15, "jump {held} → {last}");
    let mut r: f64 = 17.0;
    for _ in 0..30 {
        r += 1.0 / 3.0;
        let x = l.x(r);
        // Each frame moves forward, and less than a snap (0.25; the walk is 0.083 a frame).
        assert!(x >= last - 1e-4 && x - last < 0.2, "{last} → {x}");
        last = x;
    }
    // 0.5 s later the 1-unit hold is gone.
    assert!((last - walk(27)).abs() < 0.02, "{last} vs {}", walk(27));
}

#[test]
fn the_dead_the_rooted_and_a_teleport_are_not_extrapolated() {
    use rb_sim_netcode::zone::{zaction, zflags};
    for (flags, action) in [
        (zflags::DEAD, zaction::DEATH),
        (zflags::HELD, 0),
        (zflags::DASHING, zaction::DASH),
    ] {
        let mut l = Lane::new();
        for t in 1..=10 {
            l.send(t, walk(t), SPEED, flags, action);
        }
        let x = l.x(13.0);
        assert!((x - walk(10)).abs() < 0.02, "flags {flags}: {x}");
    }
    // A blink of 20 units: drawn at once at the far end, not slid nor carried on.
    let mut l = Lane::new();
    for t in 1..=5 {
        l.send(t, walk(t), SPEED, 0, 0);
    }
    l.send(6, 30.0, SPEED, 0, 0);
    assert!((l.x(5.5) - 30.0).abs() < 0.02);
    assert!((l.x(8.0) - 30.0).abs() < 0.02);
}
