// Power and leak measurement for `pnpm e2e power` and `pnpm e2e soak` (docs/performance.md "Heat"). Two halves:
//
// - `HostSampler` (macOS only): once a second, the GPU's busy share (`ioreg` IOAccelerator "Device Utilization %",
//   the whole GPU, as Activity Monitor's GPU History) and the CPU %, energy impact ("POWER", Activity Monitor's
//   column) and memory of this run's Chrome processes, by kind (browser, gpu, renderer, other), from a streaming
//   `top`. Only the processes under this node process are counted: other browsers on the machine are not.
//   With a C compiler, also the GPU's watts and mean clock (`gpu-power.c`, IOReport, built on first use into the
//   system temp folder): the busy share stays near 70 % at any load, as the GPU lowers its clock until it does, so the
//   watts and the clock say what a frame costs. Without one, `gpuW` and `gpuMHz` are null.
// - `PROBE`, a page init script: counts the frames the page draws to the screen, rAF callbacks, draw calls, live
//   WebGL objects (made minus deleted: textures, buffers, framebuffers, renderbuffers, programs, shaders, vertex
//   arrays, queries) and AudioContexts and their state. Read with `readProbe(page)`.
//
// `pageMetrics(page)` adds Chrome's own counters (CDP `Performance.getMetrics`: DOM nodes, JS listeners, audio
// nodes, documents) and the JS heap after a forced GC; `workerMemory(page)` the bytes `measureUserAgentSpecificMemory`
// gives the workers (the sim worker and its wasm memory), when the page is cross-origin isolated.
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

/** Page init script: the counters in `globalThis.__power`. Test instrumentation only (it allocates per frame). */
export const PROBE = () => {
  if (globalThis.__power) return;
  const p = {
    frames: 0,
    raf: 0,
    draws: 0,
    contexts: 0,
    live: { texture: 0, buffer: 0, framebuffer: 0, renderbuffer: 0, program: 0, shader: 0, vertexArray: 0, query: 0 },
    audio: [],
  };
  globalThis.__power = p;
  const G = globalThis.WebGL2RenderingContext?.prototype;
  if (G) {
    for (const k of Object.keys(p.live)) {
      const name = k[0].toUpperCase() + k.slice(1);
      const make = G[`create${name}`];
      const drop = G[`delete${name}`];
      if (!make || !drop) continue;
      G[`create${name}`] = function (...a) {
        const o = make.apply(this, a);
        if (o) p.live[k]++;
        return o;
      };
      G[`delete${name}`] = function (o) {
        if (o && !o.__gone) {
          o.__gone = true;
          p.live[k]--;
        }
        return drop.call(this, o);
      };
    }
    let screen = false;
    let counted = false;
    const bind = G.bindFramebuffer;
    G.bindFramebuffer = function (target, fb) {
      if (target === 0x8d40 || target === 0x8ca9) screen = fb === null;
      return bind.call(this, target, fb);
    };
    const onDraw = () => {
      p.draws++;
      if (screen && !counted) {
        counted = true;
        p.frames++;
        queueMicrotask(() => (counted = false));
      }
    };
    for (const m of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced']) {
      const f = G[m];
      G[m] = function (...a) {
        onDraw();
        return f.apply(this, a);
      };
    }
    const Canvas = globalThis.HTMLCanvasElement;
    const getContext = Canvas.prototype.getContext;
    Canvas.prototype.getContext = function (kind, ...a) {
      const c = getContext.call(this, kind, ...a);
      if (c && (kind === 'webgl2' || kind === 'webgl') && !this.__counted) {
        this.__counted = true;
        p.contexts++;
      }
      return c;
    };
  }
  const raf = globalThis.requestAnimationFrame;
  globalThis.requestAnimationFrame = (cb) =>
    raf((t) => {
      p.raf++;
      cb(t);
    });
  const AC = globalThis.AudioContext;
  if (AC) {
    globalThis.AudioContext = class extends AC {
      constructor(...a) {
        super(...a);
        p.audio.push(this);
      }
    };
  }
};

/** The page's counters (a copy). */
export async function readProbe(page) {
  return page.evaluate(() => {
    const p = globalThis.__power;
    if (!p) return null;
    return {
      frames: p.frames,
      raf: p.raf,
      draws: p.draws,
      contexts: p.contexts,
      live: { ...p.live },
      audio: p.audio.map((c) => c.state),
      now: performance.now(),
    };
  });
}

/** Frames, rAF callbacks and draw calls per second between two `readProbe` results. */
export function rates(a, b) {
  const s = Math.max(1e-3, (b.now - a.now) / 1000);
  return {
    fps: (b.frames - a.frames) / s,
    raf: (b.raf - a.raf) / s,
    drawsPerFrame: b.frames > a.frames ? (b.draws - a.draws) / (b.frames - a.frames) : 0,
  };
}

const cdp = new WeakMap();
async function session(page) {
  let s = cdp.get(page);
  if (!s) {
    s = await page.context().newCDPSession(page);
    await s.send('Performance.enable');
    cdp.set(page, s);
  }
  return s;
}

/** Chrome's page counters and the JS heap after a forced GC (MB). */
export async function pageMetrics(page, { gc = true } = {}) {
  const s = await session(page);
  if (gc) await s.send('HeapProfiler.collectGarbage');
  const { metrics } = await s.send('Performance.getMetrics');
  const m = Object.fromEntries(metrics.map((x) => [x.name, x.value]));
  return {
    heapMB: (m.JSHeapUsedSize ?? 0) / 1048576,
    heapTotalMB: (m.JSHeapTotalSize ?? 0) / 1048576,
    nodes: m.Nodes ?? 0,
    listeners: m.JSEventListeners ?? 0,
    audioNodes: m.AudioHandlers ?? 0,
    documents: m.Documents ?? 0,
    frames: m.Frames ?? 0,
    layoutObjects: m.LayoutObjects ?? 0,
    workers: m.WorkerGlobalScopes ?? 0,
    arrayBuffers: m.ArrayBufferContents ?? 0,
    scriptMs: (m.ScriptDuration ?? 0) * 1000,
    taskMs: (m.TaskDuration ?? 0) * 1000,
  };
}

/** Bytes by scope from `performance.measureUserAgentSpecificMemory` (MB), or null (not isolated, or too slow). */
export async function workerMemory(page, timeoutMs = 25_000) {
  return page
    .evaluate(async (t) => {
      if (!globalThis.crossOriginIsolated || !performance.measureUserAgentSpecificMemory) return null;
      const r = await Promise.race([
        performance.measureUserAgentSpecificMemory(),
        new Promise((ok) => setTimeout(() => ok(null), t)),
      ]);
      if (!r) return null;
      let worker = 0;
      let window = 0;
      for (const b of r.breakdown) {
        const scope = b.attribution?.[0]?.scope ?? '';
        if (scope === 'DedicatedWorkerGlobalScope') worker += b.bytes;
        else if (scope === 'Window') window += b.bytes;
      }
      return { totalMB: r.bytes / 1048576, workerMB: worker / 1048576, windowMB: window / 1048576 };
    }, timeoutMs)
    .catch(() => null);
}

const KINDS = ['browser', 'gpu', 'renderer', 'other'];
const kindOf = (cmd) =>
  cmd.includes('--type=gpu-process')
    ? 'gpu'
    : cmd.includes('--type=renderer')
      ? 'renderer'
      : cmd.includes('--type=')
        ? 'other'
        : 'browser';

/** The Chrome processes under `root` (this node process), pid → kind and RSS (MB). */
function chromeTree(root) {
  const out = new Map();
  let rows;
  try {
    rows = execFileSync('ps', ['-Ao', 'pid=,ppid=,rss=,command='], { encoding: 'utf8', maxBuffer: 1 << 24 }).split(
      '\n',
    );
  } catch {
    return out;
  }
  const kids = new Map();
  const info = new Map();
  for (const r of rows) {
    const m = r.match(/^\s*(\d+)\s+(\d+)\s+(\d+)\s+(.*)$/);
    if (!m) continue;
    const pid = Number(m[1]);
    const ppid = Number(m[2]);
    info.set(pid, { rss: Number(m[3]) / 1024, cmd: m[4] });
    if (!kids.has(ppid)) kids.set(ppid, []);
    kids.get(ppid).push(pid);
  }
  const walk = (pid, inChrome) => {
    for (const k of kids.get(pid) ?? []) {
      const i = info.get(k);
      const chrome = inChrome || /Google Chrome|Chromium|chrome-headless-shell/.test(i.cmd);
      if (chrome) out.set(k, { kind: kindOf(i.cmd), rss: i.rss });
      walk(k, chrome);
    }
  };
  walk(root, false);
  return out;
}

function gpuStats() {
  try {
    const s = execFileSync('ioreg', ['-r', '-d', '1', '-c', 'IOAccelerator'], { encoding: 'utf8' });
    const n = (k) => Number(s.match(new RegExp(`"${k}"=(\\d+)`))?.[1] ?? NaN);
    return {
      util: n('Device Utilization %'),
      renderer: n('Renderer Utilization %'),
      memMB: n('In use system memory') / 1048576,
    };
  } catch {
    return { util: NaN, renderer: NaN, memMB: NaN };
  }
}

/** The GPU's P-state clocks (MHz, state 1 on) from the power manager's `voltage-states9-sram`, or []. */
function gpuClocks() {
  try {
    const s = execFileSync('ioreg', ['-r', '-d', '1', '-n', 'pmgr', '-l'], { encoding: 'utf8', maxBuffer: 1 << 24 });
    const hex = s.match(/"voltage-states9-sram" = <([0-9a-f]+)>/)?.[1];
    if (!hex) return [];
    const b = Buffer.from(hex, 'hex');
    const out = [];
    // Pairs of little-endian uint32: Hz, mV. The first pair (0 Hz) is the off state.
    for (let i = 8; i + 8 <= b.length; i += 8) out.push(Math.round(b.readUInt32LE(i) / 1e6));
    return out;
  } catch {
    return [];
  }
}

/** Builds `gpu-power.c` once per source version; its path, or null (no compiler, not macOS). */
function gpuPowerTool() {
  try {
    const src = new URL('./gpu-power.c', import.meta.url);
    const hash = createHash('sha1').update(readFileSync(src)).digest('hex').slice(0, 10);
    const bin = join(tmpdir(), `rb-e2e-gpu-power-${hash}`);
    if (!existsSync(bin)) {
      execFileSync('cc', ['-O2', src.pathname, '-o', bin, '-framework', 'CoreFoundation', '-lIOReport'], {
        stdio: 'ignore',
      });
    }
    return bin;
  } catch {
    return null;
  }
}

/** One sample a second while running; `window(ms)` averages the samples taken during the next `ms`. */
export class HostSampler {
  constructor(root = process.pid) {
    this.root = root;
    this.samples = [];
    this.on = process.platform === 'darwin';
    this.gpuW = null;
    this.gpuMHz = null;
  }

  start() {
    if (!this.on || this.top) return this;
    this.top = spawn('top', ['-l', '0', '-s', '1', '-stats', 'pid,cpu,power'], { stdio: ['ignore', 'pipe', 'ignore'] });
    let buf = '';
    let block = null;
    let first = true;
    const flush = () => {
      if (!block) return;
      if (first) {
        // top's first sample is not over an interval.
        first = false;
        block = null;
        return;
      }
      const tree = chromeTree(this.root);
      const s = { t: Date.now(), gpu: gpuStats(), cpu: {}, power: 0, cpuAll: 0, rss: {} };
      s.gpuW = this.gpuW;
      s.gpuMHz = this.gpuMHz;
      for (const k of KINDS) {
        s.cpu[k] = 0;
        s.rss[k] = 0;
      }
      for (const p of tree.values()) s.rss[p.kind] += p.rss;
      for (const [pid, cpu, power] of block) {
        const p = tree.get(pid);
        if (!p) continue;
        s.cpu[p.kind] += cpu;
        s.cpuAll += cpu;
        s.power += power;
      }
      this.samples.push(s);
      if (this.samples.length > 20_000) this.samples.shift();
      block = null;
    };
    this.top.stdout.on('data', (d) => {
      buf += d;
      let i;
      while ((i = buf.indexOf('\n')) >= 0) {
        const line = buf.slice(0, i);
        buf = buf.slice(i + 1);
        if (line.startsWith('Processes:')) {
          flush();
          block = [];
          continue;
        }
        const m = block && line.match(/^\s*(\d+)\s+([\d.]+)\s+([\d.]+)/);
        if (m) block.push([Number(m[1]), Number(m[2]), Number(m[3])]);
      }
    });
    this.startGpuPower();
    return this;
  }

  startGpuPower() {
    const bin = gpuPowerTool();
    if (!bin) return;
    const clocks = gpuClocks();
    this.gpuTool = spawn(bin, ['1000', ...clocks.map(String)], { stdio: ['ignore', 'pipe', 'ignore'] });
    this.gpuTool.on('error', () => (this.gpuTool = null));
    let buf = '';
    this.gpuTool.stdout.on('data', (d) => {
      buf += d;
      let i;
      while ((i = buf.indexOf('\n')) >= 0) {
        const [, w, mhz] = buf.slice(0, i).split(' ').map(Number);
        buf = buf.slice(i + 1);
        // The latest second's watts and mean clock while active; top's next block picks them up.
        if (Number.isFinite(w)) this.gpuW = w;
        // 0 MHz: the GPU was off for the whole second.
        this.gpuMHz = clocks.length && Number.isFinite(mhz) ? mhz : null;
      }
    });
  }

  stop() {
    this.top?.kill();
    this.top = null;
    this.gpuTool?.kill();
    this.gpuTool = null;
  }

  /** Averages of the samples between now and `ms` from now. */
  async window(ms) {
    const t0 = Date.now();
    await new Promise((r) => setTimeout(r, ms));
    return this.summary(t0, Date.now());
  }

  summary(t0, t1) {
    const xs = this.samples.filter((s) => s.t > t0 + 900 && s.t <= t1 + 200);
    const avg = (f) => (xs.length ? xs.reduce((a, s) => a + f(s), 0) / xs.length : NaN);
    // The mean clock over the seconds the GPU ran at all.
    const on = xs.filter((s) => s.gpuMHz > 0);
    return {
      n: xs.length,
      gpuUtil: avg((s) => s.gpu.util),
      gpuMemMB: avg((s) => s.gpu.memMB),
      gpuW: xs.some((s) => s.gpuW == null) ? null : avg((s) => s.gpuW),
      gpuMHz: on.length ? on.reduce((a, s) => a + s.gpuMHz, 0) / on.length : null,
      cpu: avg((s) => s.cpuAll),
      cpuBy: Object.fromEntries(KINDS.map((k) => [k, avg((s) => s.cpu[k])])),
      power: avg((s) => s.power),
      rssBy: Object.fromEntries(KINDS.map((k) => [k, avg((s) => s.rss[k])])),
    };
  }
}

export const r1 = (v) => (Number.isFinite(v) ? Math.round(v * 10) / 10 : null);

/**
 * Cumulative CPU seconds of every process of this run's Chrome, from Chrome itself (CDP `SystemInfo.getProcessInfo`
 * on the browser target): works on every OS, where `HostSampler` needs macOS. `browser` is Playwright's.
 */
export async function chromeCpuTimes(browser) {
  const cdp = await browser.newBrowserCDPSession();
  try {
    const { processInfo } = await cdp.send('SystemInfo.getProcessInfo');
    return { at: performance.now(), procs: processInfo.map((p) => ({ id: p.id, type: p.type, cpu: p.cpuTime })) };
  } finally {
    await cdp.detach().catch(() => {});
  }
}

/** Chrome CPU % (100 = one core) between two `chromeCpuTimes`: the total and by process type. */
export function chromeCpuPercent(a, b) {
  const secs = (b.at - a.at) / 1000;
  const before = new Map(a.procs.map((p) => [p.id, p.cpu]));
  const byType = {};
  let total = 0;
  for (const p of b.procs) {
    const used = Math.max(0, p.cpu - (before.get(p.id) ?? 0));
    total += used;
    byType[p.type] = (byType[p.type] ?? 0) + used;
  }
  const pct = (s) => r1((s / secs) * 100);
  return {
    secs: r1(secs),
    total: pct(total),
    byType: Object.fromEntries(Object.entries(byType).map(([k, v]) => [k, pct(v)])),
  };
}

/**
 * Windows: the GPU's 3D engine busy share once a second, from the `GPU Engine(*engtype_3D)\Utilization Percentage`
 * counters (`typeperf`, what Task Manager's 3D graph reads), summed over every process' 3D engine and capped at 100.
 * `typeperf` expands the wildcard when it starts, so start this after the browser. `summary(t0, t1)` has the shape
 * of `HostSampler`'s with only `gpuUtil` (the rest null); without the counters `gpuUtil` is NaN.
 */
export class WinGpuSampler {
  constructor() {
    this.samples = [];
    this.on = process.platform === 'win32';
  }

  start() {
    if (!this.on || this.proc) return this;
    try {
      this.proc = spawn('typeperf', ['\\GPU Engine(*engtype_3D)\\Utilization Percentage', '-si', '1'], {
        stdio: ['ignore', 'pipe', 'ignore'],
        windowsHide: true,
      });
    } catch {
      this.proc = null;
      return this;
    }
    this.proc.on('error', () => (this.proc = null));
    let buf = '';
    this.proc.stdout.on('data', (d) => {
      buf += d;
      let i;
      while ((i = buf.indexOf('\n')) >= 0) {
        const line = buf.slice(0, i).trim();
        buf = buf.slice(i + 1);
        // `"time","v1","v2",...`; the header row's first cell is "(PDH-CSV 4.0)".
        if (!line.startsWith('"') || line.startsWith('"(PDH')) continue;
        const cells = line.replace(/^"|"$/g, '').split('","').slice(1);
        let sum = 0;
        let any = false;
        for (const c of cells) {
          const v = Number(c);
          if (c.trim() !== '' && Number.isFinite(v)) {
            sum += v;
            any = true;
          }
        }
        if (any) this.samples.push({ t: Date.now(), util: Math.min(100, sum) });
        if (this.samples.length > 20_000) this.samples.shift();
      }
    });
    return this;
  }

  stop() {
    this.proc?.kill();
    this.proc = null;
  }

  summary(t0, t1) {
    const xs = this.samples.filter((s) => s.t > t0 + 900 && s.t <= t1 + 200);
    return {
      n: xs.length,
      gpuUtil: xs.length ? xs.reduce((a, s) => a + s.util, 0) / xs.length : NaN,
      gpuW: null,
      gpuMHz: null,
      cpu: NaN,
      power: NaN,
    };
  }
}
