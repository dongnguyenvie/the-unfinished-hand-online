// One headless Chrome page per player, signed in by seeding localStorage (the account came from the OTP flow in
// api.mjs), driving the real client: realm card, hero list, then `window.__debug` (docs/debug-kit.md).
import { createRequire } from 'node:module';
import { join } from 'node:path';

import { ROOT, sleep } from './stack.mjs';

const require = createRequire(join(ROOT, 'apps/web/package.json'));

export async function launchBrowser({ headed = false } = {}) {
  const { chromium } = require('@playwright/test');
  // The same flags as apps/web/playwright.config.ts: the installed Chrome on the real GPU; E2E_SOFTWARE_GL=1 for a
  // machine without one.
  const args =
    process.env.E2E_SOFTWARE_GL === '1'
      ? ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']
      : ['--use-angle=metal', '--enable-gpu', '--ignore-gpu-blocklist'].filter((a) => process.platform === 'darwin' || a !== '--use-angle=metal');
  return chromium.launch({ channel: process.env.E2E_CHANNEL ?? 'chrome', headless: !headed, args });
}

export class Player {
  /**
   * @param {{browser: any, stack: any, account: any, character: any, report: any, name: string, locale?: string}} o
   */
  constructor(o) {
    Object.assign(this, o);
    this.consoleErrors = [];
  }

  get id() {
    return this.character.id;
  }

  async open() {
    this.context = await this.browser.newContext({ viewport: { width: 1280, height: 720 }, locale: this.locale === 'vi' ? 'vi-VN' : 'en-US' });
    await this.context.addInitScript((entries) => {
      for (const [k, v] of Object.entries(entries)) localStorage.setItem(k, v);
    }, { ...this.account.storage(), ...(this.locale ? { 'game.lang': this.locale } : {}) });
    this.page = await this.context.newPage();
    this.page.on('pageerror', (e) => this.consoleErrors.push(`pageerror: ${e.message}`));
    this.page.on('console', (m) => {
      if (m.type() === 'error') this.consoleErrors.push(`console: ${m.text().slice(0, 300)}`);
    });
    return this;
  }

  /** Realm card, hero card, then the zone running (`probe().tick` moving). */
  async enterGame(timeoutMs = 60_000) {
    const { page } = this;
    await page.goto(this.stack.pageUrl(), { waitUntil: 'domcontentloaded' });
    await page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: timeoutMs });
    await page.locator('.hero-play', { hasText: this.character.name }).first().click({ timeout: timeoutMs });
    await page.waitForFunction(() => window.__debug && window.__debug.probe().tick > 0, null, { timeout: timeoutMs });
    return this;
  }

  /** Runs `fn(window.__debug, arg)` in the page. */
  dbg(fn, arg) {
    return this.page.evaluate(({ src, arg }) => new Function('d', 'arg', `return (${src})(d, arg)`)(window.__debug, arg), {
      src: fn.toString(),
      arg,
    });
  }

  probe = () => this.dbg((d) => d.probe());
  snap = () => this.dbg((d) => d.snapshot());
  /** `expr` uses `s`, the snapshot; resolves with it. */
  waitFor = (expr, timeoutMs = 10_000) => this.dbg((d, a) => d.waitFor(a.expr, a.t), { expr, t: timeoutMs });
  moveTo = (x, z) => this.dbg((d, a) => d.moveTo(a.x, a.z), { x, z });
  target = (who) => this.dbg((d, w) => d.target(w), who);
  cast = (skill) => this.dbg((d, s) => d.cast(s), skill);
  talk = (npc) => this.dbg((d, n) => d.talk(n), npc);
  choose = (o) => this.dbg((d, x) => d.choose(x), o);
  openPanel = (name) => this.dbg((d, n) => d.openPanel(n), name);
  send = (action) => this.dbg((d, a) => d.send(a), action);

  /** Walks to a point and waits until the hero is within `within` of it. */
  async walkTo(x, z, { within = 1.5, timeoutMs = 25_000 } = {}) {
    await this.moveTo(x, z);
    const t0 = Date.now();
    while (Date.now() - t0 < timeoutMs) {
      const p = await this.probe();
      if (Math.hypot(p.x - x, p.z - z) <= within) return p;
      await sleep(250);
    }
    const p = await this.probe();
    throw new Error(`${this.name} did not reach (${x}, ${z}) in ${timeoutMs} ms; at (${p.x?.toFixed(1)}, ${p.z?.toFixed(1)})`);
  }

  /** A JPEG of the page (canvas and HUD) into the run folder; returns its file name. */
  async shot(label) {
    const { file, path } = this.report.nextShot(`${this.name}-${label}`);
    await this.page.screenshot({ path, type: 'jpeg', quality: 55 });
    return file;
  }

  async close() {
    await this.context?.close().catch(() => {});
  }
}
