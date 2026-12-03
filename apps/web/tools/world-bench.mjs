// `node apps/web/tools/world-bench.mjs [options]`: the world drawn raymarched and as meshes (issue 338, P4) at fixed
// places (src/dev/world-bench.ts SCENES), in one headed Chrome on the machine's GPU. Needs `pnpm generate`.
//   --shots=1                 old and new pictures (PNG) in --out (default .local/world/shots)
//   --time=<rounds>           ms a whole frame and the CPU ms inside render(), the paths in turn, `rounds` each
//   --modes=stand,run         for --time: stand (held frames, as in play), whole (none held), run (5.4 m/s)
//   --scenes=town,forest      (default: all for pictures; town,forest,dungeon for times)
//   --graphics=high,low       --hours=12,23 and --clock=10 (pictures: the scene's clock, s)    --size=1600x900
//   --dpr=3                   the screen's pixel ratio (default 1); the pictures are then what the screen shows: a canvas of the
//                             Graphics setting's ratio scaled up. --size=844x390 --dpr=3 --graphics=low is a phone
//   --strip=<n>               a run: the middle of the picture at n moments 4 frames apart, in --out, and how much a pixel
//                             changes from frame to frame (strokes that swim or shimmer raise it)
//   --seams=1                 rows of the picture that a held frame of the mesh world leaves wrong (must be 0)
//   --cold=<runs>             a cold start of each path in turn, a fresh browser profile each: ms until the programs are
//                             linked and for the first frame. Every shader's PI gets a salt, so nothing below Chrome has it
//   --browser=webkit          Playwright's WebKit, headless (default: the installed Chrome, headed)
//   --json=<file>             the times as JSON
/* global document, window, WebGL2RenderingContext -- the callbacks handed to the page run in it */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium, webkit } from '@playwright/test';
import { createServer } from 'vite';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const list = (v, d) => (v ?? d).split(',').filter(Boolean);
const [width, height] = (args.size ?? '1600x900').split('x').map(Number);
const out = resolve(repo, args.out ?? '.local/world/shots');
const median = (v) => [...v].sort((a, b) => a - b)[v.length >> 1];

/** A browser on a profile folder. WebKit headless: macOS halves a headed window's frame rate after a while. */
const launch = (dir, options) =>
  args.browser === 'webkit'
    ? webkit.launchPersistentContext(dir, options)
    : chromium.launchPersistentContext(dir, {
        channel: 'chrome',
        headless: false,
        args: ['--disable-background-timer-throttling'],
        ...options,
      });

process.env.VITE_DEBUG_TOOLS = '1';
const server = await createServer({
  root,
  logLevel: 'error',
  server: { port: 0, hmr: false },
  optimizeDeps: { entries: ['world-bench.html'] },
});
await server.listen();
const base = server.resolvedUrls.local[0];
const profile = mkdtempSync(join(tmpdir(), 'world-bench-'));
const context = await launch(profile, { viewport: { width, height }, deviceScaleFactor: Number(args.dpr ?? 1) });
const results = [];
/** One cold start: its own browser and profile. */
const coldStart = async (graphics, path, salt) => {
  const dir = mkdtempSync(join(tmpdir(), 'world-cold-'));
  const c = await launch(dir, { viewport: { width, height } });
  try {
    const page = c.pages()[0] ?? (await c.newPage());
    await page.addInitScript((n) => {
      const proto = WebGL2RenderingContext.prototype;
      const { shaderSource } = proto;
      proto.shaderSource = function (sh, text) {
        shaderSource.call(this, sh, text.replace('#define PI 3.14159265', `#define PI ${(3.14 + n / 1e6).toFixed(6)}`));
      };
    }, salt);
    await page.goto(`${base}world-bench.html?graphics=${graphics}&cold=${path}`);
    await page.waitForFunction(() => /ready|failed/.test(document.title), null, { timeout: 300_000, polling: 250 });
    const err = await page.evaluate(() => window.__worldError);
    if (err) throw new Error(err);
    return await page.evaluate(() => window.__world);
  } finally {
    await c.close();
    rmSync(dir, { recursive: true, force: true });
  }
};
try {
  for (let run = 0; run < Number(args.cold ?? 0); run++)
    for (const graphics of list(args.graphics, 'high,low'))
      for (const path of run % 2 ? ['mesh', 'ray'] : ['ray', 'mesh']) {
        const r = await coldStart(graphics, path, Math.floor(Math.random() * 1500));
        results.push({ graphics, ...r });
        console.log(
          `cold ${graphics} ${path} (${r.state}): linked ${r.ready} ms, first frame ${r.firstFrame} ms, on screen at ` +
            `${r.drawnAt} ms, then ${r.next.join(' ')} ms`,
        );
      }

  for (const graphics of args.cold ? [] : list(args.graphics, 'high,low')) {
    const page = await context.newPage();
    page.on('pageerror', (e) => console.log('page error:', e.message));
    page.on('console', (m) => /error|warning/.test(m.type()) && console.log('console:', m.text()));
    await page.goto(`${base}world-bench.html?graphics=${graphics}`);
    await page.waitForFunction(() => /ready|failed/.test(document.title), null, { timeout: 300_000, polling: 250 });
    const err = await page.evaluate(() => window.__worldError);
    if (err) throw new Error(err);
    const all = await page.evaluate(() => window.__world.scenes);
    if (args.shots) {
      mkdirSync(out, { recursive: true });
      for (const scene of args.scenes ? list(args.scenes) : all)
        for (const hour of list(args.hours, '12,23')) {
          for (const path of ['ray', 'mesh']) {
            let url = await page.evaluate(
              (a) => window.__world.shot(...a),
              [scene, Number(hour), path, Number(args.clock ?? 10)],
            );
            if (args.dpr) url = `,${(await page.screenshot()).toString('base64')}`;
            const name = `${scene}-${hour === '12' ? 'day' : `h${hour}`}-${graphics}-${path === 'ray' ? 'old' : 'new'}`;
            writeFileSync(join(out, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
          }
          console.log(
            `${scene} ${hour} h ${graphics}`,
            JSON.stringify(await page.evaluate(() => window.__world.stats())),
          );
        }
    }
    if (args.strip)
      for (const scene of list(args.scenes, 'town,forest')) {
        mkdirSync(out, { recursive: true });
        for (const path of ['ray', 'mesh']) {
          const r = await page.evaluate((a) => window.__world.strip(...a), [scene, path, Number(args.strip)]);
          const name = `run-${scene}-${graphics}-${path === 'ray' ? 'old' : 'new'}`;
          r.urls.forEach((u, i) =>
            writeFileSync(join(out, `${name}-${i}.png`), Buffer.from(u.split(',')[1], 'base64')),
          );
          console.log(`${scene} run ${graphics} ${path}: a pixel changes by ${r.flicker} of 255 from frame to frame`);
        }
      }
    if (args.seams)
      for (const scene of list(args.scenes, 'town,dungeon'))
        console.log(
          `${scene} ${graphics}: ${await page.evaluate((s) => window.__world.seams(s), scene)} rows with a seam`,
        );
    if (args.time)
      for (const scene of list(args.scenes, 'town,forest,dungeon'))
        for (const mode of list(args.modes, 'stand,run')) {
          const t = await page.evaluate((a) => window.__world.time(...a), [scene, mode, Number(args.time)]);
          const m = Object.fromEntries(
            Object.entries(t).map(([p, v]) => [
              p,
              { frame: median(v.frame), cpu: median(v.cpu), cpu95: median(v.cpu95), held: median(v.held) },
            ]),
          );
          results.push({ scene, mode, graphics, ...t, median: m });
          const gain = ((m.mesh.frame / m.ray.frame - 1) * 100).toFixed(0);
          console.log(
            `${scene} ${mode} ${graphics}: ray ${m.ray.frame} mesh ${m.mesh.frame} ms (${gain} %), ` +
              `CPU ${m.ray.cpu} / ${m.mesh.cpu}, held ${m.ray.held} / ${m.mesh.held}`,
          );
        }
    await page.close();
  }
  if (args.json) writeFileSync(resolve(repo, args.json), JSON.stringify(results, null, 2));
} finally {
  await context.close();
  await server.close();
  rmSync(profile, { recursive: true, force: true });
}
