// `node apps/web/tools/shader-bench.mjs [options]`: the shader compile bench (docs/performance.md, "Windows (geekom)",
// issue 119). Serves shader-bench.html and opens it in a headed Chrome or Edge with a fresh profile (a cold shader
// cache) on the machine's GPU, then prints each program's compile-and-link time. Needs `pnpm generate`.
//   --browser=chrome|msedge   (default chrome)        --angle=d3d11|gl|metal|...  (default: the browser's own)
//   --graphics=high|medium|low (default high)          --frames=240
//   --split=0|1               the world pass in one or two stages (default: two on ANGLE D3D11 only)
//   --entloop=all|large|none  which figures march in one loop (ENT_ONE_LOOP; default: 'large' on ANGLE D3D11 only)
//   --creatures=1             half the scene's figures are creatures (the inkwell, a wisp, a drop, ...)
//   --warm=1                  after every program links, each figure's warm-up (its first draw into the figure
//                             target, which ANGLE D3D11 builds again on the GPU process) timed one by one
//   --watchdog=off            Chrome's GPU watchdog off (a diagnostic: lets a 60 s compile finish)
//   --dump=<dir>              writes ANGLE's translated source of every shader there instead (no link)
//   --json=<file>             also writes the result as JSON
//   --meshprops=1             the props drawn as baked meshes (issue 338, P4b; `pnpm bake:props` first, served at /bake/)
//   --shot=<file>             draws a still scene (--hour=12) and writes <file>.png and <file>.rgba (raw pixels)
//   --mesh=1                  the terrain as meshes with a shadow map (PencilView.meshTerrain, issue 338 P4a)
//   --ab=<rounds>             with --mesh=1: then the frame time with the mesh terrain off and on in turn, 120 whole
//                             frames back to back each, in the same page (two runs' GPU clocks differ too much);
//                             with --meshprops=1 both flags together. --abwalk=1: each round walks the same 18 m
//   --meshfigs=1              the baked humanoid meshes draw the figures they cover (issue 338 P1, debug kit)
//   --abfigs=<rounds>         with --meshfigs=1: then the mesh figures off and on in turn, in the same page: 120 whole
//                             frames back to back (ms a frame), then 60 with GPU timers (the entity pass's ms)
//   --wardens=1               every humanoid in the warden's kit (P1's one look)
//   --crowd=<n>               n humanoids in mixed looks (every kit, hair, cloak, face, helm) instead of the 12 figures
//   --meshlod=<px>            with --meshfigs=1: a mesh figure less than this across draws level 1 (0: never)
// `node apps/web/tools/shader-bench.mjs --diff=a.rgba,b.rgba` compares two shots (share of pixels off, largest step).
/* global document, window -- the callbacks handed to the page run in it */
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium } from '@playwright/test';
import { createServer } from 'vite';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
if (args.diff) {
  const [a, b] = args.diff.split(',').map((f) => readFileSync(f));
  if (a.length !== b.length) throw new Error('the shots differ in size');
  let off = 0;
  let worst = 0;
  let sum = 0;
  for (let i = 0; i < a.length; i += 4) {
    const d = Math.max(Math.abs(a[i] - b[i]), Math.abs(a[i + 1] - b[i + 1]), Math.abs(a[i + 2] - b[i + 2]));
    if (d > 2) off++;
    worst = Math.max(worst, d);
    sum += d;
  }
  const n = a.length / 4;
  console.log(
    `pixels off by more than 2 of 255: ${((off / n) * 100).toFixed(3)} %, largest ${worst}, mean ${(sum / n).toFixed(3)}`,
  );
  process.exit(0);
}
const channel = args.browser ?? 'chrome';
const query = new URLSearchParams({ graphics: args.graphics ?? 'high', frames: args.frames ?? '240' });
if (args.dump) query.set('dump', '1');
if (args.split) query.set('split', args.split);
if (args.entloop) query.set('entloop', args.entloop);
if (args.warm) query.set('warm', args.warm);
if (args.creatures) query.set('creatures', args.creatures);
if (args.shot) query.set('shot', '1');
if (args.meshprops) query.set('meshprops', args.meshprops);
if (args.hour) query.set('hour', args.hour);
if (args.mesh) query.set('mesh', args.mesh);
if (args.ab) query.set('ab', args.ab);
if (args.abwalk) query.set('abwalk', args.abwalk);
if (args.meshfigs) query.set('meshfigs', args.meshfigs);
if (args.abfigs) query.set('abfigs', args.abfigs);
if (args.wardens) query.set('wardens', args.wardens);
if (args.crowd) query.set('crowd', args.crowd);
if (args.meshlod) query.set('meshlod', args.meshlod);
// The mesh figures load through the debug kit, which only a debug build holds.
if (args.meshfigs === '1') process.env.VITE_DEBUG_TOOLS = '1';

const server = await createServer({
  root,
  logLevel: 'error',
  server: { port: 0 },
  optimizeDeps: { entries: ['shader-bench.html'] },
});
await server.listen();
const base = server.resolvedUrls.local[0];
const profile = mkdtempSync(join(tmpdir(), 'shader-bench-'));
const flags = ['--enable-privileged-webgl-extensions', '--disable-background-timer-throttling'];
if (args.angle) flags.push(`--use-angle=${args.angle}`);
if (args.watchdog === 'off') flags.push('--disable-gpu-watchdog');
const context = await chromium.launchPersistentContext(profile, {
  channel,
  headless: false,
  args: flags,
  viewport: { width: 1600, height: 900 },
});
try {
  const page = context.pages()[0] ?? (await context.newPage());
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  const t0 = Date.now();
  await page.goto(`${base}shader-bench.html?${query}`);
  await page.waitForFunction(() => document.title === 'done', null, { timeout: 900_000, polling: 500 });
  const result = await page.evaluate(() => window.__bench);
  result.wallS = (Date.now() - t0) / 1000;
  result.browser = `${channel} ${context.browser()?.version() ?? ''}`;
  result.flags = flags;
  if (errors.length) result.pageErrors = errors;
  if (result.error) console.log('error:', result.error);
  if (args.shot && result.shot) {
    writeFileSync(`${args.shot}.png`, Buffer.from(result.png.split(',')[1], 'base64'));
    writeFileSync(`${args.shot}.rgba`, Buffer.from(result.raw, 'base64'));
    console.log(`${result.browser}; wrote ${args.shot}.png (${result.width}x${result.height})`);
  } else if (args.dump) {
    mkdirSync(args.dump, { recursive: true });
    for (const [label, s] of Object.entries(result.translated ?? {})) {
      const name = label.replace(/[^\w-]+/g, '_');
      writeFileSync(join(args.dump, `${name}.fs.hlsl`), s.fs);
      writeFileSync(join(args.dump, `${name}.vs.hlsl`), s.vs);
      writeFileSync(join(args.dump, `${name}.fs.glsl`), s.glslFs);
    }
    console.log(`wrote ${Object.keys(result.translated ?? {}).length} programs to ${args.dump}`);
  } else {
    console.log(
      `${result.browser}; ${result.renderer}; KHR_parallel_shader_compile ${result.parallel}; ${flags.join(' ')}`,
    );
    console.log(
      `view made ${result.viewMs?.toFixed(0)} ms, ready to draw ${result.warmMs?.toFixed(0)} ms, ` +
        `first frame took ${result.firstFrameMs?.toFixed(0)} ms (drawn at ${result.firstFrameAt?.toFixed(0)} ms), ` +
        `every program linked ${result.allProgramsAt ? result.allProgramsAt.toFixed(0) + ' ms' : 'not within the run'}, frames p50 ${result.frame?.p50?.toFixed(1)} / worst ` +
        `${result.frame?.worst?.toFixed(1)} ms, context lost ${result.contextLost} (${result.lost ? result.lost.toFixed(0) + ' ms' : '–'})`,
    );
    if (result.firstDraws?.length)
      console.log('first frame draws (program ms):', result.firstDraws.map((d) => `${d.program} ${d.ms}`).join(', '));
    if (result.gpu) console.log('GPU ms per pass (120 walking frames):', JSON.stringify(result.gpu));
    if (result.ab) {
      const median = (v) => [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)];
      const { base: b, mesh: m } = result.ab;
      console.log(
        `ms a whole frame (GPU busy), raymarched ${b.join(' ')} (median ${median(b)}), mesh ${m.join(' ')} (median ${median(m)})`,
      );
    }
    if (result.abFigs) {
      const median = (v) => [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)];
      const { base: b, mesh: m } = result.abFigs;
      console.log(
        `ms a whole frame (GPU busy), raymarched ${b.frame.join(' ')} (median ${median(b.frame)}), ` +
          `meshes ${m.frame.join(' ')} (median ${median(m.frame)})`,
      );
      console.log(
        `entity pass GPU ms, raymarched ${b.entities.join(' ')} (median ${median(b.entities)}), ` +
          `meshes ${m.entities.join(' ')} (median ${median(m.entities)})`,
      );
    }
    if (result.meshFigures)
      console.log(
        `figures drawn as meshes in the last frame: ${result.meshFigures.count}; mesh setup ` +
          `${result.meshFigures.setupMs} ms; ${JSON.stringify(result.meshFigures.stats)}`,
      );
    if (result.slowFrames?.length) console.log('slow frames (index, ms):', JSON.stringify(result.slowFrames));
    console.log('| Program | FS KB | started ms | ready ms | main thread blocked ms |');
    console.log('|---|---|---|---|---|');
    for (const r of result.records ?? [])
      console.log(`| ${r.label} | ${r.fsKB} | ${r.at} | ${r.readyMs} | ${r.blockedMs} |`);
    if (result.warms?.length) {
      console.log(`figure warm-ups (ENT_ONE_LOOP mode ${result.entLoop}):`);
      console.log('| Figure | waited for its link ms | warm-up ms |');
      console.log('|---|---|---|');
      for (const w of result.warms) console.log(`| ${w.id} | ${w.linkWaitMs} | ${w.ms} |`);
    }
  }
  if (args.json) writeFileSync(args.json, JSON.stringify({ ...result, translated: undefined }, null, 2));
} finally {
  await context.close();
  await server.close();
  rmSync(profile, { recursive: true, force: true });
}
