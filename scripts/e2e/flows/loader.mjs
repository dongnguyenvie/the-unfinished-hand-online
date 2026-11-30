// The first-load screen (client.md §12.3) on the production build: a cold first visit over slow 4G (the screen on the
// first paint within 500 ms of the page's first byte, the % only rising, to 100, then the sign-in card), the frames of
// its bar as a GIF, the screen at 1280x720, 1920x1080, 844x390 and 390x844 in Vietnamese and English (upright on a
// phone: the rotate hint after it), rotated mode's host and frame (one screen at a time, turned), a return visit (gone
// before it shows), the failures (a boot file that does not load, no WebGL2, a stall) with Tải lại, reduced motion,
// and Windows Chrome and Edge user agents at 1920x1080.
import { spawnSync } from 'node:child_process';
import { mkdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';

import { sleep } from '../lib/stack.mjs';

/** Chrome's "Slow 4G" preset (DevTools): 562.5 ms of latency, 1.44 Mbit/s down, 675 kbit/s up. */
const SLOW_4G = {
  offline: false,
  latency: 562.5,
  downloadThroughput: (1.6e6 * 0.9) / 8,
  uploadThroughput: (750e3 * 0.9) / 8,
};
const BOOT_JS = '**/assets/mmo-boot-*.js';
const UA = {
  'windows-chrome':
    'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36',
  'windows-edge':
    'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36 Edg/142.0.0.0',
};

/* global document, window, MutationObserver, HTMLCanvasElement */
/** In every frame: when the screen came and went, the first paint, and each % with its time and step. */
function recorder() {
  const w = /** @type {any} */ (window);
  const r = (w.__ld = { vals: [], bootAt: 0, goneAt: 0, paintAt: 0, rot: false, calm: false });
  try {
    new PerformanceObserver((l) => {
      for (const e of l.getEntries()) if (e.name === 'first-paint' && !r.paintAt) r.paintAt = e.startTime;
    }).observe({ type: 'paint', buffered: true });
  } catch {
    /* no paint timing */
  }
  new MutationObserver(() => {
    const boot = document.getElementById('boot');
    if (boot && !r.bootAt) {
      r.bootAt = performance.now();
      // Its script runs after the markup is in: the classes it adds come as changes.
      const look = () => {
        r.rot ||= boot.classList.contains('boot-rot');
        r.calm ||= boot.classList.contains('boot-calm');
      };
      look();
      new MutationObserver(look).observe(boot, { attributes: true, attributeFilter: ['class'] });
      const bar = boot.querySelector('.boot-bar');
      if (bar)
        new MutationObserver(() =>
          r.vals.push([
            Math.round(performance.now()),
            Number(bar.getAttribute('aria-valuenow')),
            boot.querySelector('.boot-step')?.textContent ?? '',
          ]),
        ).observe(bar, { attributes: true, attributeFilter: ['aria-valuenow'] });
    }
    if (r.bootAt && !r.goneAt && !boot) r.goneAt = performance.now();
  }).observe(document, { childList: true, subtree: true });
}

const stats = (page) =>
  page.evaluate(() => {
    const nav = /** @type {PerformanceNavigationTiming} */ (performance.getEntriesByType('navigation')[0]);
    return { .../** @type {any} */ (window).__ld, responseStart: nav?.responseStart ?? 0 };
  });

/** The % only rose and ended at 100. */
function monotonic(vals) {
  let prev = -1;
  for (const [, v] of vals) {
    if (v < prev) return false;
    prev = v;
  }
  return prev === 100;
}

export default {
  title: 'The first-load screen: slow 4G cold, every size and language, rotated mode, a return visit, failures.',
  web: 'build',
  async run(c) {
    const shotsDir = c.report.dir;
    const open = async ({ width = 1280, height = 720, touch = false, lang = 'vi', storage = {}, ...more } = {}) => {
      const context = await c.browser.newContext({
        viewport: { width, height },
        hasTouch: touch,
        isMobile: touch,
        locale: lang === 'vi' ? 'vi-VN' : 'en-US',
        ...more,
      });
      await context.addInitScript(
        (entries) => {
          for (const [k, v] of Object.entries(entries)) localStorage.setItem(k, v);
        },
        { 'game.cookieNotice': '1', 'mmo.install_hint': '1', 'game.lang': lang, ...storage },
      );
      await context.addInitScript(recorder);
      const page = await context.newPage();
      const errors = [];
      page.on('pageerror', (e) => errors.push(e.message));
      const p = {
        page,
        context,
        errors,
        async shot(label, opts = {}) {
          const { file, path } = c.report.nextShot(label);
          await page.screenshot({ path, type: 'jpeg', quality: 70, ...opts });
          return file;
        },
        close: () => context.close().catch(() => {}),
      };
      return p;
    };
    /** Holds the boot's big chunk back `ms` (null: forever), so the screen stays up for a picture. */
    const hold = (page, ms) =>
      page.route(BOOT_JS, async (route) => {
        if (ms === null) return; // never answered: a stall
        await sleep(ms);
        await route.continue().catch(() => {});
      });
    const loader = (page) => page.locator('[data-testid=boot-loader]');
    const signIn = (page) => page.locator('[data-testid=auth-card]');

    // 1. A cold first visit over slow 4G, with the bar's frames.
    await c.step(
      'Slow 4G, cold cache (vi, 1280x720): on the first paint, the % rising to 100, then sign-in',
      async ({ shot }) => {
        const p = await open({ lang: 'vi' });
        const cdp = await p.context.newCDPSession(p.page);
        await cdp.send('Network.enable');
        await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });
        await cdp.send('Network.emulateNetworkConditions', SLOW_4G);
        const framesDir = join(shotsDir, 'frames');
        rmSync(framesDir, { recursive: true, force: true });
        mkdirSync(framesDir, { recursive: true });
        await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
        await loader(p.page).waitFor({ state: 'attached', timeout: 10_000 });
        // The bar's frames: the card only (the paper around it is the same in every frame).
        const clip = { x: 1280 / 2 - 260, y: 720 / 2 - 150, width: 520, height: 300 };
        let n = 0;
        const mid = [];
        while ((await loader(p.page).count()) > 0 && n < 200) {
          const path = join(framesDir, `f${String(n).padStart(3, '0')}.png`);
          await p.page.screenshot({ path, clip }).catch(() => {});
          if (n === 4 || n === 12) mid.push(n);
          n++;
          await sleep(250);
        }
        await signIn(p.page).waitFor({ state: 'visible', timeout: 30_000 });
        await shot(p, 'slow4g-vi-signin');
        const s = await stats(p.page);
        await p.close();
        c.assert(s.bootAt > 0, 'the screen was never on the page');
        c.assert(
          s.paintAt > 0 && s.bootAt <= s.paintAt,
          `the screen was not in the first paint (${JSON.stringify(s)})`,
        );
        c.assert(
          s.paintAt - s.responseStart < 500,
          `first paint ${Math.round(s.paintAt - s.responseStart)} ms after the first byte`,
        );
        c.assert(monotonic(s.vals), `the % went back or stopped short: ${s.vals.map((v) => v[1]).join(',')}`);
        c.assert(s.vals.length >= 20, `too few steps of the % (${s.vals.length}): it jumped`);
        // The GIF (ffmpeg, when the machine has it) and two frames as pictures.
        const gif = join(shotsDir, 'bar-slow4g-vi.gif');
        const ff = spawnSync(
          'ffmpeg',
          [
            '-y',
            '-loglevel',
            'error',
            '-framerate',
            '8',
            '-i',
            join(framesDir, 'f%03d.png'),
            '-vf',
            'scale=390:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=64[p];[b][p]paletteuse',
            gif,
          ],
          { encoding: 'utf8' },
        );
        const keep = ff.status === 0;
        rmSync(framesDir, { recursive: true, force: true });
        const jumps = [];
        for (let i = 1; i < s.vals.length; i++) jumps.push(s.vals[i][1] - s.vals[i - 1][1]);
        const steps = [...new Set(s.vals.map((v) => v[2]))].join(' → ');
        return (
          `first byte ${Math.round(s.responseStart)} ms, first paint (with the screen) ${Math.round(s.paintAt)} ms, ` +
          `100 % at ${s.vals.at(-1)[0]} ms, gone at ${Math.round(s.goneAt)} ms; ${s.vals.length} steps of the %, the biggest ` +
          `${Math.max(...jumps)}; ${steps}; ${n} frames${keep ? ' → bar-slow4g-vi.gif' : ` (no GIF: ${ff.error?.message ?? ff.stderr})`}` +
          `\n\n${keep ? '![the bar over slow 4G](bar-slow4g-vi.gif)' : ''}`
        );
      },
    );

    // 2. The screen at every size, in both languages.
    const SIZES = [
      { width: 1280, height: 720 },
      { width: 1920, height: 1080 },
      { width: 844, height: 390, touch: true },
      { width: 390, height: 844, touch: true },
    ];
    for (const lang of ['vi', 'en'])
      for (const size of SIZES) {
        const tag = `${size.width}x${size.height}`;
        await c.step(
          `${lang} ${tag}${size.touch ? ' (touch)' : ''}: the screen, then ${size.height > size.width ? 'the rotate hint' : 'sign-in'}`,
          async ({ shot }) => {
            const p = await open({ lang, ...size });
            await hold(p.page, 2500);
            await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
            await loader(p.page).waitFor({ state: 'visible', timeout: 10_000 });
            await sleep(1600);
            await shot(p, `${lang}-${tag}-loading`);
            const pct = await p.page.locator('.boot-pct').textContent();
            const step = await p.page.locator('.boot-step').textContent();
            await loader(p.page).waitFor({ state: 'detached', timeout: 60_000 });
            const after = size.height > size.width ? p.page.locator('[data-testid=rotate-hint]') : signIn(p.page);
            await after.waitFor({ state: 'visible', timeout: 30_000 });
            await shot(p, `${lang}-${tag}-after`);
            const s = await stats(p.page);
            const errs = p.errors.slice();
            await p.close();
            c.assert(monotonic(s.vals), `the % went back or stopped short: ${s.vals.map((v) => v[1]).join(',')}`);
            c.assert(errs.length === 0, `page errors: ${errs.join(' | ')}`);
            return `"${step}" ${pct} while the boot chunk was held; 100 % at ${s.vals.at(-1)[0]} ms`;
          },
        );
      }

    // 3. Rotated mode: the host's screen, turned, until the frame's own takes over from its bar; never two.
    await c.step(
      'Rotated mode (390x844, vi): the host screen turned, then the frame’s, one at a time',
      async ({ shot }) => {
        const p = await open({ lang: 'vi', width: 390, height: 844, touch: true, storage: { 'mmo.rotated': '1' } });
        await hold(p.page, 2500);
        await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
        await loader(p.page).waitFor({ state: 'attached', timeout: 10_000 });
        let most = 0;
        let hostRot = false;
        let sawFrame = false;
        let shotTaken = false;
        const t0 = Date.now();
        for (;;) {
          // Both counted in one task of the host (the frame is same-origin): two reads could straddle the handoff.
          const now = await p.page.evaluate(() => {
            const f = /** @type {HTMLIFrameElement | null} */ (document.querySelector('iframe[name=mmo-rotated]'));
            let doc = null;
            try {
              doc = f?.contentDocument ?? null;
            } catch {
              doc = null;
            }
            return {
              host: document.querySelector('#boot') ? 1 : 0,
              inFrame: doc?.querySelector('#boot') ? 1 : 0,
              rot: !!document.querySelector('#boot.boot-rot') || !!(/** @type {any} */ (window).__ld.rot),
            };
          });
          const { host, inFrame } = now;
          hostRot ||= now.rot;
          const frame = p.page.frames().find((f) => f.name() === 'mmo-rotated');
          sawFrame ||= inFrame > 0;
          most = Math.max(most, host + inFrame);
          if (!shotTaken && Date.now() - t0 > 1500) {
            await shot(p, 'rotated-vi-loading');
            shotTaken = true;
          }
          if (
            frame &&
            (await frame
              .locator('[data-testid=auth-card]')
              .count()
              .catch(() => 0)) > 0 &&
            !inFrame &&
            !host
          )
            break;
          if (Date.now() - t0 > 60_000) throw new Error('rotated mode never reached sign-in');
          await sleep(100);
        }
        await sleep(400);
        await shot(p, 'rotated-vi-signin');
        await p.close();
        c.assert(hostRot, 'the host’s screen was not turned');
        c.assert(sawFrame, 'the frame never showed its own screen');
        c.assert(most <= 1, `${most} screens at once`);
        return 'the host’s screen turned like the frame, then the frame’s; never two at once';
      },
    );

    // 4. A return visit: from the cache the title is ready before the card fades in, so nothing shows.
    await c.step('Return visit (en, 1280x720): the screen skipped or a flash under 300 ms', async () => {
      const p = await open({ lang: 'en' });
      await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
      await signIn(p.page).waitFor({ state: 'visible', timeout: 60_000 });
      await loader(p.page).waitFor({ state: 'detached', timeout: 10_000 });
      const runs = [];
      for (let i = 0; i < 3; i++) {
        await p.page.reload({ waitUntil: 'commit' });
        await signIn(p.page).waitFor({ state: 'visible', timeout: 30_000 });
        await loader(p.page).waitFor({ state: 'detached', timeout: 10_000 });
        const s = await stats(p.page);
        // The card fades in from 200 ms after the screen is on the page (inline.css).
        runs.push({ gone: Math.round(s.goneAt - s.bootAt), shown: Math.max(0, Math.round(s.goneAt - s.bootAt - 200)) });
      }
      await p.close();
      const worst = Math.max(...runs.map((r) => r.shown));
      c.assert(worst < 300, `the card showed ${worst} ms on a return visit`);
      return `three reloads: the screen left ${runs.map((r) => r.gone).join(', ')} ms after it came (the card visible ${runs.map((r) => r.shown).join(', ')} ms)`;
    });

    // 5. Failures.
    await c.step(
      'A boot file that does not load (vi): the reason and Tải lại, which loads the game',
      async ({ shot }) => {
        const p = await open({ lang: 'vi' });
        await p.page.route(BOOT_JS, (r) => r.abort('internetdisconnected'));
        await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
        await p.page.locator('#boot[data-reason=network] .boot-help').waitFor({ state: 'visible', timeout: 30_000 });
        await sleep(300);
        await shot(p, 'fail-network-vi');
        const text = await p.page.locator('.boot-help').innerText();
        await p.page.unroute(BOOT_JS);
        await p.page.locator('[data-testid=boot-reload]').click();
        await signIn(p.page).waitFor({ state: 'visible', timeout: 60_000 });
        await p.close();
        return `"${text.replace(/\s+/g, ' ').trim()}"; Tải lại brought the sign-in card`;
      },
    );
    await c.step('No WebGL2 (en): the reason', async ({ shot }) => {
      const p = await open({ lang: 'en' });
      await p.context.addInitScript(() => {
        const get = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
          return kind === 'webgl2' ? null : get.call(this, kind, ...rest);
        };
      });
      await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
      await p.page.locator('#boot[data-reason=webgl] .boot-help').waitFor({ state: 'visible', timeout: 30_000 });
      await sleep(300);
      await shot(p, 'fail-webgl-en');
      const text = await p.page.locator('.boot-help').innerText();
      await p.close();
      return `"${text.replace(/\s+/g, ' ').trim()}"`;
    });
    await c.step('A stall (vi): nothing arrives for 20 s, the card says so with Tải lại', async ({ shot }) => {
      const p = await open({ lang: 'vi' });
      await hold(p.page, null);
      await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
      await p.page.locator('#boot[data-reason=stall] .boot-help').waitFor({ state: 'visible', timeout: 40_000 });
      const s = await stats(p.page);
      const at = await p.page.evaluate(() => performance.now());
      await shot(p, 'stall-vi');
      await p.close();
      const last = s.vals.at(-1);
      c.assert(last && last[1] < 100, 'the bar reached 100 % without the game');
      return `the stall card ${(at / 1000).toFixed(1)} s into the page; the bar held at ${last?.[1]} %`;
    });

    // 6. Reduced motion, and Windows user agents.
    await c.step('Reduced motion (en): the calm screen (no pencil motion, no fade)', async () => {
      const p = await open({ lang: 'en', reducedMotion: 'reduce' });
      // Held, so the screen stays long enough to be seen (a fast load skips it, as a return visit does).
      await hold(p.page, 1500);
      await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
      await signIn(p.page).waitFor({ state: 'visible', timeout: 60_000 });
      await loader(p.page).waitFor({ state: 'detached', timeout: 10_000 });
      const s = await stats(p.page);
      await p.close();
      c.assert(s.calm, 'the screen did not take the calm look');
      c.assert(monotonic(s.vals), `the % went back or stopped short: ${s.vals.map((v) => v[1]).join(',')}`);
      const at100 = s.vals.at(-1)[0];
      c.assert(s.goneAt - at100 < 400, `the screen stayed ${Math.round(s.goneAt - at100)} ms after 100 %`);
      return `boot-calm on, ${s.vals.length} steps to 100 %, gone ${Math.round(s.goneAt - at100)} ms after 100 %, then sign-in`;
    });
    for (const [name, userAgent] of Object.entries(UA)) {
      await c.step(
        `${name} user agent (en, 1920x1080, slow 4G): the screen, to 100 %, then sign-in`,
        async ({ shot }) => {
          const p = await open({ lang: 'en', width: 1920, height: 1080, userAgent });
          const cdp = await p.context.newCDPSession(p.page);
          await cdp.send('Network.enable');
          await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });
          await cdp.send('Network.emulateNetworkConditions', SLOW_4G);
          await p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
          await loader(p.page).waitFor({ state: 'visible', timeout: 10_000 });
          await sleep(2500);
          await shot(p, `${name}-1920x1080-loading`);
          await signIn(p.page).waitFor({ state: 'visible', timeout: 90_000 });
          await loader(p.page).waitFor({ state: 'detached', timeout: 10_000 });
          const s = await stats(p.page);
          const ua = await p.page.evaluate(() => navigator.userAgent);
          await p.close();
          c.assert(/Windows NT/.test(ua), 'the user agent was not set');
          c.assert(monotonic(s.vals), `the % went back or stopped short: ${s.vals.map((v) => v[1]).join(',')}`);
          return `${s.vals.length} steps of the % to 100 at ${s.vals.at(-1)[0]} ms`;
        },
      );
    }
  },
};
