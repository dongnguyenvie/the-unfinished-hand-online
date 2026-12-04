// The busy fight the perf bench does not have (docs/performance.md "Ten heroes on one elite group", issue 403): ten
// level 60 heroes of the classes with branches, each with a debug build of its own, fighting one group of elites in view
// of one of them, whose page is measured. Headed Chrome on the real GPU, the production web bundle with the debug kit.
//
//   pnpm e2e perf-crowd --headed --out <dir>               1440 x 900 at ratio 2
//   E2E_PHONE=1 pnpm e2e perf-crowd --headed --out <dir>   844 x 390 with touch, ratio 2
//
// The nine others are real clients in small windows of the same Chrome that draw about four frames a second (their
// `requestAnimationFrame` is slowed): their heroes cast as any player's do, and their drawing costs little. Windows:
//   alone     the measured hero fights the group, nobody else there yet
//   standing  all ten stand round the group and nobody casts (the elites still strike)
//   fighting  all ten cast every skill of their bars, without cooldowns, in god mode
//   fighting-quiet  the same, the nine others drawing one frame in two seconds: what their drawing costs the measured page
//   fighting-auto (desktop)  the same at Graphics auto pinned at PERF_PIN (default 0.7:1.5)
// All but the last are at Graphics Low. Per window: the bench's frame numbers (lib/frames.mjs), the GPU's busy share,
// watts and clock, Chrome's CPU (every process, the nine others' too), the measured page's main-thread busy share,
// figures and particles, and after it the GPU ms of its passes (fenced). Env: PERF_MS (60000), PERF_SETTLE_MS (10000), PERF_PIN, PERF_PROFILE=1 (a main-thread profile
// of the fighting window, lib/profile.mjs; with E2E_MINIFY=0 its functions have names), PERF_ONLY (windows by name).
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import os from 'node:os';
import { join } from 'node:path';

import { FRAMES, frameStats } from '../lib/frames.mjs';
import { chromeCpuPercent, chromeCpuTimes, HostSampler, pageMetrics } from '../lib/power.mjs';
import { profileTable, startProfile } from '../lib/profile.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';

const MS = Number(process.env.PERF_MS ?? 60_000);
const SETTLE_MS = Number(process.env.PERF_SETTLE_MS ?? 10_000);
const PHONE = process.env.E2E_PHONE === '1';
const SCREEN = PHONE ? { width: 844, height: 390, touch: true, dpr: 2 } : { width: 1440, height: 900, dpr: 2 };
/** Another hero's window: small, one pixel a point. */
const SIDE = { width: 480, height: 300, dpr: 1 };
const PIN = (process.env.PERF_PIN ?? '0.7:1.5').split(':').map(Number);
const PROFILE = process.env.PERF_PROFILE === '1';
const ONLY = process.env.PERF_ONLY ? process.env.PERF_ONLY.split(',') : null;
/** The measured hero first; every class with branches twice, each time another build. */
const BUILDS = [
  'tamer-lash',
  'warden-ledger',
  'warden-cinder',
  'emberwright-storm',
  'emberwright-frost',
  'strider-needle',
  'strider-bramble',
  'glossator-red',
  'glossator-blank',
  'tamer-pack',
];
/** Open ground (flows/<class>-fx.mjs's fields). */
const AT = { x: -100, z: -130 };
/** The one elite group, kept up. */
const ELITES = 6;
const MONSTER = 'cragling';
/** Where each hero stands round the group, metres. */
const spot = (i) => {
  // The measured hero south of the group, the others on a half ring to both sides: all of it in view.
  if (i === 0) return { x: AT.x, z: AT.z + 5 };
  const a = ((i - 1) / 8) * Math.PI * 1.5 - Math.PI * 0.75;
  return { x: AT.x + Math.sin(a + Math.PI) * 6, z: AT.z + Math.cos(a + Math.PI) * 4.5 };
};
/** A page that draws about four frames a second, or one every `__frameMs`. */
const SLOW_FRAMES = () => {
  globalThis.__frameMs = 250;
  globalThis.requestAnimationFrame = (done) => setTimeout(() => done(performance.now()), globalThis.__frameMs);
  globalThis.cancelAnimationFrame = (id) => clearTimeout(id);
};
/** `fighting-quiet`: the others draw this seldom, so that what they cost the measured page by drawing shows. */
const QUIET_MS = 2000;

const r = (v, d = 1) => (v == null || !Number.isFinite(v) ? null : Math.round(v * 10 ** d) / 10 ** d);
const cell = (v) => (v == null ? '-' : String(v));
const git = (args) => {
  try {
    return execFileSync('git', args, { cwd: ROOT, encoding: 'utf8' }).trim();
  } catch {
    return '';
  }
};

export default {
  title:
    'Perf crowd: ten heroes of the classes with branches on one elite group, the frames, GPU and CPU of one of them, ' +
    'at Graphics Low (and Auto pinned on a desktop).',
  web: 'build',
  async run(c) {
    const host = new HostSampler();
    host.start();
    const out = {
      bench: 'perf-crowd',
      date: new Date().toISOString(),
      commit: git(['rev-parse', '--short', 'HEAD']),
      machine: `${os.cpus()[0]?.model ?? ''}, ${Math.round(os.totalmem() / 2 ** 30)} GB, ${os.type()} ${os.release()}`,
      screen: SCREEN,
      phone: PHONE,
      pin: PIN,
      ms: MS,
      settleMs: SETTLE_MS,
      builds: BUILDS,
      runs: {},
    };
    const heroes = [];
    let casts = 0;
    let fighting = false;
    const loops = [];

    const enter = async (i) => {
      const build = BUILDS[i];
      const p = await c.newPlayer({
        name: i === 0 ? 'Bench' : `Side${'abcdefghi'[i - 1]}`,
        cls: build.split('-')[0],
        screen: i === 0 ? SCREEN : SIDE,
        query: i === 0 && PHONE ? '&touch=1' : '',
        init: [i === 0 ? FRAMES : SLOW_FRAMES],
      });
      await c.debug.op(p.id, 'setLevel', { level: 60 });
      await p.waitFor('s.hud.level === 60', 15_000);
      await c.debug.op(p.id, 'build', { build });
      await c.debug.op(p.id, 'god', { on: true });
      const at = spot(i);
      await c.debug.op(p.id, 'teleport', { x: Math.round(at.x), z: Math.round(at.z) });
      await p.dbg((d) => {
        d.pinHour(12);
        d.graphics('low');
      });
      heroes[i] = p;
      return p;
    };
    const topUp = async () => {
      const a = heroes[0];
      // The loot of a long fight piles up and would be measured with it (perf-bench's boss scene clears it too).
      await c.debug.op(a.id, 'clearDrops', {});
      const mobs = (await a.probe()).mobs ?? [];
      const near = mobs.filter((m) => m.key === MONSTER && Math.hypot(m.x - AT.x, m.z - AT.z) < 14).length;
      for (let i = near; i < ELITES; i++) {
        await c.debug.op(a.id, 'spawn', {
          monster: MONSTER,
          rank: 2,
          level: 99,
          x: Math.round(AT.x - 2.5 + (i % 3) * 2.5),
          z: Math.round(AT.z - 1.5 + Math.floor(i / 3) * 2.5),
        });
      }
    };
    /** One hero casting its bar in turn until the fight ends. A companion class draws its companions again as it goes. */
    const fight = async (i) => {
      const p = heroes[i];
      let k = i;
      while (fighting) {
        try {
          if (k % 6 === 0) await c.debug.op(p.id, 'clearCooldowns');
          await p.target('nearest', false);
          await p.cast(k % 6);
          casts++;
        } catch {
          // A page busy with a frame answers the next time.
        }
        k++;
        await sleep(420);
      }
    };
    const start = (list) => {
      fighting = true;
      for (const i of list) loops.push(fight(i));
    };
    const stop = async () => {
      fighting = false;
      await Promise.all(loops.splice(0));
    };

    const measure = async (name, graphics) => {
      const a = heroes[0];
      await a.page.bringToFront();
      await a.dbg(
        (d, [g, [scale, ratio], far]) => {
          d.graphics(g);
          if (g === 'auto') d.pinScale(scale, 'high', ratio);
          d.camera(0.8, far, 0);
        },
        [graphics, PIN, PHONE ? 14 : 18],
      );
      let keeping = true;
      const keep = (async () => {
        while (keeping) {
          await topUp().catch(() => {});
          await sleep(1500);
        }
      })();
      await sleep(SETTLE_MS);
      const prof = PROFILE && name === 'fighting' ? await startProfile(a.page) : null;
      const before = casts;
      const cpu0 = await chromeCpuTimes(c.browser);
      const page0 = await pageMetrics(a.page, { gc: false });
      const t0 = Date.now();
      await a.page.evaluate(() => globalThis.__frames.start());
      await sleep(MS);
      const w = await a.page.evaluate(() => globalThis.__frames.stop());
      const t1 = Date.now();
      const page1 = await pageMetrics(a.page, { gc: false });
      const cpu1 = await chromeCpuTimes(c.browser);
      const cast = casts - before;
      let profile = null;
      if (prof) {
        profile = await prof.stop(c.report.dir, name);
        writeFileSync(join(c.report.dir, 'profile.md'), profileTable(name, profile));
      }
      // The GPU time of the page's passes, each fenced (it stalls the GPU, so after the window), the fight still on.
      const passes = await a.dbg(async (d) => {
        const g = await d.gfx(3000, 'fence');
        return { gpu: g.gpu, frames: g.frames };
      });
      const view = await a.dbg(async (d) => {
        const g = await d.gfx(2000, 'cpu');
        const probe = d.probe();
        return {
          scale: g.scale,
          dpr: g.dpr,
          graphics: g.graphics,
          figures: g.figures,
          particles: g.particles,
          heroes: probe.mobs.filter(
            (m) => m.kind === 'player' && m.sx >= 0 && m.sx <= globalThis.innerWidth && m.sy >= 0,
          ).length,
          elites: probe.mobs.filter(
            (m) => m.kind === 'monster' && m.sx >= 0 && m.sx <= globalThis.innerWidth && m.sy >= 0,
          ).length,
        };
      });
      keeping = false;
      await keep;
      const h = host.summary(t0, t1);
      const chrome = chromeCpuPercent(cpu0, cpu1);
      const m = {
        ...frameStats(w),
        gpuBusy: r(h.gpuUtil),
        gpuW: r(h.gpuW, 2),
        gpuMHz: r(h.gpuMHz, 0),
        chromeCpu: chrome.total,
        chromeByType: chrome.byType,
        passes: Object.fromEntries(Object.entries(passes.gpu ?? {}).map(([k, v]) => [k, r(v, 2)])),
        mainBusy: r(((page1.taskMs - page0.taskMs) / (t1 - t0)) * 100),
        script: r(((page1.scriptMs - page0.scriptMs) / (t1 - t0)) * 100),
        scale: r(view.scale, 2),
        dpr: view.dpr,
        graphics: view.graphics,
        figures: r(view.figures, 0),
        particles: r(view.particles, 0),
        heroesInView: view.heroes,
        monstersInView: view.elites,
        casts: cast,
        load: os.loadavg().map((v) => r(v, 2)),
        ...(profile ? { profile: profile.top.slice(0, 15) } : {}),
      };
      out.runs[name] = m;
      writeFileSync(c.report.nextShot(name).path, await a.page.screenshot({ type: 'jpeg', quality: 80 }));
      return (
        `${m.fpsAvg} fps (p5 ${m.fpsP5}), frame p95 ${m.ftP95} ms p99 ${m.ftP99} ms max ${m.ftMax} ms, ${m.over50} over ` +
        `50 ms, ${m.longTasks} long tasks; GPU ${cell(m.gpuBusy)} % ${cell(m.gpuW)} W ${cell(m.gpuMHz)} MHz, Chrome CPU ` +
        `${cell(m.chromeCpu)} %, the page's main thread ${m.mainBusy} %; scale ${m.scale} ratio ${m.dpr}, ${m.figures} ` +
        `figures, ${m.particles} particles, ${m.heroesInView} heroes and ${m.monstersInView} monsters on screen, ` +
        `${cast} casts; GPU ms a pass ${JSON.stringify(m.passes)}; Chrome CPU by process ${JSON.stringify(m.chromeByType)}; ` +
        `load ${m.load.join(' ')}`
      );
    };

    const want = (name) => !ONLY || ONLY.includes(name);
    try {
      await c.step(`The measured hero (${BUILDS[0]}) on open ground`, async () => {
        await enter(0);
        await heroes[0].page
          .getByRole('button', { name: /Got it/ })
          .first()
          .click({ timeout: 3000 })
          .catch(() => {});
        await topUp();
        return `${SCREEN.width}x${SCREEN.height} at ratio ${SCREEN.dpr}`;
      });
      if (want('alone')) {
        await c.step('alone: one hero on the elite group, Graphics low', async () => {
          start([0]);
          try {
            return await measure('alone', 'low');
          } finally {
            await stop();
          }
        });
      }
      await c.step('Nine more heroes join', async () => {
        for (let i = 1; i < BUILDS.length; i++) await enter(i);
        // The Tamers draw their companions.
        for (const i of [0, 9]) {
          for (let k = 0; k < 3; k++) {
            await c.debug.op(heroes[i].id, 'clearCooldowns');
            await heroes[i].cast(1);
            await sleep(1200);
          }
        }
        return BUILDS.join(', ');
      });
      if (want('standing')) {
        await c.step('standing: ten heroes round the group, nobody casts, Graphics low', () =>
          measure('standing', 'low'),
        );
      }
      start(BUILDS.map((_, i) => i));
      try {
        if (want('fighting')) {
          await c.step('fighting: ten heroes cast, Graphics low', () => measure('fighting', 'low'));
        }
        if (want('fighting-quiet')) {
          const sides = (ms) =>
            Promise.all(heroes.slice(1).map((h) => h.page.evaluate((v) => (globalThis.__frameMs = v), ms)));
          await sides(QUIET_MS);
          await c.step(`fighting-quiet: the same, the others drawing every ${QUIET_MS / 1000} s`, () =>
            measure('fighting-quiet', 'low'),
          );
          await sides(250);
        }
        if (!PHONE && want('fighting-auto')) {
          await c.step(`fighting-auto: the same at Graphics auto pinned at ${PIN.join(':')}`, () =>
            measure('fighting-auto', 'auto'),
          );
        }
      } finally {
        await stop();
      }
    } finally {
      fighting = false;
      host.stop();
      writeFileSync(join(c.report.dir, 'crowd.json'), `${JSON.stringify(out, null, 2)}\n`);
    }
  },
};
