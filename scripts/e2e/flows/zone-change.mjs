// Zone changes, cold and later (docs/performance.md "Zone changes"): a new hero's first entry from the hero list, then
// a level 30 hero's moves between zones through the real transfer path, all in one new browser profile (a cold shader
// cache), best headed on the real GPU. An init script times each change from outside the game: the frames more than
// 50 ms apart, the long animation frames and their scripts, the API calls, the sim worker's start, the main thread's
// time inside WebGL calls and when the "entering zone" overlay was up. The client's `zone-change:*` performance marks
// split the time: ticket, figures warmed, engine up, the zone running, the hero in a frame. `ZC_PROFILE=1` also records
// a V8 CPU profile and `ZC_TRACE=1` a Chrome trace (add GPU categories with `PERF_TRACE_EXTRA=gpu`) of each change;
// both slow the page (use `E2E_MINIFY=0` for names). `E2E_RELEASE=1` runs optimized servers: a debug server's first
// join of a zone spends seconds building the room. In each zone the hero then stands `ZC_DWELL` seconds (default 30):
// the frames over 34 and 50 ms of that play, where the compiles ahead of the neighbours run (`ZC_NO_PRELOAD=1` turns
// them off, for a comparison). `ZC_CAST=1` records what is on the screen (a CDP screencast) and keeps, for each change,
// the picture that stayed up through its longest hold. The overlay must be gone once a zone is on the screen.
//   ZC_LABEL=<name in the report>
//   ZC_ROUTE=0:-1,1:-1,0:0,0:-1,2:-1,dungeon (zones in order, from ow:0:0; `dungeon`: through the zone's door)
//   E2E_RELEASE=1 pnpm e2e zone-change --headed
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { Account } from '../lib/api.mjs';
import { Player } from '../lib/browser.mjs';
import { startProfile, startTrace } from '../lib/profile.mjs';
import { sleep } from '../lib/stack.mjs';

/* global window, requestAnimationFrame, document, MutationObserver */
/** In the page before its scripts: what a zone change costs, seen from outside the game. */
function probeInit() {
  // The debug kit's hitch log names every program's first draw.
  localStorage.setItem('debug.hitches', '1');
  const zc = /** @type {any} */ (
    window.__zc = {
      gaps: [],
      loafs: [],
      calls: [],
      workers: [],
      gl: {},
      overlay: [],
    }
  );
  let last = 0;
  const raf = (now) => {
    requestAnimationFrame(raf);
    if (last && now - last > 34 && !document.hidden) zc.gaps.push([Math.round(last), Math.round(now - last)]);
    last = now;
  };
  requestAnimationFrame(raf);
  // When the overlay was on the page: [shown, gone] pairs.
  let up = false;
  new MutationObserver(() => {
    const now = !!document.querySelector('[data-testid=zone-loading]');
    if (now === up) return;
    up = now;
    if (up) zc.overlay.push([Math.round(performance.now()), 0]);
    else if (zc.overlay.length) zc.overlay[zc.overlay.length - 1][1] = Math.round(performance.now());
  }).observe(document, { subtree: true, childList: true });
  try {
    new PerformanceObserver((list) => {
      for (const e of /** @type {any[]} */ (list.getEntries())) {
        zc.loafs.push({
          start: Math.round(e.startTime),
          ms: Math.round(e.duration),
          scripts: (e.scripts ?? [])
            .filter((s) => s.duration > 10)
            .map((s) => ({
              ms: Math.round(s.duration),
              layout: Math.round(s.forcedStyleAndLayoutDuration),
              what: `${s.invoker} ${(s.sourceURL ?? '').split('/').pop()}:${s.sourceFunctionName}`,
            })),
        });
      }
    }).observe({ type: 'long-animation-frame' });
  } catch {
    // No long animation frames.
  }
  const fetch0 = window.fetch;
  window.fetch = async (...args) => {
    const url = String(/** @type {any} */ (args[0])?.url ?? args[0]);
    const t = performance.now();
    try {
      return await fetch0(...args);
    } finally {
      if (url.includes('/mmo/'))
        zc.calls.push([url.split('/v1')[1] ?? url, Math.round(t), Math.round(performance.now())]);
    }
  };
  const Worker0 = window.Worker;
  window.Worker = class extends Worker0 {
    constructor(url, opts) {
      super(url, opts);
      const row = [Math.round(performance.now()), 0];
      zc.workers.push(row);
      this.addEventListener('message', () => {
        if (!row[1]) row[1] = Math.round(performance.now());
      });
    }
  };
  const proto = /** @type {any} */ (window).WebGL2RenderingContext?.prototype;
  if (!proto) return;
  for (const name of [
    'compileShader',
    'linkProgram',
    'getProgramParameter',
    'getUniformLocation',
    'useProgram',
    'texImage2D',
    'texSubImage2D',
    'texStorage2D',
    'bufferData',
    'drawArrays',
    'drawArraysInstanced',
    'drawElements',
    'drawElementsInstanced',
    'readPixels',
  ]) {
    const fn = proto[name];
    if (!fn) continue;
    proto[name] = function (...a) {
      const t = performance.now();
      const out = fn.apply(this, a);
      const ms = performance.now() - t;
      const s = (zc.gl[name] ??= { n: 0, ms: 0 });
      s.n++;
      s.ms += ms;
      return out;
    };
  }
}

const sum = (xs) => xs.reduce((a, b) => a + b, 0);

/** Clears what the init script gathered and returns the page's time. */
const reset = (p) =>
  p.page.evaluate(() => {
    const zc = /** @type {any} */ (window).__zc;
    zc.gaps.length = zc.loafs.length = zc.calls.length = zc.workers.length = zc.overlay.length = 0;
    for (const k of Object.keys(zc.gl)) delete zc.gl[k];
    globalThis.__debug?.hitches?.('reset');
    return performance.now();
  });

/** The change that started at or after `since` (its `zone-change:start` mark), with times from that mark. */
async function measure(p, since) {
  const data = await p.page.evaluate(() => {
    const zc = /** @type {any} */ (window).__zc;
    const h = globalThis.__debug.hitches?.() ?? null;
    return {
      ...structuredClone(zc),
      marks: performance
        .getEntriesByType('mark')
        .filter((m) => m.name.startsWith('zone-change:'))
        .map((m) => [m.name.slice('zone-change:'.length), m.startTime]),
      firstDraws: h ? h.firstDraws : [],
    };
  });
  const start = data.marks.find((m) => m[0] === 'start' && m[1] >= since);
  if (!start) throw new Error('no zone-change:start mark');
  const t0 = start[1];
  const rel = (t) => Math.round(t - t0);
  const marks = {};
  for (const [name, t] of data.marks) if (t >= t0 && marks[name] === undefined) marks[name] = rel(t);
  // The frames after the start; those after the hero stood for 5 s are play.
  const end = t0 + (marks.hero ?? 0) + 5000;
  const gaps = data.gaps.filter((g) => g[1] > 50 && g[0] + g[1] > t0 && g[0] < end).map((g) => [rel(g[0]), g[1]]);
  const overlay = data.overlay.map(([a, b]) => [rel(a), b ? rel(b) : null]);
  // The new zone is on the screen: the hero has been in a frame, no long frame that began by then still runs, and the
  // overlay is gone.
  const hero = marks.hero ?? 0;
  const shownMs = Math.max(
    hero,
    ...gaps.filter((g) => g[0] <= hero + 500).map((g) => g[0] + g[1]),
    ...overlay.map((o) => o[1] ?? Infinity),
  );
  return {
    marks,
    shownMs,
    gaps,
    worstMs: Math.max(0, ...gaps.map((g) => g[1])),
    over200: gaps.filter((g) => g[1] > 200).length,
    stalledMs: sum(gaps.map((g) => g[1])),
    overlay,
    workers: data.workers.map((w) => [rel(w[0]), w[1] ? w[1] - w[0] : null]),
    gl: Object.fromEntries(Object.entries(data.gl).map(([k, v]) => [k, { n: v.n, ms: Math.round(v.ms) }])),
    loafs: data.loafs.filter((l) => l.start + l.ms > t0 && l.start < end).map((l) => ({ ...l, start: rel(l.start) })),
    firstDraws: data.firstDraws.filter((f) => f[0] >= t0 && f[0] < end).map((f) => [rel(f[0]), f[1], f[2]]),
  };
}

/** The frames of play since `from` (page time): what a dwell in a zone saw. */
const played = (p, from) =>
  p.page.evaluate((from) => {
    const gaps = /** @type {any} */ (window).__zc.gaps.filter((g) => g[0] >= from);
    const draws = globalThis.__debug.hitches?.().firstDraws ?? [];
    return {
      seconds: Math.round((performance.now() - from) / 1000),
      over34: gaps.length,
      over50: gaps.filter((g) => g[1] > 50).length,
      worst: Math.max(0, ...gaps.map((g) => g[1])),
      firstDraws: draws.filter((f) => f[0] >= from).map((f) => f[1]),
    };
  }, from);

/**
 * Records the screen while a change runs; `stop` saves the picture that was up through the longest hold in `forMs` (the
 * last one presented before the longest wait for the next) and returns that wait.
 */
async function screencast(p) {
  const cdp = await p.page.context().newCDPSession(p.page);
  const frames = [];
  cdp.on('Page.screencastFrame', (f) => {
    frames.push([f.metadata.timestamp * 1000, f.data]);
    void cdp.send('Page.screencastFrameAck', { sessionId: f.sessionId }).catch(() => {});
  });
  await cdp.send('Page.startScreencast', { format: 'jpeg', quality: 55, maxWidth: 800, maxHeight: 450 });
  return {
    async stop(dir, name, forMs) {
      await cdp.send('Page.stopScreencast');
      await cdp.detach().catch(() => {});
      let best = 0;
      let at = -1;
      for (let i = 0; i + 1 < frames.length && frames[i][0] < frames[0][0] + forMs; i++) {
        const hold = frames[i + 1][0] - frames[i][0];
        if (hold > best) [best, at] = [hold, i];
      }
      if (at >= 0) writeFileSync(join(dir, `held-${name}.jpg`), Buffer.from(frames[at][1], 'base64'));
      return Math.round(best);
    },
  };
}

const line = (r) =>
  `on screen after ${r.shownMs} ms; ms from the start: ${Object.entries(r.marks)
    .filter(([k]) => k !== 'start')
    .map(([k, v]) => `${k} ${v}`)
    .join(', ')}; frames over 50 ms: ${r.gaps.length} (${r.gaps.map((g) => g[1]).join(', ')}); first draws: ${
    r.firstDraws.map((d) => d[1]).join(', ') || 'none'
  }; overlay: ${r.overlay.map(([a, b]) => `${a} to ${b ?? '(still up)'}`).join(', ') || 'none'}`;

export default {
  title: 'Zone changes, cold and later: how long each takes, and what holds the frames.',
  web: 'build',
  async run(c) {
    const label = process.env.ZC_LABEL ?? '';
    const route = (process.env.ZC_ROUTE ?? '0:-1,1:-1,0:0,0:-1,2:-1,dungeon').split(',');
    const profiled = process.env.ZC_PROFILE === '1';
    const traced = process.env.ZC_TRACE === '1';
    const cast = process.env.ZC_CAST === '1';
    const dwellMs = Number(process.env.ZC_DWELL ?? 30) * 1000;
    const results = { label, renderer: '', release: process.env.E2E_RELEASE === '1', entry: null, changes: [] };
    let p;

    /** Runs `fn` under the profiler and the trace when asked for, and measures the change it makes. */
    const recorded = async (name, fn) => {
      const since = await reset(p);
      const prof = profiled ? await startProfile(p.page, 500) : null;
      const trace = traced ? await startTrace(c.browser, p.page) : null;
      const screen = cast ? await screencast(p) : null;
      await fn();
      const row = await measure(p, since);
      if (screen) row.heldMs = await screen.stop(c.report.dir, name, 20_000);
      c.assert(
        (await p.page.locator('[data-testid=zone-loading]').count()) === 0,
        'the entering overlay is gone with the zone on the screen',
      );
      if (prof) row.profile = await prof.stop(c.report.dir, name);
      if (trace) row.trace = await trace.stop(c.report.dir, name);
      return row;
    };

    await c.step('A new hero enters ow:0:0 from the hero list, in a new browser profile', async ({ shot }) => {
      const account = await new Account(c.stack.apiBase, `e2e-${c.suffix}-zc@example.test`, 'en').signIn(c.debug);
      const character = await account.createCharacter({ name: `Zed${c.suffix}`, cls: 'warden' });
      const noPreload = process.env.ZC_NO_PRELOAD === '1';
      p = new Player({
        browser: c.browser,
        stack: c.stack,
        account,
        character,
        report: c.report,
        name: 'Zed',
        locale: 'en',
        screen: { width: 1600, height: 900 },
        init: [probeInit, ...(noPreload ? [() => localStorage.setItem('debug.noPreload', '1')] : [])],
      });
      await p.open();
      c.players.push(p);
      await p.page.goto(c.stack.pageUrl(), { waitUntil: 'domcontentloaded' });
      await p.page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: 120_000 });
      const hero = p.page.locator('.hero-play', { hasText: character.name }).first();
      await hero.waitFor({ timeout: 120_000 });
      // A player reads the hero list a while; the title warms its programs meanwhile.
      await sleep(8000);
      results.entry = await recorded('0-entry', async () => {
        await hero.click();
        await p.page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
          timeout: 120_000,
        });
        await sleep(5000);
      });
      await shot(p, '0-entry');
      results.renderer = await p.page.evaluate(() => {
        const gl = /** @type {HTMLCanvasElement} */ (document.querySelector('canvas'))?.getContext('webgl2');
        const info = gl?.getExtension('WEBGL_debug_renderer_info');
        return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '';
      });
      return `${line(results.entry)}; ${results.renderer}`;
    });

    await c.step('Level 30, geared, god mode', async () => {
      await p.skipCutscene(8000);
      await c.applyPreset(p, 'lvl30-geared');
      await c.debug.op(p.id, 'god', { on: true });
      // What follows the entry (the title's and the zone's own warm-ups) settles before the first change.
      const from = await p.page.evaluate(() => performance.now());
      await sleep(dwellMs);
      results.entry.play = await played(p, from);
    });

    const seen = new Set(['ow:0:0']);
    for (const [i, step] of route.entries()) {
      const dungeon = step === 'dungeon';
      const key = dungeon ? 'dungeon' : `ow:${step}`;
      const cold = !seen.has(key);
      seen.add(key);
      await c.step(`change ${i + 1}: to ${key} (${cold ? 'first time' : 'seen before'})`, async ({ shot }) => {
        const name = `${i + 1}-${key.replaceAll(':', '_')}`;
        const row = await recorded(name, async () => {
          if (dungeon) {
            await c.debug.op(p.id, 'dungeon', {});
            await p.waitFor(`s.zone.key.startsWith('dg:') && s.probe && s.probe.tick > 0`, 240_000);
          } else {
            const [zx, zz] = step.split(':').map(Number);
            await c.debug.op(p.id, 'zone', { zx, zz, x: 0, z: 0 });
            await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 120_000);
          }
          await sleep(5000);
        });
        await shot(p, name);
        const from = await p.page.evaluate(() => performance.now());
        await sleep(dwellMs);
        row.play = await played(p, from);
        results.changes.push({ key, cold, ...row });
        const { seconds, over34, over50, worst } = row.play;
        return `${line(row)}; then ${seconds} s in the zone: ${over34} frames over 34 ms, ${over50} over 50 ms, worst ${worst} ms`;
      });
    }

    writeFileSync(join(c.report.dir, 'zone-change.json'), `${JSON.stringify(results, null, 2)}\n`);
    const rows = [{ key: 'ow:0:0 (hero list)', cold: true, ...results.entry }, ...results.changes];
    const cell = (v) => v ?? '–';
    c.report.note(
      [
        `${label ? `**${label}.** ` : ''}${results.renderer}; ${results.release ? 'optimized' : 'debug'} servers. Times are ms from the change's start.`,
        '',
        '| Change to | First time | On screen | Ticket | Figures warmed | Engine up | Hero in a frame | Overlay (from, to) | Frames over 50 / 200 ms | Worst frame | Time in frames over 50 ms | Then in the zone: s, frames over 34 / 50 ms (worst) |',
        '| --- | --- | --: | --: | --: | --: | --: | --- | --: | --: | --: | --- |',
        ...rows.map((r) => {
          const m = r.marks;
          const over = r.overlay.map((o) => o.join(', ')).join('; ') || '–';
          const play = r.play ? `${r.play.seconds}, ${r.play.over34} / ${r.play.over50} (${r.play.worst})` : '–';
          return `| ${r.key} | ${r.cold ? 'yes' : 'no'} | ${r.shownMs} | ${cell(m.ticket)} | ${cell(m.warmed)} | ${cell(m.engine)} | ${cell(m.hero)} | ${over} | ${r.gaps.length} / ${r.over200} | ${r.worstMs} | ${r.stalledMs} | ${play} |`;
        }),
      ].join('\n'),
    );
  },
};
