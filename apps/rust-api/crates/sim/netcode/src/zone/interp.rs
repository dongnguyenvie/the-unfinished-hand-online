//! The render clock of remote entities (`docs/specs/mmo.md` §9.3): the fractional server tick the
//! replica is drawn at. It follows the snapshots' arrival, not the ping clock: a snapshot of tick
//! `T` that arrives on time arrives at `base + T·dt` (local µs), `base` being a low percentile of
//! `arrival − T·dt`. The clock runs `delay` ticks behind that, where `delay` grows with the
//! arrival jitter (an EWMA of the inter-arrival deviation, RFC 3550 style). A change of `delay`
//! or of `base` is followed by running the clock up to `MAX_SLEW` faster or slower than real
//! time, never by a jump backwards. Plain arithmetic, no allocation.

/// Delay with a jitter-free link, in ticks: one tick (the next snapshot's interval) and a margin.
pub const DELAY_MIN: f64 = 1.25;
/// Delay at most, in ticks (200 ms at 20 Hz); later snapshots are bridged by extrapolation.
pub const DELAY_MAX: f64 = 4.0;
/// Delay before the jitter is known.
const DELAY_START: f64 = 2.0;
/// Ticks of delay per tick of jitter.
const JITTER_K: f64 = 3.0;
/// EWMA gain of the jitter (RFC 3550: 1/16).
const JITTER_GAIN: f64 = 1.0 / 16.0;
/// One deviation counts at most this many ticks (a retransmit hold of seconds is not jitter).
const DEVIATION_MAX: f64 = 8.0;
/// How fast `base` follows arrivals later than it (a slower route), per snapshot, of at most one
/// tick of lateness: a step of 50 ms is followed in about 3 s, while normal jitter keeps `base`
/// near the early arrivals.
const BASE_RISE: f64 = 1.0 / 64.0;
/// Rate change per tick of clock error, and at most.
const SLEW_GAIN: f64 = 0.1;
pub const MAX_SLEW: f64 = 0.1;
/// Further behind than this (a tab back from the background, a stalled thread): jump forward.
const SNAP_TICKS: f64 = 6.0;

#[derive(Clone, Copy, Debug)]
pub struct RenderClock {
    dt_us: f64,
    started: bool,
    /// Local µs at which tick 0 would arrive with no jitter.
    base_us: f64,
    last_arrival_us: u64,
    last_tick: u32,
    jitter_us: f64,
    /// Target delay, ticks.
    delay: f64,
    /// Render tick (fractional).
    render: f64,
    last_us: u64,
    rate: f64,
}

impl Default for RenderClock {
    fn default() -> Self {
        Self::new(50_000)
    }
}

impl RenderClock {
    pub fn new(dt_us: u32) -> Self {
        Self {
            dt_us: f64::from(dt_us.max(1)),
            started: false,
            base_us: 0.0,
            last_arrival_us: 0,
            last_tick: 0,
            jitter_us: 0.0,
            delay: DELAY_START,
            render: 0.0,
            last_us: 0,
            rate: 1.0,
        }
    }

    /// A snapshot of `tick` arrived at `now_us`. `measure`: the arrival time is the link's (a
    /// hidden page's timers and messages are throttled, so its arrivals do not count as jitter).
    pub fn on_snapshot(&mut self, tick: u32, now_us: u64, measure: bool) {
        let dt = self.dt_us;
        let off = now_us as f64 - f64::from(tick) * dt;
        if !self.started {
            self.started = true;
            self.base_us = off;
            self.render = f64::from(tick) - self.delay;
            self.last_us = now_us;
            self.last_tick = tick;
            self.last_arrival_us = now_us;
            return;
        }
        if off < self.base_us {
            self.base_us = off;
        } else {
            self.base_us += (off - self.base_us).min(dt) * BASE_RISE;
        }
        if measure && tick > self.last_tick {
            let gap = now_us.saturating_sub(self.last_arrival_us) as f64;
            let d = (gap - f64::from(tick - self.last_tick) * dt).abs();
            self.jitter_us += (d.min(DEVIATION_MAX * dt) - self.jitter_us) * JITTER_GAIN;
        }
        self.last_tick = tick;
        self.last_arrival_us = now_us;
        self.delay = (DELAY_MIN + JITTER_K * self.jitter_us / dt).clamp(DELAY_MIN, DELAY_MAX);
    }

    /// Moves the render tick to `now_us`. Returns it.
    pub fn advance(&mut self, now_us: u64) -> f64 {
        if !self.started {
            return self.render;
        }
        let dt = self.dt_us;
        let elapsed = now_us.saturating_sub(self.last_us) as f64 / dt;
        self.last_us = self.last_us.max(now_us);
        let target = (now_us as f64 - self.base_us) / dt - self.delay;
        // The rate of the step comes from the error before it.
        self.render += elapsed * self.rate;
        let err = target - self.render;
        if err > SNAP_TICKS {
            self.render = target;
            self.rate = 1.0;
        } else {
            self.rate = 1.0 + (err * SLEW_GAIN).clamp(-MAX_SLEW, MAX_SLEW);
        }
        self.render
    }

    pub fn started(&self) -> bool {
        self.started
    }

    pub fn render_tick(&self) -> f64 {
        self.render
    }

    /// The render tick × 256 (`ZoneStats.render_q8`).
    pub fn render_q8(&self) -> u32 {
        (self.render.max(0.0) * 256.0).min(f64::from(u32::MAX)) as u32
    }

    /// The snapshot arrival jitter, µs.
    pub fn jitter_us(&self) -> u32 {
        self.jitter_us as u32
    }

    /// The target delay behind an on-time snapshot, µs.
    pub fn delay_us(&self) -> u32 {
        (self.delay * self.dt_us) as u32
    }

    /// How far the render tick is behind an on-time snapshot at `now_us`, µs (the delay drawn).
    pub fn behind_us(&self, now_us: u64) -> u32 {
        let on_time = (now_us as f64 - self.base_us) / self.dt_us;
        ((on_time - self.render).max(0.0) * self.dt_us) as u32
    }

    pub fn rate(&self) -> f64 {
        self.rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: u64 = 50_000;

    /// Snapshots every tick, `late(k)` µs late.
    fn feed(c: &mut RenderClock, ticks: u32, late: impl Fn(u32) -> u64) -> f64 {
        let mut min_rate = f64::MAX;
        let mut prev = if c.started() {
            c.render_tick()
        } else {
            f64::MIN
        };
        for k in 1..=ticks {
            let at = 1_000_000 + u64::from(k) * DT + late(k);
            c.on_snapshot(k, at, true);
            for f in 0..3 {
                let r = c.advance(at + f * DT / 3);
                assert!(r >= prev, "backwards at tick {k}: {prev} → {r}");
                prev = r;
            }
            min_rate = min_rate.min(c.rate());
        }
        min_rate
    }

    #[test]
    fn a_clean_link_settles_at_the_minimum_delay() {
        let mut c = RenderClock::new(DT as u32);
        feed(&mut c, 200, |_| 40_000);
        assert!(c.jitter_us() < 500, "{}", c.jitter_us());
        // At the last `advance`.
        let behind = f64::from(c.behind_us(1_000_000 + 200 * DT + 40_000 + 2 * DT / 3)) / DT as f64;
        assert!((behind - DELAY_MIN).abs() < 0.1, "{behind}");
    }

    #[test]
    fn jitter_raises_the_delay_smoothly_and_never_backwards() {
        let mut c = RenderClock::new(DT as u32);
        feed(&mut c, 100, |_| 40_000);
        // Pseudo-random 0..120 ms.
        let min_rate = feed(&mut c, 400, |k| {
            40_000 + u64::from((k * 7919) % 13) * 10_000
        });
        assert!(c.delay_us() as f64 / DT as f64 > 2.5, "{}", c.delay_us());
        assert!(min_rate >= 1.0 - MAX_SLEW - 1e-9);
    }

    #[test]
    fn a_tab_back_from_the_background_jumps_forward() {
        let mut c = RenderClock::new(DT as u32);
        feed(&mut c, 20, |_| 0);
        let r0 = c.render_tick();
        let r = c.advance(1_000_000 + 400 * DT);
        assert!(r > r0 + 300.0, "{r0} → {r}");
    }
}
