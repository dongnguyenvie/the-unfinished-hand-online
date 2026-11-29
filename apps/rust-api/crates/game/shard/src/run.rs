//! The shard loop (§5.4). Allocation-free after `Shard::new` (D1): rooms live in a `Vec` with
//! `max_rooms` capacity, effects that could not be sent wait in a fixed retry array. Match rooms
//! and zone rooms share the loop through `RoomSlot` (mmo.md M1).
//!
//! A zone effect is never dropped for want of room in the effect queue: it stays in its room, and
//! a save already written into a record is held by the shard (`Saves::held`) until it is sent.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender, TrySendError};
use rb_game_room::zone::{AvatarRecord, Retired, ZoneEffect, ZoneJoin, ZoneJoinError, ZoneRoom};
use rb_game_room::{JoinRequest, Room, RoomJoinError};
use rb_sim_netcode::MatchId;

use crate::clock::{TickClock, sleep_until};
use crate::ctl::ShardCtl;
use crate::effect::Effect;
use crate::metrics::{MetricsPipe, ShardMetrics};
use crate::slot::RoomSlot;
use crate::{SavePipe, ShardConfig};

const RETRY: usize = 64;
/// A busy-ratio sample per window.
const BUSY_WINDOW_US: u64 = 100_000;
/// With no room, the loop still wakes this often (metrics swap, drain check).
const IDLE_WAKE_US: u64 = 50_000;
/// How long a shutdown waits for a full effect queue before giving up on an effect.
const SHUTDOWN_WAIT_US: u64 = 2_000_000;

/// The effect queue and its retry array.
struct Out {
    effects: Sender<Effect>,
    retry: [Option<Effect>; RETRY],
}

impl Out {
    /// `try_send`, or park in the retry array.
    fn send(&mut self, e: Effect) {
        let e = match self.effects.try_send(e) {
            Ok(()) => return,
            Err(TrySendError::Full(e) | TrySendError::Disconnected(e)) => e,
        };
        if let Some(slot) = self.retry.iter_mut().find(|s| s.is_none()) {
            *slot = Some(e);
        }
        // Retry array full: the side runtime is stuck; the effect is dropped here (counted as a
        // panic-class problem by the host's queue-depth alarm).
    }

    fn flush_retry(&mut self) {
        for slot in &mut self.retry {
            if let Some(e) = slot.take() {
                match self.effects.try_send(e) {
                    Ok(()) => {}
                    Err(TrySendError::Full(e) | TrySendError::Disconnected(e)) => {
                        *slot = Some(e);
                        return;
                    }
                }
            }
        }
    }

    /// What must not be lost (a zone save, a zone room's effects, the room itself) waits for as
    /// long as the side runtime holds the other end of the queue.
    fn send_kept(&self, e: Effect) {
        let _ = self.effects.send(e);
    }

    /// The exit path may wait (bounded) for the side runtime.
    fn send_blocking(&self, e: Effect) {
        let _ = self
            .effects
            .send_timeout(e, Duration::from_micros(SHUTDOWN_WAIT_US));
    }

    /// A zone room's retired sessions and records.
    fn zone_retired(&mut self, z: &mut ZoneRoom) {
        while let Some(r) = z.retired() {
            self.send(match r {
                Retired::Session(parts) => Effect::DropSession(parts),
                Retired::Record(rec) => Effect::DropRecord(rec),
            });
        }
    }
}

/// The shard's side of the save pool.
struct Saves {
    pipe: Option<SavePipe>,
    /// A pooled record that was not needed.
    spare: Option<Box<AvatarRecord>>,
    /// A written `ZoneSave` the effect queue had no room for. `write_save` moved the room's
    /// ledger, market, mail, gold, kill and cup rows into it, so it is the only copy: it is
    /// kept until sent, and no other zone effect goes out before it.
    held: Option<Effect>,
}

impl Saves {
    fn take(&mut self) -> Option<Box<AvatarRecord>> {
        self.spare
            .take()
            .or_else(|| self.pipe.as_ref().and_then(|p| p.empty.try_recv().ok()))
    }

    fn take_blocking(&mut self) -> Option<Box<AvatarRecord>> {
        self.spare.take().or_else(|| {
            self.pipe.as_ref().and_then(|p| {
                p.empty
                    .recv_timeout(Duration::from_micros(SHUTDOWN_WAIT_US))
                    .ok()
            })
        })
    }
}

pub(crate) struct Shard {
    cfg: ShardConfig,
    clock: TickClock,
    ctl: Receiver<ShardCtl>,
    out: Out,
    saves: Saves,
    pipe: MetricsPipe,
    rooms_gauge: Arc<AtomicU32>,
    rooms: Vec<RoomSlot>,
    metrics: Box<ShardMetrics>,
    spare: Option<Box<ShardMetrics>>,
    draining: bool,
    woke: Option<ShardCtl>,
}

impl Shard {
    pub fn new(
        mut cfg: ShardConfig,
        clock: TickClock,
        ctl: Receiver<ShardCtl>,
        effects: Sender<Effect>,
        pipe: MetricsPipe,
        rooms_gauge: Arc<AtomicU32>,
    ) -> Self {
        let max = usize::from(cfg.max_rooms.max(1));
        let metrics = Box::new(ShardMetrics::new(cfg.index));
        let saves = Saves {
            pipe: cfg.saves.take(),
            spare: None,
            held: None,
        };
        Self {
            rooms: Vec::with_capacity(max),
            out: Out {
                effects,
                retry: core::array::from_fn(|_| None),
            },
            saves,
            cfg,
            clock,
            ctl,
            pipe,
            rooms_gauge,
            metrics,
            spare: None,
            draining: false,
            woke: None,
        }
    }

    pub fn run(mut self) {
        if let Some(f) = self.cfg.on_thread_start.take() {
            f(self.cfg.index);
        }
        let mut next_swap = self.clock.now_us() + u64::from(self.cfg.metrics_period_ms) * 1000;
        let mut busy_from = self.clock.now_us();
        let mut busy_us = 0u64;
        loop {
            let loop_start = self.clock.now_us();
            if self.control() {
                break;
            }
            self.out.flush_retry();
            send_held(&mut self.out, &mut self.saves, &mut self.metrics);
            self.run_rooms();
            if self.draining && self.rooms.is_empty() {
                break;
            }

            let now = self.clock.now_us();
            busy_us += now - loop_start;
            self.metrics.c.busy_us += now - loop_start;
            if now - busy_from >= BUSY_WINDOW_US {
                let pct = busy_us * 100 / (now - busy_from).max(1);
                ShardMetrics::rec(&mut self.metrics.busy_ratio_pct, pct);
                busy_from = now;
                busy_us = 0;
            }
            if now >= next_swap {
                self.swap_metrics();
                next_swap = now + u64::from(self.cfg.metrics_period_ms) * 1000;
            }

            let mut next = now + IDLE_WAKE_US;
            // A closed room only waits to send what it has left: the idle wake retries it.
            for r in self.rooms.iter().filter(|r| !r.closed()) {
                next = next.min(r.next_deadline_us());
            }
            next = next.min(next_swap);
            self.woke = sleep_until(&self.clock, next, self.cfg.spin_us, &self.ctl);
        }
        self.shutdown_rooms();
        self.swap_metrics();
        let shard = self.cfg.index;
        self.out.send_blocking(Effect::Stopped { shard });
    }

    fn zone_index(&self, instance: MatchId) -> Option<usize> {
        self.rooms
            .iter()
            .position(|r| matches!(r, RoomSlot::Zone(z) if z.instance_id() == instance))
    }

    fn match_index(&self, match_id: MatchId) -> Option<usize> {
        self.rooms
            .iter()
            .position(|r| matches!(r, RoomSlot::Match(m) if m.match_id() == match_id))
    }

    /// A control call (join, leave, social, transfer) on the room at `i`. It runs under
    /// `catch_unwind` as a step does, and a panic fails that room alone. `None`: it did, or
    /// there is no zone room at `i`.
    fn call_zone<T>(&mut self, i: usize, f: impl FnOnce(&mut ZoneRoom) -> T) -> Option<T> {
        let RoomSlot::Zone(z) = &mut self.rooms[i] else {
            return None;
        };
        match catch_unwind(AssertUnwindSafe(|| f(z))) {
            Ok(v) => Some(v),
            Err(panic) => {
                self.fail(i, panic);
                None
            }
        }
    }

    /// [`Self::call_zone`] for a match room.
    fn call_match<T>(&mut self, i: usize, f: impl FnOnce(&mut Room) -> T) -> Option<T> {
        let RoomSlot::Match(m) = &mut self.rooms[i] else {
            return None;
        };
        match catch_unwind(AssertUnwindSafe(|| f(m))) {
            Ok(v) => Some(v),
            Err(panic) => {
                self.fail(i, panic);
                None
            }
        }
    }

    /// Takes the room at `i` off the shard after a panic. The last room moves to `i`.
    fn fail(&mut self, i: usize, panic: Box<dyn std::any::Any + Send>) {
        self.metrics.c.panics += 1;
        let room = self.rooms.swap_remove(i);
        self.rooms_gauge.fetch_sub(1, Ordering::Relaxed);
        self.failed(self.cfg.index, room, panic);
    }

    /// Handles up to `ctl_batch` messages. True on `Shutdown`.
    fn control(&mut self) -> bool {
        for _ in 0..self.cfg.ctl_batch {
            let m = match self.woke.take() {
                Some(m) => m,
                None => match self.ctl.try_recv() {
                    Ok(m) => m,
                    Err(_) => break,
                },
            };
            match m {
                ShardCtl::Adopt(room) => self.adopt(RoomSlot::Match(room)),
                ShardCtl::AdoptZone(room) => self.adopt(RoomSlot::Zone(room)),
                ShardCtl::Join { match_id, req } => match self.match_index(match_id) {
                    Some(i) => {
                        // A panic took the request with it: the session's channels close.
                        if let Some(Err((why, req))) = self.call_match(i, |r| r.join(req)) {
                            self.join_failed(match_id, why, req);
                        }
                    }
                    None => self.join_failed(match_id, RoomJoinError::Closed, req),
                },
                ShardCtl::JoinZone { instance, join } => match self.zone_index(instance) {
                    Some(i) => {
                        if let Some(Err((why, join))) = self.call_zone(i, |z| z.join(join)) {
                            self.zone_join_failed(instance, why, join);
                        }
                    }
                    None => self.zone_join_failed(instance, ZoneJoinError::Closed, join),
                },
                ShardCtl::Leave {
                    match_id,
                    slot,
                    session,
                } => {
                    if let Some(i) = self.match_index(match_id) {
                        self.call_match(i, |r| r.leave(slot, session));
                    }
                }
                ShardCtl::LeaveZone { instance, session } => {
                    if let Some(i) = self.zone_index(instance) {
                        self.call_zone(i, |z| z.leave(session));
                    }
                }
                ShardCtl::Social { instance, msg } => {
                    if let Some(i) = self.zone_index(instance) {
                        self.call_zone(i, |z| z.social(&msg));
                    }
                }
                ShardCtl::Transfer { instance, msg } => {
                    if let Some(i) = self.zone_index(instance) {
                        self.call_zone(i, |z| z.transfer(&msg));
                    }
                }
                ShardCtl::Drain => {
                    self.draining = true;
                    // Backwards: a failed room's place goes to one already told.
                    for i in (0..self.rooms.len()).rev() {
                        self.call_zone(i, ZoneRoom::start_drain);
                    }
                }
                ShardCtl::Shutdown => return true,
            }
        }
        false
    }

    fn join_failed(&mut self, match_id: MatchId, why: RoomJoinError, req: JoinRequest) {
        let session = req.session;
        self.out.send(Effect::JoinFailed {
            match_id,
            session,
            why,
            req,
        });
    }

    fn zone_join_failed(&mut self, instance: MatchId, why: ZoneJoinError, join: ZoneJoin) {
        let session = join.session;
        self.out.send(Effect::ZoneJoinFailed {
            instance,
            session,
            why,
            join,
        });
    }

    fn adopt(&mut self, mut room: RoomSlot) {
        let shard = self.cfg.index;
        if self.draining || self.rooms.len() >= self.rooms.capacity() {
            self.out.send(closed(shard, room));
            return;
        }
        // A panic here fails the new room alone. It was never announced as started: it goes
        // back as every panicked room does.
        let id = match catch_unwind(AssertUnwindSafe(|| room.adopt())) {
            Ok(id) => id,
            Err(panic) => {
                self.metrics.c.panics += 1;
                self.failed(shard, room, panic);
                return;
            }
        };
        let started = if room.is_zone() {
            Effect::ZoneStarted {
                shard,
                instance: id,
            }
        } else {
            Effect::RoomStarted {
                shard,
                match_id: id,
            }
        };
        self.rooms.push(room);
        self.rooms_gauge.fetch_add(1, Ordering::Relaxed);
        self.out.send(started);
    }

    fn run_rooms(&mut self) {
        let shard = self.cfg.index;
        let mut i = 0;
        'rooms: while i < self.rooms.len() {
            let now = self.clock.now_us();
            let unix_ms = self.clock.unix_ms();
            let mut n = 0;
            while !self.rooms[i].closed()
                && n < self.cfg.max_catch_up
                && self.rooms[i].next_deadline_us() <= now
            {
                n += 1;
                let deadline = self.rooms[i].next_deadline_us();
                ShardMetrics::rec(&mut self.metrics.lateness_us, now - deadline);
                let room = &mut self.rooms[i];
                let a = self.clock.now_us();
                let step = catch_unwind(AssertUnwindSafe(|| room.step(now, unix_ms)));
                let b = self.clock.now_us();
                let publish = match step {
                    Ok(s) => catch_unwind(AssertUnwindSafe(|| room.publish())).map(|p| (s, p)),
                    Err(e) => Err(e),
                };
                let c = self.clock.now_us();
                match publish {
                    Ok((s, p)) => {
                        let zone = self.rooms[i].is_zone();
                        let m = &mut *self.metrics;
                        let h = if zone {
                            &mut m.zone_step_us
                        } else {
                            &mut m.step_us
                        };
                        ShardMetrics::rec(h, b - a);
                        ShardMetrics::rec(&mut m.publish_us, c - b);
                        m.c.ticks += 1;
                        m.c.input_late += u64::from(s.inputs_late);
                        m.c.input_missing += u64::from(s.inputs_missing);
                        m.c.input_overflow += u64::from(s.overflow);
                        m.c.frames += u64::from(p.frames);
                        m.c.bytes_out += u64::from(p.bytes);
                        m.c.outbox_drops += u64::from(p.drops);
                        m.c.kicks += u64::from(p.kicks);
                        m.c.arena_grew += u64::from(p.arena_grew);
                        if let RoomSlot::Zone(z) = &mut self.rooms[i] {
                            let rejected = z.take_rejects();
                            for (total, n) in m.c.zone_rejected.iter_mut().zip(rejected) {
                                *total += u64::from(n);
                            }
                        }
                    }
                    Err(panic) => {
                        self.fail(i, panic);
                        continue 'rooms;
                    }
                }
            }
            // D5: still behind after the catch-up budget: skip ahead.
            let deadline = self.rooms[i].next_deadline_us();
            if !self.rooms[i].closed() && n == self.cfg.max_catch_up && deadline <= now {
                let hz = u64::from(self.rooms[i].timeline().hz());
                let skipped = ((now - deadline) * hz / 1_000_000).max(1) as u32;
                self.rooms[i].timeline().shift(skipped);
                self.metrics.c.ticks_dropped += u64::from(skipped);
            }
            // Forwarding reads the room too (`write_save`): a panic there fails the room alike.
            if let Err(panic) = catch_unwind(AssertUnwindSafe(|| self.forward(i))) {
                self.fail(i, panic);
                continue;
            }
            // A closed zone room stays until its effects are out: its `ZoneClosed` makes the
            // side runtime forget the characters, so no save may follow it.
            let unsent = match &self.rooms[i] {
                RoomSlot::Zone(z) => z.peek_effect().is_some() || self.saves.held.is_some(),
                RoomSlot::Match(_) => false,
            };
            if self.rooms[i].closed() && !unsent {
                let room = self.rooms.swap_remove(i);
                self.rooms_gauge.fetch_sub(1, Ordering::Relaxed);
                self.out.send(closed(shard, room));
                continue;
            }
            i += 1;
        }
    }

    /// A room panicked: its endpoints and records go back to the side runtime with it.
    fn failed(&mut self, shard: u16, room: RoomSlot, panic: Box<dyn std::any::Any + Send>) {
        match room {
            RoomSlot::Match(mut room) => {
                while let Some(parts) = room.retired() {
                    self.out.send(Effect::DropSession(parts));
                }
                let match_id = room.match_id();
                let tick = room.tick();
                self.out.send(Effect::RoomFailed {
                    shard,
                    match_id,
                    tick,
                    room,
                    panic,
                });
            }
            RoomSlot::Zone(mut room) => {
                // Before `ZoneFailed`, which makes the side runtime forget the characters.
                if let Some(save) = self.saves.held.take() {
                    self.out.send_kept(save);
                    self.metrics.c.zone_saves += 1;
                }
                self.out.zone_retired(&mut room);
                let instance = room.instance_id();
                let tick = room.failed_tick();
                // The room carries what is not saved yet: it must arrive.
                self.out.send_kept(Effect::ZoneFailed {
                    shard,
                    instance,
                    tick,
                    room,
                    panic,
                });
            }
        }
    }

    /// Room effects (kept by the room until sent) and retired sessions.
    fn forward(&mut self, i: usize) {
        let shard = self.cfg.index;
        match &mut self.rooms[i] {
            RoomSlot::Match(room) => {
                let match_id = room.match_id();
                while let Some(&effect) = room.peek_effect() {
                    match self.out.effects.try_send(Effect::Room {
                        shard,
                        match_id,
                        effect,
                    }) {
                        Ok(()) => room.effect_sent(),
                        Err(_) => break,
                    }
                }
                while let Some(parts) = room.retired() {
                    self.out.send(Effect::DropSession(parts));
                }
            }
            RoomSlot::Zone(z) => {
                forward_zone(shard, z, &mut self.out, &mut self.saves, &mut self.metrics);
                self.out.zone_retired(z);
            }
        }
    }

    fn swap_metrics(&mut self) {
        self.metrics.c.rooms = self.rooms.len() as u32;
        self.metrics.c.zone_rooms = self.rooms.iter().filter(|r| r.is_zone()).count() as u32;
        self.metrics.c.players = self.rooms.iter().map(RoomSlot::connected).sum();
        if self.spare.is_none() {
            self.spare = self.pipe.empty_rx.try_recv().ok();
        }
        let Some(fresh) = self.spare.take() else {
            return;
        };
        let full = core::mem::replace(&mut self.metrics, fresh);
        match self.pipe.full_tx.try_send(full) {
            Ok(()) => {}
            Err(TrySendError::Full(full) | TrySendError::Disconnected(full)) => {
                // Nobody reads: keep counting into the same set.
                let fresh = core::mem::replace(&mut self.metrics, full);
                self.spare = Some(fresh);
            }
        }
        self.metrics.shard = self.cfg.index;
    }

    /// Aborts a zone room and forwards what it queued.
    fn shutdown_zone(&mut self, z: &mut ZoneRoom) {
        let shard = self.cfg.index;
        z.abort();
        let instance = z.instance_id();
        while let Some(&effect) = z.peek_effect() {
            if let ZoneEffect::Save(mut ticket) = effect {
                // A drain save may wait for a pooled record. Without one, this save and what
                // follows stay in the room, which goes back with them: the side runtime writes
                // them.
                let Some(mut record) = self.saves.take_blocking() else {
                    self.metrics.c.zone_save_deferred += 1;
                    break;
                };
                if z.write_save(&mut ticket, &mut record) {
                    self.metrics.c.zone_saves += 1;
                    self.out.send_kept(Effect::ZoneSave {
                        shard,
                        instance,
                        ticket,
                        record,
                    });
                } else {
                    self.saves.spare = Some(record);
                }
            } else {
                self.out.send_kept(Effect::Zone {
                    shard,
                    instance,
                    effect,
                });
            }
            z.effect_sent();
        }
        while let Some(r) = z.retired() {
            self.out.send_blocking(match r {
                Retired::Session(parts) => Effect::DropSession(parts),
                Retired::Record(rec) => Effect::DropRecord(rec),
            });
        }
    }

    /// Shutdown: every match ends as aborted, every zone avatar is saved (`Drain`); effects,
    /// sessions and records are handed back.
    fn shutdown_rooms(&mut self) {
        let shard = self.cfg.index;
        if let Some(save) = self.saves.held.take() {
            self.out.send_kept(save);
            self.metrics.c.zone_saves += 1;
        }
        while let Some(room) = self.rooms.pop() {
            self.rooms_gauge.fetch_sub(1, Ordering::Relaxed);
            match room {
                RoomSlot::Match(mut room) => {
                    room.abort();
                    let match_id = room.match_id();
                    while let Some(&effect) = room.peek_effect() {
                        self.out.send_blocking(Effect::Room {
                            shard,
                            match_id,
                            effect,
                        });
                        room.effect_sent();
                    }
                    while let Some(parts) = room.retired() {
                        self.out.send_blocking(Effect::DropSession(parts));
                    }
                    self.out.send_blocking(Effect::RoomClosed { shard, room });
                }
                RoomSlot::Zone(mut z) => {
                    // Under `catch_unwind`: one broken room must not cost the others their
                    // saves. Either way the room goes back, and the side runtime finishes it.
                    match catch_unwind(AssertUnwindSafe(|| self.shutdown_zone(&mut z))) {
                        Ok(()) => self.out.send_kept(Effect::ZoneClosed { shard, room: z }),
                        Err(panic) => {
                            self.metrics.c.panics += 1;
                            let instance = z.instance_id();
                            let tick = z.failed_tick();
                            self.out.send_kept(Effect::ZoneFailed {
                                shard,
                                instance,
                                tick,
                                room: z,
                                panic,
                            });
                        }
                    }
                }
            }
        }
        if let Some(rec) = self.saves.spare.take() {
            self.out.send_blocking(Effect::DropRecord(rec));
        }
        for slot in &mut self.out.retry {
            if let Some(e) = slot.take() {
                let _ = self
                    .out
                    .effects
                    .send_timeout(e, Duration::from_micros(SHUTDOWN_WAIT_US));
            }
        }
    }
}

fn closed(shard: u16, room: RoomSlot) -> Effect {
    match room {
        RoomSlot::Match(room) => Effect::RoomClosed { shard, room },
        RoomSlot::Zone(room) => Effect::ZoneClosed { shard, room },
    }
}

/// Sends the held save; false while the queue is still full.
fn send_held(out: &mut Out, saves: &mut Saves, metrics: &mut ShardMetrics) -> bool {
    let Some(e) = saves.held.take() else {
        return true;
    };
    match out.effects.try_send(e) {
        Ok(()) => {
            metrics.c.zone_saves += 1;
            true
        }
        Err(TrySendError::Full(e) | TrySendError::Disconnected(e)) => {
            saves.held = Some(e);
            false
        }
    }
}

/// A zone room's effects, in order. A save takes a record from the pool (mmo.md §4.4): with
/// none it stays at the front of the room's queue for the next loop. With a full effect queue
/// a written save is held by the shard, and any other effect stays in the room.
fn forward_zone(
    shard: u16,
    z: &mut ZoneRoom,
    out: &mut Out,
    saves: &mut Saves,
    metrics: &mut ShardMetrics,
) {
    if !send_held(out, saves, metrics) {
        return;
    }
    let instance = z.instance_id();
    while let Some(&effect) = z.peek_effect() {
        let e = match effect {
            ZoneEffect::Save(mut ticket) => {
                let Some(mut record) = saves.take() else {
                    metrics.c.zone_save_deferred += 1;
                    return;
                };
                if !z.write_save(&mut ticket, &mut record) {
                    saves.spare = Some(record);
                    z.effect_sent();
                    continue;
                }
                Effect::ZoneSave {
                    shard,
                    instance,
                    ticket,
                    record,
                }
            }
            effect => Effect::Zone {
                shard,
                instance,
                effect,
            },
        };
        match out.effects.try_send(e) {
            Ok(()) => {
                if matches!(effect, ZoneEffect::Save(_)) {
                    metrics.c.zone_saves += 1;
                }
                z.effect_sent();
            }
            Err(TrySendError::Full(e) | TrySendError::Disconnected(e)) => {
                if matches!(e, Effect::ZoneSave { .. }) {
                    // The room is done with it: the held effect is the save now.
                    saves.held = Some(e);
                    metrics.c.zone_save_deferred += 1;
                    z.effect_sent();
                }
                return;
            }
        }
    }
}
