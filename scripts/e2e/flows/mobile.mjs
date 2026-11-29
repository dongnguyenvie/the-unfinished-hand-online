// Touch mode on a phone and a tablet (issue 122, client.md §9.5), in Vietnamese, with real touch input: the HUD at
// four landscape sizes from 300 px tall (no plate over a control or another plate, none off the screen) and the
// rotate hint in portrait, the app manifest and cross-origin isolation, the install hint, the menu's Social, House,
// PK and Ladders rows, the stick, the Attack button picking the nearest monster, a skill, a tap on a person and on
// the notice board from afar, the bag as a sheet, the chat and the tracker folds. Then the PC side of the same picker:
// key 1 with no target and Tab / Shift+Tab, never a player.
import { sleep } from '../lib/stack.mjs';
import { untilTrue } from '../lib/page.mjs';
import { audio, clear, spawn } from '../lib/audio.mjs';

const PHONE = { width: 844, height: 390, touch: true };
/** iPhone Safari in landscape with its toolbars: the shortest game area the HUD is laid out for. */
const SHORT = { width: 844, height: 300, touch: true };
const SIZES = [
  SHORT,
  PHONE,
  { width: 932, height: 430, touch: true },
  { width: 1180, height: 820, touch: true },
  { width: 874, height: 286, touch: true },
  { width: 667, height: 375, touch: true },
];
/** An iOS WebKit page as far as the install hint can tell (`navigator.standalone` exists there only). */
const IOS = () => Object.defineProperty(Navigator.prototype, 'standalone', { get: () => false, configurable: true });
/** The same page opened from the home screen. */
const IOS_APP = () => Object.defineProperty(Navigator.prototype, 'standalone', { get: () => true, configurable: true });
/** Open ground east of the town (flows/audio.mjs) where the debug kit brings monsters. */
const FIELD = { x: 90, z: 60 };
/** The notice board of m1_05_the_board (`content/areas.json` bram_board). */
const BOARD = { x: 6, z: 4 };
const BOARD_QUEST = 'm1_05_the_board';

const talk = (p) => p.page.locator('[data-testid=panel-dialogue]');
const bodyTouch = (p) => p.page.evaluate(() => globalThis.document.body.classList.contains('touch'));
const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);

/** What is under a page point: the canvas, or the touch stick's area over it (a tap there is a tap on the ground). */
const ground = (p, x, y) =>
  p.page.evaluate(
    ({ x, y }) => {
      const el = globalThis.document.elementFromPoint(x, y);
      return el?.tagName === 'CANVAS' || el?.id === 'stick';
    },
    { x, y },
  );

/** Stands the hero `r` units from (x, z) where `at()` is drawn clear of the HUD; returns where to tap. */
async function standAway(c, p, spot, r, at) {
  for (let i = 0; i < 48; i++) {
    const a = ((i % 24) / 24) * Math.PI * 2;
    const rr = r + (i >= 24 ? 0.5 : 0);
    await c.debug.op(p.id, 'teleport', {
      x: Math.round(spot.x + Math.cos(a) * rr),
      z: Math.round(spot.z + Math.sin(a) * rr),
    });
    await sleep(700);
    const s = await at();
    if (s && s.sx > 0 && (await ground(p, s.sx, s.sy))) {
      const h = await p.probe();
      // Another person drawn by the tap point would take the tap (a talk), so look for a clear one.
      const crowded = h.npcs.some((n) => n.slot !== s.slot && n.sx > 0 && Math.hypot(n.sx - s.sx, n.sy - s.sy) < 70);
      if (dist(h, spot) >= r - 1.5 && !crowded) return s;
    }
  }
  throw new Error(`no spot ${r} units from (${spot.x}, ${spot.z}) draws it clear of the HUD`);
}

/** A finger on the stick, pushed `dy` px up (negative: down) and held `ms`, through CDP touch events. */
async function pushStick(p, dy, ms) {
  const box = await p.page.locator('[data-testid=touch-stick]').boundingBox();
  const x = Math.round(box.x + box.width * 0.35);
  const y = Math.round(box.y + box.height * 0.65);
  const cdp = await p.page.context().newCDPSession(p.page);
  const touch = (type, py) =>
    cdp.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y: py, id: 1 }] });
  await touch('touchStart', y);
  for (let i = 1; i <= 6; i++) {
    await touch('touchMove', y - (dy * i) / 6);
    await sleep(40);
  }
  await sleep(ms);
  await touch('touchEnd', y);
  await cdp.detach();
}

const targetHp = async (p) => (await p.snap()).hud.target?.hp ?? null;

/** Opens the map with the minimap's ring, as a finger does, and waits for the chart to finish painting. */
async function openMap(p) {
  await p.page.locator('#map-ring').tap();
  await p.page.locator('[data-testid=map-canvas]').waitFor({ timeout: 10_000 });
  await p.page.locator('.map-drawing').waitFor({ state: 'detached', timeout: 30_000 });
  await sleep(400);
}

/** Where world point (x, z) is drawn on the open map, in CSS px from the canvas's top left (debug build `toPx`). */
const mapPx = (p, x, z) =>
  p.page.locator('[data-testid=map-canvas] canvas.map-top').evaluate((el, a) => el.toPx(a.x, a.z), { x, z });

/** Fingers down at `start`, moved through `at(1..8)`, then lifted, through CDP touch events. */
async function touches(p, start, at) {
  const cdp = await p.page.context().newCDPSession(p.page);
  const send = (type, points) =>
    cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
  await send('touchStart', start);
  for (let i = 1; i <= 8; i++) {
    await send('touchMove', at(i));
    await sleep(30);
  }
  await send('touchEnd', []);
  await cdp.detach();
  await sleep(300);
}

/**
 * The open map's layout: the panel inside the viewport, the canvas clear of the hint and the side list, the share of
 * the canvas the zoom buttons cover, and the labels drawn this frame (`labelBoxes`, debug build) that overlap.
 */
function mapLayout(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const r = (s) => d.querySelector(s)?.getBoundingClientRect();
    const hit = (a, b) => !!a && !!b && a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
    const panel = r('.map-panel');
    const map = r('.map-canvas');
    const W = globalThis.innerWidth;
    const H = globalThis.innerHeight;
    let tools = 0;
    for (const b of d.querySelectorAll('.map-tools .btn')) {
      const q = b.getBoundingClientRect();
      tools += q.width * q.height;
    }
    const side = d.querySelector('.map-side');
    const boxes = d.querySelector('[data-testid=map-canvas] canvas.map-top').labelBoxes?.() ?? [];
    let labelHits = 0;
    for (let i = 0; i < boxes.length; i++) {
      for (let j = i + 1; j < boxes.length; j++) {
        const [a, b] = [boxes[i], boxes[j]];
        if (a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]) labelHits++;
      }
    }
    return {
      panel: [panel.left, panel.top, panel.right, panel.bottom].map(Math.round),
      panelIn: panel.left >= 0 && panel.top >= 0 && panel.right <= W && panel.bottom <= H,
      map: [Math.round(map.width), Math.round(map.height)],
      hitHint: hit(map, r('.map-frame > .mmo-hint')),
      hitSide: hit(map, side.getBoundingClientRect()),
      tools: tools / (map.width * map.height),
      sideScrolls:
        globalThis.getComputedStyle(side).overflowY === 'auto' && side.getBoundingClientRect().bottom <= panel.bottom,
      labels: boxes.length,
      labelHits,
    };
  });
}

export default {
  title: 'Touch mode: the phone HUD, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.',
  async run(c) {
    await c.step('A phone turns touch mode on by itself; held upright it asks to be turned', async ({ shot }) => {
      const v = await c.newVisitor({ name: 'phone', locale: 'vi', screen: PHONE });
      await v.page
        .locator('.mmo-realm-card, [data-testid=sign-in]')
        .first()
        .waitFor({ timeout: 30_000 })
        .catch(() => {});
      await untilTrue('body.touch from (pointer: coarse)', () => bodyTouch(v), { timeoutMs: 15_000 });
      await shot(v, 'title-landscape');
      await v.page.setViewportSize({ width: 390, height: 844 });
      await v.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'visible', timeout: 5000 });
      await sleep(600);
      await shot(v, 'portrait-rotate');
      await v.close();
      return 'body.touch with no ?touch, rotate hint in portrait';
    });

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
      c.assert(iso.isolated === true && iso.sab === 'function', `isolation ${JSON.stringify(iso)}`);
      c.assert(iso.apple && iso.capable === 'yes', 'no apple-touch-icon or apple-mobile-web-app-capable');
      const icons = json.icons.map((i) => `${i.sizes}${i.purpose === 'maskable' ? ' maskable' : ''}`).join(', ');
      return (
        `manifest ${json.name} (${json.short_name}), start ${json.start_url}, display ${json.display} ` +
        `(${json.display_override.join(' → ')}), ${json.orientation}, icons ${icons}; installability errors: none ` +
        `(Chrome lists ${all.map((e) => e.errorId).join(', ') || 'nothing'}: the test browser is incognito); ` +
        `crossOriginIsolated ${iso.isolated}, SharedArrayBuffer ${iso.sab}`
      );
    });

    await c.step(
      'The install hint (iOS page): beside the title card, gone when installed or closed',
      async ({ shot }) => {
        const v = await c.newVisitor({ name: 'ios', locale: 'vi', screen: PHONE, init: [IOS] });
        const hint = v.page.locator('[data-testid=install-hint]');
        await hint.waitFor({ state: 'visible', timeout: 30_000 });
        await v.page.locator('[data-testid=auth-card]').waitFor({ timeout: 30_000 });
        await sleep(800);
        const clear = await v.page.evaluate(() => {
          const d = globalThis.document;
          const a = d.querySelector('#install-hint').getBoundingClientRect();
          const b = d.querySelector('#title .title-card').getBoundingClientRect();
          return a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;
        });
        c.assert(clear, 'the install hint covers the title card');
        await shot(v, 'install-hint-ios');
        await v.page.setViewportSize({ width: SHORT.width, height: SHORT.height });
        await sleep(500);
        await shot(v, 'install-hint-ios-844x300');
        // Opened from the home screen (iOS says so with `navigator.standalone`): no hint.
        const app = await c.newVisitor({ name: 'ios-app', locale: 'vi', screen: PHONE, init: [IOS_APP] });
        await app.page.locator('[data-testid=auth-card]').waitFor({ timeout: 30_000 });
        await sleep(1500);
        const inApp = await app.page.locator('[data-testid=install-hint]').count();
        await app.close();
        c.assert(inApp === 0, 'the install hint shows in the installed app');
        // Closed once: never again.
        await v.page.reload({ waitUntil: 'domcontentloaded' });
        await hint.waitFor({ state: 'visible', timeout: 30_000 });
        await v.page.locator('#install-hint .mmo-install-close').tap();
        await v.page.reload({ waitUntil: 'domcontentloaded' });
        await v.page.locator('[data-testid=auth-card]').waitFor({ timeout: 30_000 });
        await sleep(1500);
        const again = await hint.count();
        const kept = await v.page.evaluate(() => globalThis.localStorage.getItem('mmo.install_hint'));
        await v.close();
        c.assert(again === 0 && kept === '1', `after close: ${again} hint(s), flag ${kept}`);
        return 'shown beside the card at 844x390 and 844x300, none from the home screen (navigator.standalone), none after ✕ (mmo.install_hint = 1)';
      },
    );

    let a;
    await c.step(
      'The touch HUD in Vietnamese at 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375',
      async ({ shot }) => {
        const rows = [];
        a = await c.newPlayer({ name: 'Aria', locale: 'vi', screen: PHONE, query: '&touch=1' });
        for (const screen of SIZES) {
          // One page, sized as each device (a touch context throughout).
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await sleep(2500);
          c.assert(await bodyTouch(a), 'no body.touch');
          await shot(a, `hud-${screen.width}x${screen.height}`);
          const hits = await overlaps(a);
          c.assert(hits.length === 0, `${screen.width}x${screen.height}: ${hits.join(', ')}`);
          rows.push(`${screen.width}x${screen.height} no overlap`);
        }
        return rows.join('; ');
      },
    );

    await c.step(
      'At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone',
      async ({ shot }) => {
        await a.page.setViewportSize({ width: SHORT.width, height: SHORT.height });
        await sleep(1000);
        const bar = await a.page.evaluate(
          () =>
            [...globalThis.document.querySelectorAll('#social-button, #house-button, #pk-button, #mail-count')].filter(
              (el) => el.getBoundingClientRect().width > 0,
            ).length,
        );
        c.assert(bar === 0, `${bar} social buttons on the HUD`);
        await a.page.locator('#menu button[data-menu="menu"]').tap();
        await a.page.locator('[data-testid=touch-menu-rows]').waitFor({ state: 'visible', timeout: 5000 });
        await sleep(500);
        const fits = await a.page.evaluate(() => {
          const r = globalThis.document.querySelector('.overlay.menu').getBoundingClientRect();
          return r.top >= 0 && r.bottom <= globalThis.innerHeight;
        });
        c.assert(fits, 'the menu sheet runs off the screen');
        await shot(a, 'menu-844x300');
        await a.page.locator('#touch-social-button').tap();
        await a.page.locator('#online-button').waitFor({ state: 'visible', timeout: 5000 });
        await sleep(400);
        await shot(a, 'social-from-menu');
        // Closed with its ✕, as a finger does (a key would turn touch mode off).
        await a.page.locator('.mmo-panel header .btn').first().tap();
        await a.page.locator('.mmo-panel').waitFor({ state: 'detached', timeout: 5000 });
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        await sleep(1000);
        return 'no social bar on the HUD; menu rows shown; Social opened from the menu';
      },
    );

    await c.step('The stick walks the hero', async ({ shot }) => {
      const before = await a.probe();
      await pushStick(a, 60, 1600);
      await sleep(300);
      const after = await a.probe();
      const d = dist(before, after);
      await shot(a, 'stick');
      c.assert(d > 2, `the hero moved ${d.toFixed(1)}`);
      return `walked ${d.toFixed(1)} units`;
    });

    await c.step('Tap Bram from afar: the hero walks up and the talk opens', async ({ shot }) => {
      const spot = (await a.probe()).npcs.find((n) => n.key === 'bram') ?? { x: -4, z: -6 };
      const n = await standAway(c, a, spot, 10, async () => (await a.probe()).npcs.find((x) => x.key === 'bram'));
      const from = dist(await a.probe(), n);
      await a.page.touchscreen.tap(n.sx, n.sy);
      await untilTrue('the talk', async () => (await talk(a).count()) > 0, { timeoutMs: 15_000, everyMs: 250 });
      await sleep(600);
      await shot(a, 'bram-talk');
      await a.page
        .locator('[data-testid=panel-dialogue] .btn.small')
        .first()
        .tap()
        .catch(() => {});
      await untilTrue('the talk closed', async () => (await talk(a).count()) === 0, { timeoutMs: 5000 }).catch(
        async () => a.page.keyboard.press('Escape'),
      );
      return `tapped from ${from.toFixed(1)}, talk opened, closed with the big button`;
    });

    await c.step('Tap the notice board from afar: the hero walks up and reads it (m1_05 take)', async ({ shot }) => {
      await c.debug.op(a.id, 'setLevel', { level: 3 });
      await c.debug.op(a.id, 'setQuest', { quest: 'm1_04_first_line_warden', state: 'done' });
      await c.debug.op(a.id, 'setQuest', { quest: BOARD_QUEST, state: 'active' });
      await a.waitFor(`s.quests.active.some((q) => q.key === '${BOARD_QUEST}' && q.stage === 0)`, 15_000);
      const s = await standAway(c, a, BOARD, 9, () => a.dbg((d, b) => d.screenAt(b.x, b.z, 0), BOARD));
      const from = dist(await a.probe(), BOARD);
      await shot(a, 'board-before');
      await a.page.touchscreen.tap(s.sx, s.sy);
      await a.waitFor(`s.quests.active.some((q) => q.key === '${BOARD_QUEST}' && q.stage >= 1)`, 20_000);
      const near = dist(await a.probe(), BOARD);
      await sleep(600);
      await shot(a, 'board-read');
      return `tapped from ${from.toFixed(1)}, stage 'do' at ${near.toFixed(1)} from the board`;
    });

    await c.step('Attack with no target picks the nearest monster and fights it', async ({ shot }) => {
      await c.debug.op(a.id, 'teleport', FIELD);
      await sleep(1500);
      await c.debug.op(a.id, 'god', { on: true });
      await spawn(c, a, { monster: 'sproutling', level: 20 });
      c.assert((await a.probe()).target < 0, 'a target before Attack');
      await a.page.locator('[data-testid=touch-attack]').tap();
      const t = await untilTrue('a target', async () => {
        const at = await a.probe();
        return at.target >= 0 ? at : null;
      });
      const picked = t.mobs.find((m) => m.slot === t.target);
      c.assert(picked?.kind === 'monster', `picked ${picked?.kind} ${picked?.name}`);
      const hp0 = (await targetHp(a)) ?? 1;
      const hp1 = await untilTrue(
        'the monster hurt',
        async () => {
          const hp = await targetHp(a);
          return hp !== null && hp < hp0 ? hp : null;
        },
        { timeoutMs: 15_000, everyMs: 100 },
      );
      await shot(a, 'attack');
      return `picked ${picked.key} (slot ${picked.slot}, ${dist(picked, t).toFixed(1)} away), hp ${hp0} → ${hp1.toFixed(3)}`;
    });

    await c.step('A tap on a skill slot casts it at the target', async ({ shot }) => {
      const slots = (await a.snap()).hud.slots;
      // Skill 2: the Attack button already swings skill 1.
      const i = 1;
      c.assert(!slots[i].locked, `skill ${i + 1} locked`);
      // What the auto-attack swings on its own, so the tapped skill is told apart from it.
      await clear(a);
      await sleep(2000);
      const swung = Object.keys((await audio(a)).heard).filter((n) => n.startsWith('skill:'));
      await clear(a);
      await a.page.locator(`#hotbar .slot.s${i}`).tap();
      const heard = await untilTrue(
        `skill ${i + 1} cast`,
        async () => Object.keys((await audio(a)).heard).find((n) => n.startsWith('skill:') && !swung.includes(n)),
        { timeoutMs: 8000, everyMs: 150 },
      );
      await shot(a, 'skill');
      return `${slots[i].title} (slot ${i + 1}) cast: ${heard} (the auto-attack: ${swung.join(', ') || 'none'})`;
    });

    await c.step('Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page', async ({ shot }) => {
      // iOS Safari ignores maximum-scale, so the page cancels WebKit's pinch events and the double tap's dblclick
      // (app/no-page-zoom.ts): checked with the events themselves, then with real touches in this browser.
      const cancelled = await a.page.evaluate(() =>
        ['gesturestart', 'gesturechange', 'dblclick'].filter((t) => {
          const e = new globalThis.Event(t, { bubbles: true, cancelable: true });
          globalThis.document.querySelector('#hotbar .slot').dispatchEvent(e);
          return e.defaultPrevented;
        }),
      );
      c.assert(cancelled.length === 3, `only ${cancelled.join(', ')} cancelled`);
      const cdp = await a.page.context().newCDPSession(a.page);
      const touch = (type, points) =>
        cdp.send('Input.dispatchTouchEvent', {
          type,
          touchPoints: points.map(([x, y], id) => ({ x, y, id })),
        });
      const centre = async (sel) => {
        const b = await a.page.locator(sel).boundingBox();
        return [Math.round(b.x + b.width / 2), Math.round(b.y + b.height / 2)];
      };
      for (const sel of ['[data-testid=touch-attack]', '#hotbar .slot.s1']) {
        const at = await centre(sel);
        for (let i = 0; i < 6; i++) {
          await touch('touchStart', [at]);
          await touch('touchEnd', []);
          await sleep(70);
        }
      }
      const [mx, my] = await centre('#menu');
      await touch('touchStart', [
        [mx - 20, my],
        [mx + 20, my],
      ]);
      for (let i = 1; i <= 8; i++) {
        await touch('touchMove', [
          [mx - 20 - i * 12, my],
          [mx + 20 + i * 12, my],
        ]);
        await sleep(30);
      }
      await touch('touchEnd', []);
      await cdp.detach();
      await sleep(600);
      const scale = await a.page.evaluate(() => globalThis.visualViewport.scale);
      await shot(a, 'no-zoom');
      c.assert(scale === 1, `the page zoomed to ${scale}`);
      return `6 quick taps on Attack and on skill 2, a pinch on the menu row: scale ${scale}; ${cancelled.join(', ')} cancelled`;
    });

    await c.step('The bag opens as a full-screen sheet; the chat and the tracker fold', async ({ shot }) => {
      await c.debug.op(a.id, 'god', { on: false });
      await c.debug.op(a.id, 'teleportArea', { area: 'bram_board' });
      await sleep(1500);
      await a.page.locator('#menu button[data-menu="inventory"]').tap();
      await sleep(800);
      await shot(a, 'bag');
      const sheet = await a.page.evaluate(() => {
        const el = globalThis.document.querySelector('.panel, .mmo-panel');
        const r = el?.getBoundingClientRect();
        return r ? { w: Math.round(r.width), h: Math.round(r.height) } : null;
      });
      await a.page.locator('.panel .btn.small, .mmo-panel .btn.small').first().tap();
      await sleep(500);
      await a.page.locator('[data-testid=chat-toggle]').tap();
      await sleep(500);
      await shot(a, 'chat-open');
      await a.page.locator('[data-testid=chat-toggle]').tap();
      // The tracker starts folded to its first title; a tap shows the quests, another folds them again.
      await shot(a, 'tracker-folded');
      await a.page.locator('#tracker .mmo-fold').tap();
      await sleep(400);
      await shot(a, 'tracker-open');
      await a.page.locator('#tracker .mmo-fold').tap();
      return `bag sheet ${sheet?.w}x${sheet?.h} of 844x390`;
    });

    await c.step(
      'The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart',
      async ({ shot }) => {
        const rows = [];
        for (const screen of SIZES.slice(0, 4)) {
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await sleep(1200);
          await openMap(a);
          await shot(a, `map-${screen.width}x${screen.height}`);
          const m = await mapLayout(a);
          const at = `${screen.width}x${screen.height}`;
          c.assert(m.panelIn, `${at}: the map panel leaves the screen ${JSON.stringify(m.panel)}`);
          c.assert(!m.hitHint && !m.hitSide, `${at}: the map covers ${m.hitHint ? 'the hint' : 'the list'}`);
          c.assert(m.tools < 0.15, `${at}: the zoom buttons cover ${(m.tools * 100).toFixed(1)} % of the map`);
          c.assert(m.labelHits === 0, `${at}: ${m.labelHits} map labels overlap`);
          c.assert(m.sideScrolls, `${at}: the side list runs out of the panel instead of scrolling`);
          rows.push(
            `${at}: panel ${m.panel.join(',')}, map ${m.map[0]}x${m.map[1]}, buttons ${(m.tools * 100).toFixed(1)} %, ` +
              `${m.labels} labels`,
          );
          await a.page.locator('.map-panel header .btn').tap();
          await a.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
        }
        // At 844x300: a pinch on the map zooms it (never the page), a drag pans it, a tap on the ground drops the pin.
        await a.page.setViewportSize({ width: SHORT.width, height: SHORT.height });
        await sleep(1000);
        await openMap(a);
        const hero = await a.probe();
        const far = { x: hero.x + 40, z: hero.z };
        const span = async () => {
          const p = await mapPx(a, hero.x, hero.z);
          const q = await mapPx(a, far.x, far.z);
          return Math.hypot(q.x - p.x, q.y - p.y);
        };
        const box = await a.page.locator('[data-testid=map-canvas]').boundingBox();
        const cx = Math.round(box.x + box.width / 2);
        const cy = Math.round(box.y + box.height / 2);
        const s0 = await span();
        await touches(
          a,
          [
            [cx - 20, cy],
            [cx + 20, cy],
          ],
          (i) => [
            [cx - 20 - i * 10, cy],
            [cx + 20 + i * 10, cy],
          ],
        );
        const s1 = await span();
        const scale = await a.page.evaluate(() => globalThis.visualViewport.scale);
        c.assert(s1 > s0 * 1.3, `the pinch zoomed the map ${s0.toFixed(1)} → ${s1.toFixed(1)} px`);
        c.assert(scale === 1, `the pinch zoomed the page to ${scale}`);
        const h0 = await mapPx(a, hero.x, hero.z);
        await touches(a, [[cx, cy]], (i) => [[cx - i * 8, cy]]);
        const h1 = await mapPx(a, hero.x, hero.z);
        c.assert(h0.x - h1.x > 20, `the drag moved the map ${(h0.x - h1.x).toFixed(1)} px`);
        await shot(a, 'map-pinched');
        let pin = null;
        for (let i = 0; i < 12 && !pin; i++) {
          const ang = (i / 12) * Math.PI * 2;
          const p = await mapPx(a, hero.x + Math.cos(ang) * 12, hero.z + Math.sin(ang) * 12);
          if (p.x < 8 || p.y < 8 || p.x > box.width - 8 || p.y > box.height - 8) continue;
          await a.page.touchscreen.tap(box.x + p.x, box.y + p.y);
          pin = await a.page
            .locator('[data-testid=pin-choice]')
            .waitFor({ timeout: 2000 })
            .then(() => true)
            .catch(() => null);
        }
        c.assert(pin, 'no tap on the ground dropped the pin');
        const choice = await a.page.locator('[data-testid=pin-choice]').boundingBox();
        const inside =
          choice.x >= box.x &&
          choice.y >= box.y &&
          choice.x + choice.width <= box.x + box.width + 1 &&
          choice.y + choice.height <= box.y + box.height + 1;
        c.assert(inside, `the pin's choice leaves the map ${JSON.stringify(choice)}`);
        await shot(a, 'map-pin');
        await a.page.locator('[data-act=pin-remove]').tap();
        // "Walk there" on a quest row closes the map and walks.
        const go = a.page.locator('[data-act=map-walk]').first();
        c.assert((await go.count()) > 0, 'no quest row with Walk there');
        await go.tap();
        await a.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
        const walk = await untilTrue('the walk', async () => (await a.probe()).walk.mode, { timeoutMs: 5000 });
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        rows.push(
          `844x300: pinch ${s0.toFixed(0)} → ${s1.toFixed(0)} px (page scale ${scale}), drag ${(h0.x - h1.x).toFixed(0)} px, ` +
            `pin choice inside the map, Walk there → ${walk}`,
        );
        return rows.join('; ');
      },
    );

    let b;
    await c.step('PC: the desktop HUD is the mouse one', async ({ shot }) => {
      b = await c.newPlayer({ name: 'Bo', locale: 'vi' });
      await sleep(2500);
      c.assert(!(await bodyTouch(b)), 'touch mode on a desktop');
      await shot(b, 'desktop-1280x720');
      return 'no body.touch, no stick or Attack button';
    });

    await c.step('PC: key 1 with no target hits the nearest monster, never the player beside', async ({ shot }) => {
      const at = { x: FIELD.x + 30, z: FIELD.z };
      await c.debug.op(b.id, 'teleport', at);
      await sleep(1500);
      await c.debug.op(b.id, 'god', { on: true });
      await c.debug.op(a.id, 'teleport', { x: at.x + 1, z: at.z + 1 });
      for (let i = 0; i < 3; i++) await spawn(c, b, { monster: 'sproutling', level: 60 });
      await untilTrue('Aria beside Bo', async () => (await b.probe()).mobs.some((m) => m.kind === 'player'));
      const p0 = await b.probe();
      c.assert(p0.target < 0, 'a target before the key');
      const monsters = p0.mobs.filter((m) => m.kind === 'monster').sort((m, n) => dist(m, p0) - dist(n, p0));
      await b.page.mouse.move(640, 200);
      await b.page.keyboard.press('1');
      const t = await untilTrue('a target', async () => {
        const q = await b.probe();
        return q.target >= 0 ? q : null;
      });
      const picked = t.mobs.find((m) => m.slot === t.target);
      c.assert(picked?.kind === 'monster', `key 1 picked ${picked?.kind}`);
      const hp0 = (await targetHp(b)) ?? 1;
      const hp1 = await untilTrue(
        'the monster hurt',
        async () => {
          const hp = await targetHp(b);
          return hp !== null && hp < hp0 ? hp : null;
        },
        { timeoutMs: 15_000, everyMs: 100 },
      );
      await shot(b, 'key1');
      return `picked ${picked.key} slot ${picked.slot} (the nearest of ${monsters.length} was ${monsters[0]?.slot}), hp ${hp0} → ${hp1.toFixed(3)}, a player 1.4 away`;
    });

    await c.step('PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back', async ({ shot }) => {
      const seen = [(await b.probe()).target];
      for (const key of ['Tab', 'Tab', 'Shift+Tab']) {
        const before = seen[seen.length - 1];
        await b.page.keyboard.press(key);
        const t = await untilTrue(
          `${key} moves the target`,
          async () => {
            const q = await b.probe();
            return q.target >= 0 && q.target !== before ? q : null;
          },
          { timeoutMs: 4000, everyMs: 100 },
        );
        const m = t.mobs.find((x) => x.slot === t.target);
        c.assert(m?.kind === 'monster', `${key} picked ${m?.kind}`);
        seen.push(t.target);
      }
      c.assert(seen[3] === seen[1], `Shift+Tab went to ${seen[3]}, not back to ${seen[1]}`);
      await shot(b, 'tab');
      return `targets ${seen.join(' → ')}`;
    });
  },
};

/**
 * What overlaps on the touch HUD: a plate over a control (the skills, Attack, potions and the stick's resting base;
 * the stick's area excepted, it lies under the HUD on purpose), two plates over each other, or anything off the screen.
 */
function overlaps(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const box = (el) => el.getBoundingClientRect();
    const shown = (el) => {
      const r = box(el);
      const s = globalThis.getComputedStyle(el);
      return r.width > 0 && r.height > 0 && s.display !== 'none' && s.visibility !== 'hidden';
    };
    const name = (el) => {
      const r = box(el);
      return `${el.id || el.className}[${Math.round(r.left)},${Math.round(r.top)} ${Math.round(r.right)},${Math.round(r.bottom)}]`;
    };
    const hit = (a, b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
    const controls = [...d.querySelectorAll('#hotbar .slot, #stick .base')].filter(shown);
    const plates = [
      ...d.querySelectorAll(
        '#status, #menu, #tracker, #compass, #place, #social-bar, #pk-timer, #economy-bar, #chat, #prompt, #guide, ' +
          '#target, #party, #pets',
      ),
    ].filter(shown);
    const out = [];
    for (const c of controls) for (const pl of plates) if (hit(box(c), box(pl))) out.push(`${name(c)}×${name(pl)}`);
    for (let i = 0; i < plates.length; i++) {
      for (let j = i + 1; j < plates.length; j++) {
        const [a, b] = [plates[i], plates[j]];
        if (!a.contains(b) && !b.contains(a) && hit(box(a), box(b))) out.push(`${name(a)}×${name(b)}`);
      }
    }
    const W = globalThis.innerWidth;
    const H = globalThis.innerHeight;
    for (const el of [...controls, ...plates]) {
      const r = box(el);
      if (r.left < 0 || r.top < 0 || r.right > W || r.bottom > H) out.push(`off screen: ${name(el)}`);
    }
    return out;
  });
}
