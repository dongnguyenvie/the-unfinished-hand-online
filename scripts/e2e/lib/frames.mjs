// Frame pacing for `pnpm perf:bench` (scripts/e2e/flows/perf-bench.mjs, docs/performance.md "Perf bench"). Two halves:
//
// - `FRAMES`, a page init script: the time of every frame the page draws to the screen (the first draw call into the
//   default framebuffer in a task, as lib/power.mjs `PROBE` counts them; the game's pacer skips rAF callbacks below
//   its cap, so rAF ticks are not frames) into a preallocated ring, and the main thread's long tasks (a
//   `PerformanceObserver` on `longtask`, over 50 ms). `__frames.start()` clears both, `__frames.stop()` returns them.
// - `frameStats(window)`: what the bench records from one window: fps average and p5 (the 5th percentile of the
//   frames drawn in each whole second), frame-time p50, p95, p99 and max (the gaps between frames), the frames over
//   50 ms and over 100 ms, and the long tasks (count, total and longest ms).
//
// Test instrumentation only: the hooks add a call per draw, which the game's own code does not pay outside a bench.

/** Page init script: `globalThis.__frames`. */
export const FRAMES = () => {
  if (globalThis.__frames) return;
  // 2^16 frames: 9 minutes at 120 fps, far more than a 60 s window.
  const cap = 1 << 16;
  const f = { t: new Float64Array(cap), n: 0, on: false, t0: 0, longN: 0, longMs: 0, longMax: 0 };
  globalThis.__frames = f;
  const G = globalThis.WebGL2RenderingContext?.prototype;
  if (G) {
    let screen = false;
    let counted = false;
    const reset = () => (counted = false);
    const bind = G.bindFramebuffer;
    G.bindFramebuffer = function (target, fb) {
      // FRAMEBUFFER and DRAW_FRAMEBUFFER.
      if (target === 0x8d40 || target === 0x8ca9) screen = fb === null;
      return bind.call(this, target, fb);
    };
    const onDraw = () => {
      if (!screen || counted) return;
      counted = true;
      queueMicrotask(reset);
      if (f.on && f.n < cap) f.t[f.n++] = performance.now();
    };
    for (const m of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced']) {
      const draw = G[m];
      G[m] = function (...a) {
        onDraw();
        return draw.apply(this, a);
      };
    }
  }
  try {
    new PerformanceObserver((list) => {
      if (!f.on) return;
      for (const e of list.getEntries()) {
        f.longN++;
        f.longMs += e.duration;
        if (e.duration > f.longMax) f.longMax = e.duration;
      }
    }).observe({ type: 'longtask' });
  } catch {
    // No long task timing in this browser: the counts stay 0.
  }
  f.start = () => {
    f.n = 0;
    f.longN = 0;
    f.longMs = 0;
    f.longMax = 0;
    f.t0 = performance.now();
    f.on = true;
  };
  f.stop = () => {
    f.on = false;
    return {
      t0: f.t0,
      t1: performance.now(),
      times: Array.from(f.t.subarray(0, f.n)),
      longN: f.longN,
      longMs: f.longMs,
      longMax: f.longMax,
    };
  };
};

/** The `q` quantile (0..1) of sorted numbers, linear between ranks. */
export function quantile(sorted, q) {
  if (!sorted.length) return NaN;
  const i = (sorted.length - 1) * q;
  const lo = Math.floor(i);
  const hi = Math.ceil(i);
  return sorted[lo] + (sorted[hi] - sorted[lo]) * (i - lo);
}

const round = (v, d = 2) => (Number.isFinite(v) ? Math.round(v * 10 ** d) / 10 ** d : null);

/** The bench's numbers from one `__frames.stop()` window. */
export function frameStats(w) {
  const { times, t0, t1 } = w;
  const gaps = [];
  for (let i = 1; i < times.length; i++) gaps.push(times[i] - times[i - 1]);
  const sorted = [...gaps].sort((a, b) => a - b);
  // Frames in each whole second of the window.
  const secs = Math.floor((t1 - t0) / 1000);
  const perSec = new Array(Math.max(0, secs)).fill(0);
  for (const t of times) {
    const s = Math.floor((t - t0) / 1000);
    if (s >= 0 && s < secs) perSec[s]++;
  }
  const fpsSorted = [...perSec].sort((a, b) => a - b);
  const span = times.length > 1 ? (times[times.length - 1] - times[0]) / 1000 : 0;
  return {
    seconds: round((t1 - t0) / 1000, 1),
    frames: times.length,
    fpsAvg: round(span > 0 ? (times.length - 1) / span : 0, 1),
    fpsP5: round(quantile(fpsSorted, 0.05), 1),
    fpsMin: fpsSorted.length ? fpsSorted[0] : null,
    ftP50: round(quantile(sorted, 0.5)),
    ftP95: round(quantile(sorted, 0.95)),
    ftP99: round(quantile(sorted, 0.99)),
    ftMax: round(sorted[sorted.length - 1] ?? NaN),
    over50: gaps.filter((g) => g > 50).length,
    over100: gaps.filter((g) => g > 100).length,
    longTasks: w.longN,
    longTaskMs: round(w.longMs, 0),
    longTaskMax: round(w.longMax, 0),
  };
}
