// `pnpm perf:bench` (docs/performance.md "Perf bench", issue 173): fixed, scripted scenes in headed Chrome on the real
// GPU, each measured for `PERF_MS` (60 s) at each Graphics setting of `PERF_GRAPHICS` (`low,auto`), so that a PR that
// touches the renderer, the frame loop, the HUD or the netcode can show it did not make the game slower
// (`pnpm perf:compare base.json head.json`, docs/worker-rules.md). The scenes, with a level 30 Glossator in gear:
//   town   the hearthmere market with 20 extra figures walking round the hero (`crowd(20)`, avatars of every class and
//          tamer pets) and a say line every 1.5 s (the chat log and the speech bubbles);
//   field  larkmeadow, the hero walking (W held) while a right-drag turns the camera, so the hero walks in circles
//          through new ground;
//   boss   the spill basin with the inkwell boss, 4 elite inkblots and 4 wisps (topped up when they fall), the hero
//          casting every skill without cooldowns, in god mode.
// Each scene starts with the hero's drops cleared (`clearDrops`): the fight's loot piles up through the run.
// Each scene settles for `PERF_SETTLE_MS` (10 s: Auto steps every 0.7 s) before its window. Per window: fps average and
// p5, frame-time p50/p95/p99/max, frames over 50 and 100 ms, main-thread long tasks (lib/frames.mjs), the GPU's busy
// share where the OS gives it (macOS `ioreg` with watts and clock, lib/power.mjs `HostSampler`; Windows `typeperf`,
// `WinGpuSampler`), Chrome's CPU % (CDP, every OS), the render scale and the frame cap. Written to `bench.json` and
// `bench.md` in the run folder (`--out <dir>`, default docs/playtest/runs/perf-bench).
// Env: PERF_PIN=`<scale>:<ratio>` (such as `0.7:1.5`) holds Graphics auto at that internal scale and canvas pixel ratio
// (`__debug.pinScale`), so that two builds draw the same pixels: left to adapt, each run settles its own, and GPU and
// CPU figures of two such runs do not compare. The other settings are fixed already. PERF_GRAPHICS (comma list of
// auto|high|medium|low, default `low,auto`), PERF_MS (default 60000),
// PERF_SETTLE_MS (default 10000), PERF_ONLY (comma list of town|field|boss), PERF_DPR (device pixel ratio; default 2 on
// macOS, 1 elsewhere), PERF_LABEL (a name for the run in bench.json, e.g. `main` or the branch), PERF_SHOTS=1 (a JPEG
// of each scene), PERF_PROFILE=1 (a main-thread CPU profile of each window, lib/profile.mjs: `<graphics>-<scene>
// .cpuprofile` and the top functions in `profile.md`; the profiler slows the page, so compare profiled runs only with
// each other; `E2E_MINIFY=0` keeps the function names), PERF_TRACE=1 (a Chrome trace of each window instead,
// `<graphics>-<scene>.trace.json`: the main thread's self time by event, style, layout, paint, GC, and its tasks over
// 50 ms, in `profile.md`), PERF_PASSES=1 (after each window, `__debug.gfx(PERF_PASSES_MS, 'query')` while the scene
// still runs: the GPU ms of each pass, world, entities, gear, fx and final, in `bench.json` and `passes` in `bench.md`;
// timer queries, so it does not stall the GPU, but it is not part of the window; issue 170), PERF_NO_GPU_TIMER=1
// (Graphics auto without its GPU timer, as on ANGLE Metal: it settles by timing a frame between two fences),
// PERF_BOSS_CROWD=1 (the boss scene as a growing creature crowd, see BOSS_CROWD), PERF_HEAP=1 (the JS heap after a
// forced GC before and after each window, `heapStartMB` and `heapGrowthMB`; both GCs are outside the window),
// PERF_ALLOC=1 (V8's sampled allocations of each window, `allocMB` in `bench.json` and `<graphics>-<scene>.heap.json`;
// the sampler costs frames, so compare such runs only with each other), lib/heap.mjs.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import os from 'node:os';
import { join } from 'node:path';

import { FRAMES, frameStats } from '../lib/frames.mjs';
import { heapMeter, startAllocSample } from '../lib/heap.mjs';
import { stores } from '../lib/page.mjs';
import { chromeCpuPercent, chromeCpuTimes, HostSampler, WinGpuSampler } from '../lib/power.mjs';
import { profileTable, startProfile, startTrace, traceTable } from '../lib/profile.mjs';
import { ROOT } from '../lib/stack.mjs';

const MS = Number(process.env.PERF_MS ?? 60_000);
const SETTLE_MS = Number(process.env.PERF_SETTLE_MS ?? 10_000);
const GRAPHICS = (process.env.PERF_GRAPHICS ?? 'low,auto').split(',').filter(Boolean);
const SCENES = ['town', 'field', 'boss'];
const ONLY = process.env.PERF_ONLY ? process.env.PERF_ONLY.split(',') : SCENES;
const DPR = Number(process.env.PERF_DPR ?? (process.platform === 'darwin' ? 2 : 1));
const SCREEN = { width: 1440, height: 900, dpr: DPR };
/** A JPEG of each scene after its window (`PERF_SHOTS=1`), to check the scenes look right. */
const SHOTS = process.env.PERF_SHOTS === '1';
/** A main-thread CPU profile of each window (`PERF_PROFILE=1`). */
const PROFILE = process.env.PERF_PROFILE === '1';
/** A Chrome trace of each window instead (`PERF_TRACE=1`): `<graphics>-<scene>.trace.json`, summed in `profile.md`. */
const TRACE = process.env.PERF_TRACE === '1';
/** GPU ms per pass after each window (`PERF_PASSES=1`), sampled for `PERF_PASSES_MS` (default 4000). */
const PASSES = process.env.PERF_PASSES === '1';
const PASSES_MS = Number(process.env.PERF_PASSES_MS ?? 4000);
/** The JS heap retained across each window (`PERF_HEAP=1`). */
const HEAP = process.env.PERF_HEAP === '1';
/** Sampled allocations of each window (`PERF_ALLOC=1`). */
const ALLOC = process.env.PERF_ALLOC === '1';
/** Graphics auto without its GPU timer query (`PERF_NO_GPU_TIMER=1`): it settles by fence probes, as on ANGLE Metal. */
const NO_GPU_TIMER = process.env.PERF_NO_GPU_TIMER === '1';
/**
 * The creature-crowd stress (`PERF_BOSS_CROWD=1`): the boss fight's top-up counts its foes by archetype, as the bench
 * did before issue 170. The inkblot is drawn as a puffcap, so 4 more come every 2 s: 250 to 670 figures by the fourth
 * Graphics setting's boss scene.
 */
const BOSS_CROWD = process.env.PERF_BOSS_CROWD === '1';
/** Graphics auto held at `[scale, ratio]` (`PERF_PIN=0.7:1.5`), or null. */
const PIN = process.env.PERF_PIN ? process.env.PERF_PIN.split(':').map(Number) : null;
if (PIN && !(PIN.length === 2 && PIN.every((v) => v > 0)))
  throw new Error('PERF_PIN is <scale>:<ratio>, such as 0.7:1.5');
/** Figures added in town. */
const CROWD = 20;
/** The spill basin's fight: the boss, elites and normals kept up. */
const FOES = [
  { monster: 'inkwell', rank: 2, level: 32, keep: 1 },
  { monster: 'inkblot', rank: 1, level: 30, keep: 4 },
  { monster: 'wisp', rank: 0, level: 30, keep: 4 },
];
/** Test lines for the town's chat (not player-facing text: the bench's own hero says them). */
const LINES = [
  'selling ink, cheap',
  'anyone for the spill basin?',
  'lfg rift 3',
  'nice hat',
  'where is the clerk',
  'wts rare gloves',
  'brb',
  'gg',
];

const r = (v, d = 1) => (v == null || !Number.isFinite(v) ? null : Math.round(v * 10 ** d) / 10 ** d);
const cell = (v) => (v == null ? '-' : String(v));
const roundAll = (o) => Object.fromEntries(Object.entries(o).map(([k, v]) => [k, typeof v === 'number' ? r(v, 2) : v]));

function git(args) {
  try {
    return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
  } catch {
    return '';
  }
}

function machine() {
  let model = '';
  if (process.platform === 'darwin') {
    try {
      model = execFileSync('sysctl', ['-n', 'hw.model'], { encoding: 'utf8' }).trim();
    } catch {
      /* none */
    }
  }
  return {
    platform: process.platform,
    os: `${os.type()} ${os.release()}`,
    model,
    cpu: os.cpus()[0]?.model ?? '',
    cores: os.cpus().length,
    memGB: Math.round(os.totalmem() / 2 ** 30),
  };
}

/** The table of one run, as in `bench.md` (also printed by `pnpm perf:compare --show`). */
export function benchTable(out) {
  const lines = [
    '| Graphics | Scene | fps avg | fps p5 | ft p50 | ft p95 | ft p99 | ft max | >50 ms | >100 ms | long tasks (ms) | GPU busy % | GPU W | Chrome CPU % | scale | cap | scale steps / resizes |',
    '| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |',
  ];
  for (const [g, scenes] of Object.entries(out.runs)) {
    for (const [s, m] of Object.entries(scenes)) {
      lines.push(
        `| ${g} | ${s} | ${cell(m.fpsAvg)} | ${cell(m.fpsP5)} | ${cell(m.ftP50)} | ${cell(m.ftP95)} | ${cell(m.ftP99)} | ` +
          `${cell(m.ftMax)} | ${m.over50} | ${m.over100} | ${m.longTasks} (${cell(m.longTaskMs)}) | ${cell(m.gpuBusy)} | ` +
          `${cell(m.gpuW)} | ${cell(m.chromeCpu)} | ${cell(m.scale)} | ${cell(m.cap)} | ` +
          `${m.changes ? `${m.changes.scaleSteps} / ${m.changes.canvasResizes + m.changes.targetResizes}` : '-'} |`,
      );
    }
  }
  return lines.join('\n');
}

export default {
  title:
    'Perf bench: a busy town, field play with the camera turning and a boss fight, 60 s each at Graphics Low and ' +
    'Auto: fps average and p5, frame-time p95/p99, frames over 50 and 100 ms, long tasks, GPU busy, Chrome CPU.',
  // The production bundle (with the kit) under `vite preview`, as players get it: the dev server's unbundled modules
  // cost frames of their own. `E2E_WEB=dev` overrides it.
  web: 'build',
  async run(c) {
    const host = process.platform === 'win32' ? new WinGpuSampler() : new HostSampler();
    host.start();
    const commit = git(['rev-parse', '--short', 'HEAD']);
    const out = {
      bench: 'perf-bench',
      version: 1,
      label: process.env.PERF_LABEL ?? '',
      date: new Date().toISOString(),
      commit,
      branch: git(['rev-parse', '--abbrev-ref', 'HEAD']),
      dirty: git(['status', '--porcelain', '--untracked-files=no']) !== '',
      machine: machine(),
      browser: '',
      gl: '',
      screen: SCREEN,
      ...(PIN ? { pin: { scale: PIN[0], ratio: PIN[1] } } : {}),
      ms: MS,
      settleMs: SETTLE_MS,
      web: c.stack.webMode(),
      runs: {},
    };
    const warnings = [];
    const profiles = [];

    let a;
    await c.step('A level 30 Glossator in gear, the frame probe on', async () => {
      a = await c.newPlayer({
        name: 'Bench',
        cls: 'glossator',
        preset: 'lvl30-geared',
        screen: SCREEN,
        init: [FRAMES],
      });
      await a.page.bringToFront();
      out.browser = `${c.browser.browserType().name()} ${c.browser.version()}`;
      out.gl = await a.page.evaluate(() => {
        const gl = globalThis.document.createElement('canvas').getContext('webgl2');
        const ext = gl?.getExtension('WEBGL_debug_renderer_info');
        return ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : '';
      });
      // The hitch log's events (Auto's scale steps, settle points, canvas and target resizes) for each window below.
      await a.dbg((d) => d.hitches(true));
      return `${out.browser}; ${out.gl}; ${SCREEN.width} x ${SCREEN.height} at ratio ${DPR}; ${out.machine.cpu}`;
    });

    /** One scene's window: `busy` runs in a loop during it. */
    const measure = async (graphics, scene, busy) => {
      // Again for each scene: a zone entered anew may have set the Graphics setting's own sizes.
      const pin = graphics === 'auto' ? PIN : null;
      if (pin) await a.dbg((d, [s, ratio]) => d.pinScale(s, 'high', ratio), pin);
      await c.sleep(SETTLE_MS);
      const run = { on: !!busy };
      const loop = busy
        ? (async () => {
            while (run.on) await busy().catch(() => {});
          })()
        : null;
      const meter = HEAP ? await heapMeter(a.page) : null;
      const heap0 = meter ? await meter.retained() : null;
      const alloc = ALLOC ? await startAllocSample(a.page) : null;
      const cpu0 = await chromeCpuTimes(c.browser);
      const prof = PROFILE ? await startProfile(a.page) : null;
      const trace = TRACE && !PROFILE ? await startTrace(c.browser, a.page) : null;
      const t0 = Date.now();
      const p0 = await a.page.evaluate(() => (globalThis.__frames.start(), globalThis.performance.now()));
      await c.sleep(MS);
      const w = await a.page.evaluate(() => globalThis.__frames.stop());
      const p1 = await a.page.evaluate(() => globalThis.performance.now());
      const t1 = Date.now();
      const allocated = alloc ? await alloc.stop(c.report.dir, `${graphics}-${scene}`) : null;
      // What Auto changed inside the window (issue 170: it should hold still in play): scale steps and resizes.
      const events = await a.dbg(
        (d, [from, to]) => d.hitches().events.filter(([at]) => at >= from && at <= to),
        [p0, p1],
      );
      const changes = {
        scaleSteps: events.filter(([, e]) => e.startsWith('auto scale')).length,
        canvasResizes: events.filter(([, e]) => e.startsWith('canvas resized')).length,
        targetResizes: events.filter(([, e]) => /targets? resized/.test(e)).length,
      };
      if (prof) {
        const p = await prof.stop(c.report.dir, `${graphics}-${scene}`);
        profiles.push(profileTable(`${graphics} ${scene}`, p));
        (out.profiles ??= {})[`${graphics}/${scene}`] = { busyPct: p.busyPct, gcPct: p.gcPct, top: p.top.slice(0, 10) };
      }
      if (trace) {
        const p = await trace.stop(c.report.dir, `${graphics}-${scene}`);
        profiles.push(traceTable(`${graphics} ${scene}`, p));
        (out.traces ??= {})[`${graphics}/${scene}`] = { gcMs: p.gcMs, top: p.top.slice(0, 10), long: p.long };
      }
      const cpu1 = await chromeCpuTimes(c.browser);
      // The passes while the scene still runs (its busy loop on), after the window: timer queries, no GPU stall.
      const passes = PASSES
        ? await a.dbg(async (d, ms) => {
            const g = await d.gfx(ms, 'query');
            return { ...g.gpu, frames: g.frames, scale: g.scale, figures: g.figures, particles: g.particles };
          }, PASSES_MS)
        : null;
      run.on = false;
      await loop;
      const heap1 = meter ? await meter.retained() : null;
      await meter?.close();
      const h = host.summary(t0, t1);
      const view = await a.dbg(async (d) => {
        const g = await d.gfx(1000, 'cpu');
        return { scale: g.scale, dpr: g.dpr, graphics: g.graphics, figures: g.figures, particles: g.particles };
      });
      const cap = await a.dbg((d) => d.frameRate(-1));
      const m = {
        ...frameStats(w),
        gpuBusy: r(h.gpuUtil),
        gpuW: r(h.gpuW, 2),
        gpuMHz: r(h.gpuMHz, 0),
        chromeCpu: chromeCpuPercent(cpu0, cpu1).total,
        scale: r(view.scale, 2),
        dpr: view.dpr,
        graphics: view.graphics,
        figures: r(view.figures, 0),
        particles: r(view.particles, 0),
        cap,
        changes,
        ...(passes ? { passes: roundAll(passes) } : {}),
        ...(meter ? { heapStartMB: r(heap0), heapGrowthMB: r(heap1 - heap0) } : {}),
        ...(allocated ? { allocMB: allocated.totalMB, allocTop: allocated.top } : {}),
      };
      if (view.graphics !== graphics) warnings.push(`${graphics}/${scene}: the page reports Graphics ${view.graphics}`);
      if (pin && (Math.abs(view.scale - pin[0]) > 0.001 || Math.abs(view.dpr - pin[1]) > 0.001)) {
        warnings.push(`${graphics}/${scene}: pinned at ${pin.join(':')}, drawn at ${view.scale}:${view.dpr}`);
      }
      if (cap === 30) warnings.push(`${graphics}/${scene}: the page drew at the quiet 30 (window without focus?)`);
      (out.runs[graphics] ??= {})[scene] = m;
      return (
        `${m.fpsAvg} fps (p5 ${m.fpsP5}), frame p95 ${m.ftP95} ms p99 ${m.ftP99} ms max ${m.ftMax} ms, ` +
        `${m.over50} over 50 ms, ${m.over100} over 100 ms, ${m.longTasks} long tasks (${m.longTaskMs} ms); ` +
        `GPU ${cell(m.gpuBusy)} %${m.gpuW == null ? '' : ` ${m.gpuW} W`}, Chrome CPU ${cell(m.chromeCpu)} %; ` +
        `scale ${m.scale} ratio ${m.dpr}, ${m.figures} figures, ${m.particles} particles, cap ${cap}; in the window ` +
        `${changes.scaleSteps} scale steps, ${changes.canvasResizes} canvas and ${changes.targetResizes} target resizes` +
        (meter ? `; JS heap ${m.heapStartMB} MB, ${m.heapGrowthMB >= 0 ? '+' : ''}${m.heapGrowthMB} MB` : '') +
        (allocated ? `; ${m.allocMB} MB allocated (sampled)` : '')
      );
    };

    const toZone = async (zx, zz) => {
      await c.debug.op(a.id, 'zone', { zx, zz, x: 0, z: 0 });
      await a.waitFor(`s.zone.key === 'ow:${zx}:${zz}' && s.probe && s.probe.tick > 0`, 45_000);
      await c.debug.op(a.id, 'god', { on: true });
      // Each scene starts on bare ground: the boss fight's loot piles up (600 to 700 drops by the last Graphics setting
      // before this, issue 170), and the scenes compare only like for like.
      await c.debug.op(a.id, 'clearDrops', {});
    };

    const town = async (graphics, shot) => {
      await toZone(0, 0);
      await c.debug.op(a.id, 'teleportArea', { area: 'hearthmere_market' });
      await c.sleep(2500);
      const n = await a.dbg((d, k) => d.crowd(k), CROWD);
      c.assert(n === CROWD, `crowd(${CROWD}) drew ${n}`);
      let k = 0;
      const say = async () => {
        const line = LINES[k++ % LINES.length];
        await stores(
          a,
          (s, text) => {
            s.social.openTab('say');
            s.social.draft.value = text;
            return s.social.say();
          },
          line,
        );
        await c.sleep(1500);
      };
      try {
        const detail = await measure(graphics, 'town', say);
        if (SHOTS) await shot(a, `${graphics}-town`);
        return detail;
      } finally {
        await a.dbg((d) => d.crowd(0));
      }
    };

    const field = async (graphics, shot) => {
      await toZone(0, -1);
      await c.sleep(2000);
      const { page } = a;
      const y = 300;
      const drag = async () => {
        await page.mouse.move(420, y);
        await page.mouse.down({ button: 'right' });
        await page.mouse.move(1020, y, { steps: 30 });
        await page.mouse.up({ button: 'right' });
      };
      const yaw0 = (await a.probe()).yaw;
      await drag();
      await c.sleep(500);
      const yaw1 = (await a.probe()).yaw;
      c.assert(Math.abs(yaw1 - yaw0) > 0.2, `a right-drag did not turn the camera (${yaw0} → ${yaw1})`);
      await page.keyboard.down('KeyW');
      try {
        const detail = await measure(graphics, 'field', drag);
        if (SHOTS) await shot(a, `${graphics}-field`);
        return detail;
      } finally {
        await page.keyboard.up('KeyW');
      }
    };

    const topUp = async () => {
      const mobs = (await a.probe()).mobs ?? [];
      for (const f of FOES) {
        // By the monster's key: the inkblot is drawn as a puffcap, so its archetype never matched and 4 more were
        // spawned every 2 s (up to 640 figures by the run's end, before issue 170).
        const have = mobs.filter((m) => (BOSS_CROWD ? m.archetype : m.key) === f.monster).length;
        if (have < f.keep) {
          await c.debug.op(a.id, 'spawn', { monster: f.monster, rank: f.rank, level: f.level, count: f.keep - have });
        }
      }
    };

    const boss = async (graphics, shot) => {
      await toZone(0, -1);
      await c.debug.op(a.id, 'teleportArea', { area: 'spill_basin' });
      await c.sleep(1500);
      await topUp();
      await c.sleep(1000);
      let k = 0;
      const fight = async () => {
        if (k++ % 8 === 0) await topUp();
        await c.debug.op(a.id, 'clearCooldowns', {});
        await a.target('nearest');
        for (let i = 0; i < 4; i++) await a.cast(i);
        await c.sleep(250);
      };
      for (let i = 0; i < 4; i++) await fight();
      const detail = await measure(graphics, 'boss', fight);
      if (SHOTS) await shot(a, `${graphics}-boss`);
      return detail;
    };

    const RUN = { town, field, boss };
    for (const graphics of GRAPHICS) {
      await a.dbg((d, g) => d.graphics(g), graphics);
      if (NO_GPU_TIMER) await a.dbg((d) => d.gpuTimer(false));
      for (const scene of SCENES.filter((s) => ONLY.includes(s))) {
        await c.step(`Graphics ${graphics}: ${scene}, ${MS / 1000} s`, ({ shot }) => RUN[scene](graphics, shot));
      }
    }

    host.stop();
    out.warnings = warnings;
    writeFileSync(join(c.report.dir, 'bench.json'), `${JSON.stringify(out, null, 2)}\n`);
    const md = [
      `# Perf bench${out.label ? ` (${out.label})` : ''}`,
      '',
      `${out.date}, \`${commit}\`${out.dirty ? ' (with local changes)' : ''} on ${out.branch}. ` +
        `${out.machine.model || out.machine.platform}, ${out.machine.cpu}, ${out.machine.memGB} GB, ${out.machine.os}; ` +
        `${out.browser}, ${out.gl}; ${SCREEN.width} x ${SCREEN.height} at ratio ${DPR}; ${MS / 1000} s a scene ` +
        `after ${SETTLE_MS / 1000} s to settle; web ${out.web}` +
        `${PIN ? `; Graphics auto pinned at scale ${PIN[0]}, canvas ratio ${PIN[1]}` : ''}.`,
      '',
      'fps p5: the 5th percentile of the frames drawn in each second. ft: the time between two frames drawn (ms).',
      '',
      benchTable(out),
      ...(warnings.length ? ['', ...warnings.map((w) => `- WARNING: ${w}`)] : []),
      '',
    ].join('\n');
    writeFileSync(join(c.report.dir, 'bench.md'), md);
    if (profiles.length) {
      writeFileSync(join(c.report.dir, 'profile.md'), `# Main-thread CPU profiles\n\n${profiles.join('\n')}`);
      c.report.note('Profiles: [profile.md](profile.md) and a `.cpuprofile` per scene (DevTools, Performance).');
    }
    c.report.note(`Numbers: [bench.json](bench.json), [bench.md](bench.md).`);
    for (const w of warnings) c.report.note(`WARNING: ${w}`);
  },
};
