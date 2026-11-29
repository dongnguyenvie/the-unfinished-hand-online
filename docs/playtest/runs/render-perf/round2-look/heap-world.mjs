// Renderer allocations per frame in `?world` (docs/performance.md, render perf round 2): a sampling heap profile
// (256 B, minor and major GC kept) over `ms` of frames after `warmMs`, grouped by the deepest renderer frame.
// Run a web dev server first (`pnpm --filter web dev`), then:
//   node docs/playtest/runs/render-perf/round2-look/heap-world.mjs 'http://localhost:5173/?world' out.json [warmMs] [ms]
import { launchBrowser } from '../../../../../scripts/e2e/lib/browser.mjs';
import { writeFileSync } from 'node:fs';
const [url, out, warm = 20000, ms = 15000] = process.argv.slice(2);
const b = await launchBrowser();
const ctx = await b.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
const page = await ctx.newPage();
await page.goto(url);
await page.waitForTimeout(Number(warm));
const c = await ctx.newCDPSession(page);
await c.send('HeapProfiler.enable');
await page.evaluate(() => { globalThis.__fr = 0; const f = () => { globalThis.__fr++; globalThis.requestAnimationFrame(f); }; globalThis.requestAnimationFrame(f); });
await c.send('HeapProfiler.startSampling', { samplingInterval: 256, includeObjectsCollectedByMajorGC: true, includeObjectsCollectedByMinorGC: true });
const f0 = await page.evaluate(() => globalThis.__fr);
await page.waitForTimeout(Number(ms));
const { profile } = await c.send('HeapProfiler.stopSampling');
const f1 = await page.evaluate(() => globalThis.__fr);
const frames = f1 - f0;
const R = /vendor\/gfx|pencil-view|pencil-fx|pencil-env|sprite-cache|gear\//;
let total = 0, rend = 0; const by = new Map();
const walk = (n, inR, top) => {
  const u = n.callFrame.url || '';
  const here = R.test(u); const r = inR || here;
  const t = here ? `${u.split('/').pop().split('?')[0]}:${n.callFrame.functionName}` : top;
  total += n.selfSize; if (r) { rend += n.selfSize; by.set(t, (by.get(t) ?? 0) + n.selfSize); }
  for (const ch of n.children) walk(ch, r, t);
};
walk(profile.head, false, '');
const rows = [...by].sort((a, b) => b[1] - a[1]).slice(0, 15).map(([k, v]) => [k, Math.round(v / frames)]);
const res = { url, frames, totalPerFrame: Math.round(total / frames), rendererPerFrame: Math.round(rend / frames), rows };
writeFileSync(out, JSON.stringify(res, null, 1)); console.log(JSON.stringify(res, null, 1));
await b.close();
