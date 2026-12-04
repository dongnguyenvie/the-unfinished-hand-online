// One headless Chrome page per player, signed in by seeding localStorage (the account came from the OTP flow in
// api.mjs), driving the real client: realm card, hero list, then `globalThis.__debug` (docs/debug-kit.md).
import { createRequire } from 'node:module';
import { join } from 'node:path';

import { orTimeout } from './page.mjs';
import { ROOT, sleep } from './stack.mjs';

const require = createRequire(join(ROOT, 'apps/web/package.json'));

export async function launchBrowser({ headed = false, args: more = [] } = {}) {
  // E2E_PLAYWRIGHT: another Playwright's folder, for the older WebKit it ships (1.45 has Safari 17.4's).
  const { chromium, webkit } = require(process.env.E2E_PLAYWRIGHT || '@playwright/test');
  // E2E_BROWSER=webkit: Playwright's WebKit (`npx playwright install webkit`), for a flow that needs nothing of Chrome's.
  if (process.env.E2E_BROWSER === 'webkit') return webkit.launch({ headless: !headed });
  // The installed Chrome on the real GPU; E2E_SOFTWARE_GL=1 for a machine without one.
  const args =
    process.env.E2E_SOFTWARE_GL === '1'
      ? ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
      : ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist'].filter(
          (a) => process.platform === 'darwin' || a !== '--use-angle=metal',
        );
  // E2E_CHROME_ARGS: more switches, e.g. `--disable-gpu-vsync --disable-frame-rate-limit` (`pnpm e2e power`).
  const extra = (process.env.E2E_CHROME_ARGS ?? '').split(/\s+/).filter(Boolean);
  return chromium.launch({
    channel: process.env.E2E_CHANNEL ?? 'chrome',
    headless: !headed,
    args: [...args, ...more, ...extra],
  });
}

export class Player {
  /**
   * @param {{browser: any, stack: any, account: any, character: any, report: any, name: string, locale?: string,
   *   screen?: {width: number, height: number, dpr?: number, touch?: boolean}, init?: Function[], query?: string,
   *   installGuide?: boolean}} o
   *   `init`: more scripts to run in the page before its own (flows/intro-video.mjs taps the sound). `screen.touch`: a
   *   phone or tablet (touch events, `(pointer: coarse)`; flows/mobile.mjs). `query`: more of the page's query string
   *   (`&touch=1`). `installGuide`: the install guide is left to open by itself (flows/mobile.mjs).
   */
  constructor(o) {
    Object.assign(this, o);
    this.consoleErrors = [];
  }

  get id() {
    return this.character.id;
  }

  async open() {
    // `screen.window`: no emulated viewport, the browser's own window and scale (flows/class-video.mjs: a screencast of an
    // emulated viewport comes out in CSS pixels).
    const size = this.screen?.window
      ? { viewport: null }
      : {
          viewport: { width: this.screen?.width ?? 1280, height: this.screen?.height ?? 720 },
          deviceScaleFactor: this.screen?.dpr ?? 1,
        };
    this.context = await this.browser.newContext({
      ...size,
      hasTouch: !!this.screen?.touch,
      isMobile: !!this.screen?.touch,
      locale: this.locale === 'vi' ? 'vi-VN' : 'en-US',
    });
    await this.context.addInitScript(
      (entries) => {
        for (const [k, v] of Object.entries(entries)) localStorage.setItem(k, v);
      },
      // The notice of what the browser keeps and the phone's install guide are closed, so they are in no screenshot and
      // under no click (`installGuide`: a flow that tests the guide).
      {
        ...this.account.storage(),
        'game.cookieNotice': '1',
        ...(this.installGuide ? {} : { 'mmo.install_hint': '1' }),
        ...(this.locale ? { 'game.lang': this.locale } : {}),
      },
    );
    // `E2E_MESHFIGS=1` (or 0): the figures as meshes (or raymarched) in every page, as `?meshfigs=` (features/mmo/mesh-figures).
    const figs = process.env.E2E_MESHFIGS;
    if (figs) await this.context.addInitScript((v) => localStorage.setItem('mmo.mesh_figures', v), figs);
    for (const script of this.init ?? []) await this.context.addInitScript(script);
    // WebKit refuses a worker whose cached copy vite revalidates (its 304 has no COEP header); a routed request is not cached.
    if (process.env.E2E_BROWSER === 'webkit') await this.context.route(/sim-worker/, (r) => r.continue());
    this.page = await this.context.newPage();
    // A crashed tab ends the flow now (like a service that exits), not at the next step's timeout.
    this.page.on('crash', () => this.stack?.signalDeath?.(new Error(`${this.name}'s page crashed`)));
    this.page.on('pageerror', (e) => this.consoleErrors.push(`pageerror: ${e.message}`));
    this.page.on('console', (m) => {
      if (m.type() === 'error') this.consoleErrors.push(`console: ${m.text().slice(0, 300)}`);
    });
    return this;
  }

  /**
   * Realm card, hero card, then the zone running (`probe().tick` moving). `E2E_ENTER_MS` raises the wait for each of
   * them on a machine where a headless page takes long to draw its first frame.
   */
  async enterGame(timeoutMs = Number(process.env.E2E_ENTER_MS) || 60_000) {
    const { page } = this;
    await page.goto(this.stack.pageUrl(this.query ?? ''), { waitUntil: 'domcontentloaded' });
    await page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: timeoutMs });
    await page.locator('.hero-play', { hasText: this.character.name }).first().click({ timeout: timeoutMs });
    await page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
      timeout: timeoutMs,
    });
    return this;
  }

  /** Runs `fn(globalThis.__debug, arg)` in the page. */
  dbg(fn, arg) {
    return this.page.evaluate(
      ({ src, arg }) => new Function('d', 'arg', `return (${src})(d, arg)`)(globalThis.__debug, arg),
      {
        src: fn.toString(),
        arg,
      },
    );
  }

  probe = () => this.dbg((d) => d.probe());
  snap = () => this.dbg((d) => d.snapshot());
  /** `expr` uses `s`, the snapshot; resolves with it. */
  waitFor = (expr, timeoutMs = 10_000) => this.dbg((d, a) => d.waitFor(a.expr, a.t), { expr, t: timeoutMs });
  moveTo = (x, z) => this.dbg((d, a) => d.moveTo(a.x, a.z), { x, z });
  target = (who, pursue = true) => this.dbg((d, [w, go]) => d.target(w, go), [who, pursue]);
  cast = (skill) => this.dbg((d, s) => d.cast(s), skill);
  talk = (npc) => this.dbg((d, n) => d.talk(n), npc);
  choose = (o) => this.dbg((d, x) => d.choose(x), o);
  openPanel = (name) => this.dbg((d, n) => d.openPanel(n), name);
  send = (action) => this.dbg((d, a) => d.send(a), action);

  /**
   * Walks to a point and waits until the hero is within `within` of it. The client walks in a straight line with no
   * path finding (click-to-move is client-side), so a house in the way stops the hero: on a stall the walk detours
   * sideways (alternating sides, wider each time) and then goes on to the goal.
   */
  async walkTo(x, z, { within = 1.5, timeoutMs = 40_000 } = {}) {
    const t0 = Date.now();
    let target = [x, z];
    let detours = 0;
    let anchor = await this.probe();
    let anchorAt = Date.now();
    await this.moveTo(...target);
    while (Date.now() - t0 < timeoutMs) {
      await sleep(120);
      const p = await this.probe();
      if (Math.hypot(p.x - x, p.z - z) <= within) return p;
      if (target[0] !== x && Math.hypot(p.x - target[0], p.z - target[1]) <= 1.5) {
        target = [x, z]; // reached the detour point: on to the goal
        await this.moveTo(...target);
      }
      if (Math.hypot(p.x - anchor.x, p.z - anchor.z) > 0.5) {
        anchor = p;
        anchorAt = Date.now();
      } else if (Date.now() - anchorAt > 1_500) {
        // Stalled (the client gives up after a second): a side point, perpendicular to the way to the goal.
        detours++;
        const len = Math.hypot(x - p.x, z - p.z) || 1;
        const side = detours % 2 === 1 ? 1 : -1;
        const off = 6 + 4 * Math.floor(detours / 2);
        target = [p.x + (-(z - p.z) / len) * off * side, p.z + ((x - p.x) / len) * off * side];
        anchor = p;
        anchorAt = Date.now();
        await this.moveTo(...target);
      }
    }
    const p = await this.probe();
    throw new Error(
      `${this.name} did not reach (${x}, ${z}) in ${timeoutMs} ms; at (${p.x?.toFixed(1)}, ${p.z?.toFixed(1)})`,
    );
  }

  /**
   * Escapes a cutscene that is up, or comes up within `waitMs` (a new hero opens on one, which holds the hero still).
   * True when there was one.
   */
  async skipCutscene(waitMs = 0) {
    const up = this.page.locator('[data-testid=cutscene]');
    if (waitMs) await up.waitFor({ timeout: waitMs }).catch(() => {});
    if ((await up.count()) === 0) return false;
    await this.page.keyboard.press('Escape');
    await up.waitFor({ state: 'detached', timeout: 5000 });
    return true;
  }

  /** A JPEG of the page (canvas and HUD) into the run folder; returns its file name. */
  async shot(label) {
    const { file, path } = this.report.nextShot(`${this.name}-${label}`);
    await this.page.screenshot({ path, type: 'jpeg', quality: 55, timeout: 15_000 });
    return file;
  }

  /** Closes the page's context; one that does not answer in 10 s (a page stuck in a script) is left to the browser's own close. */
  async close() {
    await orTimeout(
      this.context?.close().catch(() => {}),
      10_000,
    );
  }
}
