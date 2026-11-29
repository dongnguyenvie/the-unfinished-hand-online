// A long session, measured for leaks (docs/performance.md "Heat"): a level 30 Tamer with its companion plays for
// `SOAK_MIN` minutes (default 30) in rounds of walking the town, opening and closing every panel, a zone transfer
// out and back, a fight in the spill basin, a network drop the client reconnects from, and every third round back
// to the hero list and into the game again. After each round, with the garbage collected: the JS heap, DOM nodes,
// JS event listeners, audio nodes and AudioContexts, live WebGL objects, the worker's memory and the RSS of each
// Chrome process. Whatever only grows is a leak: the report gives each series' first, last and slope per hour over
// the rounds after the first two (the warm-up: caches, sprite atlases, shaders). Numbers in `soak.json`.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { HostSampler, PROBE, pageMetrics, r1, readProbe, workerMemory } from '../lib/power.mjs';

const SCREEN = { width: 1440, height: 900, dpr: 2 };
const MINUTES = Number(process.env.SOAK_MIN ?? 30);
const PANELS = ['bag', 'character', 'skills', 'journal', 'social', 'map', 'menu', 'settings', 'tier', 'ladder'];

/** Least-squares slope of `ys` over `xs` (per unit of x). */
function slope(xs, ys) {
  const n = xs.length;
  if (n < 2) return 0;
  const mx = xs.reduce((a, b) => a + b, 0) / n;
  const my = ys.reduce((a, b) => a + b, 0) / n;
  let num = 0;
  let den = 0;
  for (let i = 0; i < n; i++) {
    num += (xs[i] - mx) * (ys[i] - my);
    den += (xs[i] - mx) ** 2;
  }
  return den > 0 ? num / den : 0;
}

export default {
  title: `A ${MINUTES} min session (walk, panels, transfers, fights, reconnects, re-entry) checked for leaks.`,
  async run(c) {
    const host = new HostSampler().start();
    const samples = [];
    const t0 = Date.now();
    let p;

    const sample = async (round, what) => {
      const m = await pageMetrics(p.page);
      const pr = await readProbe(p.page);
      const w = await workerMemory(p.page);
      const h = host.summary(Date.now() - 6000, Date.now());
      const live = pr ? Object.values(pr.live).reduce((a, b) => a + b, 0) : NaN;
      const s = {
        round,
        what,
        min: (Date.now() - t0) / 60_000,
        heapMB: m.heapMB,
        nodes: m.nodes,
        listeners: m.listeners,
        audioNodes: m.audioNodes,
        documents: m.documents,
        workers: m.workers,
        gl: live,
        glBy: pr?.live ?? null,
        audioContexts: pr?.audio.length ?? NaN,
        workerMB: w?.workerMB ?? NaN,
        uaTotalMB: w?.totalMB ?? NaN,
        rendererRssMB: h.rssBy.renderer,
        gpuRssMB: h.rssBy.gpu,
        gpuMemMB: h.gpuMemMB,
      };
      samples.push(s);
      return s;
    };

    const fmt = (s) =>
      `heap ${r1(s.heapMB)} MB, ${s.nodes} nodes, ${s.listeners} listeners, ${s.audioNodes} audio nodes ` +
      `(${s.audioContexts} contexts), ${s.gl} GL objects, worker ${r1(s.workerMB)} MB, renderer RSS ` +
      `${r1(s.rendererRssMB)} MB, GPU process ${r1(s.gpuRssMB)} MB`;

    await c.step('A level 30 Tamer in the hearthmere market', async () => {
      p = await c.newPlayer({ name: 'Soak', cls: 'tamer', preset: 'lvl30-geared', screen: SCREEN, init: [PROBE] });
      await c.debug.op(p.id, 'zone', { zx: 0, zz: 0, x: 0, z: 0 });
      await p.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(p.id, 'teleportArea', { area: 'hearthmere_market' });
      await c.sleep(5000);
      return fmt(await sample(0, 'start'));
    });

    const inTown = async () => {
      await c.debug.op(p.id, 'zone', { zx: 0, zz: 0, x: 0, z: 0 });
      await p.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(p.id, 'teleportArea', { area: 'hearthmere_market' });
      await c.sleep(1500);
    };

    const walk = async () => {
      const me = await p.probe();
      for (let k = 0; k < 6; k++) {
        await p.moveTo(me.x + (k % 2 ? 8 : -8), me.z + (k % 4 < 2 ? 6 : -6));
        await c.sleep(1200);
      }
    };

    const panels = async () => {
      for (const name of PANELS) {
        await p.dbg((d, n) => d.openPanel(n), name);
        await c.sleep(700);
        await p.dbg((d) => d.openPanel(false));
        await c.sleep(200);
      }
    };

    const fight = async () => {
      await c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 });
      await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(p.id, 'god', { on: true });
      await c.debug.op(p.id, 'teleportArea', { area: 'spill_basin' });
      await c.sleep(1500);
      await c.debug.op(p.id, 'spawn', { monster: 'inkblot', rank: 1, level: 30, count: 4 });
      await c.debug.op(p.id, 'spawn', { monster: 'wisp', rank: 0, level: 30, count: 4 });
      const end = Date.now() + 15_000;
      while (Date.now() < end) {
        await c.debug.op(p.id, 'clearCooldowns', {});
        await p.target('nearest');
        for (let i = 0; i < 4; i++) await p.cast(i);
        await c.sleep(300);
      }
    };

    const reconnect = async () => {
      const before = await p.dbg((d) => d.probe().reconnects ?? 0).catch(() => 0);
      await p.dbg((d) => d.net('drop', 0));
      await c.sleep(1000);
      await p.waitFor('s.probe && s.probe.netState === 3', 30_000).catch(() => {});
      await c.sleep(2000);
      return before;
    };

    const reenter = async () => {
      await p.page.keyboard.press('Escape');
      await p.page
        .locator('.btn', { hasText: /switch hero/i })
        .first()
        .click({ timeout: 10_000 });
      await p.page.locator('.hero-play', { hasText: p.character.name }).first().click({ timeout: 30_000 });
      await p.page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
        timeout: 60_000,
      });
      await p.skipCutscene(8000);
    };

    let round = 0;
    const deadline = t0 + MINUTES * 60_000;
    const notes = [];
    while (Date.now() < deadline) {
      round++;
      const r = round;
      await c.step(`Round ${r}`, async () => {
        const done = [];
        const tryDo = async (name, fn) => {
          try {
            await fn();
            done.push(name);
          } catch (e) {
            notes.push(`round ${r} ${name}: ${String(e.message ?? e).split('\n')[0]}`);
          }
        };
        await tryDo('town', inTown);
        await tryDo('walk', walk);
        await tryDo('panels', panels);
        await tryDo('fight', fight);
        await tryDo('reconnect', reconnect);
        if (r % 3 === 0) await tryDo('re-entry', reenter);
        await tryDo('town', inTown);
        await c.sleep(3000);
        const s = await sample(r, done.join(' '));
        return `${r1(s.min)} min, ${done.join(', ')}: ${fmt(s)}`;
      });
    }
    host.stop();

    const keys = [
      ['heapMB', 'JS heap (MB)'],
      ['nodes', 'DOM nodes'],
      ['listeners', 'JS event listeners'],
      ['audioNodes', 'audio nodes'],
      ['audioContexts', 'AudioContexts'],
      ['gl', 'live WebGL objects'],
      ['workerMB', 'worker memory (MB)'],
      ['rendererRssMB', 'renderer process RSS (MB)'],
      ['gpuRssMB', 'GPU process RSS (MB)'],
    ];
    const settled = samples.filter((s) => s.round >= 2);
    const series = {};
    const lines = [];
    for (const [k, label] of keys) {
      const xs = settled.map((s) => s.min / 60);
      const ys = settled.map((s) => s[k]);
      const ok = ys.every(Number.isFinite);
      const first = samples[0]?.[k];
      const last = samples.at(-1)?.[k];
      const per = ok ? slope(xs, ys) : NaN;
      const max = Math.max(...samples.map((s) => s[k]).filter(Number.isFinite));
      series[k] = { first, warm: settled[0]?.[k], last, max, perHour: per };
      lines.push(
        `${label}: ${r1(first)} at the start, ${r1(settled[0]?.[k])} after warm-up, ${r1(last)} at the end ` +
          `(max ${r1(max)}), ${r1(per)} an hour after warm-up`,
      );
    }
    writeFileSync(
      join(c.report.dir, 'soak.json'),
      `${JSON.stringify({ minutes: MINUTES, rounds: round, series, samples, notes }, null, 2)}\n`,
    );
    c.report.note(lines.join('\n'));
    if (notes.length) c.report.note(`Round actions that failed: ${notes.slice(0, 20).join(' | ')}`);
  },
};
