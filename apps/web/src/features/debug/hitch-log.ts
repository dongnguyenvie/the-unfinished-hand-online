// The hitch log (issue 168, debug kit only): every frame of the page over 50 ms, with what came with it, in the console
// and in `__debug.hitches()`. On ANGLE D3D11 a program's first draw holds the GPU process (and with it the painting of
// the page) while the main thread stays free, so a hitch is named by what happened in the frames just before it:
//   - `first draw <program>`: the renderer used a program for the first time (gl.js Program.use);
//   - `auto scale`, `auto world quality`: Auto changed the render scale (its targets are made again) or the world's quality;
//   - `long frame <ms> (<script>)`: a long animation frame on the main thread (or a long task where LoAF is missing);
//   - `GC -<MB>`: the JS heap shrank that much since the frame before (Chrome's `performance.memory`, a hint only);
//   - `zone <key>`: the zone changed (an entry or a transfer).
// Nothing seen is said too: the wait was then in the GPU process or the compositor. On with `?hitches` in the address
// or `localStorage['debug.hitches'] = '1'` before the page loads, or `__debug.hitches(true)` later.
import type { PencilView } from '@repo/renderer-three/pencil';

/** A frame over 50 ms: when it ended (ms since the page started), how long it took and what came with it. */
export interface Hitch {
  at: number;
  ms: number;
  screen: string;
  causes: string[];
}

export interface HitchStats {
  on: boolean;
  /** Frames counted since the last reset (a hidden page's are not). */
  frames: number;
  over50: number;
  over100: number;
  worst: number;
  /** The hitches since the last reset, the last 300. */
  log: Hitch[];
  /** Every program's first draw since the page started: [ms, name, screen]. */
  firstDraws: [number, string, string][];
  /** Every other event since the page started (Auto's changes, resizes, zones; the last 2000): [ms, what]. */
  events: [number, string][];
}

/** Frames this long are hitches. */
const HITCH_MS = 50;
/** A hitch is named this long after it, when the browser has reported its long animation frames. */
const SETTLE_MS = 600;
const RING = 128;
const EVENTS = 2000;

export interface HitchLog {
  start(): void;
  stats(reset?: boolean): HitchStats;
}

interface Loaf {
  start: number;
  end: number;
  what: string;
}

export function hitchLog(view: () => PencilView, screen: () => string, zoneKey: () => string): HitchLog {
  let on = false;
  let printing = false;
  // Events (first draws, Auto's changes, the zone) in a ring: time and text.
  const evAt = new Float64Array(RING);
  const evWhat: string[] = new Array<string>(RING).fill('');
  let evN = 0;
  const loafs: Loaf[] = [];
  const firstDraws: [number, string, string][] = [];
  const events: [number, string][] = [];
  const pending: Hitch[] = [];
  const pendingFrom: number[] = [];
  let log: Hitch[] = [];
  let frames = 0;
  let over50 = 0;
  let over100 = 0;
  let worst = 0;
  let prev = 0;
  let prev2 = 0;
  let heap = 0;
  let zone = '';

  // The last EVENTS events (a long perf bench reads its later windows' too, issue 170).
  const keepEvent = (e: [number, string]): void => {
    if (events.length >= EVENTS) events.shift();
    events.push(e);
  };
  const event = (what: string): void => {
    const i = evN++ % RING;
    evAt[i] = performance.now();
    evWhat[i] = what;
  };
  const memory = (): number =>
    (performance as Performance & { memory?: { usedJSHeapSize: number } }).memory?.usedJSHeapSize ?? 0;

  const name = (h: Hitch, from: number): void => {
    const to = h.at;
    for (let k = Math.max(0, evN - RING); k < evN; k++) {
      const i = k % RING;
      const t = evAt[i] as number;
      if (t >= from && t <= to) h.causes.push(evWhat[i] as string);
    }
    const start = to - h.ms;
    for (const l of loafs) {
      if (l.end > start && l.start < to) h.causes.push(`long frame ${Math.round(l.end - l.start)} ms${l.what}`);
    }
    if (h.causes.length === 0) h.causes.push('nothing on the main thread (GPU process or compositor)');
    if (log.length >= 300) log.shift();
    log.push(h);
    if (printing) {
      console.warn(
        `[hitch] ${Math.round(h.ms)} ms at ${(h.at / 1000).toFixed(1)} s (${h.screen}): ${h.causes.join('; ')}`,
      );
    }
  };

  const frame = (now: number): void => {
    requestAnimationFrame(frame);
    if (document.hidden) {
      prev = prev2 = 0;
      return;
    }
    const z = zoneKey();
    if (z !== zone) {
      zone = z;
      if (z) {
        event(`zone ${z}`);
        keepEvent([Math.round(now), `zone ${z}`]);
      }
    }
    const h = memory();
    if (heap && h < heap - 2e6) event(`GC -${((heap - h) / 1e6).toFixed(1)} MB`);
    heap = h;
    if (prev) {
      const ms = now - prev;
      frames++;
      if (ms > worst) worst = ms;
      if (ms > HITCH_MS) {
        over50++;
        if (ms > 100) over100++;
        // The causes come from the two frames before it: a first draw is sent in one frame and holds the next.
        pending.push({ at: now, ms, screen: screen(), causes: [] });
        pendingFrom.push(prev2 || prev);
      }
    }
    prev2 = prev;
    prev = now;
    while (pending.length && now - (pending[0] as Hitch).at > SETTLE_MS) {
      name(pending.shift() as Hitch, pendingFrom.shift() as number);
    }
    // Long frames older than any hitch still to name are no longer needed.
    const keep = now - SETTLE_MS - 2000;
    while (loafs.length && (loafs[0] as Loaf).end < keep) loafs.shift();
  };

  const observe = (): void => {
    const add = (start: number, duration: number, what: string): void => {
      if (duration >= HITCH_MS) loafs.push({ start, end: start + duration, what });
    };
    try {
      new PerformanceObserver((list) => {
        for (const e of list.getEntries() as (PerformanceEntry & {
          scripts?: { invoker?: string; sourceURL?: string; sourceFunctionName?: string; duration: number }[];
        })[]) {
          let top: { invoker?: string; sourceURL?: string; sourceFunctionName?: string; duration: number } | null =
            null;
          for (const s of e.scripts ?? []) if (!top || s.duration > top.duration) top = s;
          const where = top
            ? ` (${top.invoker ?? ''} ${(top.sourceURL ?? '').split('/').pop() ?? ''}:${top.sourceFunctionName ?? ''})`
            : '';
          add(e.startTime, e.duration, where);
        }
      }).observe({ type: 'long-animation-frame', buffered: false });
    } catch {
      try {
        new PerformanceObserver((list) => {
          for (const e of list.getEntries()) add(e.startTime, e.duration, ' (long task)');
        }).observe({ type: 'longtask', buffered: false });
      } catch {
        // Neither: the first draws and the rest still name hitches.
      }
    }
  };

  return {
    start() {
      if (on) return;
      on = true;
      printing = true;
      view().watchHitches(
        (program) => {
          const s = screen();
          event(`first draw ${program}${s === 'game' ? '' : ` (${s})`}`);
          firstDraws.push([Math.round(performance.now()), program, s]);
        },
        (what) => {
          event(what);
          keepEvent([Math.round(performance.now()), what]);
        },
      );
      observe();
      requestAnimationFrame(frame);
    },
    stats(reset = false) {
      const out: HitchStats = { on, frames, over50, over100, worst: Math.round(worst), log, firstDraws, events };
      if (reset) {
        log = [];
        frames = over50 = over100 = worst = 0;
      }
      return out;
    },
  };
}

/** `?hitches` in the address, or `debug.hitches` = '1' in the page's storage. */
export function hitchesWanted(): boolean {
  if (new URLSearchParams(location.search).has('hitches')) return true;
  try {
    return localStorage.getItem('debug.hitches') === '1';
  } catch {
    return false;
  }
}
