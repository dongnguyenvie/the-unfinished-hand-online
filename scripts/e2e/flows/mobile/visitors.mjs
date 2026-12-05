// Visitor-side mobile checks: touch auto-detection, rotation, manifest/COI, install guides and site phone section.
import { hudOverlaps, settled, untilTrue } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';
import {
  assertFit,
  bodyTouch,
  dist,
  FIELD,
  guide,
  guideLayout,
  IOS,
  IOS_APP,
  PHONE,
  PORTRAIT,
  pushStick,
  sheetFit,
  ZALO,
} from './common.mjs';

export async function runVisitors(c) {
  await c.step(
    'A phone turns touch mode on by itself and, held upright, opens straight into the upright layout: no rotate hint, no choice, no tap',
    async ({ shot }) => {
      const v = await c.newVisitor({ name: 'phone', locale: 'vi', screen: PHONE });
      await v.page
        .locator('.mmo-realm-card, [data-testid=sign-in], [data-testid=auth-card]')
        .first()
        .waitFor({ timeout: 30_000 })
        .catch(() => {});
      await untilTrue('body.touch from (pointer: coarse)', () => bodyTouch(v), { timeoutMs: 15_000 });
      await shot(v, 'title-landscape');
      await v.close();
      // A phone opened upright: nothing to tap before the game, the page is the upright one at once.
      const u = await c.newVisitor({ name: 'upfirst', locale: 'vi', screen: PORTRAIT });
      await u.page.locator('[data-testid=auth-card]').waitFor({ timeout: 30_000 });
      await settled(u);
      const got = await u.page.evaluate(() => {
        const d = globalThis.document;
        const card = d.querySelector('[data-testid=auth-card]').getBoundingClientRect();
        return {
          touch: d.body.classList.contains('touch'),
          upright: d.body.classList.contains('upright'),
          hint: d.querySelectorAll('[data-testid=rotate-hint], [data-testid=rotated-frame], #rot-stage').length,
          kept: globalThis.localStorage.getItem('mmo.rotated'),
          inside: card.left >= 0 && card.right <= globalThis.innerWidth && card.bottom <= globalThis.innerHeight,
          scrollW: d.documentElement.scrollWidth,
          W: globalThis.innerWidth,
        };
      });
      c.assert(got.touch && got.upright && got.hint === 0, `upright first screen: ${JSON.stringify(got)}`);
      c.assert(got.inside && got.scrollW <= got.W, `the sign-in card inside 390x844: ${JSON.stringify(got)}`);
      // The title is two lines at most (it was three at 13vw: "The / Unfinished / Hand").
      const titleLines = () =>
        u.page.evaluate(() => {
          const h = globalThis.document.querySelector('[data-testid=auth-card] h1');
          const r = globalThis.document.createRange();
          r.selectNodeContents(h);
          const tops = new Set([...r.getClientRects()].map((q) => Math.round(q.top / 4)));
          return { lines: tops.size, size: parseFloat(globalThis.getComputedStyle(h).fontSize) };
        });
      const t390 = await titleLines();
      c.assert(t390.lines <= 2, `the title is ${t390.lines} lines at 390x844 (${t390.size}px)`);
      await shot(u, 'upright-first-screen-390x844');
      // No hint on the way in either.
      await u.page.setViewportSize({ width: 375, height: 667 });
      await settled(u);
      const t375 = await titleLines();
      c.assert(t375.lines <= 2, `the title is ${t375.lines} lines at 375x667 (${t375.size}px)`);
      c.assert((await u.page.locator('[data-testid=rotate-hint]').count()) === 0, 'a rotate hint at 375x667');
      await u.close();
      return 'body.touch and body.upright with no ?touch and no tap, no rotate hint or frame, the sign-in card inside 390x844 and 375x667, the title on two lines';
    },
  );

  await c.step(
    'Turning the phone in the game (portrait, landscape, portrait by a viewport change): no reload, the game runs, the view fills the screen, the sheet and chat stay open, the held stick lets go, nothing overlaps',
    async ({ shot }) => {
      const p = await c.newPlayer({ name: 'Turn', locale: 'vi', screen: PORTRAIT, query: '&touch=1' });
      await c.debug.op(p.id, 'teleport', { x: FIELD.x + 30, z: FIELD.z - 20 });
      await settled(p);
      const out = [];
      const mark = () => p.page.evaluate(() => (globalThis.__stayed = true));
      const turn = async (size) => {
        await p.page.setViewportSize({ width: size.width, height: size.height });
        await settled(p);
      };
      const view = () =>
        p.page.evaluate(() => {
          const c = globalThis.document.querySelector('canvas#view').getBoundingClientRect();
          return {
            stayed: globalThis.__stayed === true,
            upright: globalThis.document.body.classList.contains('upright'),
            canvas: [Math.round(c.width), Math.round(c.height)],
            W: globalThis.innerWidth,
            H: globalThis.innerHeight,
            held: !!globalThis.document.querySelector('#stick.held'),
            chat: !!globalThis.document.querySelector('#chat.open'),
          };
        });
      // The game goes on: the server moves the hero to a new spot and the view's hero follows (net, sim and drawing alive).
      let step = 0;
      const running = async (label) => {
        const to = { x: FIELD.x + 30 + (++step % 2) * 6, z: FIELD.z - 20 };
        await c.debug.op(p.id, 'teleport', to);
        await untilTrue(
          `${label}: the hero follows a teleport`,
          async () => {
            const q = await p.probe();
            return Math.hypot(q.x - to.x, q.z - to.z) < 2 ? true : null;
          },
          { timeoutMs: 8000, everyMs: 150 },
        );
      };
      /** The layout of the moment: the view fills the page, nothing overlaps, the game goes on, no reload. */
      const check = async (label, upright) => {
        const v = await view();
        c.assert(v.stayed, `${label}: the page reloaded`);
        c.assert(v.upright, `${label}: body.upright is not kept (touch mode keeps it on)`);
        c.assert(v.canvas[0] === v.W && v.canvas[1] >= v.H - 1, `${label}: the view ${v.canvas} in ${v.W}x${v.H}`);
        const hits = await hudOverlaps(p);
        c.assert(hits.length === 0, `${label}: ${hits.join(', ')}`);
        await running(label);
        if (upright) c.assert(v.H > v.W, `${label}: not upright`);
        return v;
      };
      await mark();
      await check('portrait 390x844', true);
      await shot(p, 'turn-0-upright-390x844');

      // A sheet and the chat stay open through a turn; the held stick lets go.
      await p.openPanel('bag');
      await sleep(600);
      await turn(PHONE);
      const side = await sheetFit(p);
      assertFit(c, side, 'bag sheet after turning to 844x390');
      await shot(p, 'turn-1-sheet-landscape-844x390');
      await turn(PORTRAIT);
      const back = await sheetFit(p);
      assertFit(c, back, 'bag sheet after turning back to 390x844');
      await p.openPanel(false);
      await settled(p);
      out.push(`bag sheet open through both turns (844x390 ${side.rect.join(',')}, 390x844 ${back.rect.join(',')})`);

      await p.page.locator('[data-testid=chat-toggle]').tap();
      await p.page.locator('#chat.open').waitFor({ timeout: 5000 });
      await turn(PHONE);
      c.assert((await view()).chat, 'the chat closed on the turn to landscape');
      await turn(PORTRAIT);
      c.assert((await view()).chat, 'the chat closed on the turn back');
      await p.page.locator('[data-testid=chat-toggle]').tap();
      await p.page.locator('#chat.open').waitFor({ state: 'detached', timeout: 5000 });
      out.push('chat open through both turns');

      // A finger held on the stick while the phone turns: the stick lets go (the hero stops, never walks on).
      const box = await p.page.locator('[data-testid=touch-stick]').evaluate((el) => {
        const q = el.getBoundingClientRect();
        return { x: q.left + q.width * 0.35, y: q.top + q.height * 0.65 };
      });
      const cdp = await p.page.context().newCDPSession(p.page);
      const touch = (type, y) =>
        cdp.send('Input.dispatchTouchEvent', {
          type,
          touchPoints: type === 'touchEnd' ? [] : [{ x: Math.round(box.x), y: Math.round(y), id: 1 }],
        });
      await touch('touchStart', box.y);
      for (let i = 1; i <= 4; i++) {
        await touch('touchMove', box.y - 12 * i);
        await sleep(40);
      }
      c.assert((await view()).held, 'the stick is not held before the turn');
      const at = await p.probe();
      await turn(PHONE);
      c.assert(!(await view()).held, 'the stick is still held after the turn');
      await sleep(600);
      const a1 = await p.probe();
      await sleep(600);
      const a2 = await p.probe();
      c.assert(dist(a1, a2) < 0.3, `the hero walks on after the turn (${dist(a1, a2).toFixed(2)})`);
      await touch('touchEnd');
      await cdp.detach();
      out.push(
        `stick released by the turn (moved ${dist(at, a1).toFixed(1)} before it, ${dist(a1, a2).toFixed(2)} after)`,
      );

      await check('landscape 844x390', false);
      await shot(p, 'turn-2-landscape-844x390');
      await turn(PORTRAIT);
      await check('portrait again', true);
      await shot(p, 'turn-3-upright-again-390x844');
      // The stick still works upright after the round trip.
      const from = await p.probe();
      await pushStick(p, 60, 1600);
      await sleep(300);
      const moved = dist(from, await p.probe());
      c.assert(moved > 2, `the stick moved the hero ${moved.toFixed(1)} after the round trip`);
      out.push(
        `canvas ${(await view()).canvas.join('x')} each time, no reload, nothing overlapping, stick walked ${moved.toFixed(1)}`,
      );
      return out.join('; ');
    },
  );

  await c.step(
    'A device that had chosen rotated mode (mmo.rotated, the tab names, an old host page) lands in the normal game: the key is gone, no reload loop',
    async ({ shot }) => {
      const out = [];
      // Seeded once per tab (a session flag), so a reload would show whether the page cleared it for good.
      const OLD_KEY = () => {
        try {
          if (globalThis.sessionStorage.getItem('e2e.seeded')) return;
          globalThis.sessionStorage.setItem('e2e.seeded', '1');
          globalThis.localStorage.setItem('mmo.rotated', '1');
          globalThis.name = 'mmo-rotated-wanted';
        } catch {
          // Storage refused.
        }
      };
      const v = await c.newVisitor({ name: 'oldkey', locale: 'vi', screen: PORTRAIT, init: [OLD_KEY] });
      await v.page.locator('[data-testid=auth-card]').waitFor({ timeout: 30_000 });
      await settled(v);
      const read = () =>
        v.page.evaluate(() => ({
          seeded: globalThis.sessionStorage.getItem('e2e.seeded'),
          kept: globalThis.localStorage.getItem('mmo.rotated'),
          name: globalThis.name,
          frame: globalThis.document.querySelectorAll('[data-testid=rotated-frame], [data-testid=rotated-hint]').length,
          upright: globalThis.document.body.classList.contains('upright'),
        }));
      let got = await read();
      c.assert(got.seeded === '1' && got.kept == null && got.name === '' && got.frame === 0, JSON.stringify(got));
      c.assert(got.upright, `the upright game: ${JSON.stringify(got)}`);
      await v.page.evaluate(() => (globalThis.__stayed = true));
      await sleep(2500);
      c.assert(await v.page.evaluate(() => globalThis.__stayed === true), 'the page reloaded on its own (a loop)');
      await shot(v, 'old-key-cleared-390x844');
      // A reload keeps it gone (the seed runs once per tab).
      await v.page.reload({ waitUntil: 'domcontentloaded' });
      await v.page.locator('[data-testid=auth-card]').waitFor({ timeout: 30_000 });
      got = await read();
      c.assert(got.kept == null && got.frame === 0, `after a reload ${JSON.stringify(got)}`);
      out.push(
        'mmo.rotated and the window name cleared at start, the upright sign-in card, no reload on its own or after one',
      );

      // An old host page still open in a tab: its frame (this page, named mmo-rotated) takes the tab back.
      const origin = new URL(c.stack.pageUrl()).origin;
      await v.page.route(`${origin}/old-host.html`, (r) =>
        r.fulfill({
          contentType: 'text/html',
          body: `<!doctype html><title>old host</title><iframe name="mmo-rotated" src="${c.stack.pageUrl()}" style="width:844px;height:390px"></iframe>`,
        }),
      );
      await v.page.evaluate(() => {
        globalThis.name = 'mmo-rotated-wanted';
        globalThis.localStorage.setItem('mmo.rotated', '1');
      });
      await v.page.goto(`${origin}/old-host.html`);
      await v.page.waitForURL((u) => u.pathname.startsWith('/play'), { timeout: 30_000 });
      await v.page.locator('[data-testid=auth-card]').waitFor({ timeout: 30_000 });
      got = await read();
      const frames = v.page.frames().length;
      c.assert(
        frames === 1 && got.kept == null && got.name === '',
        `old host: ${frames} frames ${JSON.stringify(got)}`,
      );
      out.push(
        'an old host page with its frame: the frame replaces the host with the plain game, one document, key gone',
      );
      await v.close();
      return out.join('; ');
    },
  );

  await c.step('The game installs: its manifest, no installability error, cross-origin isolated', async () => {
    const v = await c.newVisitor({ name: 'installer', locale: 'vi', screen: PHONE });
    await v.page.waitForLoadState('load');
    const cdp = await v.page.context().newCDPSession(v.page);
    const m = await cdp.send('Page.getAppManifest');
    // Playwright's contexts are incognito windows, where Chrome installs nothing: that one is the browser's, not ours.
    const all = (await cdp.send('Page.getInstallabilityErrors')).installabilityErrors ?? [];
    const errors = all.filter((e) => e.errorId !== 'in-incognito');
    await cdp.detach();
    const json = JSON.parse(m.data ?? '{}');
    const iso = await v.page.evaluate(() => ({
      isolated: globalThis.crossOriginIsolated,
      sab: typeof globalThis.SharedArrayBuffer,
      apple: !!globalThis.document.querySelector('link[rel=apple-touch-icon]'),
      capable: globalThis.document.querySelector('meta[name=apple-mobile-web-app-capable]')?.content,
    }));
    await v.close();
    c.assert(m.url.endsWith('/manifest.webmanifest'), `manifest ${m.url}`);
    c.assert((m.errors ?? []).length === 0, `manifest errors ${JSON.stringify(m.errors)}`);
    c.assert(errors.length === 0, `installability ${errors.map((e) => e.errorId).join(', ')}`);
    c.assert(json.start_url === '/play/' && json.display === 'fullscreen', `manifest ${m.data}`);
    c.assert(json.orientation === undefined, `the manifest locks the orientation: ${json.orientation}`);
    c.assert(iso.isolated === true && iso.sab === 'function', `isolation ${JSON.stringify(iso)}`);
    c.assert(iso.apple && iso.capable === 'yes', 'no apple-touch-icon or apple-mobile-web-app-capable');
    const icons = json.icons.map((i) => `${i.sizes}${i.purpose === 'maskable' ? ' maskable' : ''}`).join(', ');
    return (
      `manifest ${json.name} (${json.short_name}), start ${json.start_url}, display ${json.display} ` +
      `(${json.display_override.join(' → ')}), orientation ${json.orientation ?? 'unset'}, icons ${icons}; installability errors: none ` +
      `(Chrome lists ${all.map((e) => e.errorId).join(', ') || 'nothing'}: the test browser is incognito); ` +
      `crossOriginIsolated ${iso.isolated}, SharedArrayBuffer ${iso.sab}`
    );
  });

  await c.step(
    'The install guide (iPhone): opens once by itself, readable at 390x844 and 844x390',
    async ({ shot }) => {
      const v = await c.newVisitor({ name: 'ios', locale: 'vi', screen: PORTRAIT, init: [IOS], installGuide: true });
      await guide(v).waitFor({ state: 'visible', timeout: 60_000 });
      await sleep(600);
      const up = await guideLayout(v);
      c.assert(up.platform === 'ios', `opened on ${up.platform}`);
      c.assert(up.inside && up.onTop, `390x844: ${JSON.stringify(up)}`);
      c.assert(up.steps === 4 && up.pictures === 4 && up.font >= 18, `390x844: ${JSON.stringify(up)}`);
      await shot(v, 'install-guide-ios-390x844');
      await v.page.locator('.mmo-install > .body').evaluate((el) => el.scrollTo(0, el.scrollHeight));
      await sleep(300);
      await shot(v, 'install-guide-ios-390x844-end');
      await v.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await settled(v);
      const side = await guideLayout(v);
      c.assert(side.inside && side.onTop && side.steps === 4, `844x390: ${JSON.stringify(side)}`);
      await v.page.locator('.mmo-install > .body').evaluate((el) => el.scrollTo(0, 0));
      await shot(v, 'install-guide-ios-844x390');
      // The Android guide is one tap away.
      await v.page.locator('[data-testid=install-tab-android]').tap();
      await v.page.locator('[data-testid=install-steps-android]').waitFor({ timeout: 5000 });
      await shot(v, 'install-guide-android-tab-844x390');
      // Closed once: it does not open by itself again on this device.
      await v.page.locator('[data-testid=install-done]').tap();
      await guide(v).waitFor({ state: 'detached', timeout: 5000 });
      await v.page.reload({ waitUntil: 'domcontentloaded' });
      await v.page.locator('[data-testid=auth-card]').waitFor({ timeout: 60_000 });
      await sleep(2500);
      const again = await guide(v).count();
      const kept = await v.page.evaluate(() => globalThis.localStorage.getItem('mmo.install_hint'));
      await v.close();
      c.assert(again === 0 && kept === '1', `after Đã hiểu: ${again} guide(s), flag ${kept}`);
      return (
        `iOS guide first (navigator.standalone), 4 steps with 4 pictures, ${up.font} px print, inside and on top ` +
        `at 390x844 and 844x390; the Android tab; none after Đã hiểu and a reload (mmo.install_hint = 1)`
      );
    },
  );

  await c.step(
    'The install guide (Android): Chrome’s Install button where it offers one, the ⋮ steps otherwise',
    async ({ shot }) => {
      const v = await c.newVisitor({ name: 'android', locale: 'vi', screen: PORTRAIT, installGuide: true });
      await guide(v).waitFor({ state: 'visible', timeout: 60_000 });
      await sleep(600);
      const up = await guideLayout(v);
      c.assert(up.platform === 'android' && up.steps === 4 && up.pictures === 4, JSON.stringify(up));
      c.assert((await v.page.locator('[data-testid=install-now]').count()) === 0, 'an Install button with no prompt');
      await shot(v, 'install-guide-android-390x844');
      // Chrome's `beforeinstallprompt`, as the test browser (incognito) never fires it: the button calls prompt().
      await v.page.evaluate(() => {
        const e = new Event('beforeinstallprompt', { cancelable: true });
        e.prompt = async () => {
          globalThis.__prompted = (globalThis.__prompted ?? 0) + 1;
        };
        e.userChoice = Promise.resolve({ outcome: 'accepted' });
        globalThis.dispatchEvent(e);
      });
      const now = v.page.locator('[data-testid=install-now]');
      await now.waitFor({ state: 'visible', timeout: 5000 });
      await shot(v, 'install-guide-android-button-390x844');
      await now.tap();
      await guide(v).waitFor({ state: 'detached', timeout: 5000 });
      const prompted = await v.page.evaluate(() => globalThis.__prompted ?? 0);
      const kept = await v.page.evaluate(() => globalThis.localStorage.getItem('mmo.install_hint'));
      await v.close();
      c.assert(prompted === 1 && kept === '1', `prompted ${prompted}, flag ${kept}`);
      return 'Android guide first off iOS, the ⋮ steps; a beforeinstallprompt adds Cài đặt, which calls prompt() once and closes the guide';
    },
  );

  await c.step(
    'The install guide: “Mở bằng Safari” first inside Zalo; never in the app opened from the Home Screen',
    async ({ shot }) => {
      const z = await c.newVisitor({
        name: 'zalo',
        locale: 'vi',
        screen: PORTRAIT,
        init: [IOS, ZALO],
        installGuide: true,
      });
      await guide(z).waitFor({ state: 'visible', timeout: 60_000 });
      await z.page.locator('[data-testid=install-in-app]').waitFor({ state: 'visible', timeout: 5000 });
      await sleep(600);
      await shot(z, 'install-guide-zalo-390x844');
      await z.close();
      const app = await c.newVisitor({
        name: 'ios-app',
        locale: 'vi',
        screen: PHONE,
        init: [IOS_APP],
        installGuide: true,
      });
      await app.page.locator('[data-testid=auth-card]').waitFor({ timeout: 60_000 });
      await sleep(3000);
      const inApp = await guide(app).count();
      await app.close();
      c.assert(inApp === 0, 'the install guide opens in the installed app');
      return 'the in-app note with its picture for a Zalo user agent; no guide with navigator.standalone true';
    },
  );

  await c.step(
    'The site’s “Play on your phone” section, linked from the hero, at 390 and 1280 px in Vietnamese and English',
    async ({ shot }) => {
      const rows = [];
      for (const [lang, path] of [
        ['vi', '/vi/'],
        ['en', '/'],
      ]) {
        for (const screen of [PORTRAIT, { width: 1280, height: 900 }]) {
          const v = await c.newVisitor({ name: `site-${lang}`, locale: lang, screen });
          await v.page.goto(`${c.stack.webUrl}${path}`, { waitUntil: 'load' });
          const link = v.page.locator('.play-note a[href="#phone"]');
          c.assert((await link.count()) === 1, `${path}: no link to #phone in the hero`);
          await link.click();
          await sleep(800);
          const s = await v.page.evaluate(() => {
            const d = globalThis.document;
            const sec = d.getElementById('phone');
            const r = sec.getBoundingClientRect();
            return {
              top: Math.round(r.top),
              hash: globalThis.location.hash,
              guides: sec.querySelectorAll('.phone-guide').length,
              pictures: sec.querySelectorAll('.phone-steps li svg').length,
              wide: d.documentElement.scrollWidth <= globalThis.innerWidth,
            };
          });
          c.assert(
            s.hash === '#phone' && s.guides === 2 && s.pictures === 8,
            `${path} ${screen.width}: ${JSON.stringify(s)}`,
          );
          c.assert(s.wide, `${path} ${screen.width}: the page scrolls sideways`);
          await shot(v, `site-phone-${lang}-${screen.width}`);
          await v.page.evaluate(() => globalThis.scrollBy(0, globalThis.innerHeight * 0.8));
          await sleep(300);
          await shot(v, `site-phone-${lang}-${screen.width}-more`);
          await v.close();
          rows.push(`${path} at ${screen.width} px: 2 guides, 8 pictures, no sideways scroll`);
        }
      }
      return rows.join('; ');
    },
  );
}
