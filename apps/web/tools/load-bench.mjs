// `node apps/web/tools/load-bench.mjs [options]`: the cold-load bench of `/play/` (docs/performance.md, "Windows
// (geekom): sign-in before the world"). Opens the page in a headed Chrome or Edge with a new profile (cold HTTP and
// shader caches) on the machine's GPU and times what a first visit sees: the first paint, the sign-in card shown, the
// sign-in card usable (its first field is the topmost element and enabled), the loading screen and the first world
// frame; with the main thread's long tasks and stalls, every program's link wait and the network waterfall.
//   --url=<page>              (default https://unfinishedhand.birchapps.com/play/?lang=vi)
//   --browser=chrome|msedge   (default chrome)          --runs=1
//   --phone                   a mid phone held sideways: 915 × 412 at pixel ratio 2.625, touch, an Android user agent, CPU 4× slower
//   --net=4g                  Lighthouse's mobile network: 150 ms RTT, 1.6 Mbit/s down, 750 kbit/s up
//   --frames=<s>              then the title's frame intervals for that many seconds (default 10)
//   --gpu                     also prints chrome://gpu's renderer, ANGLE back end and driver
//   --type=<s>                types in the sign-in card's first field once usable, a key every 250 ms (default 20 s);
//                             --pause=<ms> adds a pause that long after every 6th key
//   --shots=<dir>             a JPEG at 1, 2, 4, 8 and 16 s and when each milestone is reached
//   --json=<file>             also writes the result as JSON
/* global document, window, WebGL2RenderingContext, HTMLCanvasElement, requestAnimationFrame, getComputedStyle, MutationObserver, innerWidth, innerHeight, devicePixelRatio -- the callbacks handed to the page run in it */
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

import { chromium } from '@playwright/test';

const args = Object.fromEntries(
  process.argv.slice(2).map((a) => {
    const [k, ...v] = a.replace(/^--/, '').split('=');
    return [k, v.length ? v.join('=') : '1'];
  }),
);
const url = args.url ?? 'https://unfinishedhand.birchapps.com/play/?lang=vi';
const channel = args.browser ?? 'chrome';
const runs = Number(args.runs ?? 1);
const frameS = Number(args.frames ?? 10);
const phone = args.phone === '1';
const pauseMs = Number(args.pause ?? 0);

/** Runs in the page before its scripts: milestones, long tasks, stalls, program links, frames. */
function probe() {
  const w = /** @type {any} */ (window);
  const lb = (w.__lb = {
    at: {},
    long: [],
    loaf: [],
    stalls: [],
    links: [],
    slowCalls: [],
    events: [],
    blocked: 0,
    frames: [],
    perSecond: [],
    maxStall: 0,
  });
  const mark = (k) => {
    if (lb.at[k] === undefined) lb.at[k] = Math.round(performance.now());
  };
  try {
    new PerformanceObserver((l) => {
      for (const e of l.getEntries()) lb.long.push([Math.round(e.startTime), Math.round(e.duration)]);
    }).observe({ type: 'longtask', buffered: true });
    new PerformanceObserver((l) => {
      for (const e of l.getEntries()) {
        const s = e.scripts?.[0];
        lb.loaf.push([
          Math.round(e.startTime),
          Math.round(e.duration),
          Math.round(e.blockingDuration ?? 0),
          s ? `${s.invoker ?? ''} ${(s.sourceURL ?? '').split('/').pop()}:${s.sourceFunctionName ?? ''}` : '',
        ]);
      }
    }).observe({ type: 'long-animation-frame', buffered: true });
    new PerformanceObserver((l) => {
      for (const e of l.getEntries()) if (e.name === 'first-contentful-paint') lb.at.fcp = Math.round(e.startTime);
    }).observe({ type: 'paint', buffered: true });
    // Key presses in the sign-in card: from the key to the next paint (Event Timing), what typing feels like.
    new PerformanceObserver((l) => {
      for (const e of l.getEntries())
        if (e.name === 'keydown') lb.events.push([Math.round(e.startTime), Math.round(e.duration)]);
    }).observe({ type: 'event', buffered: true, durationThreshold: 16 });
  } catch {
    // An older browser: no long-task entries.
  }
  const proto = WebGL2RenderingContext.prototype;
  const get = proto.getProgramParameter;
  proto.getProgramParameter = function (p, pname) {
    const a = performance.now();
    const v = get.call(this, p, pname);
    const took = performance.now() - a;
    lb.blocked += took;
    if (pname === this.LINK_STATUS) lb.links.push([Math.round(a), Math.round(took)]);
    if (took > 50) lb.slowCalls.push([Math.round(a), Math.round(took), pname]);
    return v;
  };
  for (const name of ['drawArrays', 'drawElements']) {
    const draw = proto[name];
    proto[name] = function (...a) {
      mark('firstDraw');
      return draw.apply(this, a);
    };
  }
  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
    if (kind === 'webgl2') mark('gl');
    return getContext.call(this, kind, ...rest);
  };
  let last = performance.now();
  setInterval(() => {
    const now = performance.now();
    const gap = now - last - 50;
    if (gap > 200) lb.stalls.push([Math.round(last), Math.round(gap)]);
    if (gap > lb.maxStall) lb.maxStall = Math.round(gap);
    last = now;
  }, 50);
  const check = () => {
    const d = document;
    if (d.body && getComputedStyle(d.body).backgroundColor !== 'rgb(27, 35, 48)') mark('pageStyled');
    if (d.querySelector('#app > *, #hud > *')) mark('hud');
    // The loading screen: the first-load screen (`#boot`, client.md §12.3) or, before it, the graphics card.
    const loading = d.querySelector('#boot, .mmo-gfx-loading');
    if (loading) mark('loadingUp');
    else if (lb.at.loadingUp !== undefined) mark('loadingGone');
    // The world drawn and shown: no loading screen, and the canvas not hidden behind the paper (`world-wait`).
    if (!loading && d.body?.classList.contains('titled') && !d.body.classList.contains('world-wait') && lb.at.firstDraw)
      mark('worldShown');
    const card = d.querySelector('[data-testid=auth-card]');
    if (card) {
      mark('authCard');
      const input = card.querySelector('input:not([disabled])');
      if (input) {
        const r = input.getBoundingClientRect();
        const top = d.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
        if (r.width > 0 && (top === input || input.contains(top) || top?.closest?.('label') === input.closest('label')))
          mark('authUsable');
      }
    }
    if (d.querySelector('.mmo-realm-card, .title-card.heroes')) mark('realm');
  };
  new MutationObserver(check).observe(document, { subtree: true, childList: true, attributes: true });
  let lastRaf = 0;
  const raf = (now) => {
    check();
    if (lastRaf && lb.frames.length < 20000) lb.frames.push(Math.round((now - lastRaf) * 10) / 10);
    const s = Math.floor(now / 1000);
    lb.perSecond[s] = (lb.perSecond[s] ?? 0) + 1;
    lastRaf = now;
    requestAnimationFrame(raf);
  };
  requestAnimationFrame(raf);
}

const pct = (xs, p) => {
  if (!xs.length) return 0;
  const s = [...xs].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.floor((p / 100) * s.length))];
};
const sec = (ms) => (ms === undefined ? '–' : (ms / 1000).toFixed(2));

/** What chrome://gpu shows, from the browser's SystemInfo (the GPU, its driver, ANGLE's back end, feature status). */
async function gpuInfo(browser) {
  const cdp = await browser.newBrowserCDPSession();
  const { gpu } = await cdp.send('SystemInfo.getInfo');
  const dev = gpu.devices.find((d) => d.active) ?? gpu.devices[0] ?? {};
  const aux = gpu.auxAttributes ?? {};
  return {
    device: dev.deviceString,
    driver: `${dev.driverVendor ?? ''} ${dev.driverVersion ?? ''}`.trim(),
    glRenderer: aux.glRenderer ?? '',
    angle: aux.displayType ?? '',
    webgl2: gpu.featureStatus?.webgl2 ?? '',
    gpuCompositing: gpu.featureStatus?.gpu_compositing ?? '',
  };
}

async function once(k) {
  // A new temporary profile each run (Playwright's own): cold HTTP and shader caches. The driver's own shader cache
  // (outside the profile) is not cleared.
  const browser = await chromium.launch({
    channel,
    headless: false,
    args: ['--enable-gpu', '--ignore-gpu-blocklist', '--disable-background-timer-throttling'],
  });
  const context = await browser.newContext({
    viewport: phone ? { width: 915, height: 412 } : { width: 1600, height: 900 },
    deviceScaleFactor: phone ? 2.625 : 1,
    isMobile: phone,
    hasTouch: phone,
    userAgent: phone
      ? 'Mozilla/5.0 (Linux; Android 14; Pixel 7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Mobile Safari/537.36'
      : undefined,
  });
  const result = { run: k + 1, browser: `${channel} ${browser.version()}`, phone, net: args.net ?? '' };
  try {
    if (args.gpu === '1' && k === 0) result.gpu = await gpuInfo(browser);
    const page = context.pages()[0] ?? (await context.newPage());
    const cdp = await context.newCDPSession(page);
    await cdp.send('Network.enable');
    if (args.net === '4g') {
      await cdp.send('Network.emulateNetworkConditions', {
        offline: false,
        latency: 150,
        downloadThroughput: (1.6 * 1024 * 1024) / 8,
        uploadThroughput: (750 * 1024) / 8,
      });
    }
    if (phone) await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
    const net = new Map();
    cdp.on('Network.responseReceived', (e) => {
      const h = Object.fromEntries(Object.entries(e.response.headers).map(([a, b]) => [a.toLowerCase(), b]));
      net.set(e.requestId, {
        url: e.response.url.replace(/^https?:\/\/[^/]+/, ''),
        type: e.type,
        status: e.response.status,
        cache: h['cache-control'] ?? '',
        enc: h['content-encoding'] ?? '',
        start: e.response.timing ? Math.round(e.response.timing.requestTime * 1000) : 0,
      });
    });
    cdp.on('Network.loadingFinished', (e) => {
      const r = net.get(e.requestId);
      if (r) {
        r.bytes = e.encodedDataLength;
        r.end = Math.round(e.timestamp * 1000);
      }
    });
    const errors = [];
    page.on('pageerror', (e) => errors.push(e.message.slice(0, 200)));
    page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 200)));
    // The cookie notice and the phone's install guide (once per device) are taken as seen: the card is measured.
    await context.addInitScript(() => {
      localStorage.setItem('game.cookieNotice', '1');
      localStorage.setItem('mmo.install_hint', '1');
    });
    await context.addInitScript(probe);
    const shotsDir = args.shots ? join(args.shots, `${channel}${phone ? '-phone' : ''}-${k + 1}`) : '';
    if (shotsDir) mkdirSync(shotsDir, { recursive: true });
    const shot = async (label) => {
      if (!shotsDir) return;
      await page
        .screenshot({ path: join(shotsDir, `${label}.jpg`), type: 'jpeg', quality: 55, timeout: 8000 })
        .catch(() => {});
    };
    const t0 = Date.now();
    await page.goto(url, { waitUntil: 'commit' });
    // Typing in the sign-in card from the moment it is usable, while the page goes on loading: one key every 250 ms
    // (--type seconds, default 20; --pause adds pauses).
    const typeS = Number(args.type ?? 20);
    const typeIn = async () => {
      const input = page.locator('[data-testid=auth-card] input:not([disabled])').first();
      await input.click({ timeout: 30_000 });
      const keys = [];
      const tType = Date.now();
      result.typingFrom = tType - t0;
      for (let i = 0; Date.now() - tType < typeS * 1000; i++) {
        const a = Date.now();
        await page.keyboard.press(i % 12 === 11 ? 'Backspace' : 'a');
        keys.push(Date.now() - a);
        // --pause=<ms>: a pause that long after every 6th key (a player reading, thinking), else none.
        await page.waitForTimeout(pauseMs && i % 6 === 5 ? pauseMs : 250);
      }
      result.typingTo = Date.now() - t0;
      const ev = await page.evaluate(() => /** @type {any} */ (window).__lb.events);
      result.keyEvents = ev;
      result.typing = {
        keys: keys.length,
        // Event Timing reports only events over 16 ms; the rest were faster.
        over16: ev.length,
        p50: pct(
          ev.map((e) => e[1]),
          50,
        ),
        p95: pct(
          ev.map((e) => e[1]),
          95,
        ),
        worst: Math.max(0, ...ev.map((e) => e[1])),
        over200: ev.filter((e) => e[1] > 200).length,
        dispatchWorst: Math.max(...keys),
      };
    };
    let typing = null;
    let typed = typeS <= 0;
    const timed = [1, 2, 4, 8, 16];
    const seen = new Set();
    const limit = Number(args.timeout ?? 180) * 1000;
    let lb;
    for (;;) {
      await page.waitForTimeout(100);
      const el = Date.now() - t0;
      lb = await page.evaluate(() => /** @type {any} */ (window).__lb).catch(() => null);
      if (!typing && !typed && lb?.at.authUsable !== undefined) {
        typing = typeIn()
          .catch((e) => (result.typingError = String(e).slice(0, 200)))
          .finally(() => (typed = true));
      }
      if (shotsDir) {
        for (const s of timed) {
          if (el >= s * 1000 && !seen.has(`t${s}`)) {
            seen.add(`t${s}`);
            await shot(`at-${String(s).padStart(2, '0')}s`);
          }
        }
        for (const m of ['authCard', 'authUsable', 'firstDraw', 'loadingGone', 'worldShown']) {
          if (lb?.at[m] !== undefined && !seen.has(m)) {
            seen.add(m);
            await shot(m);
          }
        }
      }
      const loaded =
        lb && lb.at.loadingGone !== undefined && (lb.at.authUsable !== undefined || lb.at.realm !== undefined);
      if (loaded && lb.at.worldShown !== undefined && (typed || lb.at.authUsable === undefined)) break;
      if (el > limit) {
        result.timedOut = true;
        break;
      }
    }
    if (typing) await typing;
    // Frames on the title once the world is drawn.
    await page.evaluate(() => /** @type {any} */ (window.__lb.frames = []));
    await page.waitForTimeout(frameS * 1000);
    lb = await page.evaluate(() => /** @type {any} */ (window).__lb);
    const nav = await page.evaluate(() => {
      const n = /** @type {PerformanceNavigationTiming} */ (performance.getEntriesByType('navigation')[0]);
      return { ttfb: Math.round(n.responseStart), domContentLoaded: Math.round(n.domContentLoadedEventEnd) };
    });
    result.renderer = await page.evaluate(() => {
      const gl = /** @type {HTMLCanvasElement} */ (document.querySelector('canvas'))?.getContext('webgl2');
      const info = gl?.getExtension('WEBGL_debug_renderer_info');
      return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '';
    });
    result.screen = await page.evaluate(() => ({
      w: innerWidth,
      h: innerHeight,
      dpr: devicePixelRatio,
      canvas: [document.querySelector('canvas')?.width, document.querySelector('canvas')?.height],
      isolated: globalThis.crossOriginIsolated,
    }));
    result.at = { ...lb.at, ...nav };
    const f = lb.frames;
    result.frames = {
      n: f.length,
      fps: f.length ? Math.round((f.length / (f.reduce((a, b) => a + b, 0) / 1000)) * 10) / 10 : 0,
      p50: pct(f, 50),
      p95: pct(f, 95),
      p99: pct(f, 99),
      worst: f.length ? Math.max(...f) : 0,
    };
    result.longTasks = lb.long;
    result.longTaskMs = lb.long.reduce((a, [, d]) => a + d, 0);
    result.loaf = lb.loaf.filter(([, d]) => d > 100).slice(0, 40);
    result.stalls = lb.stalls;
    result.maxStall = lb.maxStall;
    result.links = {
      n: lb.links.length,
      blockedMs: Math.round(lb.blocked),
      worst: Math.max(0, ...lb.slowCalls.map((l) => l[1])),
    };
    result.slowCalls = lb.slowCalls;
    result.perSecond = Array.from(lb.perSecond, (v) => v ?? 0);
    const first = Math.min(...[...net.values()].map((r) => r.start).filter(Boolean));
    result.network = [...net.values()]
      .filter((r) => r.bytes !== undefined)
      .map((r) => ({ ...r, start: r.start - first, end: r.end - first }))
      .sort((a, b) => a.start - b.start);
    result.bytes = result.network.reduce((a, r) => a + (r.bytes ?? 0), 0);
    result.errors = errors.slice(0, 10);
  } finally {
    await browser.close().catch(() => {});
  }
  return result;
}

const all = [];
for (let k = 0; k < runs; k++) {
  const r = await once(k);
  all.push(r);
  const a = r.at;
  console.log(
    `${r.browser}${r.phone ? ' phone' : ''}${r.net ? ` ${r.net}` : ''} run ${r.run}: ttfb ${sec(a.ttfb)} s, paint ${sec(a.fcp)} s, ` +
      `styled ${sec(a.pageStyled)} s, HUD ${sec(a.hud)} s, sign-in shown ${sec(a.authCard)} s, usable ${sec(a.authUsable)} s, ` +
      `loading ${sec(a.loadingUp)}–${sec(a.loadingGone)} s, first draw ${sec(a.firstDraw)} s, world shown ${sec(a.worldShown)} s, realm ${sec(a.realm)} s${r.timedOut ? ' (TIMED OUT)' : ''}`,
  );
  console.log(
    `  ${r.renderer} ${r.screen.w}×${r.screen.h} dpr ${r.screen.dpr} canvas ${r.screen.canvas.join('×')}; ` +
      `${(r.bytes / 1024).toFixed(0)} KB over the wire; long tasks ${r.longTasks.length} (${r.longTaskMs} ms), ` +
      `worst stall ${r.maxStall} ms; ${r.links.n} links, ${r.links.blockedMs} ms waited (worst ${r.links.worst} ms)`,
  );
  console.log(
    `  title frames: ${r.frames.fps} fps, p50 ${r.frames.p50} p95 ${r.frames.p95} p99 ${r.frames.p99} worst ${r.frames.worst} ms`,
  );
  if (r.typing)
    console.log(
      `  typing in the sign-in card ${sec(r.typingFrom)}–${sec(r.typingTo)} s: ${r.typing.keys} keys, ${r.typing.over16} over 16 ms (p50 ${r.typing.p50}, p95 ${r.typing.p95}, worst ${r.typing.worst} ms), ${r.typing.over200} over 200 ms`,
    );
  console.log(`  frames each second: ${r.perSecond.join(' ')}`);
  if (r.gpu) console.log('  gpu:', JSON.stringify(r.gpu));
  if (r.errors.length) console.log('  errors:', r.errors.join(' | '));
}
if (args.json) {
  mkdirSync(dirname(args.json), { recursive: true });
  writeFileSync(args.json, JSON.stringify(all, null, 2));
}
