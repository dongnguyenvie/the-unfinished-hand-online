// `node apps/web/tools/creature-bench.mjs [options]`: the creature crowd bench (issue 338, P3 drawing). Serves
// creature-bench.html with VITE_DEBUG_TOOLS=1 and opens it in a headed Chrome with a fresh profile on the machine's GPU.
//   --phase=ab (default)   a mixed crowd of --n=1,10,40 creatures raymarched (sprite cache on and off) against meshes, in turn
//                          in one page: ms a whole frame (120 frames back to back, GPU busy) and the entity pass's GPU ms
//                          (60 frames with fence timers), --rounds=8 each
//   --phase=link --path=ray|mesh   that path's programs for the whole mix: from the first request to every one linked,
//                          and the first frame that draws them (cold on the first run of a changed source, warm after)
//   --salt=<n>      (with --phase=link) PI in every shader source becomes 3.14 + n / 10000: a new n is a cold run, the same again warm
//   --lod=0|1       the meshes' level 0 (1.5 mm) or level 1 (6 mm) always (default: by size, under 300 px across level 1)
//   --phase=cost    raymarched against meshes through the production switch (sprite cache on, as in play): a crowd of
//                   --n=1,10,40 figures (every fourth a hero) --motion=run,stand, --rounds each: ms a whole frame, the
//                   entity pass's GPU ms and the JS of a frame (render, CPU ms)
//                   --budget: a creature whose level 0 is over its budget (a boss 6,000 triangles, others 3,000) is
//                   drawn at level 1, the stand-in for a lighter model
//                   --only=colossus --scale=2.8: that creature alone, without heroes, at its size in the game
//   --phase=cold --path=ray|mesh   that path's cold start for the mix and the hero (with --salt): to linked, the first
//                   draws, the longest frame while it loads (the mesh path is the switch's, files to first draw)
//   --phase=meshonly   the figure drawn only as meshes (src/dev/mesh-only.ts): its states and screenshots (--shots=<dir>)
//   --phase=look    the hero, a hog, a blotmastiff and a boss raymarched and as meshes: at play distance over 8 frames of a
//                   run and close up (--shots=<dir>)
//   --phone         an 844 x 390 page at a pixel ratio of 3, the internal scale pinned at 0.55
//   --graphics=high|medium|low   --json=<file>   --angle=<backend>   --browser=chrome|msedge
/* global document, window -- the callbacks handed to the page run in it */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium } from '@playwright/test';
import { createServer } from 'vite';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
process.env.VITE_DEBUG_TOOLS = '1';
const query = new URLSearchParams({ phase: args.phase ?? 'ab', graphics: args.graphics ?? 'high' });
for (const k of ['path', 'n', 'rounds', 'salt', 'lod', 'motion', 'all', 'only', 'scale'])
  if (args[k]) query.set(k, args[k]);
if ('phone' in args) query.set('phone', '1');
if ('budget' in args) query.set('budget', '1');

const server = await createServer({
  root,
  logLevel: 'error',
  server: { port: 0 },
  optimizeDeps: { entries: ['creature-bench.html'] },
});
await server.listen();
const base = server.resolvedUrls.local[0];
const profile = mkdtempSync(join(tmpdir(), 'creature-bench-'));
const flags = ['--enable-privileged-webgl-extensions', '--disable-background-timer-throttling'];
if (args.angle) flags.push(`--use-angle=${args.angle}`);
const context = await chromium.launchPersistentContext(profile, {
  channel: args.browser ?? 'chrome',
  headless: false,
  args: flags,
  viewport: 'phone' in args ? { width: 844, height: 390 } : { width: 1600, height: 900 },
  deviceScaleFactor: 'phone' in args ? 3 : 1,
});
try {
  const page = context.pages()[0] ?? (await context.newPage());
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(`${base}creature-bench.html?${query}`);
  await page.waitForFunction(() => document.title === 'done', null, { timeout: 900_000, polling: 500 });
  const result = await page.evaluate(() => window.__bench);
  result.browser = `${args.browser ?? 'chrome'} ${context.browser()?.version() ?? ''}`;
  if (errors.length) result.pageErrors = errors;
  if (result.error) console.log('error:', result.error);
  if (result.shots) {
    if (args.shots) {
      mkdirSync(args.shots, { recursive: true });
      for (const [name, url] of Object.entries(result.shots))
        writeFileSync(join(args.shots, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
    }
    result.shots = Object.keys(result.shots);
  }
  console.log(JSON.stringify(result.summary ?? result, null, args.json ? 0 : 1));
  if (args.json) writeFileSync(args.json, JSON.stringify(result, null, 2));
} finally {
  await context.close();
  await server.close();
  rmSync(profile, { recursive: true, force: true });
}
