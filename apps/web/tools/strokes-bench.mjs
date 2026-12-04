// `pnpm strokes:bench [options]`: the pencil strokes against the ones before them, the same figures, models, camera and size,
// drawn by two views of one page in turn (src/dev/strokes-bench.ts), in a headed Chrome on the machine's GPU. For each scene the
// ms of the one pass that draws the strokes (the figures, or the final pass for the world), back to back to the end of a
// readPixels, and of whole frames as in play. Needs `pnpm install` and `pnpm generate`.
//   --graphics=low,high   --rounds=12 (each A B B A, then B A A B)   --ms=120 (a sample)   --size=1600x900   --dpr=1
//   --scenes=townsfolk,geared,monsters,marched,boss,boss-marched,world-town,world-field,world-forest
//   --marched=1           no figure is a mesh, as on iPhones and iPads      --phone=1   844 x 390 at 3, that setting's scale
//   --cold=<runs>         programs made, and ms from the view's making to its first frame and to two crowds drawn, a fresh
//                         profile and salted shaders each
//   --sheets=<dir>        pictures instead (strokes-sheets.mjs), PNG, at --graphics (default high); --only=town,boss
//   --variants=1          every variant of strokes-variants.ts: ms of the figures' pass; with --sheets=<dir>, pictures
//   --json=<file>   --browser=chrome|msedge   --angle=<backend>
/* global document, window, WebGL2RenderingContext -- the callbacks handed to the page run in it */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium } from '@playwright/test';
import { createServer } from 'vite';

import { composeSheet } from './compose-sheet.mjs';
import { SHEETS } from './strokes-sheets.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const [width, height] = (args.size ?? '1600x900').split('x').map(Number);
const rounds = Number(args.rounds ?? 12);
const sorted = (v) => [...v].sort((a, b) => a - b);
const at = (v, q) => sorted(v)[Math.min(v.length - 1, Math.floor(q * v.length))];
const ms = (v) => v.toFixed(v < 1 ? 3 : 2);
const pct = (v) => `${v >= 1 ? '+' : ''}${((v - 1) * 100).toFixed(1)} %`;

process.env.VITE_DEBUG_TOOLS = '1';
const server = await createServer({
  root,
  logLevel: 'error',
  server: { port: 0, hmr: false, watch: null },
  optimizeDeps: { entries: ['strokes-bench.html'] },
});
await server.listen();
const flags = ['--disable-background-timer-throttling', '--disable-renderer-backgrounding'];
if (args.angle) flags.push(`--use-angle=${args.angle}`);

async function open(query, salt) {
  const profile = mkdtempSync(join(tmpdir(), 'strokes-bench-'));
  const context = await chromium.launchPersistentContext(profile, {
    channel: args.browser ?? 'chrome',
    headless: false,
    args: flags,
    viewport: args.phone ? { width: 844, height: 390 } : { width, height },
    deviceScaleFactor: args.phone ? 3 : Number(args.dpr ?? 1),
  });
  const page = context.pages()[0] ?? (await context.newPage());
  page.on('pageerror', (e) => console.error('page:', e.message));
  page.on('console', (m) => m.type() === 'error' && console.error('console:', m.text().slice(0, 2000)));
  if (salt)
    await page.addInitScript((n) => {
      const set = WebGL2RenderingContext.prototype.shaderSource;
      WebGL2RenderingContext.prototype.shaderSource = function (sh, text) {
        set.call(this, sh, text.replace('#define PI 3.14159265', `#define PI ${(3.14 + n / 1e4).toFixed(4)}`));
      };
    }, salt);
  await page.goto(`${server.resolvedUrls.local[0]}strokes-bench.html?${new URLSearchParams(query)}`);
  await page.waitForFunction(() => document.title === 'ready' || document.title === 'failed', null, {
    timeout: 600_000,
    polling: 250,
  });
  const close = async () => {
    await context.close();
    rmSync(profile, { recursive: true, force: true });
  };
  const error = await page.evaluate(() => window.__strokesError);
  if (error) {
    await close();
    throw new Error(error);
  }
  return { page, close };
}

async function sheets(dir) {
  mkdirSync(dir, { recursive: true });
  const only = args.only?.split(',');
  if (args.variants) return variantSheets(dir);
  for (const marched of [false, true]) {
    const list = Object.entries(SHEETS).filter(([k, s]) => !!s.marched === marched && (!only || only.includes(k)));
    if (!list.length) continue;
    const { page, close } = await open({ graphics: args.graphics ?? 'high', ...(marched ? { marched: '1' } : {}) });
    for (const [name, sheet] of list) {
      const cells = [];
      for (const c of sheet.cells) {
        const urls = await page.evaluate(([s, n, o]) => window.__strokes.shot(s, n, o), [c.style, c.scene, c.o]);
        for (const url of urls) cells.push({ label: c.label, url });
      }
      const url = await page.evaluate(composeSheet, { ...sheet, cells });
      writeFileSync(join(dir, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
      console.log(`${name}.png`);
    }
    await close();
  }
}

/** Every variant: the crowds at play distance, and one figure near. */
async function variantSheets(dir) {
  const { page, close } = await open({ graphics: 'low', variants: '1' });
  const names = await page.evaluate(() => window.__strokes.names);
  const near = { count: 1, distance: 6, pitch: 0.45, w: 460, h: 460, aim: 0.8 };
  for (const [name, scene, o, columns] of [
    ['variants-town', 'townsfolk', { w: 860, h: 480 }, 2],
    ['variants-field', 'monsters', { w: 860, h: 480 }, 2],
    ['variants-near', 'one', near, 4],
    ['variants-play', 'one', { ...near, distance: 15.5, pitch: 0.8, w: 230, h: 230, dpr: 2 }, 4],
  ]) {
    const cells = [];
    for (const k of names)
      for (const url of await page.evaluate(([s, n, q]) => window.__strokes.shot(s, n, q), [k, scene, o]))
        cells.push({ label: k, url });
    const url = await page.evaluate(composeSheet, { title: name, columns, cells });
    writeFileSync(join(dir, `${name}.png`), Buffer.from(url.split(',')[1], 'base64'));
    console.log(`${name}.png`);
  }
  await close();
}

async function variantTimes() {
  const { page, close } = await open({ graphics: 'low', variants: '1' });
  const info = await page.evaluate(() => window.__strokes.info());
  console.log(
    `\n${info.gpu}, ${info.figures.join('x')}; ms of the figures' pass, median of ${rounds} (against the old)`,
  );
  for (const name of (args.scenes ?? 'townsfolk,monsters,boss').split(',')) {
    const r = await page.evaluate(
      ([n, k, t]) => window.__strokes.variants(n, k, t),
      [name, rounds, Number(args.ms ?? 80)],
    );
    const base = Object.values(r)[0];
    console.log(`\n${name}`);
    for (const [k, v] of Object.entries(r))
      console.log(
        `${k.padEnd(32)} ${ms(at(v, 0.5)).padStart(6)}  ${pct(
          at(
            v.map((x, i) => x / base[i]),
            0.5,
          ),
        ).padStart(8)}   ${ms(Math.min(...v))} to ${ms(Math.max(...v))}`,
      );
  }
  await close();
}

const results = [];
try {
  if (args.sheets) await sheets(resolve(root, '../..', args.sheets));
  else if (args.variants) await variantTimes();
  else await bench();
  if (args.json) writeFileSync(args.json, JSON.stringify(results, null, 1));
} finally {
  await server.close();
}

async function bench() {
  const more = { ...(args.marched ? { marched: '1' } : {}), ...(args.phone ? { phone: '1' } : {}) };
  for (const graphics of (args.graphics ?? 'low,high').split(',')) {
    if (args.cold) {
      const runs = { old: [], new: [] };
      for (let i = 0; i < Number(args.cold); i++)
        for (const style of i % 2 ? ['new', 'old'] : ['old', 'new']) {
          const { page, close } = await open({ graphics, cold: style, ...more }, 1 + Math.floor(Math.random() * 8000));
          runs[style].push(await page.evaluate(() => window.__strokes));
          await close();
        }
      for (const [style, list] of Object.entries(runs)) {
        const of = (k) => list.map((r) => r[k]).join(', ');
        console.log(
          `${graphics} ${style}: programs ${of('programs')} (linked ${of('linked')}); first frame ${of('firstFrameMs')} ms; two crowds drawn ${of('zoneMs')} ms`,
        );
      }
      results.push({ graphics, cold: runs });
      continue;
    }
    const { page, close } = await open({ graphics, ...more });
    const info = await page.evaluate(() => window.__strokes.info());
    console.log(
      `\n${info.gpu}\nGraphics ${graphics}${args.marched ? ', every figure raymarched' : ''}: canvas ${info.canvas.join('x')}, figures ${info.figures.join('x')}, world ${info.world.join('x')}; ${rounds} rounds, ms, median (lowest to highest)\n`,
    );
    console.log(
      "| scene | what | old | new | new against old, the rounds' median | quarters | lowest to highest |\n| --- | --- | --: | --: | --: | --: | --: |",
    );
    const all = args.scenes?.split(',') ?? (await page.evaluate(() => window.__strokes.scenes));
    for (const name of all) {
      const r = await page.evaluate(
        ([n, k, t]) => window.__strokes.time(n, k, t),
        [name, rounds, Number(args.ms ?? 120)],
      );
      for (const what of ['pass', 'frame']) {
        const { old, new: now } = r[what];
        // A round is two samples a side; the same side's two against each other are the noise.
        const ratio = [];
        const self = [];
        for (let i = 0; i < old.length; i += 2) {
          ratio.push((now[i] + now[i + 1]) / (old[i] + old[i + 1]));
          self.push(Math.abs(old[i] / old[i + 1] - 1), Math.abs(now[i] / now[i + 1] - 1));
        }
        const cell = (v) => `${ms(at(v, 0.5))} (${ms(Math.min(...v))} to ${ms(Math.max(...v))})`;
        console.log(
          `| ${name} | ${what === 'pass' ? (name.startsWith('world') ? 'final pass' : 'figures') : 'whole frame'} | ${cell(old)} | ${cell(now)} | **${pct(at(ratio, 0.5))}** | ${pct(at(ratio, 0.25))} to ${pct(at(ratio, 0.75))} | ${pct(Math.min(...ratio))} to ${pct(Math.max(...ratio))} |`,
        );
        r[what].ratio = ratio;
        r[what].noise = at(self, 0.5);
      }
      results.push({ ...info, ...r });
    }
    await close();
  }
}
