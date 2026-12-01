#!/usr/bin/env node
// The cost of the 3D mounts, on `/play/?bestiary&riders=n` (riders-boot.ts) of the production web build, in headed
// Chrome on the real GPU. No server stack is needed. "without" is the same heroes walking with no mount figure, which
// is how the game draws a rider without the 3D mounts. Run `pnpm generate`, `pnpm --filter rust-api build:wasm` and
// `pnpm --filter web build` first.
//
//   node scripts/perf/mounts-bench.mjs [frames,warm,shots] [--out <dir>]
//
//   frames  10/30/60 riders, with and without mounts, Graphics Low and Auto, each figure alone at 30, and mount and
//           dismount bursts: fps, frame time, draws and triangles a frame, GL buffer and texture bytes, JS heap,
//           GPU busy and watts (macOS), then 4 s of fence-timed GPU ms per pass (`bench.json`, `bench.md`)
//   warm    each figure's compile and first draw in a fresh Chrome, with a changed shader source so that neither
//           Chrome's nor the OS shader cache answers (`warm.json`)
//   shots   screenshots, desktop and phone width (a phone-sized window on this GPU, not a phone)
// Env: BENCH_MS (window, default 20000), BENCH_SETTLE_MS (8000), BENCH_ROUNDS (2).
import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import { join, resolve } from 'node:path';

import { launchBrowser } from '../e2e/lib/browser.mjs';
import { FRAMES, frameStats } from '../e2e/lib/frames.mjs';
import { HostSampler } from '../e2e/lib/power.mjs';
import { freePort, ROOT, sleep, waitFor } from '../e2e/lib/stack.mjs';

const MS = Number(process.env.BENCH_MS ?? 20_000);
const SETTLE_MS = Number(process.env.BENCH_SETTLE_MS ?? 8000);
const ROUNDS = Number(process.env.BENCH_ROUNDS ?? 2);
const args = process.argv.slice(2);
const outAt = args.indexOf('--out');
const OUT = resolve(ROOT, outAt >= 0 ? args[outAt + 1] : 'docs/playtest/runs/mounts-bench');
const modes = (args.find((a, i) => !a.startsWith('--') && args[i - 1] !== '--out') ?? 'frames,warm,shots').split(',');
const DESKTOP = { viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 };
const PHONE = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true };

/** Page init script: draw calls, triangles, and the bytes of the live GL buffers and textures. */
const COUNT = () => {
  const c = { draws: 0, tris: 0, buffers: new Map(), textures: new Map() };
  globalThis.__gl = c;
  const G = globalThis.WebGL2RenderingContext.prototype;
  const wrap = (name, before) => {
    const f = G[name];
    G[name] = function (...a) {
      before.call(this, a);
      return f.apply(this, a);
    };
  };
  const draw = (mode, verts, instances) => {
    c.draws++;
    // TRIANGLES 4, TRIANGLE_STRIP 5.
    if (mode === 4) c.tris += (verts / 3) * instances;
    else if (mode === 5) c.tris += Math.max(0, verts - 2) * instances;
  };
  wrap('drawArrays', (a) => draw(a[0], a[2], 1));
  wrap('drawElements', (a) => draw(a[0], a[1], 1));
  wrap('drawArraysInstanced', (a) => draw(a[0], a[2], a[3]));
  wrap('drawElementsInstanced', (a) => draw(a[0], a[1], a[4]));
  wrap('bufferData', function (a) {
    // ARRAY_BUFFER 0x8892, ELEMENT_ARRAY_BUFFER 0x8893, UNIFORM_BUFFER 0x8a11.
    const binding = { 0x8892: 0x8894, 0x8893: 0x8895, 0x8a11: 0x8a28 }[a[0]];
    const b = binding && this.getParameter(binding);
    if (b) c.buffers.set(b, typeof a[1] === 'number' ? a[1] : a[1].byteLength);
  });
  const bytesPerPixel = (f) =>
    ({ 0x8229: 1, 0x822b: 2, 0x822d: 2, 0x822f: 4, 0x881a: 8, 0x8814: 16, 0x81a5: 2, 0x8cac: 4 })[f] ?? 4;
  const BIND = { 0x0de1: 0x8069, 0x8c1a: 0x8c1d, 0x806f: 0x806a, 0x8513: 0x8514 };
  const texture = (gl, target, key, bytes) => {
    const t = BIND[target] && gl.getParameter(BIND[target]);
    if (!t) return;
    const levels = c.textures.get(t) ?? new Map();
    levels.set(key, bytes);
    c.textures.set(t, levels);
  };
  wrap('texStorage2D', function (a) {
    texture(this, a[0], 'storage', a[3] * a[4] * bytesPerPixel(a[2]) * (a[1] > 1 ? 4 / 3 : 1));
  });
  wrap('texStorage3D', function (a) {
    texture(this, a[0], 'storage', a[3] * a[4] * a[5] * bytesPerPixel(a[2]) * (a[1] > 1 ? 4 / 3 : 1));
  });
  wrap('texImage2D', function (a) {
    if (a.length >= 9) texture(this, a[0], a[1], a[3] * a[4] * bytesPerPixel(a[2]));
  });
  for (const [name, map] of [
    ['deleteBuffer', 'buffers'],
    ['deleteTexture', 'textures'],
  ])
    wrap(name, (a) => c[map].delete(a[0]));
};

const glRead = () => {
  const c = globalThis.__gl;
  let buf = 0;
  for (const v of c.buffers.values()) buf += v;
  let tex = 0;
  for (const levels of c.textures.values()) for (const v of levels.values()) tex += v;
  return { draws: c.draws, tris: c.tris, bufferBytes: buf, textureBytes: tex };
};

const r = (v, d = 2) => (v == null || !Number.isFinite(v) ? null : Math.round(v * 10 ** d) / 10 ** d);

async function openPage(browser, base, query, { screen = DESKTOP, init = [] } = {}) {
  const context = await browser.newContext(screen);
  await context.addInitScript(() => localStorage.setItem('game.lang', 'en'));
  for (const s of init) await context.addInitScript(s);
  const page = await context.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)));
  await page.goto(`${base}/play/?bestiary&${query}`);
  await page.waitForFunction(() => globalThis.__riders?.view.framesDrawn > 5, null, { timeout: 120_000 });
  return { context, page, errors };
}

/** Warms every wanted program, so that none is first drawn inside a window or missing from a screenshot. */
async function warmAll(page) {
  await page.waitForFunction(
    () => {
      const v = globalThis.__riders.view;
      v.warmNext();
      return v.warmProgress() >= 1;
    },
    null,
    { timeout: 120_000, polling: 'raf' },
  );
}

const heapMB = async (cdp) => {
  await cdp.send('HeapProfiler.collectGarbage');
  return (await cdp.send('Runtime.getHeapUsage')).usedSize / 2 ** 20;
};

async function measure(browser, base, host, run) {
  const { context, page, errors } = await openPage(browser, base, run.query, { init: [FRAMES, COUNT] });
  try {
    await page.bringToFront();
    await warmAll(page);
    await sleep(SETTLE_MS);
    const cdp = await context.newCDPSession(page);
    const heap0 = await heapMB(cdp);
    const g0 = await page.evaluate(glRead);
    const d0 = await page.evaluate(() => globalThis.__riders.stats.dismounts);
    await page.evaluate(() => globalThis.__frames.start());
    const t0 = Date.now();
    await sleep(MS);
    const t1 = Date.now();
    const frames = await page.evaluate(() => globalThis.__frames.stop());
    const g1 = await page.evaluate(glRead);
    const d1 = await page.evaluate(() => globalThis.__riders.stats.dismounts);
    const heap1 = await heapMB(cdp);
    const gpu = host.summary(t0, t1);
    const f = frameStats(frames);
    const n = Math.max(1, frames.times.length);
    // The GPU's own time, in a window of its own: the fences stall the GPU.
    await page.evaluate(() => globalThis.__riders.view.profile(true, 'fence'));
    await sleep(4000);
    const p = await page.evaluate(() => {
      const v = globalThis.__riders.view;
      const out = v.readProfile();
      v.profile(false);
      return { ...out, gpuName: v.gpuName() };
    });
    return {
      ...run,
      fpsAvg: r(f.fpsAvg, 1),
      ftP50: r(f.ftP50),
      ftP95: r(f.ftP95),
      ftP99: r(f.ftP99),
      ftMax: r(f.ftMax),
      over50: f.over50,
      longTasks: f.longTasks,
      drawsPerFrame: r((g1.draws - g0.draws) / n, 1),
      trisPerFrame: r((g1.tris - g0.tris) / n, 0),
      bufferKB: r(g1.bufferBytes / 1024, 0),
      textureMB: r(g1.textureBytes / 2 ** 20, 1),
      heapMB: r(heap1, 1),
      heapGrowthMB: r(heap1 - heap0, 2),
      gpuBusy: r(gpu.gpuUtil, 1),
      gpuW: r(gpu.gpuW),
      gpuProcMB: r(gpu.rssBy?.gpu, 0),
      cpuMsMean: r(p.cpuMs.mean),
      gpuEntMs: r(p.gpu.entities),
      gpuPassMs: Object.fromEntries(Object.entries(p.gpu).map(([k, v]) => [k, r(v)])),
      figures: r(p.figures, 1),
      particles: r(p.particles, 0),
      sprites: p.sprites,
      scale: r(p.scale),
      dismounts: d1 - d0,
      gl: p.gpuName,
      errors: errors.slice(0, 3),
    };
  } finally {
    await context.close();
  }
}

/** One camera for every count, far enough that 60 riders are on screen. */
const FIELD = 'sp=2.2&dist=29';

function plan() {
  const runs = [];
  for (const gfx of ['low', 'auto']) {
    for (const riders of [10, 30, 60])
      for (const mount of ['none', 'mix'])
        runs.push({ gfx, riders, mount, burst: 0, query: `riders=${riders}&mount=${mount}&gfx=${gfx}&${FIELD}` });
    for (const mount of ['none', 'mix'])
      runs.push({
        gfx,
        riders: 30,
        mount,
        burst: 2000,
        query: `riders=30&mount=${mount}&gfx=${gfx}&burst=2000&${FIELD}`,
      });
  }
  for (const mount of ['paper_steed', 'ink_stag', 'quillwing'])
    runs.push({ gfx: 'low', riders: 30, mount, burst: 0, query: `riders=30&mount=${mount}&gfx=low&${FIELD}` });
  return runs;
}

const COLUMNS = [
  'gfx',
  'riders',
  'mount',
  'burst',
  'round',
  'fpsAvg',
  'ftP50',
  'ftP95',
  'ftP99',
  'over50',
  'drawsPerFrame',
  'trisPerFrame',
  'gpuEntMs',
  'cpuMsMean',
  'gpuBusy',
  'gpuW',
  'bufferKB',
  'textureMB',
  'heapMB',
  'heapGrowthMB',
  'gpuProcMB',
  'particles',
  'scale',
];
const table = (rows) =>
  [
    `| ${COLUMNS.join(' | ')} |`,
    `|${' --- |'.repeat(COLUMNS.length)}`,
    ...rows.map((m) => `| ${COLUMNS.map((k) => m[k] ?? '-').join(' | ')} |`),
  ].join('\n');

async function frames(base) {
  const browser = await launchBrowser({ headed: true });
  const host = new HostSampler().start();
  const rows = [];
  try {
    for (let round = 1; round <= ROUNDS; round++) {
      // Every other round backwards, so that a drift of the machine does not favour one side.
      const runs = round % 2 ? plan() : plan().reverse();
      for (const run of runs) {
        const load = r(os.loadavg()[0], 1);
        const m = { round, load, ...(await measure(browser, base, host, run)) };
        rows.push(m);
        console.log(
          `r${round} ${run.query}: ${m.fpsAvg} fps, p95 ${m.ftP95}, ent ${m.gpuEntMs} ms, draws ${m.drawsPerFrame}`,
        );
        const out = { date: new Date().toISOString(), browser: browser.version(), ms: MS, settleMs: SETTLE_MS, rows };
        writeFileSync(join(OUT, 'bench.json'), JSON.stringify(out, null, 1));
        writeFileSync(join(OUT, 'bench.md'), `${table(rows)}\n`);
      }
    }
  } finally {
    host.stop();
    await browser.close();
  }
}

async function warm(base) {
  const rows = [];
  for (let rep = 1; rep <= 3; rep++) {
    for (const id of ['paper_steed', 'ink_stag', 'quillwing', 'puffcap']) {
      const browser = await launchBrowser({ headed: true });
      try {
        // A number of its own in every fragment shader, in a branch never taken: a source no cache has seen.
        const nonce = 100_000 + Math.floor(Math.random() * 800_000);
        const context = await browser.newContext(DESKTOP);
        await context.addInitScript((n) => {
          const G = globalThis.WebGL2RenderingContext.prototype;
          const source = G.shaderSource;
          G.shaderSource = function (shader, text) {
            // 0x8b4f SHADER_TYPE, 0x8b30 FRAGMENT_SHADER.
            const fragment = this.getShaderParameter(shader, 0x8b4f) === 0x8b30;
            const changed = fragment
              ? text.replace(/void main\s*\(\s*\)\s*\{/, `$&\nif (gl_FragCoord.x < -${n}.0) discard;`)
              : text;
            return source.call(this, shader, changed);
          };
        }, nonce);
        const page = await context.newPage();
        await page.goto(`${base}/play/?bestiary&riders=0&mount=none&gfx=low&warm=1`);
        await page.waitForFunction(() => globalThis.__riders?.view.framesDrawn > 5, null, { timeout: 120_000 });
        await warmAll(page);
        await sleep(1500);
        const m = await page.evaluate(
          (figure) =>
            new Promise((done) => {
              const v = globalThis.__riders.view;
              const gl = v.renderer.gl;
              const t0 = performance.now();
              v.wantFigures([figure]);
              const asked = performance.now() - t0;
              let worstGap = 0;
              let last = performance.now();
              const tick = () => {
                const now = performance.now();
                worstGap = Math.max(worstGap, now - last);
                last = now;
                const before = performance.now();
                if (!v.warmNext()) return void globalThis.requestAnimationFrame(tick);
                // Waits for the GPU: the first draw's own cost.
                gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
                done({
                  askMs: asked,
                  linkedAfterMs: before - t0,
                  firstDrawMs: performance.now() - before,
                  worstFrameGapMs: worstGap,
                });
              };
              globalThis.requestAnimationFrame(tick);
            }),
          id,
        );
        const row = { rep, figure: id, ...Object.fromEntries(Object.entries(m).map(([k, v]) => [k, r(v, 1)])) };
        rows.push(row);
        console.log(JSON.stringify(row));
      } finally {
        await browser.close();
      }
    }
  }
  writeFileSync(join(OUT, 'warm.json'), JSON.stringify(rows, null, 1));
}

async function shots(base) {
  const browser = await launchBrowser({ headed: true });
  const list = [
    ...['paper_steed', 'ink_stag', 'quillwing'].flatMap((m) => [
      [`desktop-${m}`, DESKTOP, `riders=2&cols=2&sp=3.2&mount=${m}&dist=9&pitch=0.38&labels=1&gfx=high`],
      [`phone-${m}`, PHONE, `riders=1&mount=${m}&dist=10&pitch=0.42&labels=1&gfx=high`],
    ]),
    ['desktop-group', DESKTOP, 'riders=9&cols=5&mount=mix&dist=17&pitch=0.55&labels=1&gfx=high'],
    ['phone-group', PHONE, 'riders=9&cols=3&sp=2.2&mount=mix&dist=23&pitch=0.65&labels=1&gfx=high'],
    ['desktop-all-bases', DESKTOP, 'riders=15&cols=5&sp=2.9&mount=all&dist=20&pitch=0.62&labels=1&gfx=high'],
    ['desktop-60', DESKTOP, `riders=60&mount=mix&gfx=low&${FIELD}`],
    ['desktop-burst', DESKTOP, 'riders=9&cols=5&mount=mix&dist=17&pitch=0.55&burst=2400&gfx=high', true],
  ];
  try {
    for (const [name, screen, query, burst] of list) {
      const { context, page, errors } = await openPage(browser, base, query, { screen });
      await warmAll(page);
      await sleep(3000);
      // The burst: just after everyone gets down.
      if (burst) {
        await page.waitForFunction(() => (performance.now() % 2400) / 2400 < 0.1, null, { polling: 'raf' });
        const n = await page.evaluate(() => globalThis.__riders.stats.dismounts);
        await page.waitForFunction((k) => globalThis.__riders.stats.dismounts > k, n, { polling: 'raf' });
        await sleep(220);
      }
      await page.screenshot({ path: join(OUT, `${name}.jpg`), type: 'jpeg', quality: 70, scale: 'css' });
      if (errors.length) console.log(name, errors.slice(0, 3));
      console.log(`shot ${name}`);
      await context.close();
    }
  } finally {
    await browser.close();
  }
}

mkdirSync(OUT, { recursive: true });
const port = await freePort();
const base = `http://localhost:${port}`;
const server = spawn(
  'pnpm',
  ['--filter', 'web', 'exec', 'vite', 'preview', '--port', String(port), '--strictPort', '--host', 'localhost'],
  { cwd: ROOT, stdio: 'ignore', detached: true },
);
try {
  await waitFor('vite preview', async () => (await fetch(`${base}/play/`)).ok, { timeoutMs: 60_000 });
  if (modes.includes('warm')) await warm(base);
  if (modes.includes('shots')) await shots(base);
  if (modes.includes('frames')) await frames(base);
} finally {
  process.kill(-server.pid);
}
