//! Per-shard aggregation and the Prometheus text (labels: `shard`, never room).

use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};

use hdrhistogram::Histogram;
use rb_game_room::zone::Reject;
use rb_game_shard::{Counters, ShardMetrics};
use rb_sim_netcode::RejectCode;

type HistOf = fn(&ShardSnap) -> Option<&Histogram<u32>>;
type CounterOf = fn(&Counters) -> u64;

pub(crate) struct ShardSnap {
    total: Counters,
    step: Option<Histogram<u32>>,
    zone_step: Option<Histogram<u32>>,
    publish: Option<Histogram<u32>>,
    lateness: Option<Histogram<u32>>,
}

pub struct HostMetrics {
    shards: std::sync::Mutex<Vec<ShardSnap>>,
    pub sessions: AtomicU64,
    /// Chat lines the node dropped: a full social queue, a muted or bad line (P14).
    pub chat_dropped: AtomicU64,
    /// Chat lines delivered to sessions from the social bus.
    pub chat_delivered: AtomicU64,
    rejects: [AtomicU64; RejectCode::ALL.len()],
}

impl HostMetrics {
    pub fn new(shards: usize) -> Self {
        Self {
            shards: std::sync::Mutex::new(
                (0..shards)
                    .map(|_| ShardSnap {
                        total: Counters::default(),
                        step: None,
                        zone_step: None,
                        publish: None,
                        lateness: None,
                    })
                    .collect(),
            ),
            sessions: AtomicU64::new(0),
            chat_dropped: AtomicU64::new(0),
            chat_delivered: AtomicU64::new(0),
            rejects: core::array::from_fn(|_| AtomicU64::new(0)),
        }
    }

    pub fn reject(&self, code: RejectCode) {
        if let Some(i) = RejectCode::ALL.iter().position(|c| *c == code) {
            self.rejects[i].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Merges one period of a shard and clears the set (it goes back to the shard).
    pub fn merge(&self, m: &mut ShardMetrics) {
        let mut shards = self
            .shards
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(s) = shards.get_mut(usize::from(m.shard)) {
            let t = &mut s.total;
            let c = &m.c;
            t.ticks += c.ticks;
            t.ticks_dropped += c.ticks_dropped;
            t.frames += c.frames;
            t.bytes_out += c.bytes_out;
            t.outbox_drops += c.outbox_drops;
            t.input_late += c.input_late;
            t.input_missing += c.input_missing;
            t.input_overflow += c.input_overflow;
            t.panics += c.panics;
            t.kicks += c.kicks;
            t.arena_grew += c.arena_grew;
            t.busy_us += c.busy_us;
            t.zone_saves += c.zone_saves;
            t.zone_save_deferred += c.zone_save_deferred;
            for (total, n) in t.zone_rejected.iter_mut().zip(c.zone_rejected) {
                *total += n;
            }
            t.rooms = c.rooms;
            t.zone_rooms = c.zone_rooms;
            t.players = c.players;
            s.step = Some(m.step_us.clone());
            s.zone_step = Some(m.zone_step_us.clone());
            s.publish = Some(m.publish_us.clone());
            s.lateness = Some(m.lateness_us.clone());
        }
        m.reset();
    }

    /// The p99 zone room step of a shard in the last period (`game:zone:<id>`, §6.4).
    pub fn zone_step_p99(&self, shard: u16) -> u32 {
        let shards = self
            .shards
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        shards
            .get(usize::from(shard))
            .and_then(|s| s.zone_step.as_ref())
            .map_or(0, |h| {
                u32::try_from(h.value_at_quantile(0.99)).unwrap_or(u32::MAX)
            })
    }

    pub fn players(&self) -> u32 {
        let shards = self
            .shards
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        shards.iter().map(|s| s.total.players).sum()
    }

    pub fn render(&self) -> String {
        let shards = self
            .shards
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut o = String::with_capacity(4096);
        let summaries: [(&str, HistOf); 3] = [
            ("game_tick_step_us", |s| s.step.as_ref()),
            ("game_tick_publish_us", |s| s.publish.as_ref()),
            ("game_tick_lateness_us", |s| s.lateness.as_ref()),
        ];
        for (name, get) in summaries {
            let _ = writeln!(o, "# TYPE {name} summary");
            for (i, s) in shards.iter().enumerate() {
                let Some(h) = get(s) else { continue };
                for q in [0.5, 0.9, 0.99, 0.999] {
                    let _ = writeln!(
                        o,
                        "{name}{{shard=\"{i}\",quantile=\"{q}\"}} {}",
                        h.value_at_quantile(q)
                    );
                }
                let _ = writeln!(o, "{name}_count{{shard=\"{i}\"}} {}", h.len());
            }
        }
        // Per-room cost by kind (mmo.md M1): a hot zone shows next to the matches.
        let _ = writeln!(o, "# TYPE game_room_step_us summary");
        let kinds: [(&str, HistOf); 2] = [
            ("match", |s| s.step.as_ref()),
            ("zone", |s| s.zone_step.as_ref()),
        ];
        for (kind, get) in kinds {
            for (i, s) in shards.iter().enumerate() {
                let Some(h) = get(s) else { continue };
                for q in [0.5, 0.99] {
                    let _ = writeln!(
                        o,
                        "game_room_step_us{{shard=\"{i}\",kind=\"{kind}\",quantile=\"{q}\"}} {}",
                        h.value_at_quantile(q)
                    );
                }
            }
        }
        let counters: [(&str, &str, CounterOf); 17] = [
            ("game_ticks_total", "counter", |c| c.ticks),
            ("game_ticks_dropped_total", "counter", |c| c.ticks_dropped),
            ("game_outbox_drops_total", "counter", |c| c.outbox_drops),
            ("game_input_late_total", "counter", |c| c.input_late),
            ("game_input_missing_total", "counter", |c| c.input_missing),
            ("game_input_overflow_total", "counter", |c| c.input_overflow),
            ("game_room_panics_total", "counter", |c| c.panics),
            ("game_kicks_total", "counter", |c| c.kicks),
            ("game_arena_grew_total", "counter", |c| c.arena_grew),
            ("game_bytes_out_total", "counter", |c| c.bytes_out),
            ("game_frames_total", "counter", |c| c.frames),
            ("game_busy_us_total", "counter", |c| c.busy_us),
            ("game_rooms", "gauge", |c| u64::from(c.rooms)),
            ("game_players", "gauge", |c| u64::from(c.players)),
            ("zone_saves_total", "counter", |c| c.zone_saves),
            ("zone_save_deferred_total", "counter", |c| {
                c.zone_save_deferred
            }),
            ("zone_rooms", "gauge", |c| u64::from(c.zone_rooms)),
        ];
        for (name, kind, get) in counters {
            let _ = writeln!(o, "# TYPE {name} {kind}");
            for (i, s) in shards.iter().enumerate() {
                let _ = writeln!(o, "{name}{{shard=\"{i}\"}} {}", get(&s.total));
            }
        }
        let _ = writeln!(o, "# TYPE zone_action_rejected_total counter");
        for (i, s) in shards.iter().enumerate() {
            for (reason, n) in Reject::ALL.iter().zip(s.total.zone_rejected) {
                let _ = writeln!(
                    o,
                    "zone_action_rejected_total{{shard=\"{i}\",reason=\"{}\"}} {n}",
                    reason.name()
                );
            }
        }
        let _ = writeln!(o, "# TYPE game_sessions gauge");
        let _ = writeln!(o, "game_sessions {}", self.sessions.load(Ordering::Relaxed));
        let _ = writeln!(o, "# TYPE game_chat_dropped_total counter");
        let _ = writeln!(
            o,
            "game_chat_dropped_total {}",
            self.chat_dropped.load(Ordering::Relaxed)
        );
        let _ = writeln!(o, "# TYPE game_chat_delivered_total counter");
        let _ = writeln!(
            o,
            "game_chat_delivered_total {}",
            self.chat_delivered.load(Ordering::Relaxed)
        );
        let _ = writeln!(o, "# TYPE game_rejects_total counter");
        for (i, c) in RejectCode::ALL.iter().enumerate() {
            let _ = writeln!(
                o,
                "game_rejects_total{{code=\"{}\"}} {}",
                c.name(),
                self.rejects[i].load(Ordering::Relaxed)
            );
        }
        o
    }
}
