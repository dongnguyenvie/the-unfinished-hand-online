// Power and leak measurement for `pnpm e2e power` and `pnpm e2e soak` (docs/performance.md "Heat"). Two halves:
//
// - `HostSampler` (macOS only): once a second, the GPU's busy share (`ioreg` IOAccelerator "Device Utilization %",
//   the whole GPU, as Activity Monitor's GPU History) and the CPU %, energy impact ("POWER", Activity Monitor's
//   column) and memory of this run's Chrome processes, by kind (browser, gpu, renderer, other), from a streaming
//   `top`. Only the processes under this node process are counted: other browsers on the machine are not.
// - `PROBE`, a page init script: counts the frames the page draws to the screen, rAF callbacks, draw calls, live
//   WebGL objects (made minus deleted: textures, buffers, framebuffers, renderbuffers, programs, shaders, vertex
//   arrays, queries) and AudioContexts and their state. Read with `readProbe(page)`.
//
// `pageMetrics(page)` adds Chrome's own counters (CDP `Performance.getMetrics`: DOM nodes, JS listeners, audio
// nodes, documents) and the JS heap after a forced GC; `workerMemory(page)` the bytes `measureUserAgentSpecificMemory`
// gives the workers (the sim worker and its wasm memory), when the page is cross-origin isolated.
import { execFileSync, spawn } from 'node:child_process';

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

/** One sample a second while running; `window(ms)` averages the samples taken during the next `ms`. */
export class HostSampler {
  constructor(root = process.pid) {
    this.root = root;
    this.samples = [];
    this.on = process.platform === 'darwin';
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
    return this;
  }

  stop() {
    this.top?.kill();
    this.top = null;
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
    return {
      n: xs.length,
      gpuUtil: avg((s) => s.gpu.util),
      gpuMemMB: avg((s) => s.gpu.memMB),
      cpu: avg((s) => s.cpuAll),
      cpuBy: Object.fromEntries(KINDS.map((k) => [k, avg((s) => s.cpu[k])])),
      power: avg((s) => s.power),
      rssBy: Object.fromEntries(KINDS.map((k) => [k, avg((s) => s.rss[k])])),
    };
  }
}

export const r1 = (v) => (Number.isFinite(v) ? Math.round(v * 10) / 10 : null);
