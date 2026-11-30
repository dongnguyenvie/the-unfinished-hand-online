// A first visit (issue 119): each browser in FIRST_VISIT_CHANNELS (default `chrome,msedge`) starts headed on the real GPU
// with a new profile, so its shader cache is cold, opens /play/ signed in, and the flow times the loading screen, the
// first world frame and the hero in the zone. An init script times every program's compile and link as the page waits
// on them, the main thread's stalls and the frame gaps. Then 20 s in the zone (first-use hitches), and the WebGL
// context is lost on purpose (WEBGL_lose_context) to show the notice. Shots: the loading screen, the world, the notice.
import { mkdtempSync, rmSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { Account } from '../lib/api.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';

const require = createRequire(join(ROOT, 'apps/web/package.json'));

/* global document, window, WebGL2RenderingContext, HTMLCanvasElement, requestAnimationFrame */
function probeInit() {
  const w = /** @type {any} */ (window);
  const t = (w.__fv = { gl: 0, stalls: [], gaps: [], blocked: 0, links: 0, lastRaf: 0 });
  const proto = WebGL2RenderingContext.prototype;
  const get = proto.getProgramParameter;
  proto.getProgramParameter = function (p, pname) {
    const a = performance.now();
    const v = get.call(this, p, pname);
    const took = performance.now() - a;
    if (pname === this.LINK_STATUS) t.links++;
    t.blocked += took;
    return v;
  };
  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
    if (kind === 'webgl2' && !t.gl) t.gl = performance.now();
    return getContext.call(this, kind, ...rest);
  };
  let last = performance.now();
  setInterval(() => {
    const now = performance.now();
    if (now - last > 250) t.stalls.push([Math.round(last), Math.round(now - last - 50)]);
    last = now;
  }, 50);
  const raf = (now) => {
    if (t.lastRaf && now - t.lastRaf > 250) t.gaps.push([Math.round(t.lastRaf), Math.round(now - t.lastRaf)]);
    t.lastRaf = now;
    requestAnimationFrame(raf);
  };
  requestAnimationFrame(raf);
}

const s1 = (ms) => (ms / 1000).toFixed(1);

export default {
  title:
    'First visit (cold shader cache): the loading screen, the first world frame, entering the zone, a lost context.',
  async run(c) {
    const { chromium } = require('@playwright/test');
    const channels = (process.env.FIRST_VISIT_CHANNELS ?? 'chrome,msedge').split(',').filter(Boolean);
    const rows = [];
    /** Seconds on the title before entering: a first visit's sign-up (FIRST_VISIT_TITLE_S, default 20). */
    const titleWait = Number(process.env.FIRST_VISIT_TITLE_S ?? 20);
    // The UI language of each browser in turn (FIRST_VISIT_LANGS, default en then vi): the loading screen in both.
    const langs = (process.env.FIRST_VISIT_LANGS ?? 'en,vi').split(',');
    for (const [k, channel] of channels.entries()) {
      const lang = langs[k % langs.length] === 'vi' ? 'vi' : 'en';
      const email = `e2e-${c.suffix}-${channel}@example.test`;
      const account = await new Account(c.stack.apiBase, email, lang).signIn(c.debug);
      const character = await account.createCharacter({ name: `First${channel.slice(0, 4)}${c.suffix}`.slice(0, 16) });
      const dir = mkdtempSync(join(tmpdir(), 'first-visit-'));
      const context = await chromium.launchPersistentContext(dir, {
        channel,
        headless: false,
        viewport: { width: 1600, height: 900 },
        args: ['--enable-gpu', '--ignore-gpu-blocklist'],
      });
      const page = context.pages()[0] ?? (await context.newPage());
      const shot = async (label) => {
        const { file, path } = c.report.nextShot(`${channel}-${lang}-${label}`);
        await page.screenshot({ path, type: 'jpeg', quality: 60 });
        return file;
      };
      const errors = [];
      page.on('pageerror', (e) => errors.push(e.message));
      page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 200)));
      try {
        await context.addInitScript(
          (entries) => {
            for (const [k, v] of Object.entries(entries)) localStorage.setItem(k, v);
          },
          { ...account.storage(), 'game.cookieNotice': '1', 'game.lang': lang },
        );
        await context.addInitScript(probeInit);
        const row = { channel, lang, version: context.browser()?.version() ?? '' };
        await c.step(`${channel}: from the address bar to the first world frame`, async () => {
          const t0 = Date.now();
          await page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
          // The first-load screen (client.md §12.3): painted by the page itself, gone once the title is drawn.
          const loader = page.locator('[data-testid=boot-loader]');
          await loader.waitFor({ state: 'visible', timeout: 60_000 });
          row.loadingAt = Date.now() - t0;
          await sleep(1200);
          if ((await loader.count()) > 0) row.loadingShot = await shot('loading');
          await loader.waitFor({ state: 'detached', timeout: 180_000 });
          row.worldAt = Date.now() - t0;
          const fv = await page.evaluate(() => /** @type {any} */ (window).__fv);
          row.glAt = Math.round(fv.gl);
          row.renderer = await page.evaluate(() => {
            const gl = /** @type {HTMLCanvasElement} */ (document.querySelector('canvas')).getContext('webgl2');
            const info = gl?.getExtension('WEBGL_debug_renderer_info');
            return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '';
          });
          row.stallsToWorld = fv.stalls;
          await sleep(500);
          row.worldShot = await shot('title-world');
          return `loading screen at ${s1(row.loadingAt)} s, world drawn at ${s1(row.worldAt)} s (WebGL context made at ${s1(row.glAt)} s); ${row.renderer}`;
        });
        await c.step(`${channel}: the realm card and the hero into the zone`, async () => {
          // A first visit signs up on the title first; meanwhile the figures' programs are warmed (mmo-boot.tsx).
          await sleep(titleWait * 1000);
          const t1 = Date.now();
          await page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: 30_000 });
          await page.locator('.hero-play', { hasText: character.name }).first().click({ timeout: 30_000 });
          await page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
            timeout: 120_000,
          });
          row.enterMs = Date.now() - t1;
          row.inZoneAt = row.worldAt + titleWait * 1000 + row.enterMs;
          // A new hero opens on a cutscene, which holds it still.
          const scene = page.locator('[data-testid=cutscene]');
          await scene.waitFor({ timeout: 8000 }).catch(() => {});
          if ((await scene.count()) > 0) await page.keyboard.press('Escape');
          return `in the zone ${s1(row.enterMs)} s after the click (${titleWait} s on the title first)`;
        });
        await c.step(`${channel}: 20 s in the zone, walking`, async () => {
          await page.evaluate(() => {
            const w = /** @type {any} */ (window).__fv;
            w.stalls = [];
            w.gaps = [];
          });
          const at = await page.evaluate(() => globalThis.__debug.probe());
          for (let i = 0; i < 4; i++) {
            await page.evaluate(([x, z]) => globalThis.__debug.moveTo(x, z), [at.x + (i % 2 ? -12 : 12), at.z + 8 * i]);
            await sleep(5000);
          }
          const fv = await page.evaluate(() => /** @type {any} */ (window).__fv);
          row.zoneGaps = fv.gaps;
          row.zoneStalls = fv.stalls;
          row.zoneShot = await shot('zone');
          return `frame gaps over 250 ms: ${fv.gaps.map(([, ms]) => ms).join(', ') || 'none'}; main-thread stalls: ${fv.stalls.map(([, ms]) => ms).join(', ') || 'none'}`;
        });
        await c.step(`${channel}: the WebGL context lost`, async () => {
          await page.evaluate(() =>
            /** @type {HTMLCanvasElement} */ (document.querySelector('canvas'))
              .getContext('webgl2')
              ?.getExtension('WEBGL_lose_context')
              ?.loseContext(),
          );
          await page.locator('.mmo-gfx-lost').waitFor({ state: 'visible', timeout: 10_000 });
          row.lostShot = await shot('context-lost');
          return 'the notice with Reload is up';
        });
        row.errors = errors.slice(0, 6);
        rows.push(row);
      } finally {
        await context.close().catch(() => {});
        rmSync(dir, { recursive: true, force: true });
      }
    }
    c.report.note(
      [
        `| Browser | Renderer | Loading screen | WebGL context | World drawn | In the zone (after ${titleWait} s on the title) | Stalls before the world (ms) | Frame gaps in the zone (ms) |`,
        '| --- | --- | --- | --- | --- | --- | --- | --- |',
        ...rows.map(
          (r) =>
            `| ${r.channel} ${r.version} (${r.lang}) | ${r.renderer} | ${s1(r.loadingAt)} s | ${s1(r.glAt)} s | ${s1(r.worldAt)} s | ${s1(r.inZoneAt)} s | ${r.stallsToWorld.map(([, ms]) => ms).join(', ') || 'none'} | ${r.zoneGaps.map(([, ms]) => ms).join(', ') || 'none'} |`,
        ),
      ].join('\n'),
    );
    for (const r of rows)
      c.report.note(`console errors ${r.channel}: ${r.errors.length ? r.errors.join(' | ') : 'none'}`);
  },
};
