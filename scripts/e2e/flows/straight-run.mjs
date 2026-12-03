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
// The phone scenes (names starting with `far-`) run 3 minutes there and back under what a phone has and this machine has
// not: a slowed worker, frames that miss the display's refresh, a 4G link (lib/link.mjs), WebKit. `far-gate` runs through a
// road gate again and again with the finger never moving. Each also reads the page's own performance report, with the
// causes it counted (`hitchCauses`).
//   RUN_SCENES=<name regex>   RUN_MS=75000   RUN_LABEL=<name>   RUN_PROFILE=1 (a CPU profile a scene)
//   RUN_SIMULATOR=<udid> (the `far-ios` scenes: Safari in that iOS Simulator)
//   RUN_TRACE=1 (a Chrome trace a scene)   RUN_SERIES=1 (every frame, a file a scene)   RUN_STRICT=0 (only measure)
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { Account } from '../lib/api.mjs';
import { Player } from '../lib/browser.mjs';
import { Link, LTE } from '../lib/link.mjs';
import { pathAcross } from '../lib/long-path.mjs';
import { Simulator } from '../lib/simulator.mjs';
import { profileTable, startProfile, startTrace, traceTable } from '../lib/profile.mjs';
import { freePort, ROOT, sleep } from '../lib/stack.mjs';

const require = createRequire(join(ROOT, 'apps/web/package.json'));
const MS = Number(process.env.RUN_MS ?? 0);
/** The game server's public address is a proxy's: clean unless the scene has a `link`. */
const LINK_PORT = await freePort();
const ONLY = new RegExp(process.env.RUN_SCENES ?? '.');
const STRICT = process.env.RUN_STRICT !== '0';
const SIMULATOR = process.env.RUN_SIMULATOR ?? '';
const PHONE = { width: 390, height: 844, dpr: 3, touch: true };
/** A phone held sideways. */
const PHONE_WIDE = { width: 844, height: 390, dpr: 3, touch: true };

/**
 * `zone`, the side the run starts from, the mount (none: on foot), Graphics, the CPU throttle (page and worker), the
 * round trip added (`__debug.net('lag')`), the screen. `hiccups`: at these ms of the run the link is quiet
 * (`__debug.net('stall')`) or the game server stands still (SIGSTOP: not on Windows) for that long; `settle`: how long the
 * hero waits before it runs (3 s, 6 s on a slow link).
 * `ms`: how long it runs (75 s), there and back when that is longer than the way. `worker`: the client's worker does
 * everything this many times slower. `late`: one of its timers in 20 is this many ms late (from, to). `busy`: every
 * drawn frame keeps the page busy this many ms more (from, to: evenly spread), so that it misses refreshes as a weak GPU's
 * does. `fps`: the Frame rate setting. `link`: the wire (lib/link.mjs). `browser`: 'webkit' (Playwright's; the stick is
 * held by the mouse there, which it takes as a finger) or 'simulator' (lib/simulator.mjs). `gate`: the run goes to and fro through the gate at this x (z 0).
 * `top`: the longest stand allowed (100 ms), `frame`: the longest frame (50 ms, 100 with `cpu`),
 * `leap`: the biggest leap (units), `stands`: how many stands over 60 ms; both unchecked where not given.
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
  // What a phone has: docs/performance.md "Frame pacing on phones".
  ...[
    { name: 'far-link', link: LTE },
    { name: 'far-bad-link', link: { ...LTE, loss: 0.01, stop: [400, 1500] } },
    { name: 'far-late-worker-4x', cpu: 4, worker: 4, late: [20, 150], stands: 90 },
    { name: 'far-slow-worker-6x', cpu: 6, worker: 6 },
    { name: 'far-30-busy', fps: 30, busy: [6, 24] },
    { name: 'far-60-busy', busy: [4, 30] },
    {
      name: 'far-30-busy-link-4x',
      fps: 30,
      busy: [6, 24],
      cpu: 4,
      worker: 4,
      late: [20, 150],
      link: LTE,
      top: 180,
      stands: 110,
    },
    { name: 'far-gate', zone: [0, 0], gate: 512, graphics: 'auto', cpu: 4, link: LTE },
    { name: 'far-webkit', browser: 'webkit' },
    { name: 'far-webkit-30-busy-link', browser: 'webkit', frame: 100, fps: 30, busy: [6, 24], link: LTE },
    { name: 'far-ios', browser: 'simulator', frame: 500, top: 500, link: LTE },
    { name: 'far-ios-30-busy', browser: 'simulator', frame: 500, top: 500, fps: 30, busy: [6, 24], link: LTE },
  ].map((s) => ({
    zone: [1, -1],
    from: 'w',
    mount: true,
    graphics: 'low',
    screen: PHONE,
    ms: 180_000,
    leap: 0.6,
    stands: 20,
    ...s,
  })),
];

/**
 * In the client's worker, before its own work: its timers and messages cost `rate` times as much, and one timer in 20 is
 * late by `late` (from, to) ms, as a thread that a phone with few cores puts off.
 */
function slowWorker([rate, late]) {
  const g = /** @type {any} */ (globalThis);
  let seed = 3;
  const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  const slow = (f, timer) => {
    // The mean cost of this handler (ms): the extra time goes before the work, as the result of slow work comes late.
    let mean = 0;
    return function (...a) {
      const t = g.performance.now();
      const put = late && timer && random() < 0.05 ? late[0] + (late[1] - late[0]) * random() : 0;
      const until = t + mean * (rate - 1) + put;
      while (g.performance.now() < until);
      const t1 = g.performance.now();
      const r = f.apply(this, a);
      mean += (g.performance.now() - t1 - mean) * 0.1;
      return r;
    };
  };
  const timeout = g.setTimeout;
  const known = new WeakMap();
  g.setTimeout = (f, ms, ...a) => {
    let s = known.get(f);
    if (!s) known.set(f, (s = slow(f, true)));
    return timeout(s, ms, ...a);
  };
  const on = Object.getOwnPropertyDescriptor(g.WebSocket.prototype, 'onmessage');
  Object.defineProperty(g.WebSocket.prototype, 'onmessage', {
    ...on,
    set(f) {
      on.set.call(this, f && slow(f, false));
    },
  });
}

/**
 * In the page, before its own scripts: `__drawnAt` is the rAF time of the last tick that drew (the frame cap skips some),
 * `__work` the page's own time in it (ms, the GPU's is not in it), and a tick that drew keeps the page busy for `lo` to `hi` ms more while the run is on.
 */
function watchDraws([lo, hi]) {
  const g = /** @type {any} */ (globalThis);
  let drew = false;
  g.__drawnAt = 0;
  let seed = 1;
  const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
  for (const name of ['drawElements', 'drawArrays', 'drawElementsInstanced', 'drawArraysInstanced']) {
    const draw = g.WebGL2RenderingContext.prototype[name];
    g.WebGL2RenderingContext.prototype[name] = function (...a) {
      drew = true;
      return draw.apply(this, a);
    };
  }
  const raf = g.requestAnimationFrame.bind(g);
  g.requestAnimationFrame = (f) =>
    raf((now) => {
      drew = false;
      const t = g.performance.now();
      f(now);
      if (!drew) return;
      g.__drawnAt = now;
      g.__work = g.performance.now() - t;
      if (!g.__run?.on || !hi) return;
      const until = g.performance.now() + lo + (hi - lo) * random();
      while (g.performance.now() < until);
    });
}

/** In the page: reads every frame, steers the camera along `path` (the hero runs where it looks). */
function startRun({ path, look, turns }) {
  const g = /** @type {any} */ (globalThis);
  const d = g.__debug;
  const at = new Float64Array(6);
  const s = (g.__run = {
    on: true,
    frames: 0,
    times: [],
    work: [],
    long: [],
    stands: [],
    back: [],
    camStands: [],
    marks: [],
    dist: 0,
    corrections: 0,
    /** How far each drawn frame's step of the hero and of the camera is from the speed of the frame before x its time, and how much the hero slid on the screen along its way (units). */
    heroOff: [],
    /** Every judged frame: when, its time, the hero's step, the camera's, how far apart they are (RUN_SERIES=1 keeps it). */
    series: [],
    camOff: [],
    slide: [],
    /** The farthest a frame's step went past what its time gives at the hero's speed (units). */
    leap: 0,
    /** Each gate passed: how long the hero stood in the new zone before it ran on under the finger that never moved. */
    gates: [],
    /** The frames of the first seconds in each new zone: when, its time, the hero's place, the corrections (RUN_SERIES=1 keeps it). */
    arrivals: [],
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
  // Where the way goes back on itself the hero turns: nothing is judged until it is up to speed again.
  let turn = 0;
  let judgeAt = 0;
  // How far the camera is behind the hero, and the speeds (units a ms) of the hero and the camera in the frame before.
  let lag = 0;
  let speed0 = 0;
  let cam0 = 0;
  // Between two zones; then where and when the hero came into the new one.
  let gone = false;
  let came = null;
  const where = () => ({
    t: Math.round(g.performance.now() - s.t0),
    x: Math.round(at[0]),
    z: Math.round(at[1]),
    d: Math.round(s.dist),
  });
  const frame = () => {
    if (!s.on) return;
    g.requestAnimationFrame(frame);
    // Only the frames that were drawn: the cap skips some refreshes.
    const now = g.__drawnAt;
    if (now === last) return;
    const there = d.pose(at) && (at[0] !== 0 || at[1] !== 0);
    const x = at[0];
    const z = at[1];
    // Through a gate: no pose for a while, or the hero is at the other side of it.
    if (!there || (last && Math.hypot(x - px, z - pz) > 8)) gone = true;
    if (!there) {
      last = 0;
      return;
    }
    if (gone) {
      gone = false;
      last = 0;
      came = { x, z, now };
      judgeAt = now + 5000;
      corr0 = -1;
    }
    if (came && Math.hypot(x - came.x, z - came.z) > 0.5) {
      s.gates.push({ ms: Math.round(now - came.now), ...where() });
      came = null;
    }
    if (corr0 < 0) corr0 = at[4];
    if (last) {
      const ms = now - last;
      const step = Math.hypot(x - px, z - pz);
      if (s.gates.length && now < judgeAt) s.arrivals.push([now - s.t0, ms, x, z, at[4]]);
      const cam = Math.hypot(at[2] - cx, at[3] - cz);
      s.dist += step;
      s.frames++;
      s.times.push(ms);
      s.work.push(g.__work);
      if (ms > 50) s.long.push({ ms: Math.round(ms), ...where() });
      const want = (s.speed * ms) / 1000;
      if (now < judgeAt) {
        best = prog;
        bestAt = now;
        camStand = 0;
      } else if (s.speed && !s.ended) {
        if (cam < want / 4) camStand += ms;
        else {
          if (camStand > 40) s.camStands.push({ ms: Math.round(camStand), ...where() });
          camStand = 0;
        }
        const a = path[Math.max(0, k - 2)];
        const b = path[k];
        const len = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
        const along = ((x - px) * (b[0] - a[0]) + (z - pz) * (b[1] - a[1])) / len;
        const off = Math.hypot(at[2] - x, at[3] - z);
        s.series.push([now - s.t0, ms, along, cam, off]);
        // Against the frame before, for the hero is slower in shallow water and faster on a road.
        if (speed0) {
          s.heroOff.push(Math.abs(along - speed0 * ms));
          s.camOff.push(Math.abs(cam - cam0 * ms));
        }
        speed0 = along / ms;
        cam0 = cam / ms;
        s.slide.push(Math.abs(off - lag));
        lag = off;
        s.leap = Math.max(s.leap, along - want);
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
    while (turn < turns.length && k >= turns[turn]) {
      turn++;
      judgeAt = now + 3500;
    }
    if (k >= end && Math.hypot(path[end][0] - x, path[end][1] - z) < 12 && !s.ended) s.ended = now - s.t0;
    // The near way round: the camera glides to the angle it is given.
    const to = Math.atan2(x - path[k][0], z - path[k][1]);
    yaw += Math.atan2(Math.sin(to - yaw), Math.cos(to - yaw));
    d.camera(look.pitch, look.distance, yaw);
    s.corrections = at[4] - corr0;
    if (now - mark > 1000) {
      mark = now;
      const net = d.probe();
      if (net)
        s.marks.push({ ...where(), rtt: Math.round(net.rttMs), lead: Math.round(net.leadMs), corrections: at[4] });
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

const q2 = (xs, p) => {
  const s = [...xs].sort((a, b) => a - b);
  return s.length ? Math.round(s[Math.min(s.length - 1, Math.floor(p * s.length))] * 1000) / 1000 : 0;
};

export default {
  title: 'A long straight run has no stop: frames, and the hero on them, desktop and phone, several zones.',
  web: 'build',
  env: { GAME_PUBLIC_URL: `ws://127.0.0.1:${LINK_PORT}/play` },
  async run(c) {
    const link = await Link.open(LINK_PORT, c.stack.ports.game);
    const { chromium, webkit } = require('@playwright/test');
    const out = { label: process.env.RUN_LABEL ?? '', rows: [] };
    const tables = [];
    let n = 0;

    for (const scene of SCENES.filter((s) => ONLY.test(s.name) && (SIMULATOR || s.browser !== 'simulator'))) {
      const dir = mkdtempSync(join(tmpdir(), 'straight-run-'));
      const who = `run-${c.suffix}-${++n}@example.test`;
      const account = await new Account(c.stack.apiBase, who, 'en').signIn(c.debug);
      const name = `Run${c.suffix}${'abcdefghijklmnopqrstuvwxyz'[n]}`;
      const character = await account.createCharacter({ name, cls: 'warden' });
      try {
        for (const visit of scene.warm ? ['cold', 'warm'] : ['cold']) {
          await c.step(`${scene.name}, ${visit} profile`, async ({ shot }) => {
            const safari = !!scene.browser;
            const launch = (o) => (safari ? webkit : chromium).launchPersistentContext(dir, o);
            const options = {
              channel: safari ? undefined : (process.env.E2E_CHANNEL ?? 'chrome'),
              headless: process.env.RUN_HEADLESS === '1',
              viewport: { width: scene.screen?.width ?? 1440, height: scene.screen?.height ?? 810 },
              deviceScaleFactor: scene.screen?.dpr ?? 1,
              hasTouch: !!scene.screen,
              isMobile: !!scene.screen,
              locale: 'en-US',
              args: safari
                ? []
                : [
                    '--enable-gpu',
                    '--ignore-gpu-blocklist',
                    '--disable-background-timer-throttling',
                    '--disable-renderer-backgrounding',
                    '--disable-backgrounding-occluded-windows',
                    ...(process.env.E2E_CHROME_ARGS ?? '').split(/\s+/).filter(Boolean),
                  ],
            };
            const context =
              scene.browser === 'simulator' ? await Simulator.open(SIMULATOR, c.stack) : await launch(options);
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
              await context.addInitScript(watchDraws, scene.busy ?? [0, 0]);
              // The page's own reports, as it sends them.
              await context.addInitScript(() => {
                const g = /** @type {any} */ (globalThis);
                g.__reports = [];
                const beacon = g.navigator.sendBeacon?.bind(g.navigator);
                g.navigator.sendBeacon = (url, body) => {
                  const sent = beacon?.(url, body) ?? false;
                  if (String(url).includes('/perf/reports')) g.__reports.push({ sent, body: JSON.parse(body) });
                  return sent;
                };
              });
              const page = context.pages()[0] ?? (await context.newPage());
              p.page = page;
              page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`));
              page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 300)));
              if (scene.worker || scene.late) {
                page.on('worker', (w) =>
                  w.evaluate(slowWorker, [scene.worker ?? 1, scene.late ?? null]).catch((e) => errors.push(String(e))),
                );
              }
              const cdp = safari ? null : await context.newCDPSession(page);
              if (scene.cpu) await cdp.send('Emulation.setCPUThrottlingRate', { rate: scene.cpu });
              await p.enterGame(180_000);
              await p.skipCutscene(8000);
              if (visit === 'cold') {
                await c.debug.preset(p.id, 'lvl30-geared');
                await p.waitFor('s.hud.level === 30', 30_000);
                if (scene.mount) await c.debug.op(p.id, 'giveItem', { base: 'paper_steed', rarity: 2, equip: true });
              }
              await p.dbg((d, g) => d.graphics(g), scene.graphics);
              // Through a gate: the road along z 0, 110 units on each side.
              const path = scene.gate
                ? Array.from({ length: 111 }, (_, i) => [scene.gate - 110 + i * 2, 0])
                : pathAcross(...scene.zone, scene.from);
              c.assert(path, `a way across ${scene.zone}`);
              const ms = MS || (scene.ms ?? 75_000);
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
              if (scene.fps) await p.dbg((d, fps) => d.frameRate(fps), scene.fps);
              // There and back, as often as the time may take; the first points are behind the hero.
              const way = path.slice(4);
              const turns = [];
              for (let there = path.slice(4); scene.ms && way.length * 2 < (ms / 1000) * 20;) {
                there = [...there].reverse();
                turns.push(way.length);
                way.push(...there);
              }
              link.set(scene.link ?? null);
              // The finger or the key goes down and stays.
              let letGo;
              if (scene.screen) {
                const box = await page.locator('[data-testid=touch-stick]').boundingBox();
                const at = { x: Math.round(box.x + box.width * 0.4), y: Math.round(box.y + box.height * 0.6), id: 0 };
                if (safari) {
                  await page.mouse.move(at.x, at.y);
                  await page.mouse.down();
                  await page.mouse.move(at.x, at.y - 60, { steps: 4 });
                  letGo = () => page.mouse.up();
                } else {
                  const touch = (type, pts) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: pts });
                  await touch('touchStart', [at]);
                  for (const up of [10, 25, 40, 60]) await touch('touchMove', [{ ...at, y: at.y - up }]);
                  letGo = () => touch('touchEnd', []);
                }
              } else {
                await page.keyboard.down('KeyW');
                letGo = () => page.keyboard.up('KeyW');
              }
              const profile = process.env.RUN_PROFILE === '1' ? await startProfile(page) : null;
              const trace = process.env.RUN_TRACE === '1' ? await startTrace(context.browser(), page) : null;
              await p.dbg((d) => d.hitches('reset'));
              const { yaw } = await p.probe();
              await page.evaluate(
                ([path, turns, yaw]) =>
                  globalThis.__startRun({ path, turns, look: { pitch: 0.8, distance: 15.5, yaw } }),
                [way, turns, yaw],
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
              while (Date.now() - t0 < ms && !(await page.evaluate(() => globalThis.__run.ended))) await sleep(1000);
              const r = await page.evaluate(() => {
                const s = globalThis.__run;
                s.on = false;
                return s;
              });
              timers.forEach(clearTimeout);
              await letGo();
              // As a page that is put away: the report goes when one is due (3 minutes of play).
              const reports = await page.evaluate(() => {
                globalThis.dispatchEvent(new Event('pagehide'));
                return globalThis.__reports;
              });
              const stops = link.stops;
              link.set(null);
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
                p95: q(r.times, 0.95),
                p99: q(r.times, 0.99),
                longest: Math.round(Math.max(...r.times)),
                work50: q(r.work, 0.5),
                work99: q(r.work, 0.99),
                workMax: q(r.work, 1),
                over50: r.long.length,
                over100: r.long.filter((l) => l.ms > 100).length,
                longestStand: Math.max(0, ...r.stands.map((x) => x.ms)),
                stands: r.stands,
                leap: Math.round(r.leap * 100) / 100,
                gates: r.gates,
                report: reports.at(-1)?.body ?? null,
                stepsBack: r.back.length,
                back: r.back.slice(0, 50),
                camStands: r.camStands,
                corrections: r.corrections,
                heroOff95: q2(r.heroOff, 0.95),
                heroOffMax: q2(r.heroOff, 1),
                camOff95: q2(r.camOff, 0.95),
                slide95: q2(r.slide, 0.95),
                slideMax: q2(r.slide, 1),
                linkStops: stops.length,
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
              if (process.env.RUN_SERIES === '1') {
                writeFileSync(join(c.report.dir, `${scene.name}-${visit}.series.json`), JSON.stringify(r.series));
                if (scene.gate)
                  writeFileSync(join(c.report.dir, `${scene.name}-${visit}.arrivals.json`), JSON.stringify(r.arrivals));
              }
              writeFileSync(join(c.report.dir, 'straight-run.json'), `${JSON.stringify(out, null, 1)}\n`);
              const said =
                `${row.distance} units in ${row.seconds} s at ${row.speed}; longest frame ${row.longest} ms, ${row.over50} over 50 ms; ` +
                `the hero's longest stand ${row.longestStand} ms (${r.stands.length} over 60 ms), biggest leap ${row.leap}, ${row.stepsBack} steps back, ${row.corrections} corrections` +
                (scene.gate ? `; gates ${r.gates.map((x) => x.ms).join(', ')} ms` : '') +
                (row.report ? `; the page counted ${JSON.stringify(row.report.hitchCauses ?? {})}` : '');
              console.log(`    ${said}`);
              if (STRICT) {
                const top = scene.frame ?? (scene.cpu ? 100 : 50);
                const stand = scene.top ?? 100;
                c.assert(row.longest <= top, `a frame of ${row.longest} ms (${top} at most); ${said}`);
                c.assert(
                  row.longestStand <= stand,
                  `the hero stood ${row.longestStand} ms (${stand} at most); ${said}`,
                );
                if (scene.leap)
                  c.assert(row.leap <= scene.leap, `a leap of ${row.leap} (${scene.leap} at most); ${said}`);
                if (scene.stands)
                  c.assert(
                    r.stands.length <= scene.stands,
                    `${r.stands.length} stands (${scene.stands} at most); ${said}`,
                  );
                if (scene.gate) {
                  c.assert(r.gates.length > 0, `no gate was passed; ${said}`);
                  const held = Math.max(...r.gates.map((x) => x.ms));
                  c.assert(
                    held < 1500,
                    `the finger stayed down and the hero stood ${held} ms in the new zone; ${said}`,
                  );
                }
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
    link.close();
    c.report.note(
      [
        '| Scene | profile | units | longest frame ms | work p50 / p99 / max ms | over 50 / 100 ms | longest stand ms | stands | biggest leap | steps back | corrections | counted by the page |',
        '| --- | --- | --: | --: | --: | --: | --: | --: | --: | --: | --: | --- |',
        ...out.rows.map(
          (r) =>
            `| ${r.scene} | ${r.visit} | ${r.distance} | ${r.longest} | ${r.work50} / ${r.work99} / ${r.workMax} | ${r.over50} / ${r.over100} | ${r.longestStand} | ${r.stands.length} | ${r.leap} | ${r.stepsBack} | ${r.corrections} | ${JSON.stringify(r.report?.hitchCauses ?? {}).replace(/["{}]/g, '')} |`,
        ),
        '',
        ...tables,
      ].join('\n'),
    );
  },
};
