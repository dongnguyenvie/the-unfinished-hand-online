// Does a long straight run stop (docs/performance.md "A long straight run")? A level 30 hero in god mode runs across a
// zone without letting go, on real keys (or a finger held on the stick), along a way that nothing blocks
// (lib/long-path.mjs); the camera turns the run where the way bends. Every frame two things are read apart:
//   - the frame's own time: a long one is a picture that froze (frame hitch);
//   - the drawn hero's way: the time in which it came no farther is a run that stands while the frames go on (position
//     hitch), whether it is drawn in place or goes over the same step again and again; and each step back. The camera's
//     step likewise.
// Each hitch has its time, the place and the distance run, so that the same place, distance or clock interval shows.
// Results to `straight-run.json` and the table in the report. Headed Chrome on the real GPU, one browser per scene with
// a new profile (a cold shader cache); a scene with `warm` runs again on the same profile.
//   RUN_SCENES=<name regex>   RUN_MS=75000   RUN_LABEL=<name>   RUN_PROFILE=1 (a CPU profile a scene)
//   RUN_TRACE=1 (a Chrome trace a scene)   RUN_STRICT=0 (only measure)
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { Account } from '../lib/api.mjs';
import { Player } from '../lib/browser.mjs';
import { pathAcross } from '../lib/long-path.mjs';
import { profileTable, startProfile, startTrace, traceTable } from '../lib/profile.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';

const require = createRequire(join(ROOT, 'apps/web/package.json'));
const MS = Number(process.env.RUN_MS ?? 75_000);
const ONLY = new RegExp(process.env.RUN_SCENES ?? '.');
const STRICT = process.env.RUN_STRICT !== '0';
const PHONE = { width: 390, height: 844, dpr: 3, touch: true };
/** A phone held sideways. */
const PHONE_WIDE = { width: 844, height: 390, dpr: 3, touch: true };

/**
 * `zone`, the side the run starts from, the mount (none: on foot), Graphics, the CPU throttle (page and worker), the
 * round trip added (`__debug.net('lag')`), the screen. `hiccups`: at these ms of the run the link is quiet
 * (`__debug.net('stall')`) or the game server stands still (SIGSTOP: not on Windows) for that long; `settle`: how long the
 * hero waits before it runs (3 s, 6 s on a slow link).
 */
const SCENES = [
  { name: 'hearthmere-w-mount-low', zone: [0, 0], from: 'w', mount: true, graphics: 'low', warm: true },
  { name: 'hearthmere-n-foot-low', zone: [0, 0], from: 'n', graphics: 'low' },
  { name: 'hearthmere-s-mount-auto', zone: [0, 0], from: 's', mount: true, graphics: 'auto' },
  { name: 'larkmeadow-e-mount-low-4x', zone: [0, -1], from: 'e', mount: true, graphics: 'low', cpu: 4 },
  { name: 'larkmeadow-n-mount-auto-6x', zone: [0, -1], from: 'n', mount: true, graphics: 'auto', cpu: 6 },
  { name: 'kitefield-w-mount-low-6x', zone: [1, -1], from: 'w', mount: true, graphics: 'low', cpu: 6 },
  { name: 'kitefield-s-foot-auto-4x', zone: [1, -1], from: 's', graphics: 'auto', cpu: 4 },
  {
    name: 'phone-hearthmere-e-mount-auto-4x',
    zone: [0, 0],
    from: 'e',
    mount: true,
    graphics: 'auto',
    cpu: 4,
    screen: PHONE,
    warm: true,
  },
  { name: 'phone-larkmeadow-w-foot-low-6x', zone: [0, -1], from: 'w', graphics: 'low', cpu: 6, screen: PHONE },
  {
    name: 'phone-wide-kitefield-n-mount-low-4x',
    zone: [1, -1],
    from: 'n',
    mount: true,
    graphics: 'low',
    cpu: 4,
    screen: PHONE_WIDE,
  },
  // The two that stopped it (docs/decisions.md "A run stopped when the clock corrected itself"): the link quiet for a
  // moment soon after the zone change, and the server's thread late.
  {
    name: 'phone-kitefield-w-mount-low-4x-quiet',
    zone: [1, -1],
    from: 'w',
    mount: true,
    graphics: 'low',
    cpu: 4,
    screen: PHONE,
    lag: 60,
    settle: 300,
    hiccups: [
      [300, 'link', 900],
      [25_000, 'link', 900],
      [45_000, 'link', 900],
    ],
  },
  {
    name: 'phone-hearthmere-w-mount-low-4x-server-late',
    zone: [0, 0],
    from: 'w',
    mount: true,
    graphics: 'low',
    cpu: 4,
    screen: PHONE,
    lag: 60,
    hiccups: [
      [12_000, 'server', 700],
      [35_000, 'server', 1000],
      [55_000, 'server', 300],
    ],
  },
  {
    name: 'larkmeadow-w-foot-low-server-late',
    zone: [0, -1],
    from: 'w',
    graphics: 'low',
    hiccups: [
      [12_000, 'server', 700],
      [35_000, 'server', 1000],
      [55_000, 'server', 300],
    ],
  },
];

/** In the page: reads every frame, steers the camera along `path` (the hero runs where it looks). */
function startRun({ path, look }) {
  const g = /** @type {any} */ (globalThis);
  const d = g.__debug;
  const at = new Float64Array(6);
  const s = (g.__run = {
    on: true,
    frames: 0,
    times: [],
    long: [],
    stands: [],
    back: [],
    camStands: [],
    marks: [],
    dist: 0,
    corrections: 0,
    ended: 0,
    t0: g.performance.now(),
  });
  // Set by the flow once the run is up to speed (the mount's speed is rolled with its gear).
  s.speed = 0;
  let last = 0;
  let k = 0;
  let px = 0;
  let pz = 0;
  let cx = 0;
  let cz = 0;
  let prog = 0;
  let best = 0;
  let bestAt = 0;
  let camStand = 0;
  let corr0 = -1;
  let mark = 0;
  let yaw = look.yaw;
  const end = path.length - 1;
  const where = () => ({
    t: Math.round(g.performance.now() - s.t0),
    x: Math.round(at[0]),
    z: Math.round(at[1]),
    d: Math.round(s.dist),
  });
  const frame = (now) => {
    if (!s.on) return;
    g.requestAnimationFrame(frame);
    d.pose(at);
    const x = at[0];
    const z = at[1];
    if (corr0 < 0) corr0 = at[4];
    if (last) {
      const ms = now - last;
      const step = Math.hypot(x - px, z - pz);
      const cam = Math.hypot(at[2] - cx, at[3] - cz);
      s.dist += step;
      s.frames++;
      s.times.push(ms);
      if (ms > 50) s.long.push({ ms: Math.round(ms), ...where() });
      const want = (s.speed * ms) / 1000;
      if (s.speed && !s.ended) {
        if (cam < want / 4) camStand += ms;
        else {
          if (camStand > 40) s.camStands.push({ ms: Math.round(camStand), ...where() });
          camStand = 0;
        }
        const a = path[Math.max(0, k - 2)];
        const b = path[k];
        const len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
        const along = ((x - px) * (b[0] - a[0]) + (z - pz) * (b[1] - a[1])) / len;
        if (along < -0.02) s.back.push({ by: Math.round(-along * 100) / 100, ...where() });
        // Farther than it ever was: the time since the last such frame is how long the run stood (in place, or going
        // over the same step again).
        prog += along;
        if (prog > best + 0.04) {
          const ms = now - bestAt;
          if (bestAt && ms > 60)
            s.stands.push({ ms: Math.round(ms), leap: Math.round((prog - best) * 100) / 100, ...where() });
          best = prog;
          bestAt = now;
        }
      }
    }
    // The point about 12 units on.
    while (k < end && Math.hypot(path[k][0] - x, path[k][1] - z) < 12) k++;
    if (k >= end && Math.hypot(path[end][0] - x, path[end][1] - z) < 12 && !s.ended) s.ended = now - s.t0;
    // The near way round: the camera glides to the angle it is given.
    const to = Math.atan2(x - path[k][0], z - path[k][1]);
    yaw += Math.atan2(Math.sin(to - yaw), Math.cos(to - yaw));
    d.camera(look.pitch, look.distance, yaw);
    s.corrections = at[4] - corr0;
    if (now - mark > 1000) {
      mark = now;
      s.marks.push({ ...where(), tick: at[5] });
    }
    last = now;
    px = x;
    pz = z;
    cx = at[2];
    cz = at[3];
  };
  g.requestAnimationFrame(frame);
}

/** The game server's process stands still for `ms`, as on a host that is busy with something else. */
function freezeServer(stack, ms) {
  const { pid } = stack.procs.find((x) => x.name === 'game').p;
  process.kill(pid, 'SIGSTOP');
  setTimeout(() => process.kill(pid, 'SIGCONT'), ms);
}

const q = (xs, p) => {
  const s = [...xs].sort((a, b) => a - b);
  return s.length ? Math.round(s[Math.min(s.length - 1, Math.floor(p * s.length))] * 10) / 10 : 0;
};

export default {
  title: 'A long straight run has no stop: frames, and the hero on them, desktop and phone, several zones.',
  web: 'build',
  async run(c) {
    const { chromium } = require('@playwright/test');
    const out = { label: process.env.RUN_LABEL ?? '', ms: MS, rows: [] };
    const tables = [];
    let n = 0;

    for (const scene of SCENES.filter((s) => ONLY.test(s.name))) {
      const dir = mkdtempSync(join(tmpdir(), 'straight-run-'));
      const who = `run-${c.suffix}-${++n}@example.test`;
      const account = await new Account(c.stack.apiBase, who, 'en').signIn(c.debug);
      const name = `Run${c.suffix}${'abcdefghijklmnopqrstuvwxyz'[n]}`;
      const character = await account.createCharacter({ name, cls: 'warden' });
      try {
        for (const visit of scene.warm ? ['cold', 'warm'] : ['cold']) {
          await c.step(`${scene.name}, ${visit} profile`, async ({ shot }) => {
            const context = await chromium.launchPersistentContext(dir, {
              channel: process.env.E2E_CHANNEL ?? 'chrome',
              headless: process.env.RUN_HEADLESS === '1',
              viewport: { width: scene.screen?.width ?? 1440, height: scene.screen?.height ?? 810 },
              deviceScaleFactor: scene.screen?.dpr ?? 1,
              hasTouch: !!scene.screen,
              isMobile: !!scene.screen,
              locale: 'en-US',
              args: [
                '--enable-gpu',
                '--ignore-gpu-blocklist',
                '--disable-background-timer-throttling',
                '--disable-renderer-backgrounding',
                '--disable-backgrounding-occluded-windows',
                ...(process.env.E2E_CHROME_ARGS ?? '').split(/\s+/).filter(Boolean),
              ],
            });
            const p = new Player({
              browser: null,
              stack: c.stack,
              account,
              character,
              report: c.report,
              name: scene.name,
              locale: 'en',
            });
            p.context = context;
            // The card clicks are a mouse's, which would turn the touch HUD off.
            if (scene.screen) p.query = '&touch=1';
            const errors = p.consoleErrors;
            try {
              await context.addInitScript(
                ([entries, graphics]) => {
                  // Once: the page renews its tokens itself.
                  if (localStorage.getItem('run.seeded')) return;
                  for (const [k, v] of Object.entries(entries)) localStorage.setItem(k, v);
                  localStorage.setItem('run.seeded', '1');
                  localStorage.setItem('debug.hitches', '1');
                  localStorage.setItem('game.cookieNotice', '1');
                  localStorage.setItem('mmo.install_hint', '1');
                  localStorage.setItem('game.lang', 'en');
                  localStorage.setItem('run.graphics', graphics);
                },
                [account.storage(), scene.graphics],
              );
              const page = context.pages()[0] ?? (await context.newPage());
              p.page = page;
              page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
              page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)));
              const cdp = await context.newCDPSession(page);
              if (scene.cpu) await cdp.send('Emulation.setCPUThrottlingRate', { rate: scene.cpu });
              await p.enterGame(180_000);
              await p.skipCutscene(8000);
              if (visit === 'cold') {
                await c.debug.preset(p.id, 'lvl30-geared');
                await p.waitFor('s.hud.level === 30', 30_000);
                if (scene.mount) await c.debug.op(p.id, 'giveItem', { base: 'paper_steed', rarity: 2, equip: true });
              }
              await p.dbg((d, g) => d.graphics(g), scene.graphics);
              const path = pathAcross(...scene.zone, scene.from);
              c.assert(path, `a way across ${scene.zone}`);
              const key = `ow:${scene.zone[0]}:${scene.zone[1]}`;
              if ((await p.snap()).zone.key !== key) {
                await c.debug.op(p.id, 'zone', { zx: scene.zone[0], zz: scene.zone[1], x: path[4][0], z: path[4][1] });
                await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 120_000);
                await sleep(1500);
              }
              await c.debug.op(p.id, 'god', { on: true });
              await c.debug.op(p.id, 'teleport', { x: path[4][0], z: path[4][1] });
              if (scene.lag) await p.dbg((d, ms) => d.net('lag', ms), scene.lag);
              await p.dbg(
                (d, yaw) => d.camera(0.8, 15.5, yaw),
                Math.atan2(path[4][0] - path[10][0], path[4][1] - path[10][1]),
              );
              await sleep(scene.settle ?? (scene.lag ? 6000 : 3000));

              await page.evaluate(
                (src) => (globalThis.__startRun = new Function(`return ${src}`)()),
                startRun.toString(),
              );
              // The finger or the key goes down and stays.
              let letGo;
              if (scene.screen) {
                const box = await page.locator('[data-testid=touch-stick]').boundingBox();
                const at = { x: Math.round(box.x + box.width * 0.4), y: Math.round(box.y + box.height * 0.6), id: 0 };
                const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts });
                await touch('touchStart', [at]);
                for (const up of [10, 25, 40, 60]) await touch('touchMove', [{ ...at, y: at.y - up }]);
                letGo = () => touch('touchEnd', []);
              } else {
                await page.keyboard.down('KeyW');
                letGo = () => page.keyboard.up('KeyW');
              }
              const profile = process.env.RUN_PROFILE === '1' ? await startProfile(page) : null;
              const trace = process.env.RUN_TRACE === '1' ? await startTrace(context.browser(), page) : null;
              await p.dbg((d) => d.hitches('reset'));
              const { yaw } = await p.probe();
              await page.evaluate(
                ([path, yaw]) => globalThis.__startRun({ path, look: { pitch: 0.8, distance: 15.5, yaw } }),
                [path.slice(4), yaw],
              );
              await sleep(1500);
              const speed = (await p.probe()).moveSpeed;
              await page.evaluate((v) => (globalThis.__run.speed = v), speed);
              const t0 = Date.now();
              const timers = (scene.hiccups ?? []).map(([at, who, ms]) =>
                setTimeout(() => {
                  if (who === 'link') p.dbg((d, x) => d.net('stall', x), ms).catch(() => {});
                  else freezeServer(c.stack, ms);
                }, at),
              );
              while (Date.now() - t0 < MS && !(await page.evaluate(() => globalThis.__run.ended))) await sleep(1000);
              const r = await page.evaluate(() => {
                const s = globalThis.__run;
                s.on = false;
                return s;
              });
              timers.forEach(clearTimeout);
              await letGo();
              await sleep(800);
              const h = await p.dbg((d) => d.hitches());
              const probe = await p.probe();
              if (profile)
                tables.push(
                  profileTable(`${scene.name} ${visit}`, await profile.stop(c.report.dir, `${scene.name}-${visit}`)),
                );
              if (trace)
                tables.push(
                  traceTable(`${scene.name} ${visit}`, await trace.stop(c.report.dir, `${scene.name}-${visit}`)),
                );
              await shot(p, visit);
              const row = {
                scene: scene.name,
                visit,
                seconds: Math.round((Date.now() - t0) / 1000),
                distance: Math.round(r.dist),
                speed: Math.round(speed * 10) / 10,
                frames: r.frames,
                p50: q(r.times, 0.5),
                p99: q(r.times, 0.99),
                longest: Math.round(Math.max(...r.times)),
                over50: r.long.length,
                over100: r.long.filter((l) => l.ms > 100).length,
                longestStand: Math.max(0, ...r.stands.map((x) => x.ms)),
                stands: r.stands,
                stepsBack: r.back.length,
                back: r.back.slice(0, 50),
                camStands: r.camStands,
                corrections: r.corrections,
                long: r.long,
                hitches: h.log,
                firstDraws: h.firstDraws.slice(-20),
                marks: r.marks,
                rtt: Math.round(probe.rttMs),
                lead: Math.round(probe.leadMs),
                tier: probe.tier,
                errors: errors.slice(0, 5),
              };
              out.rows.push(row);
              writeFileSync(join(c.report.dir, 'straight-run.json'), `${JSON.stringify(out, null, 1)}\n`);
              const said =
                `${row.distance} units in ${row.seconds} s at ${row.speed}; longest frame ${row.longest} ms, ${row.over50} over 50 ms; ` +
                `the hero's longest stand ${row.longestStand} ms (${r.stands.length} over 60 ms), ${row.stepsBack} steps back, ${row.corrections} corrections`;
              console.log(`    ${said}`);
              if (STRICT) {
                const top = scene.cpu ? 100 : 50;
                c.assert(row.longest <= top, `a frame of ${row.longest} ms (${top} at most); ${said}`);
                c.assert(row.longestStand <= 100, `the hero stood ${row.longestStand} ms; ${said}`);
              }
              return said;
            } finally {
              await context.close().catch(() => {});
            }
          });
        }
      } finally {
        rmSync(dir, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
      }
    }
    c.report.note(
      [
        '| Scene | profile | units | longest frame ms | over 50 / 100 ms | longest stand ms | stands | steps back | corrections |',
        '| --- | --- | --: | --: | --: | --: | --: | --: | --: |',
        ...out.rows.map(
          (r) =>
            `| ${r.scene} | ${r.visit} | ${r.distance} | ${r.longest} | ${r.over50} / ${r.over100} | ${r.longestStand} | ${r.stands.length} | ${r.stepsBack} | ${r.corrections} |`,
        ),
        '',
        ...tables,
      ].join('\n'),
    );
  },
};
