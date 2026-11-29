// `node apps/web/tools/gear-bench.mjs [options]`: the worn-gear GPU bench (docs/performance.md) in headless Chrome.
// Needs `pnpm generate`. Variants run interleaved, `--runs` times each, every run in a fresh browser with no shader
// disk cache; the table prints the median of each variant's run medians, and each change from "before" also run by
// run (the median of run i's ratio to the same run's "before"), which a GPU clock change between runs distorts less.
//   --before=<ref>   the commit whose pencil renderer is "before" (default 14c3365, the last one without gear)
//   --merged=<ref>   also measure the renderer of this commit (default 4e9b24c, gear raymarched); empty: skip
//   --players=40,80  how many players are in view     --runs=5    --frames=240    --dpr=1
//   --trace=<dir>    also record one Chrome performance trace per variant there (a run of its own)
/* global document, window -- the callbacks handed to the page run in it */
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium } from '@playwright/test';
import { createServer } from 'vite';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const before = args.before ?? '14c3365';
const merged = args.merged ?? '4e9b24c';
const counts = (args.players ?? '40,80').split(',').map(Number);
const runs = Number(args.runs ?? 5);
const frames = Math.ceil(Number(args.frames ?? 240) / 12) * 12;
const dpr = Number(args.dpr ?? 1);

// Earlier renderers, straight from git: each imports nothing outside its folder but the content ids.
const bench = join(root, '.bench');
rmSync(bench, { recursive: true, force: true });
const prefix = 'packages/renderer-three/src/pencil/';
function extract(ref, name) {
  const git = (argv) => execFileSync('git', argv, { cwd: repo, maxBuffer: 32e6 });
  for (const file of git(['ls-tree', '-r', '--name-only', ref, '--', prefix]).toString().split('\n').filter(Boolean)) {
    const to = join(bench, name, 'pencil', file.slice(prefix.length));
    mkdirSync(dirname(to), { recursive: true });
    writeFileSync(to, git(['show', `${ref}:${file}`]));
  }
}
extract(before, 'before');
if (merged) extract(merged, 'merged');

const server = await createServer({ root, logLevel: 'error', server: { port: 0 } });
await server.listen();
const base = server.resolvedUrls.local[0];

const VARIANTS = [
  { name: `before (${before})`, query: 'build=before' },
  ...(merged
    ? [
        { name: `${merged}, class kits`, query: 'build=merged' },
        { name: `${merged}, all geared`, query: 'build=merged&gear=1' },
      ]
    : []),
  { name: 'this tree, class kits', query: 'build=after' },
  { name: 'this tree, all geared', query: 'build=after&gear=1' },
];

async function run(variant, players, trace) {
  const browser = await chromium.launch({
    channel: 'chrome',
    args: [
      '--use-angle=metal',
      '--enable-gpu',
      '--ignore-gpu-blocklist',
      '--disable-gpu-shader-disk-cache',
      '--enable-webgl-developer-extensions',
      '--disable-background-timer-throttling',
    ],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 1600, height: 900 }, deviceScaleFactor: dpr });
    const errors = [];
    page.on('pageerror', (e) => errors.push(e.message));
    if (trace) {
      await browser.startTracing(page, {
        path: trace,
        categories: ['blink.user_timing', 'devtools.timeline', 'disabled-by-default-devtools.timeline', 'gpu'],
      });
    }
    await page.goto(`${base}gear-bench.html?${variant.query}&players=${players}&frames=${frames}&dpr=${dpr}`);
    await page.waitForFunction(() => document.title === 'done', null, { timeout: 600_000 });
    const result = await page.evaluate(() => window.__bench);
    if (trace) await browser.stopTracing();
    if (result.error || errors.length) throw new Error(`${variant.name}: ${result.error ?? errors.join('; ')}`);
    return result;
  } finally {
    await browser.close();
  }
}

const median = (list) => {
  const s = list.filter((v) => v != null).sort((a, b) => a - b);
  return s.length ? s[Math.floor(s.length / 2)] : null;
};
const ms = (v) => (v == null ? '–' : v.toFixed(2));

/** The GPU process's busy time per measured frame, from a trace: its `GPUTask` slices between the page's marks. */
function gpuTaskPerFrame(path) {
  const trace = JSON.parse(readFileSync(path, 'utf8'));
  const events = Array.isArray(trace) ? trace : trace.traceEvents;
  const mark = (name) => events.find((e) => e.name === name)?.ts;
  const from = mark('gear-bench-start');
  const to = mark('gear-bench-end');
  if (from === undefined || to === undefined) return null;
  let busy = 0;
  for (const e of events) {
    if (e.name === 'GPUTask' && e.ph === 'X') busy += Math.max(0, Math.min(to, e.ts + e.dur) - Math.max(from, e.ts));
  }
  return busy / 1000 / frames;
}

try {
  if (args.trace) mkdirSync(args.trace, { recursive: true });
  const results = [];
  for (const players of counts) {
    const per = VARIANTS.map(() => []);
    for (let r = 0; r < runs; r++) {
      for (let v = 0; v < VARIANTS.length; v++) {
        const got = await run(VARIANTS[v], players);
        per[v].push(got);
        console.error(`${players} players, run ${r + 1}, ${VARIANTS[v].name}: frame ${ms(got.wallMs.median)} ms`);
      }
    }
    for (let v = 0; v < VARIANTS.length; v++) {
      const list = per[v];
      let traced = null;
      if (args.trace) {
        const path = join(args.trace, `${players}-players-${VARIANTS[v].query.replace(/[=&]/g, '-')}.json`);
        await run(VARIANTS[v], players, path);
        traced = gpuTaskPerFrame(path);
      }
      const walls = list.map((x) => x.wallMs.median);
      results.push({
        players,
        variant: VARIANTS[v].name,
        frame: median(walls),
        // `per[0]` is "before": run i of each variant ran next to run i of it.
        paired: median(walls.map((w, i) => w / per[0][i].wallMs.median)),
        range: [Math.min(...walls), Math.max(...walls)],
        gpu: median(list.map((x) => x.gpuMs.median)),
        traced,
        humanoid: median(list.map((x) => x.compileMs.humanoid)),
        item: median(list.map((x) => x.compileMs.gear_item)),
        pass: median(list.map((x) => x.compileMs.gear_pass)),
        inView: list[0].inView,
        renderer: list[0].renderer,
        canvas: list[0].canvas.join('×'),
      });
    }
  }
  console.log(`\n${results[0].renderer}; canvas ${results[0].canvas}; dpr ${dpr}; ${runs} runs × ${frames} frames`);
  console.log(`players on screen: ${[...new Set(results.map((r) => `${r.inView} of ${r.players}`))].join(', ')}\n`);
  console.log(
    '| Players | Variant | Frame ms (run range) | vs before | vs before, run by run | GPU timer, vs before | Trace GPUTask ms | Compile ms: humanoid / gear_item / gear pass |',
  );
  console.log('|---|---|---|---|---|---|---|---|');
  const change = (v, from) => `${v >= from ? '+' : ''}${(((v - from) / from) * 100).toFixed(0)} %`;
  for (const r of results) {
    const first = results.find((x) => x.players === r.players);
    console.log(
      `| ${r.players} | ${r.variant} | ${ms(r.frame)} (${ms(r.range[0])}–${ms(r.range[1])}) | ${change(r.frame, first.frame)} | ${change(r.paired, 1)} | ${r.gpu ? change(r.gpu, first.gpu) : '–'} | ${ms(r.traced)} | ${ms(r.humanoid)} / ${ms(r.item)} / ${ms(r.pass)} |`,
    );
  }
} finally {
  await server.close();
  rmSync(bench, { recursive: true, force: true });
}
