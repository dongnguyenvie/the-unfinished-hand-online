// What happens when the world cannot be drawn (client.md §12.3, docs/decisions.md "The raymarched world is gone"): the
// props' file does not come, comes late or broken, the browser cannot inflate it, a program or a render target of the
// normal form fails, and then the low form too. Each case is forced from outside the game by an init script, and must end
// in the sign-in card, a hero in the world, or a message with a button that works. Any browser:
//   E2E_WEB=build pnpm e2e draw-failures
//   E2E_WEB=build E2E_BROWSER=webkit pnpm e2e draw-failures
//   DF_REPORT=1   also waits for the performance report (3 minutes of play) and reads its `low-fallback`
/* global window, WebGL2RenderingContext */
import { Player } from '../lib/browser.mjs';
import { sleep } from '../lib/stack.mjs';

const PROPS = /\/props-[\w-]+\.bin|\/props\.bin/;
const SIZES = [
  [390, 797],
  [844, 390],
];

/**
 * In the page before its scripts. `window.__break`: 'normal', 'low' or 'both' fails the ground's program in that form when
 * it compiles; 'targets-normal' or 'targets-both' the world's render targets (RGBA32F in the normal form, RG32F in the
 * low one); 'slow-link' holds every link's completion back for 8 s. It starts as sessionStorage says (`breakPage`).
 */
function breakGl() {
  const w = /** @type {any} */ (window);
  const at = sessionStorage.getItem('df.break');
  w.__break = at ?? '';
  const P = WebGL2RenderingContext.prototype;
  const source = P.shaderSource;
  P.shaderSource = function (sh, text) {
    const ground = text.includes('uniform vec2 uTileOf');
    const low = text.includes('#define LOW_PENCIL');
    const hit = ground && (w.__break === 'both' || w.__break === (low ? 'low' : 'normal'));
    source.call(this, sh, hit ? text + '\nthis driver says no' : text);
  };
  let last = 0;
  const tex = P.texImage2D;
  P.texImage2D = function (...a) {
    last = a[2];
    return tex.apply(this, a);
  };
  const image = P.framebufferTexture2D;
  const precise = new WeakMap();
  P.framebufferTexture2D = function (...a) {
    if (a[1] === this.COLOR_ATTACHMENT0) precise.set(this.getParameter(this.FRAMEBUFFER_BINDING), last);
    return image.apply(this, a);
  };
  const check = P.checkFramebufferStatus;
  P.checkFramebufferStatus = function (t) {
    const first = precise.get(this.getParameter(this.FRAMEBUFFER_BINDING));
    const normal = first === this.RGBA32F;
    const low = first === this.RG32F;
    if ((normal && /^targets-/.test(w.__break)) || (low && w.__break === 'targets-both'))
      return this.FRAMEBUFFER_INCOMPLETE_ATTACHMENT;
    return check.call(this, t);
  };
  const get = P.getProgramParameter;
  P.getProgramParameter = function (p, name) {
    if (name === 0x91b1 && w.__break === 'slow-link' && performance.now() < 8000) return false;
    return get.call(this, p, name);
  };
}

/** A fetch of the props that brings a thirtieth of the file a second. */
function slowProps() {
  const w = /** @type {any} */ (window);
  w.__propsAsked = 0;
  const real = w.fetch;
  w.fetch = async (url, o) => {
    if (!/props[\w-]*\.bin/.test(String(url))) return real.call(w, url, o);
    w.__propsAsked++;
    const bytes = new Uint8Array(await (await real.call(w, url, o)).arrayBuffer());
    const step = Math.ceil(bytes.length / 30);
    let from = 0;
    const body = new ReadableStream({
      async pull(c) {
        await new Promise((r) => setTimeout(r, 1000));
        if (from >= bytes.length) return c.close();
        c.enqueue(bytes.slice(from, (from += step)));
      },
    });
    return new Response(body, { headers: { 'content-length': String(bytes.length) } });
  };
}

export default {
  title: 'When the world cannot be drawn: every failure ends in a game or a message.',
  web: 'build',
  async run(c) {
    /** The loading screen is gone and the sign-in card shows: the world is drawn. */
    const title = async (p) => {
      await p.page.locator('#boot').waitFor({ state: 'detached', timeout: 60_000 });
      await p.page.locator('[data-testid=auth-card]').waitFor({ timeout: 10_000 });
    };
    const card = (p, why) => p.page.locator(`#boot[data-reason=${why}] .boot-help`);
    const open = async ({ lang = 'en', init = [], graphics, brk, width = 1280, height = 720, storage = {} } = {}) => {
      const p = new Player({
        browser: c.browser,
        stack: c.stack,
        account: { storage: () => storage },
        character: { id: '', name: '' },
        report: c.report,
        name: 'draw',
        locale: lang,
        screen: { width, height },
        init: [breakGl, ...init],
      });
      await p.open();
      if (graphics)
        await p.context.addInitScript((g) => {
          if (!localStorage.getItem('mmo.settings.v1'))
            localStorage.setItem('mmo.settings.v1', JSON.stringify({ graphics: g, graphicsDefault: 2 }));
        }, graphics);
      if (brk) await breakPage(p, brk);
      c.players.push(p);
      return p;
    };
    /** Sets what breaks from the next load on. */
    const breakPage = async (p, what) => {
      // On the game's origin without the game, so that sessionStorage is there before its scripts run.
      await p.page.goto(`${c.stack.webUrl}/version.json`);
      await p.page.evaluate((b) => sessionStorage.setItem('df.break', b), what);
    };
    const mend = (p) => p.page.evaluate(() => sessionStorage.removeItem('df.break'));
    const go = (p) => p.page.goto(c.stack.pageUrl(), { waitUntil: 'commit' });
    const drop = async (p) => {
      c.players.splice(c.players.indexOf(p), 1);
      await p.close();
    };
    /** The message's text, and a picture of it at both phone sizes; it must lie inside the screen. */
    const message = async (p, box, shot, label) => {
      for (const [width, height] of SIZES) {
        await p.page.setViewportSize({ width, height });
        await sleep(400);
        const r = await box.boundingBox();
        c.assert(r && r.y >= 0 && r.y + r.height <= height && r.x >= 0 && r.x + r.width <= width, `${label}: cut off`);
        await shot(p, `${label}-${width}x${height}`);
      }
      return `"${(await box.innerText()).replace(/\s+/g, ' ').trim()}"`;
    };

    await c.step('props.bin fails twice: the screen says it tries again, then the game', async ({ shot }) => {
      const p = await open({ lang: 'vi', width: 390, height: 797 });
      let asked = 0;
      await p.context.route(PROPS, (r) => (++asked <= 2 ? r.abort('connectionreset') : r.continue()));
      await go(p);
      const hint = p.page.locator('#boot .boot-hint', { hasText: 'đang thử lại' });
      await hint.waitFor({ timeout: 30_000 });
      await shot(p, 'again-vi');
      await title(p);
      await drop(p);
      c.assert(asked === 3, `asked ${asked} times, not 3`);
      return 'asked 3 times';
    });

    await c.step('props.bin comes broken once: asked for again', async () => {
      const p = await open();
      let asked = 0;
      await p.context.route(PROPS, async (r) => {
        if (++asked > 1) return r.continue();
        const whole = await (await r.fetch()).body();
        return r.fulfill({ body: whole.subarray(0, whole.length >> 1), contentType: 'application/octet-stream' });
      });
      await go(p);
      await title(p);
      await drop(p);
      c.assert(asked === 2, `asked ${asked} times, not 2`);
      return 'asked twice';
    });

    for (const lang of ['en', 'vi'])
      await c.step(`props.bin never comes (${lang}): a message, and Try again brings the game`, async ({ shot }) => {
        const p = await open({ lang });
        let asked = 0;
        // Once without a connection, once as a file that is none.
        await p.context.route(PROPS, (r) => {
          asked++;
          return lang === 'en' ? r.abort('internetdisconnected') : r.fulfill({ body: '<!doctype html>' });
        });
        const t0 = Date.now();
        await go(p);
        await card(p, 'files').waitFor({ timeout: 90_000 });
        const after = Math.round((Date.now() - t0) / 1000);
        const text = await message(p, card(p, 'files'), shot, `files-${lang}`);
        const total = asked;
        await sleep(3000);
        c.assert(asked === total, 'it asks on behind the message');
        await p.context.unroute(PROPS);
        await p.page.locator('[data-testid=boot-reload]').click();
        await title(p);
        await drop(p);
        c.assert(total === 5, `asked ${total} times, not 5`);
        return `after ${after} s and ${total} tries: ${text}; the button brought the sign-in card`;
      });

    await c.step('props.bin comes slowly (30 s): the one try goes on', async ({ shot }) => {
      const p = await open({ init: [slowProps], width: 390, height: 797 });
      await go(p);
      await sleep(24_000);
      const pct = await p.page.locator('.boot-pct').innerText();
      await shot(p, 'slow-en');
      await title(p);
      const asked = await p.page.evaluate(() => /** @type {any} */ (window).__propsAsked);
      await drop(p);
      c.assert(asked === 1, `asked ${asked} times`);
      return `the bar at ${pct} after 24 s; asked once`;
    });

    await c.step('props.bin is gone from the host after a deploy: one reload, then the message', async () => {
      const p = await open();
      let loads = 0;
      p.page.on('request', (r) => r.isNavigationRequest() && r.url().includes('/play/') && loads++);
      await p.context.route(PROPS, (r) => r.fulfill({ status: 404, body: 'gone' }));
      await p.context.route('**/version.json', (r) =>
        r.fulfill({ json: { contentHash: '0123456789abcdef', build: 'a-newer-one' } }),
      );
      await go(p);
      await card(p, 'files').waitFor({ timeout: 90_000 });
      await sleep(3000);
      await drop(p);
      c.assert(loads === 2, `the page loaded ${loads} times, not 2`);
      return 'loaded twice, then the message';
    });

    await c.step('No DecompressionStream: inflated by the library', async () => {
      const p = await open({ init: [() => delete (/** @type {any} */ (window).DecompressionStream)] });
      const files = [];
      p.page.on('response', (r) => /browser-|fflate/.test(r.url()) && files.push(r.url().split('/').pop()));
      await go(p);
      await title(p);
      const has = await p.page.evaluate(() => 'DecompressionStream' in window);
      await drop(p);
      c.assert(!has && files.length > 0, `the library was not loaded (${files}, ${has})`);
      return files.join(', ');
    });

    await c.step('A link that takes 8 s is no failure: Graphics High stays', async () => {
      const p = await open({ graphics: 'high', brk: 'slow-link' });
      const said = [];
      p.page.on('console', (m) => said.push(m.text()));
      await go(p);
      await title(p);
      await drop(p);
      c.assert(!said.some((s) => s.includes('Graphics Low')), said.join(' | '));
      return 'drawn at High';
    });

    for (const [what, label] of [
      ['normal', 'a program'],
      ['targets-normal', 'a render target'],
    ])
      await c.step(`Graphics High, ${label} fails: the game at Low, the setting kept`, async ({ shot }) => {
        const p = await c.newPlayer({
          name: what === 'normal' ? 'Pro' : 'Tar',
          init: [
            breakGl,
            new Function(
              `window.__break = '${what}'; if (!localStorage.getItem('mmo.settings.v1')) ` +
                `localStorage.setItem('mmo.settings.v1', '{"graphics":"high","graphicsDefault":2}');` +
                `window.__sent = []; const s = navigator.sendBeacon.bind(navigator); ` +
                `navigator.sendBeacon = (u, b) => { window.__sent.push(b); return s(u, b); };`,
            ),
          ],
        });
        const g = await p.dbg((d) => d.gfx(500, 'cpu'));
        const world = await p.dbg((d) => d.world());
        const at = await p.probe();
        await p.moveTo(at.x + 6, at.z);
        await sleep(2000);
        const now = await p.probe();
        await p.page.keyboard.press('Escape');
        await p.page.getByRole('button', { name: 'Settings' }).click();
        await p.page.locator('[data-testid=quality-only-low]').scrollIntoViewIfNeeded();
        await shot(p, `low-${what}`);
        const kept = await p.page.evaluate(() => JSON.parse(localStorage.getItem('mmo.settings.v1') ?? '{}').graphics);
        // Choosing a setting now changes what is kept, not what is drawn.
        await p.page.getByRole('button', { name: 'Medium', exact: true }).first().click();
        const g2 = await p.dbg((d) => d.gfx(300, 'cpu'));
        let sent = '';
        if (process.env.DF_REPORT && what === 'normal') {
          await p.page.locator('.panel .x').first().click();
          await p.page.waitForFunction(() => /** @type {any} */ (window).__sent.length > 0, null, { timeout: 260_000 });
          const body = JSON.parse(await p.page.evaluate(() => /** @type {any} */ (window).__sent[0]));
          const r = await fetch(`${c.stack.apiBase}/perf/reports`, { method: 'POST', body: JSON.stringify(body) });
          c.assert(body.hitchCauses?.['low-fallback'] === 1 && body.graphics === 'low', JSON.stringify(body));
          c.assert(r.ok, `the API said ${r.status}: ${await r.text()}`);
          sent = `; the report says ${JSON.stringify(body.hitchCauses)}, the API ${r.status}`;
        }
        await drop(p);
        c.assert(g.graphics === 'low' && g2.graphics === 'low', `drawn at ${g.graphics}, then ${g2.graphics}`);
        c.assert(world.patches > 0 && world.kinds === 34, JSON.stringify(world));
        c.assert(Math.hypot(now.x - at.x, now.z - at.z) > 2, 'the hero did not walk');
        c.assert(kept === 'high', `the kept setting is ${kept}`);
        return `${g.graphics} at scale ${g.scale}, ${world.draws} prop draws; kept: ${kept}${sent}`;
      });

    for (const [what, lang] of [
      ['both', 'en'],
      ['both', 'vi'],
      ['targets-both', 'en'],
    ])
      await c.step(`Nothing can be drawn (${what}, ${lang}): the message, and Try again`, async ({ shot }) => {
        const p = await open({ lang, graphics: 'high', brk: what });
        await go(p);
        await card(p, 'draw').waitFor({ timeout: 60_000 });
        const text = await message(p, card(p, 'draw'), shot, `draw-${what}-${lang}`);
        await mend(p);
        await p.page.locator('[data-testid=boot-reload]').click();
        await title(p);
        await drop(p);
        return `${text}; once mended the button brought the sign-in card`;
      });

    await c.step('At Low, High is chosen in play and its program fails: play goes on at Low', async () => {
      const p = await c.newPlayer({ name: 'Cho', init: [breakGl, new Function(`window.__break = 'normal';`)] });
      const before = await p.dbg((d) => d.gfx(300, 'cpu'));
      await p.page.keyboard.press('Escape');
      await p.page.getByRole('button', { name: 'Settings' }).click();
      await p.page.getByRole('button', { name: 'High', exact: true }).first().click();
      await p.page.locator('[data-testid=quality-only-low]').waitFor({ timeout: 20_000 });
      const after = await p.dbg((d) => d.gfx(500, 'cpu'));
      await drop(p);
      c.assert(before.graphics === 'low' && after.graphics === 'low' && after.scale === before.scale, 'not at Low');
      c.assert(after.frames > 10, `${after.frames} frames in half a second`);
      return `${after.frames} frames in half a second at scale ${after.scale}`;
    });

    for (const lang of ['en', 'vi'])
      await c.step(`In play no target can be made any more (${lang}): the notice, and Try again`, async ({ shot }) => {
        const p = await c.newPlayer({ name: lang === 'en' ? 'Eng' : 'Vie', locale: lang, init: [breakGl] });
        await p.page.evaluate(() => /** @type {any} */ (window.__break = 'targets-both'));
        await p.page.setViewportSize({ width: 800, height: 600 });
        const box = p.page.locator('.mmo-gfx-lost .mmo-lost-card');
        await box.waitFor({ timeout: 20_000 });
        const text = await message(p, box, shot, `notice-${lang}`);
        await p.page.locator('.mmo-gfx-lost button').click();
        await p.page.locator('.mmo-realm-card').first().waitFor({ timeout: 60_000 });
        await drop(p);
        return text;
      });

    await c.step('The old switch is gone: ?meshworld=0 does nothing, its key is cleared', async () => {
      const p = await open({ storage: { 'mmo.mesh_world': '0' } });
      await p.page.goto(c.stack.pageUrl('&meshworld=0'), { waitUntil: 'commit' });
      await title(p);
      const kept = await p.page.evaluate(() => localStorage.getItem('mmo.mesh_world'));
      await drop(p);
      c.assert(kept === null, `still kept: ${kept}`);
      return 'cleared';
    });
  },
};
