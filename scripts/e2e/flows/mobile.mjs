// Touch mode on a phone and a tablet (issue 122, client.md §9.5), in Vietnamese, with real touch input, against the
// production web build (`web: 'build'`: the stylesheet order of the live site, which the dev server does not have):
// the HUD at landscape sizes from 290 px tall (no plate over a control or another plate, none off the screen, the
// share of the screen it covers) and the rotate hint in portrait, the upright HUD after Chơi dọc (390x844, 375x667,
// 430x932: nothing over a control, the banners over the controls, bottom sheets), a tamer's pet strip (844x390, 390x844,
// 375x667, alone and in a party of three, its orders by taps), the touch settings (compact HUD,
// hidden frame; kept on the device), the app manifest and cross-origin isolation, the install guide (iOS and Android
// steps, Chrome's Install button, the in-app browser note, once per device, opened again from Settings and the menu) and the site's
// "Play on your phone" section, the menu's Social, House, PK and
// Ladders rows, the stick, the Attack button picking the nearest monster, a skill, a tap on a person and on the notice
// board from afar, the chat fold, the tracker's quest sheet, every panel and dialog as a sheet that fits 667x290, the
// banners in their top-centre slot clear of the controls, the respawn card. Then the PC side: the desktop panels, and
// the same picker with key 1 with no target and Tab / Shift+Tab, never a player. Last the player menu as a full sheet at
// 844x390 and 667x290 and the target frame's ✕ dropping the target. The camera view (client.md §9.7):
// each preset with and without the lock on the phone, kept after a reload, and the desktop's own default and key.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { Account } from '../lib/api.mjs';
import { Player } from '../lib/browser.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';
import { chatPreviewBox, hudOverlaps, partyFit, settled, stores, untilTrue } from '../lib/page.mjs';
import { audio, clear, spawn } from '../lib/audio.mjs';

const PHONE = { width: 844, height: 390, touch: true };
/** iPhone Safari in landscape with its toolbars: a short game area the HUD is laid out for. */
const SHORT = { width: 844, height: 300, touch: true };
/** A small phone (iPhone SE class) in Safari with its toolbars: the smallest game area the sheets must fit. */
const TINY = { width: 667, height: 290, touch: true };
const BIG = { width: 932, height: 430, touch: true };
const TABLET = { width: 1180, height: 820, touch: true };
/** The phone HUD's three sizes of issue #258: with PHONE, an iPhone SE in an app and the smallest landscape phone. */
const SE = { width: 667, height: 375, touch: true };
const SMALL = { width: 568, height: 320, touch: true };
const SIZES = [
  TINY,
  { width: 690, height: 300, touch: true },
  SHORT,
  PHONE,
  BIG,
  TABLET,
  { width: 874, height: 286, touch: true },
  { width: 667, height: 375, touch: true },
];
/** The sizes the banners are checked at (the issue's list). */
const BANNER_SIZES = SIZES.slice(0, 5);
/** At most this share (%) of a 667x290 screen under the compact HUD, the stick and the action buttons apart. */
const COMPACT_COVER = 13;
/** Every panel the debug kit opens (`__debug.openPanel`); the map has a step of its own. */
const PANELS = [
  'character',
  'bag',
  'skills',
  'journal',
  'menu',
  'settings',
  'social',
  'house',
  'pk',
  'shop',
  'market',
  'tier',
  'rift',
  'ladder',
];
/** An iOS WebKit page as far as the install guide can tell (`navigator.standalone` exists there only). */
const IOS = () => Object.defineProperty(Navigator.prototype, 'standalone', { get: () => false, configurable: true });
/** The same page opened from the home screen. */
const IOS_APP = () => Object.defineProperty(Navigator.prototype, 'standalone', { get: () => true, configurable: true });
/** The browser inside Zalo, as its user agent says. */
const ZALO = () =>
  Object.defineProperty(Navigator.prototype, 'userAgent', {
    get: () =>
      'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Zalo iOS',
    configurable: true,
  });
const PORTRAIT = { width: 390, height: 844, touch: true };
/** A user agent for the whole page (the in-app browser check reads it once, when the game loads). */
const ua = (agent) =>
  `Object.defineProperty(Navigator.prototype, 'userAgent', { get: () => ${JSON.stringify(agent)}, configurable: true });`;
/** Facebook's browser on an iPhone (WKWebView, never turns sideways), on Android, and plain Safari on an iPhone. */
const FB_IOS =
  'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 ' +
  '[FBAN/FBIOS;FBAV/503.0.0.40.106;FBBV/712345678;FBDV/iPhone15,2;FBMD/iPhone;FBSN/iOS;FBSV/18.5;FBSS/3;FBID/phone;FBLC/vi_VN;FBOP/5;FBRV/0]';
const FB_ANDROID =
  'Mozilla/5.0 (Linux; Android 14; SM-A546E Build/UP1A.231005.007; wv) AppleWebKit/537.36 (KHTML, like Gecko) ' +
  'Version/4.0 Chrome/131.0.6778.135 Mobile Safari/537.36 [FB_IAB/FB4A;FBAV/494.0.0.55.73;]';
const SAFARI_IOS =
  'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 ' +
  'Mobile/15E148 Safari/604.1';
/** Threads on an iPhone (its codename `Barcelona`), Instagram on Android, and a WKWebView of an app with no token. */
const THREADS_IOS =
  'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 ' +
  'Barcelona 389.0.0.30.80 (iPhone15,2; iOS 18_5; vi_VN; vi; scale=3.00; 1179x2556; 712345678)';
const INSTAGRAM_ANDROID =
  'Mozilla/5.0 (Linux; Android 14; SM-A546E Build/UP1A.231005.007; wv) AppleWebKit/537.36 (KHTML, like Gecko) ' +
  'Version/4.0 Chrome/131.0.6778.135 Mobile Safari/537.36 Instagram 361.0.0.46.88 Android (34/14; 450dpi; ' +
  '1080x2340; samsung; SM-A546E; a54x; s5e8835; vi_VN; 674675155)';
const WKWEBVIEW_IOS =
  'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148';
const guide = (p) => p.page.locator('[data-testid=install-guide]');

/**
 * The open guide's layout: inside the viewport, over the rotate hint (the point at its centre is the guide's), the
 * step lines' print size, and the steps of which platform are drawn with a picture each.
 */
function guideLayout(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const g = d.querySelector('[data-testid=install-guide]');
    const r = g.getBoundingClientRect();
    const W = globalThis.innerWidth;
    const H = globalThis.innerHeight;
    const top = d.elementFromPoint(W / 2, H / 2);
    const steps = [...g.querySelectorAll('.mmo-install-steps li')];
    const line = g.querySelector('.mmo-install-steps p');
    return {
      inside: r.left >= 0 && r.top >= 0 && r.right <= W + 0.5 && r.bottom <= H + 0.5,
      onTop: !!top && g.contains(top),
      platform: g.dataset.platform,
      steps: steps.length,
      pictures: steps.filter((li) => li.querySelector('svg')).length,
      font: line ? parseFloat(globalThis.getComputedStyle(line).fontSize) : 0,
    };
  });
}
/** Open ground east of the town (flows/audio.mjs) where the debug kit brings monsters. */
const FIELD = { x: 90, z: 60 };
/** The notice board of m1_05_the_board (`content/areas.json` bram_board). */
const BOARD = { x: 6, z: 4 };
const BOARD_QUEST = 'm1_05_the_board';
/** The warden's skill 2 (`content/classes.json` start) and the fury it costs (`content/skills.json`). */
const SKILL2 = 'cleave';
const SKILL2_COST = JSON.parse(readFileSync(join(ROOT, 'content/skills.json'), 'utf8')).find((k) => k.id === SKILL2)
  .params.cost;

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

/**
 * Stands the hero `r` units from (x, z) where `at()` is drawn clear of the HUD; returns where to tap and the try `i`
 * (pass `i + 1` as `from` for the next spot).
 */
async function standAway(c, p, spot, r, at, from = 0) {
  for (let i = from; i < 48; i++) {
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
      if (dist(h, spot) >= r - 1.5 && !crowded) return { ...s, i };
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

/**
 * Rotated mode (app/rotated-mode.ts): the game in a frame turned 90° clockwise inside an upright 390x844 page. `r` is
 * the player seen through the frame: its `page` is the frame (locators, `__debug`), `top` the real page (touch, keys,
 * screenshots). `at(x, y)` turns a point of the game's own landscape viewport into the page's: the frame's top-left
 * corner sits at the page's top-right, its x running down the page and its y to the left.
 */
function rotated(p, frame) {
  const r = Object.create(p);
  r.page = frame;
  r.top = p.page;
  r.dbg = (fn, arg) => Object.getPrototypeOf(p).dbg.call(r, fn, arg);
  r.probe = () => r.dbg((d) => d.probe());
  r.snap = () => r.dbg((d) => d.snapshot());
  r.waitFor = (expr, timeoutMs = 10_000) => r.dbg((d, a) => d.waitFor(a.expr, a.t), { expr, t: timeoutMs });
  r.shot = (label) => p.shot(label);
  r.at = (x, y) => ({ x: PORTRAIT.width - y, y: x });
  /** A finger on the centre of `sel` in the game, through the turn. */
  r.tapOn = async (sel) => {
    const b = await frame
      .locator(sel)
      .first()
      .evaluate((el) => {
        const q = el.getBoundingClientRect();
        return { x: q.left + q.width / 2, y: q.top + q.height / 2 };
      });
    const pt = r.at(b.x, b.y);
    await r.top.touchscreen.tap(pt.x, pt.y);
  };
  return r;
}

/** The stick pushed `dy` px up the game's screen and held `ms`, as CDP touches on the turned page. */
async function pushStickRotated(r, dy, ms) {
  const box = await r.page.locator('[data-testid=touch-stick]').evaluate((el) => {
    const q = el.getBoundingClientRect();
    return { x: q.left, y: q.top, width: q.width, height: q.height };
  });
  const x = box.x + box.width * 0.35;
  const y = box.y + box.height * 0.65;
  const cdp = await r.top.context().newCDPSession(r.top);
  const touch = (type, gy) => {
    const pt = r.at(x, gy);
    return cdp.send('Input.dispatchTouchEvent', {
      type,
      touchPoints: type === 'touchEnd' ? [] : [{ x: Math.round(pt.x), y: Math.round(pt.y), id: 1 }],
    });
  };
  await touch('touchStart', y);
  for (let i = 1; i <= 6; i++) {
    await touch('touchMove', y - (dy * i) / 6);
    await sleep(40);
  }
  await sleep(ms);
  await touch('touchEnd', y);
  await cdp.detach();
}

/** After Xoay ngang: the page came back as rotated mode's host (a turned frame, no rotate hint, the choice kept). */
async function playedRotated(v) {
  await v.page.locator('[data-testid=rotated-frame]').waitFor({ timeout: 30_000 });
  const got = await v.page.evaluate(() => ({
    hint: !!globalThis.document.querySelector('[data-testid=rotate-hint]'),
    kept: globalThis.localStorage.getItem('mmo.rotated'),
  }));
  if (got.hint || got.kept !== '1') throw new Error(`not rotated mode after Xoay ngang: ${JSON.stringify(got)}`);
}

/** After Chơi dọc: the game goes on upright on this page (no frame, nothing kept) and the hint stays away, turns too. */
async function playedUpright(v) {
  const read = () =>
    v.page.evaluate(() => ({
      hint: !!globalThis.document.querySelector('[data-testid=rotate-hint]'),
      frame: !!globalThis.document.querySelector('[data-testid=rotated-frame]'),
      game: !!globalThis.document.querySelector('.title-card'),
      kept: globalThis.localStorage.getItem('mmo.rotated'),
    }));
  await untilTrue('the hint gone after Chơi dọc', async () => (!(await read()).hint ? true : null), {
    timeoutMs: 5000,
  });
  await v.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await sleep(300);
  await v.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await settled(v);
  const got = await read();
  if (got.hint || got.frame || !got.game || got.kept != null) {
    throw new Error(`not upright after Chơi dọc: ${JSON.stringify(got)}`);
  }
}

/** The frame's viewport, the stage's turn and the hint, read from both sides. */
function rotatedLayout(r) {
  return Promise.all([
    r.page.evaluate(() => ({
      w: globalThis.innerWidth,
      h: globalThis.innerHeight,
      iso: globalThis.crossOriginIsolated,
    })),
    r.top.evaluate(() => {
      const d = globalThis.document;
      const stage = d.querySelector('#rot-stage');
      const hint = d.querySelector('[data-testid=rotated-hint]');
      return {
        host: d.documentElement.classList.contains('rot-host'),
        game: !!d.querySelector('#game'),
        turned: stage ? globalThis.getComputedStyle(stage).transform !== 'none' : null,
        hint: !!hint && globalThis.getComputedStyle(hint).display !== 'none',
      };
    }),
  ]).then(([inner, outer]) => ({ ...inner, ...outer }));
}

/** The camera pitch of each preset (camera-view.ts `PRESETS`). */
const CAMERA_PITCH = { default: 0.8, top: 1.15, free: 0.8 };
const near = (a, b) => Math.abs(a - b) < 0.02;
/** An angle brought into (-π, π]: 0 is north up. */
const north = (y) => Math.atan2(Math.sin(y), Math.cos(y));

/** One finger dragged `dx`, `dy` px across open ground right of the hero (no stick, no plate), then a settle. */
async function dragView(p, dx, dy = 0) {
  const vp = p.page.viewportSize();
  const x = Math.round(vp.width * 0.62);
  const y = Math.round(vp.height * 0.3);
  const onCanvas = await p.page.evaluate(
    ({ x, y }) => globalThis.document.elementFromPoint(x, y)?.tagName === 'CANVAS',
    { x, y },
  );
  if (!onCanvas) throw new Error(`no open ground at ${x}, ${y} for a camera drag`);
  await touches(p, [[x, y]], (i) => [[x + (dx * i) / 8, y + (dy * i) / 8]]);
  await sleep(900);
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
 * A finger tap at game point (x, y) as a real one lands: down, a wobble of up to 7 px (past a mouse's 5 px click
 * slop), up, through CDP touch events on `page`. `at` turns a game point into the page's (rotated mode's `r.at`).
 */
async function jitterTap(page, x, y, at = (gx, gy) => ({ x: gx, y: gy })) {
  const cdp = await page.context().newCDPSession(page);
  const send = (type, pts) =>
    cdp.send('Input.dispatchTouchEvent', {
      type,
      touchPoints: pts.map(([gx, gy]) => {
        const q = at(gx, gy);
        return { x: Math.round(q.x), y: Math.round(q.y), id: 1 };
      }),
    });
  await send('touchStart', [[x, y]]);
  for (const [dx, dy] of [
    [2, 1],
    [4, 3],
    [5, 5],
    [3, 4],
  ]) {
    await send('touchMove', [[x + dx, y + dy]]);
    await sleep(16);
  }
  await send('touchEnd', []);
  await cdp.detach();
}

/**
 * The pin's choice on the open map (client.md §9.6), read in the game's own viewport: inside the map and the
 * viewport, clear of the zoom buttons and of the pin, every button at least 34 px tall.
 */
function pinChoiceLayout(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const r = (el) => el.getBoundingClientRect();
    const el = d.querySelector('[data-testid=pin-choice]');
    if (!el) return null;
    const ch = r(el);
    const map = r(d.querySelector('[data-testid=map-canvas]'));
    const top = d.querySelector('[data-testid=map-canvas] canvas.map-top');
    const hit = (a, b) =>
      a.left < b.right - 0.5 && b.left < a.right - 0.5 && a.top < b.bottom - 0.5 && b.top < a.bottom - 0.5;
    const pin = globalThis.__debug.probe().walk.pin;
    const at = pin ? top.toPx(pin.x, pin.z) : null;
    const pinBox = at && {
      left: map.left + at.x - 8,
      right: map.left + at.x + 8,
      top: map.top + at.y - 26,
      bottom: map.top + at.y,
    };
    const style = globalThis.getComputedStyle(el);
    return {
      box: [ch.left, ch.top, ch.right, ch.bottom].map(Math.round),
      visible: style.visibility === 'visible' && style.display !== 'none' && ch.width > 0 && ch.height > 0,
      inMap:
        ch.left >= map.left - 0.5 &&
        ch.top >= map.top - 0.5 &&
        ch.right <= map.right + 0.5 &&
        ch.bottom <= map.bottom + 0.5,
      inView: ch.left >= 0 && ch.top >= 0 && ch.right <= globalThis.innerWidth && ch.bottom <= globalThis.innerHeight,
      overTools: [...d.querySelectorAll('.map-tools .btn')].some((b) => hit(ch, r(b))),
      overPin: !!pinBox && hit(ch, pinBox),
      acts: [...el.querySelectorAll('button')].map((b) => `${b.dataset.act}:${Math.round(r(b).height)}`),
      short: [...el.querySelectorAll('button')].filter((b) => r(b).height < 34).length,
    };
  });
}

/**
 * Drops the pin with a jittered finger tap on open ground about 12 m around the hero on the open map, as on a phone;
 * asserts the choice comes up laid out as `pinChoiceLayout` wants it. `page` and `at` are where the touches go
 * (rotated mode: the real page and `r.at`); `tapOn` taps a control and `open` opens the map again after a tap that hit
 * a quest mark (it walks there and closes the map).
 */
async function tapPin(c, p, label, page = p.page, at = undefined, tapOn = undefined, open = () => openMap(p)) {
  const canvasBox = () =>
    p.page.locator('[data-testid=map-canvas]').evaluate((el) => {
      const q = el.getBoundingClientRect();
      return { x: q.left, y: q.top, width: q.width, height: q.height };
    });
  let box = await canvasBox();
  const hero = await p.probe();
  let up = false;
  for (let i = 0; i < 12 && !up; i++) {
    if ((await p.page.locator('.map-panel').count()) === 0) {
      await walkStarted(p, tapOn, false);
      await open();
      box = await canvasBox();
    }
    const ang = (i / 12) * Math.PI * 2;
    const q = await mapPx(p, hero.x + Math.cos(ang) * 12, hero.z + Math.sin(ang) * 12);
    if (q.x < 20 || q.y < 20 || q.x > box.width - 20 || q.y > box.height - 20) continue;
    const x = box.x + q.x;
    const y = box.y + q.y;
    const free = await p.page.evaluate(
      ({ x, y }) => globalThis.document.elementFromPoint(x, y)?.classList.contains('map-top'),
      { x, y },
    );
    if (!free) continue;
    await jitterTap(page, x, y, at);
    up = await p.page
      .locator('[data-testid=pin-choice]')
      .waitFor({ timeout: 2500 })
      .then(() => true)
      .catch(() => false);
  }
  c.assert(up, `${label}: no jittered tap on the ground brought up the pin's choice`);
  return checkPinChoice(c, p, label);
}

async function checkPinChoice(c, p, label) {
  await sleep(250);
  const l = await pinChoiceLayout(p);
  c.assert(l, `${label}: no pin choice`);
  c.assert(l.visible && l.inMap && l.inView, `${label}: the choice ${JSON.stringify(l)}`);
  c.assert(!l.overTools, `${label}: the choice covers the zoom buttons ${JSON.stringify(l)}`);
  c.assert(!l.overPin, `${label}: the choice covers the pin ${JSON.stringify(l)}`);
  c.assert(l.short === 0, `${label}: a button under 34 px ${l.acts.join(', ')}`);
  for (const act of ['pin-walk', 'pin-guide', 'pin-remove', 'pin-close']) {
    c.assert(
      l.acts.some((a) => a.startsWith(`${act}:`)),
      `${label}: no ${act} in ${l.acts.join(', ')}`,
    );
  }
  return l;
}

/** Waits for the walk (or guide) to start, then cancels it on its badge; returns the mode. */
async function walkStarted(p, tapOn = undefined, closes = true) {
  const tap = tapOn ?? ((sel) => p.page.locator(sel).tap());
  if (closes) await p.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
  const mode = await untilTrue('the walk to the pin', async () => (await p.probe()).walk.mode, { timeoutMs: 5000 });
  await p.page.locator('[data-act=walk-cancel]').waitFor({ timeout: 5000 });
  await tap('[data-act=walk-cancel]');
  await untilTrue('the walk cancelled', async () => ((await p.probe()).walk.mode === null ? true : null), {
    timeoutMs: 5000,
  });
  return mode;
}

/**
 * The pin on a phone (client.md §9.6), at each of `sizes`: a jittered tap drops it and its choice shows inside the map
 * and the screen, clear of the zoom buttons and the pin. Upright 390x844: ✕ closes the choice and keeps the pin, the side
 * list's pin row asks again, Tự đi tới đó walks. 375x667: the map closed and opened again, a tap on the pin asks
 * again, Chỉ đường thôi guides. Sideways: Tự đi tới đó walks.
 */
async function pinPhoneStep(c, p, shot, sizes) {
  const rows = [];
  for (const s of sizes) {
    const at = `${s.width}x${s.height}`;
    await p.page.setViewportSize({ width: s.width, height: s.height });
    await settled(p);
    await openMap(p);
    const l = await tapPin(c, p, at);
    await shot(p, `pin-choice-${at}`);
    let how;
    if (s.width === 375) {
      // Closed with the map and opened again: no choice until the pin is tapped.
      await p.page.locator('.map-panel header .btn:not(.map-share)').tap();
      await p.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
      await openMap(p);
      c.assert((await p.page.locator('[data-testid=pin-choice]').count()) === 0, `${at}: the choice came back alone`);
      const pin = (await p.probe()).walk.pin;
      const box = await p.page.locator('[data-testid=map-canvas]').boundingBox();
      const q = await mapPx(p, pin.x, pin.z);
      await jitterTap(p.page, box.x + q.x, box.y + q.y - 10);
      await p.page.locator('[data-testid=pin-choice]').waitFor({ timeout: 3000 });
      await checkPinChoice(c, p, `${at} asked again`);
      await shot(p, `pin-choice-${at}-asked-again`);
      await p.page.locator('[data-act=pin-guide]').tap();
      how = `map closed and opened, a tap on the pin asked again, Chỉ đường thôi → ${await walkStarted(p)}`;
    } else if (s.height > s.width) {
      // ✕ closes the choice and keeps the pin; the side list's pin row asks again.
      await p.page.locator('[data-act=pin-close]').tap();
      await p.page.locator('[data-testid=pin-choice]').waitFor({ state: 'detached', timeout: 3000 });
      c.assert((await p.probe()).walk.pin !== null, `${at}: ✕ removed the pin`);
      const row = p.page.locator('[data-act=pin-open]');
      await row.waitFor({ timeout: 3000 });
      await shot(p, `pin-choice-${at}-closed`);
      await row.tap();
      await p.page.locator('[data-testid=pin-choice]').waitFor({ timeout: 3000 });
      await checkPinChoice(c, p, `${at} from the list`);
      await p.page.locator('[data-act=pin-walk]').tap();
      how = `✕ kept the pin, the list's row asked again, Tự đi tới đó → ${await walkStarted(p)}`;
    } else {
      await p.page.locator('[data-act=pin-walk]').tap();
      how = `Tự đi tới đó → ${await walkStarted(p)}`;
    }
    rows.push(`${at}: choice ${l.box.join(',')} in the map and the screen, clear of the buttons and the pin; ${how}`);
  }
  return rows;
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

/** What the open chat sheet looks like: lines left-aligned and unboxed, the log filling the sheet between the title row
 * and the tabs and scrolled to its newest line, and the tabs on one row. */
function chatSheet(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const rect = (el) => el.getBoundingClientRect();
    const sheet = d.querySelector('#chat.open');
    const head = sheet.querySelector('.chat-head') ?? sheet.querySelector('.chat-toggle');
    const log = sheet.querySelector('#log');
    const tabs = sheet.querySelector('.mmo-tabs');
    const s = rect(sheet);
    const l = rect(log);
    const lp = Number.parseFloat(globalThis.getComputedStyle(log).paddingLeft) || 0;
    const lines = [...log.querySelectorAll('p')].map((el) => {
      const cs = globalThis.getComputedStyle(el);
      return { left: rect(el).left - l.left - lp, align: cs.textAlign, border: Number.parseFloat(cs.borderTopWidth) };
    });
    const tops = [...tabs.children].map((el) => Math.round(rect(el).top));
    return {
      sheet: [s.left, s.top, s.right, s.bottom].map(Math.round),
      inScreen: s.left >= 0 && s.top >= 0 && s.right <= globalThis.innerWidth && s.bottom <= globalThis.innerHeight,
      lines: lines.length,
      offLeft: lines.filter((x) => Math.abs(x.left) > 2 || x.align !== 'left').length,
      boxed: lines.filter((x) => x.border > 0).length,
      gapTop: Math.round(l.top - rect(head).bottom),
      gapBottom: Math.round(rect(tabs).top - l.bottom),
      atEnd: log.scrollHeight - log.scrollTop - log.clientHeight < 2,
      scrolls: log.scrollHeight > log.clientHeight + 1,
      rows: new Set(tops).size,
      tabsFit: tabs.scrollWidth <= tabs.clientWidth + 1,
    };
  });
}

/** The chat sheet on a phone (owner's report, 2026-11-30): a second player comes online and speaks on World, the phone
 * speaks there too through the sheet's own input, then the sheet is measured and shot at 844x390 and 667x290; the
 * second player's desktop chat is shot as it was. Returns the step's detail. */
export async function chatSheetStep(c, a, shot) {
  const b = await c.newPlayer({ name: 'Cam', locale: 'vi' });
  const said = ['Ai đi săn sói không?', 'Mình ở cổng làng, chờ tổ đội nhé'];
  for (const text of said) {
    await stores(
      b,
      (s, t) => {
        s.social.openTab('world');
        s.social.draft.value = t;
        return s.social.say();
      },
      text,
    );
  }
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await settled(a);
  await a.page.locator('[data-testid=chat-toggle]').tap();
  await a.page.locator('#chat.open').waitFor({ timeout: 5000 });
  await a.page.locator('#chat .mmo-tabs [data-tab=world]').tap();
  const mine = [
    'Đi chứ! Đợi mình một chút',
    'Một dòng dài hơn để xem chữ xuống dòng thế nào trong khung chat trên điện thoại, canh trái như trên máy tính',
    'ok',
  ];
  for (const text of mine) {
    await a.page.locator('#chat-input').tap();
    await a.page.locator('#chat-input').fill(text);
    await a.page.locator('#chat-input').press('Enter');
    await sleep(300);
  }
  await a.page.locator('#chat-input').blur();
  await untilTrue('the lines in the phone log', () =>
    stores(a, (s, t) => t.every((x) => s.social.chat.value.some((l) => l.text === x)), [said[1], mine[2]]),
  );
  const notices = await stores(a, (s) => s.social.chat.value.filter((l) => l.notice && l.tabs).length);
  const rows = [];
  for (const screen of [PHONE, TINY]) {
    const at = `${screen.width}x${screen.height}`;
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    const m = await chatSheet(a);
    await shot(a, `chat-sheet-${at}`);
    c.assert(m.inScreen, `${at}: the chat sheet ${m.sheet.join(',')} leaves the screen`);
    c.assert(m.offLeft === 0, `${at}: ${m.offLeft} of ${m.lines} lines are not left-aligned`);
    c.assert(m.boxed === 0, `${at}: ${m.boxed} lines are boxed`);
    c.assert(
      m.gapTop <= 10 && m.gapBottom <= 10,
      `${at}: the log leaves ${m.gapTop} px over and ${m.gapBottom} px under it`,
    );
    c.assert(m.atEnd, `${at}: the log is not at its newest line`);
    c.assert(m.rows === 1, `${at}: the tabs take ${m.rows} rows`);
    rows.push(
      `${at}: sheet ${m.sheet.join(',')}, ${m.lines} lines left-aligned${m.scrolls ? ', scrolling' : ''}, ` +
        `tabs on 1 row${m.tabsFit ? '' : ' (scrolls sideways)'}`,
    );
  }
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await a.page.locator('[data-testid=chat-toggle]').tap();
  await stores(b, (s) => s.social.openTab('world'));
  await sleep(500);
  await shot(b, 'chat-desktop');
  await b.close();
  return `${notices} login line(s) and ${said.length + mine.length} player lines; ${rows.join('; ')}`;
}

/** The phone's chat preview (owner's request, 2026-11-30, "chơi không biết mọi người đang chat gì"): with the sheet
 * closed a translucent plate over the game always shows the last 3 player lines of 'Tất cả' (or a dim hint when nobody
 * spoke), tagged and coloured by channel, at most two rows each, clear of the controls and plates, over bright stone at noon and
 * in a dark night, at 844x390 and 667x290 and held upright (Chơi dọc) at 390x844 and 375x667; it is still there 11 s
 * after a line; its chevron folds it to one line (kept on the device); a tap opens the sheet on 'Tất cả' (from another
 * tab) and the plate is gone while it is open; closed again, it shows the lines again and counts the ones it cannot. */
export async function chatPreviewStep(c, a, shot) {
  const b = await c.newPlayer({ name: 'Dao', locale: 'vi' });
  const me = a.character.name;
  const count = () => a.page.locator('[data-testid=chat-preview]').count();
  const clearLog = () =>
    stores(a, (s) => {
      s.social.chat.value = [];
    });
  let n = 0;
  /** B speaks on World and whispers to A, A says a line: three channels, in that order. */
  const speak = async () => {
    n += 1;
    const lines = [`Có ai đi Đầm Sương không? (${n})`, `Mình gửi riêng nè (${n})`, `Mình ở bảng tin đây (${n})`];
    await stores(
      b,
      async (s, [t, name]) => {
        s.social.openTab('world');
        s.social.draft.value = t[0];
        await s.social.say();
        if (await s.social.whisper(name)) {
          s.social.draft.value = t[1];
          await s.social.say();
        }
      },
      [lines, me],
    );
    await untilTrue('the whisper on the plate', () =>
      a.page.evaluate(
        (t) => globalThis.document.querySelector('[data-testid=chat-preview]')?.textContent.includes(t) ?? false,
        lines[1],
      ),
    );
    await stores(
      a,
      (s, t) => {
        s.social.openTab('say');
        s.social.draft.value = t;
        return s.social.say();
      },
      lines[2],
    );
    await untilTrue('the lines on the plate', () =>
      a.page.evaluate(
        (t) => t.every((x) => globalThis.document.querySelector('[data-testid=chat-preview]')?.textContent.includes(x)),
        lines,
      ),
    );
    return lines;
  };
  /** The preview at `at`: on screen, bare text that takes taps, over nothing, and (`want`) its lines or its hint. */
  const look = async (at, want) => {
    const m = await chatPreviewBox(a);
    c.assert(m, `${at}: no chat preview with the sheet closed`);
    c.assert(m.taps && !m.plate, `${at}: the preview takes no taps or paints a plate`);
    const hits = m.over.filter((o) => !o.startsWith('banner'));
    c.assert(hits.length === 0, `${at}: the preview ${m.box.join(',')} covers ${hits.join(', ')}`);
    c.assert(m.over.length === 0, `${at}: a shown line lies under ${m.over.join(', ')}`);
    const hud = (await hudOverlaps(a)).filter((h) => h.includes('chat-preview'));
    c.assert(hud.length === 0, `${at}: ${hud.join('; ')}`);
    if (want === 'empty') {
      c.assert(m.hint && m.lines.length === 0, `${at}: no hint on an empty plate: ${JSON.stringify(m)}`);
    } else {
      const shownLines = m.lines.filter((l) => !l.cut);
      // The talk prompt over the chat button lifts the plate; below 330 px tall it keeps its top edge, so one line
      // (the newest) is left. Everywhere else the 3 lines fit.
      const short = await a.page.evaluate(
        () => globalThis.innerHeight <= 330 && !!globalThis.document.querySelector('#prompt'),
      );
      const need = short ? 1 : 3;
      c.assert(m.lines.length === 3, `${at}: ${m.lines.length} lines on the plate`);
      c.assert(
        shownLines.length >= need && !m.lines[2].cut,
        `${at}: only ${shownLines.length} lines fit: ${JSON.stringify(m.lines)}`,
      );
      c.assert(
        m.lines.every((l) => l.cut || l.rows <= 2),
        `${at}: a line on more than two rows: ${JSON.stringify(m.lines)}`,
      );
      const order = m.lines.map((l) => l.cls).join('/');
      c.assert(order === 'zone/whisper/say', `${at}: the lines are ${order}, not World, whisper, say (newest last)`);
      c.assert(
        want.every((t, i) => m.lines[i].text.includes(t)),
        `${at}: the plate shows ${JSON.stringify(m.lines.map((l) => l.text))}`,
      );
    }
    return m;
  };
  const landscape = async (label, want) => {
    const out = [];
    for (const screen of [PHONE, TINY, SE, SMALL]) {
      const at = `${screen.width}x${screen.height}`;
      await a.page.setViewportSize({ width: screen.width, height: screen.height });
      await settled(a);
      const m = await look(`${label} ${at}`, want);
      await shot(a, `chat-preview-${label}-${at}`);
      out.push(`${label} ${at}: [${m.box.join(',')}]`);
    }
    return out;
  };
  const rows = [];
  // Nobody has spoken: the dim hint.
  await clearLog();
  rows.push(...(await landscape('empty', 'empty')));
  for (const [label, hour, dark] of [
    ['bright', 12, false],
    ['dark', 0, true],
  ]) {
    await a.dbg(
      (d, [h, on]) => {
        d.pinHour(h);
        return d.darkNights(on);
      },
      [hour, dark],
    );
    await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
    await settled(a);
    const said = await speak();
    rows.push(...(await landscape(label, said)));
  }
  await a.dbg((d) => {
    d.pinHour(12);
    return d.darkNights(false);
  });
  // The owner's point: the lines stay. 11 s after the last one the plate still shows all three.
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  const kept = await speak();
  await sleep(11_000);
  await look('11 s later', kept);
  await shot(a, 'chat-preview-11s-844x390');
  rows.push('all 3 lines still there 11 s after the last');
  // The fold: one line, kept on this device; unfolded again, three.
  await a.page.locator('[data-testid=chat-preview-fold]').tap();
  await sleep(300);
  const one = await chatPreviewBox(a);
  c.assert(one.folded && one.lines.length === 1, `folded: ${JSON.stringify(one.lines)}`);
  c.assert(one.lines[0].text.includes(kept[2]), `folded, the plate shows ${one.lines[0].text}, not the newest`);
  c.assert(
    (await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.chat.fold'))) === '1',
    'the fold is not kept',
  );
  for (const screen of [PHONE, TINY]) {
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    await shot(a, `chat-preview-folded-${screen.width}x${screen.height}`);
  }
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await a.page.locator('[data-testid=chat-preview-fold]').tap();
  await sleep(300);
  c.assert((await chatPreviewBox(a)).lines.length === 3, 'unfolded: not three lines');
  rows.push('folds to the newest line and back, kept on the device');

  // Held upright (Chơi dọc, the upright HUD): the plate hangs from the top of the banner column, which starts under it.
  await a.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  const play = a.page.locator('[data-testid=rotate-play-upright]');
  await play.waitFor({ state: 'visible', timeout: 15_000 });
  await play.tap();
  await a.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'detached', timeout: 5000 });
  const ok = a.page.locator('[data-act=hint-ok]');
  if (await ok.count()) await ok.first().tap();
  await sleep(1200);
  await clearLog();
  for (const screen of UPRIGHT_SIZES.slice(0, 2)) {
    const at = `${screen.width}x${screen.height}`;
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    const m = await look(`upright empty ${at}`, 'empty');
    await shot(a, `chat-preview-empty-upright-${at}`);
    rows.push(`upright empty ${at}: [${m.box.join(',')}]`);
  }
  await a.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await settled(a);
  const up = await speak();
  for (const screen of UPRIGHT_SIZES.slice(0, 2)) {
    const at = `${screen.width}x${screen.height}`;
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    const m = await look(`upright ${at}`, up);
    await shot(a, `chat-preview-upright-${at}`);
    rows.push(`upright ${at}: [${m.box.join(',')}]`);
  }

  // A tap on the plate opens the sheet on 'Tất cả', even when another tab was picked; the plate is gone meanwhile.
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await settled(a);
  await stores(a, (s) => s.social.openTab('say'));
  await a.page.locator('[data-testid=chat-preview-open]').tap();
  await a.page.locator('#chat.open').waitFor({ timeout: 5000 });
  await sleep(400);
  const tab = await stores(a, (s) => s.social.tab.value);
  c.assert(tab === 'all', `the tap opened the sheet on ${tab}`);
  c.assert((await count()) === 0, 'the preview shows with the sheet open');
  const all = await a.page.evaluate(() =>
    [...globalThis.document.querySelectorAll('#chat.open #log p')].map((p) => [
      p.className,
      p.querySelector('.chat-tag')?.textContent ?? '',
    ]),
  );
  const kinds = new Set(all.map(([cls]) => cls));
  c.assert(kinds.has('zone') && kinds.has('whisper') && kinds.has('say'), `the All tab has ${[...kinds].join(',')}`);
  c.assert(
    all.every(([, tag]) => tag.startsWith('[')),
    `lines without a channel tag in All: ${JSON.stringify(all)}`,
  );
  for (const screen of [PHONE, TINY]) {
    await a.page.setViewportSize({ width: screen.width, height: screen.height });
    await settled(a);
    await shot(a, `chat-all-sheet-${screen.width}x${screen.height}`);
  }
  // Closed again: the plate is back with the same lines; two more rounds (6 lines) show "+3" for the ones it cannot.
  await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await a.page.locator('[data-testid=chat-toggle]').tap();
  await sleep(500);
  const back = await chatPreviewBox(a);
  c.assert(back && back.lines.length === 3 && back.more === '', `after the sheet: ${JSON.stringify(back)}`);
  await speak();
  await speak();
  await sleep(300);
  const more = await chatPreviewBox(a);
  c.assert(more.more === '+3', `"+N" after 6 new lines: '${more.more}'`);
  await shot(a, 'chat-preview-more-844x390');
  await a.dbg((d) => {
    d.pinHour(-1);
    return d.darkNights(false);
  });
  await b.close();
  return (
    `${rows.join('; ')}; a tap opens 'Tất cả' (from Gần; All has ${[...kinds].join(', ')}), ` +
    `hidden with the sheet open, back after it with "+3" after 6 new lines`
  );
}

export default {
  title:
    'Touch mode: the phone HUD, sheets and banners, the stick, Attack, skills, taps on people and objects; key 1 and Tab on a PC.',
  // The production bundle under `vite preview`, as deployed: its CSS order is the live site's (E2E_WEB=dev overrides).
  web: 'build',
  // `--part visitors,phone`: the flow in four parts that stand alone (see `c.part`).
  parts: ['visitors', 'phone', 'pc', 'pets'],
  async run(c) {
    // `visitors` makes pages of its own; `phone` is Aria's; `pc` is Bo's, with Aria beside; `pets` has players of its own.
    c.part('visitors');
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
      await v.page.locator('[data-testid=rotate-lock]').waitFor({ state: 'visible', timeout: 5000 });
      await sleep(600);
      const lock = await v.page.evaluate(() => {
        const h = globalThis.document.querySelector('[data-testid=rotate-hint]');
        const r = h.querySelector('[data-testid=rotate-lock]').getBoundingClientRect();
        return { platform: h.dataset.platform, top: r.top, bottom: r.bottom, H: globalThis.innerHeight };
      });
      // Not an iPhone (no navigator.standalone, no iPhone user agent): Android's Auto-rotate steps, in view unscrolled.
      c.assert(lock.platform === 'android' && lock.top >= 0 && lock.bottom <= lock.H, JSON.stringify(lock));
      await shot(v, 'portrait-rotate');
      await v.close();
      return 'body.touch with no ?touch, rotate hint in portrait with the rotation-lock card (Android steps) in view';
    });

    await c.step(
      'Inside an app’s browser (Facebook, Threads, Instagram, an unnamed WKWebView) the rotate hint offers Safari or Chrome, a copy of the link, Xoay ngang and Chơi dọc; in Safari the lock card shows both at once',
      async ({ shot }) => {
        const seen = [];
        // [name, user agent, iOS, the app it should name (null: a real browser), Chơi dọc (else Xoay ngang), Home Screen]
        for (const [name, agent, ios, app, upright, home] of [
          ['fb-ios', FB_IOS, true, 'facebook'],
          ['fb-android', FB_ANDROID, false, 'facebook'],
          ['threads-ios', THREADS_IOS, true, 'threads', true],
          ['instagram-android', INSTAGRAM_ANDROID, false, 'instagram', true],
          ['wkwebview-ios', WKWEBVIEW_IOS, true, 'webview'],
          ['home-screen-ios', WKWEBVIEW_IOS, true, null, true, true],
          ['safari-ios', SAFARI_IOS, true, null],
        ]) {
          const init = ios ? [home ? IOS_APP : IOS, ua(agent)] : [ua(agent)];
          const v = await c.newVisitor({ name, locale: 'vi', screen: PORTRAIT, init });
          const hint = v.page.locator('[data-testid=rotate-hint]');
          await hint.waitFor({ state: 'visible', timeout: 60_000 });
          const card = v.page.locator(app ? '[data-testid=rotate-in-app]' : '[data-testid=rotate-lock]');
          await card.waitFor({ state: 'visible', timeout: 5000 });
          const read = () =>
            v.page.evaluate(() => {
              const h = globalThis.document.querySelector('[data-testid=rotate-hint]');
              const open = h.querySelector('[data-testid=rotate-open-browser]');
              const esc = h.querySelector('[data-testid=rotate-escape]');
              return {
                platform: h.dataset.platform,
                app: h.dataset.inApp ?? null,
                lock: !!h.querySelector('[data-testid=rotate-lock]'),
                href: open?.getAttribute('href') ?? null,
                title: h.querySelector('h2')?.textContent ?? '',
                escape: esc ? globalThis.getComputedStyle(esc).visibility : null,
              };
            });
          const got = await read();
          c.assert(got.platform === (ios ? 'ios' : 'android'), `${name}: ${JSON.stringify(got)}`);
          c.assert(got.app === app && got.lock === !app, `${name}: ${JSON.stringify(got)}`);
          const play = v.page.locator(`[data-testid=rotate-play-${upright ? 'upright' : 'rotated'}]`);
          const played = () => (upright ? playedUpright(v) : playedRotated(v));
          const how = upright ? 'Chơi dọc: upright' : 'Xoay ngang: rotated mode';
          const copy = async () => {
            await v.page.locator('[data-testid=rotate-copy-link]').tap();
            const copied = v.page.locator('[data-testid=rotate-copied]');
            await copied.waitFor({ state: 'visible', timeout: 5000 });
            return (await copied.getAttribute('data-ok')) === '1' ? 'ok' : 'refused';
          };
          if (app) {
            const want = ios
              ? /^x-safari-https?:\/\/[^/]+\/play\//
              : /^intent:\/\/[^/]+\/play\/.*package=com\.android\.chrome;/;
            c.assert(want.test(got.href), `${name}: open href ${got.href}`);
            const generic = 'Trình duyệt trong ứng dụng này không xoay ngang được';
            c.assert(app === 'webview' ? got.title === generic : !got.title.includes('ứng dụng này'), got.title);
            await sleep(600);
            await shot(v, `in-app-${name}-390x844`);
            // A shorter phone, or the app's own bars over a taller one: Xoay ngang and Chơi dọc still in view unscrolled.
            if (name === 'threads-ios' || name === 'fb-android') {
              await v.page.setViewportSize({ width: 375, height: 667 });
              await sleep(300);
              const box = await v.page.evaluate(() => {
                const b = globalThis.document
                  .querySelector('[data-testid=rotate-play-upright]')
                  .getBoundingClientRect();
                return { top: b.top, bottom: b.bottom, H: globalThis.innerHeight };
              });
              c.assert(box.top >= 0 && box.bottom <= box.H, `${name}: the choices at 375x667 ${JSON.stringify(box)}`);
              await shot(v, `in-app-${name}-375x667`);
              await v.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
            }
            const ok = await copy();
            if (name === 'fb-ios') await shot(v, `in-app-${name}-copied-390x844`);
            // Xoay ngang: the page reloads as rotated mode's host (a turned frame, no hint); Chơi dọc: the hint goes.
            await play.tap();
            await played();
            seen.push(`${name}: ${got.app}, “${got.title}”, ${got.href.split(':')[0]} link, copy ${ok}, ${how}`);
          } else {
            // A real browser (or what passes for one): the lock card, its way out on show at once (no delay).
            const shown = async () => {
              const r = await read();
              c.assert(r.escape === 'visible', `${name}: the way out at once ${JSON.stringify(r)}`);
              await play.waitFor({ state: 'visible', timeout: 1000 });
              await v.page.locator('[data-testid=rotate-copy-link]').waitFor({ state: 'visible', timeout: 1000 });
            };
            await shown();
            await shot(v, `in-app-${name}-lock-card-play-390x844`);
            // Smaller phones: the whole hint, buttons included, in view without a scroll.
            for (const [w, h] of [
              [375, 667],
              [320, 568],
            ]) {
              await v.page.setViewportSize({ width: w, height: h });
              await hint.waitFor({ state: 'visible', timeout: 5000 });
              await shown();
              const fit = await v.page.evaluate(() => {
                const el = globalThis.document.querySelector('[data-testid=rotate-hint]');
                const b = el.querySelector('[data-testid=rotate-escape]').getBoundingClientRect();
                return { sh: el.scrollHeight, ch: el.clientHeight, bottom: b.bottom, H: globalThis.innerHeight };
              });
              c.assert(fit.sh <= fit.ch && fit.bottom <= fit.H, `${name}: ${w}x${h} ${JSON.stringify(fit)}`);
              if (name === 'safari-ios' || w === 320) await shot(v, `in-app-${name}-lock-card-play-${w}x${h}`);
            }
            // Turned sideways the hint goes; upright again the way out is there at once too.
            await v.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
            await hint.waitFor({ state: 'hidden', timeout: 5000 });
            await v.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
            await hint.waitFor({ state: 'visible', timeout: 5000 });
            await shown();
            const ok = await copy();
            await play.tap();
            await played();
            seen.push(
              `${name}: the rotation-lock card, Xoay ngang / Chơi dọc and Sao chép link (${ok}) at once (390x844, 375x667 and 320x568 unscrolled, again after a turn), ${how}`,
            );
          }
          await v.close();
        }
        return seen.join('; ');
      },
    );

    await c.step(
      'Rotated mode: Xoay ngang turns the game inside an upright 390x844 page; stick, tap to target, a skill, chat, a sheet',
      async ({ shot }) => {
        const p = await c.newPlayer({ name: 'Rota', locale: 'vi', screen: PHONE, query: '&touch=1' });
        await c.debug.op(p.id, 'teleport', { x: FIELD.x + 30, z: FIELD.z - 20 });
        await sleep(1000);
        // Held upright: the rotate hint (a real browser: the lock card) and its Xoay ngang, which reloads as the host.
        await p.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
        await p.page
          .locator('[data-testid=rotate-lock] [data-testid=rotate-play-rotated]')
          .waitFor({ timeout: 10_000 });
        await shot(p, 'rotated-0-lock-card-play');
        await p.page.locator('[data-testid=rotate-play-rotated]').tap();
        const frameEl = p.page.locator('[data-testid=rotated-frame]');
        await frameEl.waitFor({ timeout: 30_000 });
        const frame = await (await frameEl.elementHandle()).contentFrame();
        const r = rotated(p, frame);
        await frame.locator('.mmo-realm-card:not([disabled])').first().waitFor({ timeout: 60_000 });
        // A tap goes to a point: the frame's loading screen must be gone first (on ANGLE D3D11 it stays until every
        // figure program is warmed, client.md §12.3).
        await frame.locator('#boot').waitFor({ state: 'detached', timeout: 120_000 });
        await r.tapOn('.mmo-realm-card:not([disabled])');
        await frame.locator('.hero-play', { hasText: p.character.name }).first().waitFor({ timeout: 60_000 });
        await r.tapOn('.hero-play');
        await frame.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
          timeout: 60_000,
        });
        await sleep(1500);
        const lay = await rotatedLayout(r);
        c.assert(lay.host && !lay.game && lay.turned && lay.hint, `host ${JSON.stringify(lay)}`);
        c.assert(lay.w === PORTRAIT.height && lay.h === PORTRAIT.width && lay.iso, `frame ${JSON.stringify(lay)}`);
        c.assert((await frame.locator('#rotate-hint').count()) === 0, 'a rotate hint inside the frame');
        await shot(r, 'rotated-1-in-zone-390x844');
        const out = [`frame ${lay.w}x${lay.h} turned in 390x844, isolated, hint shown`];

        // The stick: pushed up the game's screen, the hero walks.
        const before = await r.probe();
        await pushStickRotated(r, 60, 1600);
        await sleep(300);
        const walked = dist(before, await r.probe());
        c.assert(walked > 2, `the stick moved the hero ${walked.toFixed(1)}`);
        await shot(r, 'rotated-2-stick');
        out.push(`stick walked ${walked.toFixed(1)}`);

        // A tap on a monster drawn on the turned screen targets it.
        await c.debug.op(p.id, 'god', { on: true });
        await clear(r);
        const mob = await spawn(c, r, { monster: 'sproutling', level: 20 });
        await sleep(600);
        const sp = await r.dbg((d, m) => d.screenAt(m.x, m.z, 0.5), mob);
        const pt = r.at(sp.sx, sp.sy);
        await r.top.touchscreen.tap(pt.x, pt.y);
        const tgt = await untilTrue(
          'the tapped monster targeted',
          async () => {
            const at = await r.probe();
            return at.target === mob.slot ? at : null;
          },
          { timeoutMs: 8000, everyMs: 150 },
        );
        await shot(r, 'rotated-3-target');
        out.push(
          `tapped ${mob.key} at game (${Math.round(sp.sx)}, ${Math.round(sp.sy)}) = page (${pt.x}, ${pt.y}): target ${tgt.target}`,
        );

        // Attack, tapped through the turn, fills the fury; then a skill slot casts at the target.
        await r.tapOn('[data-testid=touch-attack]');
        await r.waitFor(`s.hud.mana >= ${SKILL2_COST} && s.hud.target !== null`, 20_000);
        await clear(r);
        await r.tapOn('#hotbar .slot.s1');
        await untilTrue('skill 2 cast', async () => ((await audio(r)).counts[`skill:${SKILL2}`] > 0 ? true : null), {
          timeoutMs: 8000,
          everyMs: 150,
        });
        await shot(r, 'rotated-4-skill');
        out.push(`skill:${SKILL2} cast from its slot`);
        await c.debug.op(p.id, 'god', { on: false });

        // Chat: open, tap the field, type on the keyboard, send; the line is in the log.
        const line = 'Chơi xoay vẫn gõ được';
        await r.tapOn('[data-testid=chat-toggle]');
        await frame.locator('#chat.open').waitFor({ timeout: 5000 });
        await r.tapOn('#chat-input');
        await r.top.keyboard.type(line);
        await r.top.keyboard.press('Enter');
        await untilTrue('the typed line in the log', () =>
          stores(r, (s, t) => s.social.chat.value.some((l) => l.text === t), line),
        );
        await shot(r, 'rotated-5-chat');
        await r.tapOn('[data-testid=chat-toggle]');
        out.push('chat typed and sent');

        // A sheet: the bag, inside the game's own viewport.
        await r.tapOn('#menu button[data-menu="inventory"]');
        await sleep(800);
        const fit = await sheetFit(r);
        assertFit(c, fit, 'rotated bag');
        await shot(r, 'rotated-6-bag-sheet');
        await r.top.keyboard.press('Escape');
        out.push(`bag sheet ${fit.rect.join(',')} inside the frame, its list scrolls`);

        // The map: a jittered tap through the turn drops the pin, its choice inside the frame; Tự đi tới đó walks.
        const mapRotated = async () => {
          await r.tapOn('#map-ring');
          await frame.locator('[data-testid=map-canvas]').waitFor({ timeout: 10_000 });
          await frame.locator('.map-drawing').waitFor({ state: 'detached', timeout: 30_000 });
          await sleep(400);
        };
        await mapRotated();
        const pc = await tapPin(c, r, 'rotated', r.top, r.at, r.tapOn, mapRotated);
        await shot(r, 'rotated-6b-map-pin-390x844');
        await r.tapOn('[data-act=pin-walk]');
        out.push(`map pin: choice ${pc.box.join(',')} in the frame, Tự đi tới đó → ${await walkStarted(r, r.tapOn)}`);

        await r.top.locator('[data-testid=rotated-hint-close]').tap();
        await r.top.locator('[data-testid=rotated-hint]').waitFor({ state: 'detached', timeout: 3000 });
        out.push('hint dismissed');

        // `__stayed` lives as long as the document: gone, the top page reloaded.
        const mark = () => p.page.evaluate(() => (globalThis.__stayed = true));
        const stayed = () => p.page.evaluate(() => globalThis.__stayed === true);
        const turn = (size) => p.page.setViewportSize({ width: size.width, height: size.height });
        // No reload for a wobble that turns back at once, nor for a keyboard that leaves the page wider than tall.
        await mark();
        await turn(PHONE);
        await sleep(80);
        await turn(PORTRAIT);
        await sleep(900);
        await turn({ width: PORTRAIT.width, height: 360 });
        await sleep(900);
        await turn(PORTRAIT);
        await sleep(900);
        c.assert((await stayed()) && (await frameEl.count()) === 1, 'the host reloaded for a wobble or a keyboard');
        out.push('no reload for a wobble or a 390x360 resize');

        // The page really turns: it reloads into the plain game, with no frame, and touch lands where it is drawn.
        await turn(PHONE);
        await p.page.waitForFunction(() => globalThis.__stayed !== true, null, { timeout: 15_000 });
        await p.page.locator('.mmo-realm-card:not([disabled])').first().waitFor({ timeout: 60_000 });
        await p.page.locator('#boot').waitFor({ state: 'detached', timeout: 120_000 });
        await p.page.locator('.mmo-realm-card:not([disabled])').first().tap();
        await p.page.locator('.hero-play', { hasText: p.character.name }).first().tap({ timeout: 60_000 });
        await p.page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
          timeout: 60_000,
        });
        await sleep(1500);
        const plain = await p.page.evaluate(() => ({
          frame: !!globalThis.document.querySelector('[data-testid=rotated-frame]'),
          host: globalThis.document.documentElement.classList.contains('rot-host'),
          kept: globalThis.localStorage.getItem('mmo.rotated'),
        }));
        c.assert(!plain.frame && !plain.host && plain.kept === '1', `landscape: ${JSON.stringify(plain)}`);
        const from = await p.probe();
        await pushStick(p, 60, 1600);
        await sleep(300);
        const moved = dist(from, await p.probe());
        c.assert(moved > 2, `after the turn the stick moved the hero ${moved.toFixed(1)}`);
        await shot(p, 'rotated-7-landscape-844x390');
        out.push(`landscape: reloaded into the plain game, stick walked ${moved.toFixed(1)}`);

        // Upright again: it reloads into the host and its frame.
        await mark();
        await turn(PORTRAIT);
        await p.page.waitForFunction(() => globalThis.__stayed !== true, null, { timeout: 15_000 });
        await frameEl.waitFor({ timeout: 30_000 });
        const again = await (await frameEl.elementHandle()).contentFrame();
        await again.locator('.mmo-realm-card:not([disabled])').first().waitFor({ timeout: 60_000 });
        await shot(p, 'rotated-8-upright-host-390x844');
        out.push('upright again: the host and its frame');
        return out.join('; ');
      },
    );

    await c.step(
      'Rotated mode turns off: the hint’s Tắt, and the Chế độ xoay ngang switch in Settings, bring back the upright page',
      async ({ shot }) => {
        const out = [];
        const v = await c.newVisitor({ name: 'rotaoff', locale: 'vi', screen: PORTRAIT });
        const frameEl = v.page.locator('[data-testid=rotated-frame]');
        const kept = () => v.page.evaluate(() => globalThis.localStorage.getItem('mmo.rotated'));
        /** Rotated mode on (as Xoay ngang leaves it) and the page reloaded: the host and its frame. */
        const rotatedOn = async () => {
          await v.page.evaluate(() => globalThis.localStorage.setItem('mmo.rotated', '1'));
          await v.page.reload();
          await frameEl.waitFor({ timeout: 30_000 });
        };
        /** Off: the top page came back as itself, the rotate hint and its choices up, no frame, nothing kept. */
        const upright = async (how) => {
          await v.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'visible', timeout: 30_000 });
          const got = { frame: await frameEl.count(), kept: await kept() };
          c.assert(got.frame === 0 && got.kept == null, `${how}: ${JSON.stringify(got)}`);
        };

        // The host's hint: Tắt beside the ✕.
        await rotatedOn();
        const off = v.page.locator('[data-testid=rotated-hint-off]');
        await off.waitFor({ state: 'visible', timeout: 10_000 });
        await sleep(1500);
        await shot(v, 'rotated-off-0-hint-390x844');
        await off.tap();
        await upright('the hint’s Tắt');
        await shot(v, 'rotated-off-1-upright-390x844');
        out.push('the hint’s Tắt: the rotate hint again, no frame, mmo.rotated cleared');

        // Settings inside the frame: the switch reads on, Tắt reloads the top page out of the frame.
        await rotatedOn();
        const frame = await (await frameEl.elementHandle()).contentFrame();
        const r = rotated(v, frame);
        const settings = 'button.btn.small:has-text("Cài đặt")';
        await frame.locator(settings).first().waitFor({ timeout: 60_000 });
        // As above: the frame's loading screen leaves first (on ANGLE D3D11 after the figures' warm-up).
        await frame.locator('#boot').waitFor({ state: 'detached', timeout: 120_000 });
        await r.tapOn(settings);
        const on = frame.locator('[data-testid=touch-rotated-on]');
        await on.waitFor({ timeout: 10_000 });
        await frame.locator('[data-testid=touch-rotated-off]').scrollIntoViewIfNeeded();
        await sleep(400);
        c.assert((await on.getAttribute('aria-pressed')) === 'true', 'the switch reads on inside the frame');
        await shot(v, 'rotated-off-2-settings-390x844');
        await r.tapOn('[data-testid=touch-rotated-off]');
        await upright('Settings’ switch');
        out.push('Settings: Chế độ xoay ngang reads Bật in the frame, Tắt reloads the top page upright and clears it');

        // Upright again, Xoay ngang still brings it back.
        await v.page.locator('[data-testid=rotate-play-rotated]').waitFor({ state: 'visible', timeout: 10_000 });
        await v.page.locator('[data-testid=rotate-play-rotated]').tap();
        await frameEl.waitFor({ timeout: 30_000 });
        c.assert((await kept()) === '1', 'Xoay ngang again keeps it');
        out.push('Xoay ngang turns it back on');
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
      'The install guide (iPhone): opens once by itself, readable at 390x844 and 844x390, over the rotate hint',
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
          `at 390x844 (over the rotate hint) and 844x390; the Android tab; none after Đã hiểu and a reload (mmo.install_hint = 1)`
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

    c.part('phone');
    let a;
    // Aria, the phone hero: made by the first step of `phone`, or here when only `pc` runs.
    const phoneHero = async () =>
      (a ??= await c.newPlayer({ name: 'Aria', locale: 'vi', screen: PHONE, query: '&touch=1' }));
    await c.step(
      'The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375',
      async ({ shot }) => {
        const rows = [];
        a = await phoneHero();
        for (const screen of SIZES) {
          // One page, sized as each device (a touch context throughout).
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await settled(a);
          c.assert(await bodyTouch(a), 'no body.touch');
          await shot(a, `hud-${screen.width}x${screen.height}`);
          const hits = await hudOverlaps(a);
          c.assert(hits.length === 0, `${screen.width}x${screen.height}: ${hits.join(', ')}`);
          const cover = await hudCover(a);
          if (screen === TINY) c.assert(cover <= COMPACT_COVER, `the compact HUD covers ${cover} % of 667x290`);
          rows.push(`${screen.width}x${screen.height} no overlap, HUD ${cover} %`);
        }
        return rows.join('; ');
      },
    );

    await c.step(
      'Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only',
      async ({ shot }) => {
        const rows = [];
        const modes = [
          ['compact', true, false],
          ['compact, no frame', true, true],
          ['full', false, false],
          ['full, no frame', false, true],
        ];
        for (const [label, compact, hideFrame] of modes) {
          await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
          await a.openPanel('settings');
          await a.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
          await a.page.locator(`[data-testid=touch-compactHud-${compact ? 'on' : 'off'}]`).tap();
          await a.page.locator(`[data-testid=touch-hideFrame-${hideFrame ? 'on' : 'off'}]`).tap();
          if (label === 'compact') await shot(a, 'settings-touch-667x290');
          await a.openPanel(false);
          const covers = [];
          for (const screen of [TINY, PHONE]) {
            await a.page.setViewportSize({ width: screen.width, height: screen.height });
            await settled(a);
            const hits = await hudOverlaps(a);
            c.assert(hits.length === 0, `${label} ${screen.width}x${screen.height}: ${hits.join(', ')}`);
            covers.push(`${screen.width}x${screen.height} ${await hudCover(a)} %`);
            await shot(a, `hud-${label.replace(/[ ,]+/g, '-')}-${screen.width}x${screen.height}`);
          }
          const body = await a.page.evaluate(() => globalThis.document.body.className);
          c.assert(body.includes('hud-compact') === compact, `${label}: body ${body}`);
          c.assert(body.includes('no-frame') === hideFrame, `${label}: body ${body}`);
          rows.push(`${label}: ${covers.join(', ')}`);
        }
        // Back to the defaults; the values live in this browser's storage under a touch-only key, nowhere else.
        await a.openPanel('settings');
        await a.page.locator('[data-testid=touch-compactHud-on]').tap();
        await a.page.locator('[data-testid=touch-hideFrame-off]').tap();
        await a.openPanel(false);
        const kept = await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.touch.v1'));
        c.assert(kept && JSON.parse(kept).compactHud === true, `mmo.touch.v1 = ${kept}`);
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        await settled(a);
        return `${rows.join('; ')}; stored as mmo.touch.v1 = ${kept}`;
      },
    );

    await c.step(
      'Upright (Chơi dọc from Threads on an iPhone): the view fills the screen and the HUD floats over it with nothing overlapping at 390x844, 375x667 and 430x932, the first-steps card, the talk prompt, the sheets and the dialogue; held sideways the landscape HUD is unchanged',
      async ({ shot }) => uprightStep(c, shot),
    );

    await c.step(
      'Upright sheets (client.md §9.5 "Sheets"): every panel fits 390x844 and 375x667 with a one-row header; the skill tree has its title whole, the tabs and points on one row, the tree on top and the chosen skill under it with its buttons and bar slots on one line; held sideways its card stays beside the tree',
      async ({ shot }) => uprightSheetsStep(c, shot),
    );

    await c.step(
      'The bag on touch: a tap on an item shows Equip, the changes and both cards with no scroll, sideways and upright',
      async ({ shot }) => bagSheetStep(c, shot),
    );

    await c.step(
      'The title cards on a phone (Chơi dọc from Threads on an iPhone): Chọn nhân vật and Tạo nhân vật fit 390x844, 375x667, 360x740, 844x390 and 667x290 with Vào game and the create button in view, the title one line; at 1280x720 the create card is laid out as before',
      async ({ shot }) => titleStep(c, shot),
    );

    await c.step('The install guide opens again from the touch settings and from the menu', async ({ shot }) => {
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await a.openPanel('settings');
      const row = a.page.locator('[data-testid=touch-install-guide]');
      await row.scrollIntoViewIfNeeded();
      await shot(a, 'settings-install-row-844x390');
      await row.tap();
      await guide(a).waitFor({ state: 'visible', timeout: 5000 });
      await sleep(400);
      const g = await guideLayout(a);
      c.assert(g.inside && g.onTop && g.steps === 4, `from Settings: ${JSON.stringify(g)}`);
      await shot(a, 'install-guide-from-settings-844x390');
      await a.page.locator('.mmo-install header .x').tap();
      await guide(a).waitFor({ state: 'detached', timeout: 5000 });
      await a.openPanel(false);
      await a.openPanel('menu');
      const item = a.page.locator('[data-testid=menu-install]');
      await item.scrollIntoViewIfNeeded();
      await item.tap();
      await guide(a).waitFor({ state: 'visible', timeout: 5000 });
      await shot(a, 'install-guide-from-menu-844x390');
      await a.page.locator('.mmo-install header .x').tap();
      await guide(a).waitFor({ state: 'detached', timeout: 5000 });
      await a.openPanel(false);
      await sleep(400);
      return 'Settings → Thêm vào Màn hình chính → Xem hướng dẫn, and Menu → Thêm vào Màn hình chính, each open the guide';
    });

    await c.step(
      'Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload',
      async ({ shot }) => {
        const rows = [];
        // A fresh phone starts in Tự do, unlocked (camera-view.ts `PRESETS`, mmo-settings.ts `DEFAULT_TOUCH`): the
        // usual pitch and distance, and a drag turns it.
        const p0 = await a.probe();
        c.assert(
          near(p0.pitch, CAMERA_PITCH.free) && Math.abs(p0.distance - 15.5) < 0.05,
          `phone default pitch ${p0.pitch} distance ${p0.distance}`,
        );
        await shot(a, 'camera-fresh-phone-844x390');
        await dragView(a, 160);
        const p1 = await a.probe();
        const turned0 = Math.abs(north(p1.yaw - p0.yaw));
        c.assert(turned0 > 0.2, `a fresh phone's drag turned ${turned0}`);
        await dragView(a, -160);
        await a.openPanel('settings');
        const pressed = await a.page.evaluate(() =>
          [...globalThis.document.querySelectorAll('[data-testid^=touch-camera-][aria-pressed=true]')].map(
            (el) => el.dataset.testid,
          ),
        );
        c.assert(
          pressed.join() === 'touch-camera-view-free,touch-camera-lock-off',
          `fresh phone rows ${pressed.join()}`,
        );
        await a.page.locator('[data-testid=touch-camera-view-free]').scrollIntoViewIfNeeded();
        await shot(a, 'settings-camera-fresh-phone-844x390');
        await a.openPanel(false);
        rows.push(
          `fresh phone: Tự do + Khóa xoay off, pitch ${p0.pitch.toFixed(2)}, ${p0.distance.toFixed(1)} m, ` +
            `a drag turned ${turned0.toFixed(2)} rad`,
        );
        for (const preset of ['default', 'top', 'free']) {
          for (const lock of [true, false]) {
            await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
            await a.openPanel('settings');
            await a.page.locator(`[data-testid=touch-camera-view-${preset}]`).tap();
            await a.page.locator(`[data-testid=touch-camera-lock-${lock ? 'on' : 'off'}]`).tap();
            await a.openPanel(false);
            await sleep(1500);
            const q = await a.probe();
            c.assert(near(q.pitch, CAMERA_PITCH[preset]), `${preset}: pitch ${q.pitch}`);
            if (lock) c.assert(near(north(q.yaw), 0), `${preset} locked: yaw ${q.yaw}`);
            // A one-finger drag across open ground: it turns the view only when unlocked.
            await dragView(a, 160);
            const d = await a.probe();
            const turned = Math.abs(north(d.yaw - q.yaw));
            c.assert(
              lock ? turned < 0.01 : turned > 0.2,
              `${preset} ${lock ? 'locked' : 'free'}: a drag turned ${turned}`,
            );
            // The shots show the view as the drag left it: turned (the minimap with it) unless locked.
            const tag = `${preset}-${lock ? 'locked' : 'turned'}`;
            for (const screen of [TINY, PHONE]) {
              await a.page.setViewportSize({ width: screen.width, height: screen.height });
              await settled(a);
              await shot(a, `camera-${tag}-${screen.width}x${screen.height}`);
            }
            // Back to north for the next view (a drag the other way).
            if (!lock) {
              await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
              await sleep(300);
              await dragView(a, -160);
            }
            rows.push(
              `${tag}: pitch ${q.pitch.toFixed(2)}, ${q.distance.toFixed(1)} m, drag turned ${turned.toFixed(2)} rad`,
            );
          }
        }
        // Tự do keeps its tilt and each preset its zoom: tilt and pinch, then a reload.
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        await a.openPanel('settings');
        await a.page.locator('[data-testid=touch-camera-view-free]').tap();
        await a.page.locator('[data-testid=touch-camera-lock-on]').tap();
        await a.openPanel(false);
        await sleep(1200);
        await dragView(a, 0, -60);
        const cx = PHONE.width * 0.62;
        const cy = PHONE.height * 0.4;
        await touches(
          a,
          [
            [cx - 40, cy],
            [cx + 40, cy],
          ],
          (i) => [
            [cx - 40 - i * 12, cy],
            [cx + 40 + i * 12, cy],
          ],
        );
        await sleep(1600);
        const kept = await a.probe();
        c.assert(kept.pitch < CAMERA_PITCH.free - 0.1, `the tilt did not change: ${kept.pitch}`);
        c.assert(kept.distance < 15, `the pinch did not zoom in: ${kept.distance}`);
        const stored = await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.touch.v1'));
        await a.enterGame();
        await sleep(2500);
        const back = await a.probe();
        c.assert(
          Math.abs(back.pitch - kept.pitch) < 0.02 &&
            Math.abs(back.distance - kept.distance) < 0.1 &&
            near(north(back.yaw), 0),
          `after a reload: pitch ${back.pitch} (was ${kept.pitch}), ${back.distance} m (was ${kept.distance}), yaw ${back.yaw}`,
        );
        await shot(a, 'camera-free-kept-after-reload-844x390');
        // The phone wrote nothing under the desktop's key.
        const desk = await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.camera.v1'));
        c.assert(desk === null, `the phone wrote mmo.camera.v1 = ${desk}`);
        // Back to the phone's default (Tự do, unlocked) for the steps after this one. Tự do keeps the tilt and zoom
        // just left, so those are dropped from storage and the game reloaded: the later steps see a fresh phone's view.
        await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
        await a.openPanel('settings');
        await a.page.locator('[data-testid=touch-camera-view-free]').tap();
        await a.page.locator('[data-testid=touch-camera-lock-off]').tap();
        await a.page.locator('[data-testid=touch-camera-view-free]').scrollIntoViewIfNeeded();
        await shot(a, 'settings-camera-667x290');
        await a.openPanel(false);
        const unlocked = JSON.parse(await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.touch.v1')));
        c.assert(
          unlocked.camera.preset === 'free' && unlocked.camera.lockYaw === false,
          `back to Tự do: ${JSON.stringify(unlocked.camera)}`,
        );
        await a.page.evaluate(() => {
          const s = JSON.parse(globalThis.localStorage.getItem('mmo.touch.v1'));
          s.camera = { ...s.camera, zoom: { default: 0, top: 0, free: 0 }, tilt: 0 };
          globalThis.localStorage.setItem('mmo.touch.v1', JSON.stringify(s));
        });
        await a.enterGame();
        await sleep(2500);
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        await settled(a);
        const free = await a.probe();
        c.assert(
          near(free.pitch, CAMERA_PITCH.free) && Math.abs(free.distance - 15.5) < 0.05,
          `back to Tự do: ${free.pitch} ${free.distance}`,
        );
        await dragView(a, 160);
        const freeTurned = Math.abs(north((await a.probe()).yaw - free.yaw));
        c.assert(freeTurned > 0.2, `back to Tự do: a drag turned ${freeTurned}`);
        await dragView(a, -160);
        rows.push(
          `Tự do tilted to ${kept.pitch.toFixed(2)} and pinched to ${kept.distance.toFixed(1)} m, the same after a reload ` +
            `(${back.pitch.toFixed(2)}, ${back.distance.toFixed(1)} m); stored as mmo.touch.v1 = ${stored}; no mmo.camera.v1; ` +
            `back to Tự do unlocked: pitch ${free.pitch.toFixed(2)}, ${free.distance.toFixed(1)} m, a drag turned ${freeTurned.toFixed(2)} rad`,
        );
        return rows.join('; ');
      },
    );

    await c.step(
      'At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone',
      async ({ shot }) => {
        await a.page.setViewportSize({ width: SHORT.width, height: SHORT.height });
        await settled(a);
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
        await settled(a);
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
      // The walk up steers straight at the board (no path finding): a stall or the fountain in the way stops it, so
      // a blocked walk tries the next spot round the board. A short screen may not draw the board from every spot 9
      // units off, so closer rings follow.
      const read = `s.quests.active.some((q) => q.key === '${BOARD_QUEST}' && q.stage >= 1)`;
      const at = () => a.dbg((d, b) => d.screenAt(b.x, b.z, 0), BOARD);
      let from = 0;
      let tries = 0;
      let done = false;
      for (const r of [9, 7, 6]) {
        let s = { i: -1 };
        while (!done && tries < 6) {
          s = await standAway(c, a, BOARD, r, at, s.i + 1).catch(() => null);
          if (!s) break;
          from = dist(await a.probe(), BOARD);
          if (tries === 0) await shot(a, 'board-before');
          tries++;
          await a.page.touchscreen.tap(s.sx, s.sy);
          done = await a
            .waitFor(read, 12_000)
            .then(() => true)
            .catch(() => false);
          if (!done) await closeTalk(a);
        }
        if (done) break;
      }
      c.assert(done, `the walk up never reached the board (${tries} spots tried)`);
      const near = dist(await a.probe(), BOARD);
      await sleep(600);
      await shot(a, 'board-read');
      // The walk up may end in the talk of whoever stands by the board.
      await closeTalk(a);
      return `tapped from ${from.toFixed(1)} (spot ${tries}), stage 'do' at ${near.toFixed(1)} from the board`;
    });

    await c.step('Attack with no target picks the nearest monster and fights it', async ({ shot }) => {
      // Out of a patrolling guard's reach: with a talk prompt up, Attack talks (E) instead, and the talk is a
      // full-screen sheet over the Attack button.
      await c.debug.op(a.id, 'teleport', { x: FIELD.x + 30, z: FIELD.z });
      await sleep(1500);
      await c.debug.op(a.id, 'god', { on: true });
      await spawn(c, a, { monster: 'sproutling', level: 20 });
      await closeTalk(a);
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
      // The warden starts with no fury and fills it by striking: the tap comes once the bar holds the cost, as a
      // player sees it. The server drops a cast it cannot pay for.
      const ready = await a.waitFor(`s.hud.mana >= ${SKILL2_COST} && s.hud.target !== null`, 15_000);
      // What the auto-attack casts on its own, so the tapped skill is told apart from it.
      await clear(a);
      await sleep(1000);
      const swung = Object.keys((await audio(a)).counts).filter((n) => n.startsWith('skill:'));
      c.assert(!swung.includes(`skill:${SKILL2}`), `skill:${SKILL2} cast before the tap`);
      await clear(a);
      await a.page.locator(`#hotbar .slot.s${i}`).tap();
      // The cast is read from the hero's cast events the client got (every one starts its sound, `counts`), not
      // from the voices: the synth drops a voice while its clock lags (a busy machine's headless Chrome), and
      // the strike and the cleave share the `skill` sound.
      const cast = await untilTrue(
        `skill ${i + 1} cast`,
        async () => {
          const got = await audio(a);
          return got.counts[`skill:${SKILL2}`] > 0 ? got : null;
        },
        { timeoutMs: 8000, everyMs: 150 },
      ).catch(async (e) => {
        const [s, got] = [await a.snap(), await audio(a)];
        const list = (o) =>
          Object.keys(o)
            .filter((n) => n.startsWith('skill'))
            .join(', ') || 'none';
        throw new Error(
          `${e.message}; fury ${s.hud.mana}/${s.hud.maxMana} (was ${ready.hud.mana}), target ` +
            `${JSON.stringify(s.hud.target)}, audio ${got.status}, cast events: ${list(got.counts)}, heard: ${list(got.heard)}`,
          { cause: e },
        );
      });
      await shot(a, 'skill');
      const voiced = cast.heard[`skill:${SKILL2}`] > 0 ? 'heard' : 'not voiced';
      return (
        `${slots[i].title} (slot ${i + 1}) cast: skill:${SKILL2}, ${voiced}, fury ${ready.hud.mana} before the tap ` +
        `(cost ${SKILL2_COST}) (the auto-attack: ${swung.join(', ') || 'none'})`
      );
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

    await c.step('The bag opens as a full-screen sheet; the chat folds', async ({ shot }) => {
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
      return `bag sheet ${sheet?.w}x${sheet?.h} of 844x390`;
    });

    await c.step(
      'The chat sheet at 844x390 and 667x290: lines left-aligned, the log filling the sheet, the tabs on one row',
      ({ shot }) => chatSheetStep(c, a, shot),
    );

    await c.step(
      'The chat preview: the last 3 lines stay on a plate with the sheet closed, fold to one, open the sheet on Tất cả',
      ({ shot }) => chatPreviewStep(c, a, shot),
    );

    await c.step('A tap on the tracker opens the quest sheet; Đi tới walks and closes it', async ({ shot }) => {
      const rows = [];
      for (const screen of [TINY, PHONE]) {
        const at = `${screen.width}x${screen.height}`;
        await a.page.setViewportSize({ width: screen.width, height: screen.height });
        await settled(a);
        const line = await a.page.locator('#tracker').evaluate((el) => ({
          clipped: el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1,
          text: el.textContent.trim(),
        }));
        c.assert(!line.clipped, `${at}: the tracker clips "${line.text}"`);
        await shot(a, `tracker-${at}`);
        await a.page.locator('[data-act=quest-sheet]').tap();
        await a.page.locator('[data-testid=quest-sheet]').waitFor({ timeout: 5000 });
        await sleep(500);
        const fit = await sheetFit(a);
        assertFit(c, fit, `quest sheet ${at}`);
        const go = await a.page.locator('[data-testid=quest-sheet] [data-act=sheet-walk]').count();
        c.assert(go > 0, `${at}: no Đi tới in the quest sheet`);
        await shot(a, `quest-sheet-${at}`);
        rows.push(`${at}: sheet ${fit.rect.join(',')}, ${go} × Đi tới`);
        if (screen === TINY) {
          await a.page.locator('[data-testid=quest-sheet] [data-act=close]').tap();
          await a.page.locator('[data-testid=quest-sheet]').waitFor({ state: 'detached', timeout: 5000 });
        }
      }
      await a.page.locator('[data-testid=quest-sheet] [data-act=sheet-walk]').first().tap();
      await a.page.locator('[data-testid=quest-sheet]').waitFor({ state: 'detached', timeout: 5000 });
      const walk = await untilTrue('the walk', async () => (await a.probe()).walk.mode, { timeoutMs: 5000 });
      await shot(a, 'quest-sheet-walk');
      await a.page.locator('[data-act=walk-cancel]').tap();
      return `${rows.join('; ')}; the tracker never clipped; Đi tới → walk ${walk}, sheet closed`;
    });

    await c.step(
      'Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it',
      async ({ shot }) => {
        const rows = [];
        const check = async (name, open, shotSizes = [TINY, PHONE]) => {
          for (const screen of shotSizes) {
            await a.page.setViewportSize({ width: screen.width, height: screen.height });
            await settled(a);
            await open();
            await settled(a);
            const fit = await sheetFit(a);
            assertFit(c, fit, `${name} ${screen.width}x${screen.height}`);
            await shot(a, `sheet-${name}-${screen.width}x${screen.height}`);
            if (screen === TINY) rows.push(`${name} ${fit.rect.join(',')}${fit.close ? ` ✕${fit.close[1]}` : ''}`);
          }
        };
        const panel = (name, tab) => async () => {
          await a.openPanel(false);
          await sleep(150);
          await a.openPanel(name);
          if (tab) {
            if (tab === 'craft') await atSmith(a);
            await sleep(400);
            await a.page.locator(`[data-tab=${tab}]`).first().tap();
          }
        };
        for (const name of PANELS) {
          const more = ['character', 'journal', 'settings', 'bag'].includes(name) ? [BIG, TABLET] : [];
          await check(name, panel(name), [TINY, PHONE, ...more]);
        }
        await check('craft', panel('shop', 'craft'));
        await check('mail', panel('market', 'mail'));
        await a.openPanel(false);
        // Bram's talk and the warden's board inside it.
        await c.debug.op(a.id, 'teleportArea', { area: 'bram_board' });
        await sleep(1500);
        await check('dialogue', async () => {
          if ((await talk(a).count()) === 0) await a.talk('bram');
          await talk(a).waitFor({ timeout: 10_000 });
        });
        await check('board', async () => {
          if ((await a.page.locator('[data-testid=bounty-board]').count()) === 0) {
            await a.page.locator('[data-testid=panel-dialogue] [data-act=board]').tap();
          }
          await a.page.locator('[data-testid=bounty-board]').waitFor({ timeout: 10_000 });
        });
        await a.page.keyboard.press('Escape').catch(() => {});
        await a.openPanel(false);
        // The yes/no cards stay cards on their full-screen scrim, inside the safe area.
        await check('confirm', () =>
          stores(a, (s) => {
            s.social.confirm.value = { kind: 'duel', pick: { name: 'Bryn' } };
            return true;
          }),
        );
        await stores(a, (s) => {
          s.social.confirm.value = null;
          return true;
        });
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        return rows.join('; ');
      },
    );

    await c.step(
      'The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart',
      async ({ shot }) => {
        const rows = [];
        for (const screen of [SHORT, PHONE, BIG, TABLET]) {
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await settled(a);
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
          await a.page.locator('.map-panel header .btn:not(.map-share)').tap();
          await a.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
        }
        // At 844x300: a pinch on the map zooms it (never the page), a drag pans it, a tap on the ground drops the pin.
        await a.page.setViewportSize({ width: SHORT.width, height: SHORT.height });
        await settled(a);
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

    await c.step(
      'Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker',
      async ({ shot }) => {
        const rows = [];
        // A walk to the first tracked quest, started again from the field or the town (whichever it is not near)
        // when the last one has arrived.
        let far = 0;
        const walking = async () => {
          if ((await a.page.locator('[data-testid=auto-walk]').count()) > 0) return;
          far += 1;
          if (far % 2) await c.debug.op(a.id, 'teleport', FIELD);
          else await c.debug.op(a.id, 'teleportArea', { area: 'bram_board' });
          await sleep(1500);
          await a.page.locator('[data-act=quest-sheet]').tap();
          await a.page.locator('[data-testid=quest-sheet] [data-act=sheet-walk]').first().tap();
          await a.page.locator('[data-testid=auto-walk]').waitFor({ timeout: 5000 });
        };
        for (const screen of BANNER_SIZES) {
          const at = `${screen.width}x${screen.height}`;
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await settled(a);
          // A party invite from nobody, put back until it shows (the social overview's 30 s poll drops it), and the
          // walk going: measured once both are on the screen.
          const b = await untilTrue(
            'the walk and the invite banners',
            async () => {
              await walking();
              await stores(a, (s) => {
                const o = s.social.overview.value ?? {};
                const invites = [{ kind: 'party', fromName: 'Bryn', id: 'e2e', partyId: 'e2e' }];
                if (!o.invites?.length) s.social.overview.value = { ...o, invites };
                return true;
              });
              await sleep(700);
              const r = await bannerHits(a);
              const on = (n) => r.banners.some((x) => x.startsWith(n));
              return on('mmo-invite') && on('mmo-walk') ? r : null;
            },
            { timeoutMs: 30_000, everyMs: 100 },
          );
          for (const want of ['mmo-walk', 'mmo-invite'])
            c.assert(
              b.banners.some((n) => n.startsWith(want)),
              `${at}: no ${want} (${b.banners.join(', ')})`,
            );
          c.assert(b.hits.length === 0, `${at}: ${b.hits.join(', ')}`);
          c.assert(b.tall.length === 0, `${at}: banners on more than one line: ${b.tall.join(', ')}`);
          c.assert(b.cut.length === 0, `${at}: banners cut by the column: ${b.cut.join(', ')}`);
          await shot(a, `banners-${at}`);
          rows.push(`${at}: ${b.banners.join(' ')}`);
        }
        await stores(a, (s) => {
          const o = s.social.overview.value ?? {};
          s.social.overview.value = { ...o, invites: [] };
          return true;
        });
        await a.page.locator('[data-act=walk-cancel]').tap();
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        return rows.join('; ');
      },
    );

    await c.step('Death: the respawn card fits a 667x290 screen and brings the hero back', async ({ shot }) => {
      await c.debug.ops(a.id, [
        { op: 'teleport', x: FIELD.x + 40, z: FIELD.z },
        { op: 'god', on: false },
        { op: 'heal' },
      ]);
      await sleep(1000);
      // Sproutlings wait to be hit; bristlehogs come for the hero.
      await c.debug.op(a.id, 'spawn', { monster: 'bristlehog', level: 30, count: 3 });
      await a.page.locator('.mmo-death').waitFor({ timeout: 60_000 });
      const rows = [];
      for (const screen of [TINY, PHONE]) {
        await a.page.setViewportSize({ width: screen.width, height: screen.height });
        await settled(a);
        const fit = await sheetFit(a);
        assertFit(c, fit, `respawn ${screen.width}x${screen.height}`);
        await shot(a, `respawn-${screen.width}x${screen.height}`);
        rows.push(`${screen.width}x${screen.height} card ${fit.rect.join(',')}`);
      }
      await a.page.locator('.mmo-death-card .btn').tap();
      await a.page.locator('.mmo-death').waitFor({ state: 'detached', timeout: 10_000 });
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      return `${rows.join('; ')}; respawned`;
    });

    let b;
    if (c.part('pc')) await phoneHero();
    await c.step('PC: the desktop HUD and panels are the mouse ones, with no touch settings', async ({ shot }) => {
      b = await c.newPlayer({ name: 'Bo', locale: 'vi' });
      await settled(b, { quiet: 15 });
      c.assert(!(await bodyTouch(b)), 'touch mode on a desktop');
      await shot(b, 'desktop-1280x720');
      for (const name of ['character', 'journal']) {
        await b.openPanel(name);
        await sleep(700);
        await shot(b, `desktop-${name}-1280x720`);
        await b.openPanel(false);
      }
      await b.openPanel('settings');
      await sleep(500);
      const touchRows = await b.page.locator('[data-testid=touch-settings]').count();
      const body = await b.page.evaluate(() => globalThis.document.body.className);
      await b.openPanel(false);
      c.assert(touchRows === 0, 'touch settings on a desktop');
      c.assert(!/hud-compact|no-frame/.test(body), `desktop body ${body}`);
      return 'no body.touch, no stick or Attack button, no touch settings; character and journal as before';
    });

    await c.step('PC: the camera view is Tự do by default, has its own rows and its own key', async ({ shot }) => {
      const p0 = await b.probe();
      c.assert(
        near(p0.pitch, 0.8) && Math.abs(p0.distance - 15.5) < 0.05,
        `desktop default ${p0.pitch} ${p0.distance}`,
      );
      const fresh = await b.page.evaluate(() => [
        globalThis.localStorage.getItem('mmo.camera.v1'),
        globalThis.localStorage.getItem('mmo.touch.v1'),
      ]);
      c.assert(fresh[0] === null && fresh[1] === null, `desktop storage ${JSON.stringify(fresh)}`);
      await b.openPanel('settings');
      await sleep(400);
      const on = await b.page.evaluate(() =>
        [...globalThis.document.querySelectorAll('[data-testid^=camera-][aria-pressed=true]')].map(
          (e) => e.dataset.testid,
        ),
      );
      c.assert(on.join() === 'camera-view-free,camera-lock-off', `desktop rows ${on.join()}`);
      await b.page.locator('[data-testid=camera-view-top]').click();
      await b.page.locator('[data-testid=camera-lock-on]').click();
      await shot(b, 'settings-camera-desktop-1280x720');
      await b.openPanel(false);
      await sleep(1500);
      const top = await b.probe();
      c.assert(
        near(top.pitch, CAMERA_PITCH.top) && near(north(top.yaw), 0),
        `desktop Trên cao ${top.pitch} ${top.yaw}`,
      );
      await shot(b, 'camera-top-locked-1280x720');
      // A right-drag does not turn it while locked.
      await b.page.mouse.move(900, 300);
      await b.page.mouse.down({ button: 'right' });
      await b.page.mouse.move(1100, 300, { steps: 8 });
      await b.page.mouse.up({ button: 'right' });
      await sleep(800);
      const still = await b.probe();
      c.assert(near(north(still.yaw), 0), `a right-drag turned the locked view: ${still.yaw}`);
      await b.openPanel('settings');
      await b.page.locator('[data-testid=camera-view-free]').click();
      await b.page.locator('[data-testid=camera-lock-off]').click();
      await b.openPanel(false);
      await sleep(1500);
      const back = await b.probe();
      c.assert(
        near(back.pitch, 0.8) && Math.abs(back.distance - 15.5) < 0.05,
        `desktop back ${back.pitch} ${back.distance}`,
      );
      const keys = await b.page.evaluate(() => [
        globalThis.localStorage.getItem('mmo.camera.v1'),
        globalThis.localStorage.getItem('mmo.touch.v1'),
      ]);
      c.assert(keys[0] !== null && keys[1] === null, `desktop storage after ${JSON.stringify(keys)}`);
      return (
        `Tự do by default: pitch ${p0.pitch.toFixed(2)}, ${p0.distance.toFixed(1)} m, unlocked, no key stored; ` +
        `Trên cao + Khóa xoay: pitch ${top.pitch.toFixed(2)}, ${top.distance.toFixed(1)} m, yaw 0, a right-drag held; ` +
        `back to Tự do ${back.pitch.toFixed(2)}, ${back.distance.toFixed(1)} m; mmo.camera.v1 = ${keys[0]}, no mmo.touch.v1`
      );
    });

    await c.step('PC: key 1 with no target hits the nearest monster, never the player beside', async ({ shot }) => {
      const at = { x: FIELD.x + 30, z: FIELD.z };
      // Sent again until Bo stands there: a single teleport has been seen not to land, leaving Bo in the town.
      await untilTrue(
        'Bo in the field',
        async () => {
          if (dist(await b.probe(), at) < 3) return true;
          await c.debug.op(b.id, 'teleport', at);
          await sleep(1000);
          return false;
        },
        { timeoutMs: 20_000, everyMs: 250 },
      );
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
      // The order is by distance and the monsters wander, so a cycle whose order changed under it is tried again.
      let seen = [];
      for (let attempt = 1; attempt <= 3; attempt++) {
        seen = [(await b.probe()).target];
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
        if (seen[3] === seen[1]) break;
      }
      c.assert(seen[3] === seen[1], `Shift+Tab went to ${seen[3]}, not back to ${seen[1]} (3 tries)`);
      await shot(b, 'tab');
      return `targets ${seen.join(' → ')}`;
    });

    await c.step(
      'Phone: the player menu is a full sheet at 844x390 and 667x290, every button shown, the HUD under it',
      async ({ shot }) => {
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        await a.openPanel(false);
        const pb = await b.probe();
        await c.debug.op(a.id, 'teleport', { x: Math.round(pb.x) + 2, z: Math.round(pb.z) });
        await sleep(1500);
        await closeTalk(a);
        const bo = await untilTrue('Bo in view', async () =>
          (await a.probe()).mobs.find((m) => m.kind === 'player' && m.name.includes(b.character.name)),
        );
        await a.target(bo.slot);
        await a.page.locator('[data-testid=target-menu]').tap();
        const sheet = a.page.locator('#player-card.mmo-player-sheet');
        await sheet.waitFor({ timeout: 5000 });
        const rows = [];
        for (const screen of [PHONE, TINY]) {
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await settled(a);
          const at = `player menu ${screen.width}x${screen.height}`;
          const fit = await sheetFit(a);
          assertFit(c, fit, at);
          // Every button whole inside the sheet's body, none scrolled away or cut.
          const cut = await sheet.evaluate((el) => {
            const body = el.querySelector('.body').getBoundingClientRect();
            return [...el.querySelectorAll('.body button')]
              .map((b) => [b.dataset.act, b.getBoundingClientRect()])
              .filter(
                ([, r]) => r.top < body.top || r.bottom > body.bottom || r.left < body.left || r.right > body.right,
              )
              .map(([act]) => act);
          });
          c.assert(cut.length === 0, `${at}: buttons cut: ${cut.join(', ')}`);
          const n = await sheet.locator('.body button').count();
          rows.push(`${screen.width}x${screen.height}: ${n} buttons in ${fit.rect.join(',')}`);
          await shot(a, `player-sheet-${screen.width}x${screen.height}`);
        }
        // Its ✕ closes it and keeps the target.
        await sheet.locator('header button').tap();
        await sheet.waitFor({ state: 'detached', timeout: 5000 });
        c.assert((await a.probe()).target === bo.slot, 'closing the player menu dropped the target');
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        return rows.join('; ');
      },
    );

    await c.step(
      "Phone: the target frame's ✕ drops the target (a mouse has no ✕; Esc and a click are as before)",
      async ({ shot }) => {
        await sleep(600);
        const clear = a.page.locator('[data-testid=target-clear]');
        await clear.waitFor({ state: 'visible', timeout: 5000 });
        const hits = await hudOverlaps(a);
        c.assert(hits.length === 0, `the target frame with its ✕ overlaps: ${hits.join('; ')}`);
        await shot(a, 'target-with-clear');
        // A player's frame: ⋯ and ✕ side by side, the same square, inside the frame and clear of the name and the bar.
        for (const screen of [PHONE, SE, SMALL]) {
          const at = `${screen.width}x${screen.height}`;
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await settled(a);
          const bad = await a.page.evaluate(() => {
            const box = (s) => globalThis.document.querySelector(s).getBoundingClientRect();
            const frame = box('#target');
            const menu = box('#target .target-menu');
            const x = box('#target .target-clear');
            const text = [box('#target .who > span:first-child'), box('#target .who > .dim'), box('#target .bar')];
            const out = [];
            if (Math.round(menu.width) !== 44 || Math.round(menu.height) !== 44) out.push('⋯ is not 44 px square');
            if (Math.round(x.width) !== 44 || Math.round(x.height) !== 44) out.push('✕ is not 44 px square');
            if (menu.right > x.left || Math.abs(menu.top - x.top) > 0.5) out.push('⋯ and ✕ not side by side');
            if (text.some((t) => t.right > menu.left)) out.push('the name or the bar runs under ⋯');
            if (menu.left < frame.left || x.right > frame.right || x.top < frame.top || x.bottom > frame.bottom)
              out.push('a button leaves the frame');
            return out;
          });
          c.assert(bad.length === 0, `${at}: ${bad.join('; ')}`);
          const over = (await hudOverlaps(a)).filter((h) => h.includes('target'));
          c.assert(over.length === 0, `${at}: ${over.join('; ')}`);
          await shot(a, `target-player-${at}`);
        }
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        await settled(a);
        await clear.tap();
        await untilTrue('no target', async () => (await a.probe()).target < 0, { timeoutMs: 5000, everyMs: 100 });
        await a.page.locator('#target').waitFor({ state: 'detached', timeout: 5000 });
        await shot(a, 'target-dropped');
        // Bo, on a PC, targets Aria (the other player nearest it, brought beside it again): the frame shows its ⋯
        // and no ✕. Bo stands among the level-60 sproutlings of the key-1 step: Aria (level 3) is made unkillable
        // first, or one of them can kill it and send it back to the town before Bo's frame shows (seen in runs).
        await c.debug.op(a.id, 'god', { on: true });
        const pb = await b.probe();
        const aria = await untilTrue(
          'Aria in view',
          async () => {
            const q = await b.probe();
            const near = q.mobs.filter((m) => m.kind === 'player' && m.slot !== q.ownId && dist(m, q) < 6);
            if (near.length) return near.sort((m, n) => dist(m, q) - dist(n, q))[0];
            // Sent again until Aria stands there: a single teleport has been seen not to land.
            await c.debug.op(a.id, 'teleport', { x: Math.round(pb.x) + 2, z: Math.round(pb.z) });
            await sleep(1000);
            return null;
          },
          { timeoutMs: 20_000, everyMs: 250 },
        );
        await b.target(aria.slot);
        await b.page.locator('[data-testid=target-menu]').waitFor({ state: 'visible', timeout: 5000 });
        c.assert(!(await b.page.locator('[data-testid=target-clear]').isVisible()), 'the PC target frame shows a ✕');
        await c.debug.op(a.id, 'god', { on: false });
        return 'the ✕ shows on the phone only; a tap on it leaves no target and no frame';
      },
    );

    await c.step(
      'Phone: the party frame fits its box at 844x390, 667x290 and 932x430, alone and with three, compact and full HUD',
      async ({ shot }) => {
        const dee = await c.newPlayer({ name: 'Dee', locale: 'vi' });
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        // Aria invites Bo and Dee: a party of one until they accept.
        for (const p of [b, dee]) {
          c.assert(
            await stores(a, (s, n) => s.social.inviteToParty(n), p.character.name),
            `invite ${p.character.name}`,
          );
        }
        await stores(a, (s) => s.social.refresh());
        await a.page.locator('#party.folded').waitFor({ timeout: 10_000 });
        await a.page.locator('[data-testid=party-head]').tap();
        await a.page.locator('#party [data-testid=party-alone]').waitFor({ timeout: 5000 });
        const out = [`alone: ${await partySizes(c, a, shot, 'party-one')}`];
        for (const p of [b, dee]) {
          const invite = await untilTrue(
            `the invite to reach ${p.character.name}`,
            async () => {
              await stores(p, (s) => s.social.refresh());
              return stores(p, (s) => s.social.overview.value?.invites?.find((i) => i.kind === 'party') ?? null);
            },
            { timeoutMs: 30_000, everyMs: 1_500 },
          );
          c.assert(await stores(p, (s, i) => s.social.accept(i), invite), `${p.character.name} could not accept`);
        }
        // Dee beside Aria, so both rows have their HP bar.
        const pa = await a.probe();
        await c.debug.op(dee.id, 'teleport', { x: Math.round(pa.x) - 2, z: Math.round(pa.z) + 1 });
        await untilTrue(
          'a party of three on the phone',
          async () => {
            await stores(a, (s) => s.social.refresh());
            return (await a.page.locator('#party .mmo-member').count()) === 2;
          },
          { timeoutMs: 20_000, everyMs: 1_000 },
        );
        await sleep(1500);
        out.push(`three: ${await partySizes(c, a, shot, 'party-three')}`);
        await compactHud(a, false);
        out.push(`three, full HUD: ${await partySizes(c, a, shot, 'party-three-full')}`);
        await compactHud(a, true);
        await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
        // The header folds it back to the pill; the ⋯ sheet keeps Invite, Leave and the Party & Guild panel.
        await a.page.locator('[data-testid=party-head]').tap();
        await a.page.locator('#party.folded').waitFor({ timeout: 3000 });
        await shot(a, 'party-three-folded-844x390');
        await a.page.locator('[data-testid=party-head]').tap();
        await a.page.locator('[data-testid=party-self]').tap();
        const sheet = a.page.locator('#party-member-sheet');
        await sheet.waitFor({ timeout: 3000 });
        const acts = await sheet.locator('[data-act]').evaluateAll((l) => l.map((e) => e.dataset.act).join(','));
        c.assert(acts === 'panel,invite,leave', `the ⋯ sheet: ${acts}`);
        await shot(a, 'party-self-sheet-844x390');
        await sheet.locator('[data-act=leave]').tap();
        await a.page.locator('#party').waitFor({ state: 'detached', timeout: 10_000 });
        return `${out.join('; ')}; folds on the header, the ⋯ sheet has ${acts}`;
      },
    );

    c.part('pets');
    // Last, with players of its own: its two minutes leave the timing of the steps above as before (the PC target
    // step timed out twice when it ran earlier, with Bo out among the monsters at night).
    await c.step(
      'The tamer pet strip on a phone (client.md §9.5 "Pet strip"): at 844x390, 390x844 and 375x667, alone and under the pill of a party of three, at most 80 px tall, the frame width, clear of the stick, the skills, the chat button and the party frame; the orders still work; at 1280x720 the mouse frame is as before',
      async ({ shot }) => petStep(c, shot),
    );
  },
};

/** A shop the debug kit opened has no keeper, and only the smith's shop has the forge tab (`ShopPanel`): stand it at
 *  the smith's. */
const atSmith = (p) =>
  stores(p, (s) => {
    s.economy.role.value = 0; // `ROLE.smith` (economy.ts)
  });

/** The phone sizes the party frame is checked at (the owner's report, 2026-11-30). */
const PARTY_SIZES = [PHONE, TINY, BIG];

/** The touch party frame, unfolded, at each of `PARTY_SIZES`: nothing past its sides, no scroll bar, one line of hint,
 *  clear of the stick and of the other plates; a shot of each. */
async function partySizes(c, p, shot, label) {
  const out = [];
  for (const v of PARTY_SIZES) {
    await p.page.setViewportSize({ width: v.width, height: v.height });
    await settled(p);
    const at = `${label} ${v.width}x${v.height}`;
    const fit = await partyFit(p);
    c.assert(fit && fit.cls.includes('open'), `${at}: no open party frame`);
    c.assert(!fit.wide, `${at}: the party frame overflows sideways`);
    c.assert(!fit.bar, `${at}: the party frame shows a scroll bar`);
    c.assert(fit.cut.length === 0, `${at}: cut by the frame's sides: ${fit.cut.join(', ')}`);
    c.assert(fit.hintLines <= 1, `${at}: the alone hint takes ${fit.hintLines} lines`);
    c.assert(!fit.overStick && (fit.stickGap === null || fit.stickGap >= 0), `${at}: over the stick (${fit.stickGap})`);
    const hits = (await hudOverlaps(p)).filter((h) => h.includes('party'));
    c.assert(hits.length === 0, `${at}: ${hits.join('; ')}`);
    await shot(p, `${label}-${v.width}x${v.height}`);
    out.push(
      `${v.width}x${v.height} [${fit.rect.join(',')}] head ${fit.head}, rows ${fit.rows.join('/') || '-'}, ${fit.stickGap} px above the stick`,
    );
  }
  return out.join(', ');
}

/** Turns the touch compact HUD on or off through the touch settings. */
async function compactHud(p, on) {
  await p.openPanel('settings');
  await p.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
  await p.page.locator(`[data-testid=touch-compactHud-${on ? 'on' : 'off'}]`).tap();
  await p.openPanel(false);
  await sleep(400);
}

/** Every sheet and dialog card the touch UI opens (one at a time). */
const SHEETS =
  '#panels > .panel, #panels > .overlay, .mmo-panel, .scrim > .panel, .scrim > .overlay, .mmo-quest-sheet, ' +
  '.mmo-dialog .plate, .mmo-death-card';

/**
 * The open sheet: its box inside the screen, no sideways overflow, its body scrolling (or able to), nothing of the HUD
 * visible over it, buttons of 36 px or more and the size of its ✕.
 */
function sheetFit(p) {
  return p.page.evaluate((sel) => {
    const d = globalThis.document;
    const css = (el) => globalThis.getComputedStyle(el);
    const box = (el) => el.getBoundingClientRect();
    const el = d.querySelector(sel);
    if (!el) return null;
    const r = box(el);
    const body = el.querySelector('.body, .branches, .mmo-quest-list') ?? el;
    const top = body.scrollTop;
    body.scrollTop = top + 40;
    const scrolls =
      body.scrollTop !== top || (body.scrollHeight <= body.clientHeight + 1 && /auto|scroll/.test(css(body).overflowY));
    body.scrollTop = top;
    const seen = (e) =>
      box(e).width > 0 && box(e).height > 0 && css(e).visibility === 'visible' && css(e).display !== 'none';
    const hud = [...d.querySelectorAll('#ui *')].filter(seen).map((e) => e.id || e.className);
    const small = [...el.querySelectorAll('button')]
      .filter(seen)
      .filter((b) => box(b).height < 35.5)
      .map((b) => `${(b.textContent || b.getAttribute('aria-label') || '').trim().slice(0, 16)} ${box(b).height}`);
    const close = [...el.querySelectorAll('header button, [data-act=close]')].pop();
    return {
      rect: [r.left, r.top, r.right, r.bottom].map(Math.round),
      inside: r.left >= 0 && r.top >= 0 && r.right <= globalThis.innerWidth && r.bottom <= globalThis.innerHeight,
      wide: body.scrollWidth > body.clientWidth + 1,
      scrolls,
      hud: hud.slice(0, 4),
      small: small.slice(0, 4),
      close: close ? [Math.round(box(close).width), Math.round(box(close).height)] : null,
    };
  }, SHEETS);
}

function assertFit(c, fit, at) {
  c.assert(fit, `${at}: no sheet open`);
  c.assert(fit.inside, `${at}: the sheet leaves the screen ${fit.rect.join(',')}`);
  c.assert(!fit.wide, `${at}: the sheet overflows sideways`);
  c.assert(fit.scrolls, `${at}: the sheet's content does not scroll`);
  c.assert(fit.hud.length === 0, `${at}: HUD over the sheet: ${fit.hud.join(', ')}`);
  c.assert(fit.small.length === 0, `${at}: buttons under 36 px: ${fit.small.join(', ')}`);
  c.assert(!fit.close || (fit.close[1] >= 36 && fit.close[1] <= 40), `${at}: the ✕ is ${fit.close?.join('x')}`);
}

/**
 * The share of the screen (%) the HUD's plates cover, the stick and the action buttons apart (they are the controls):
 * the union of their boxes on a 2 px grid. Banners are not counted (they come and go).
 */
function hudCover(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const W = globalThis.innerWidth;
    const H = globalThis.innerHeight;
    const sel = '#status, #menu, #tracker, #compass, #chat, #party, #pets, #social-bar, #pk-timer';
    const shown = (el) => {
      for (let e = el; e && e !== d.body; e = e.parentElement) {
        const s = globalThis.getComputedStyle(e);
        if (s.display === 'none' || s.visibility === 'hidden' || Number(s.opacity) < 0.05) return false;
      }
      const r = el.getBoundingClientRect();
      return r.width > 1 && r.height > 1;
    };
    const boxes = [...d.querySelectorAll(sel)].filter(shown).map((el) => el.getBoundingClientRect());
    let n = 0;
    for (let y = 0; y < H; y += 2) {
      for (let x = 0; x < W; x += 2)
        if (boxes.some((r) => x >= r.left && x < r.right && y >= r.top && y < r.bottom)) n++;
    }
    return +((400 * n) / (W * H)).toFixed(1);
  });
}

/**
 * The banners in the top-centre slot (`.hud-center`): what they overlap among the controls (skills, Attack, potions,
 * the stick's base), the tracker, the menu row, the player frame, the minimap and the chat, and which run past one line
 * (the guide, a tutorial note, and an invite with its answers excepted).
 */
/** Closes an open talk (a full-screen sheet in touch mode) with its ✕. */
async function closeTalk(p) {
  if ((await talk(p).count()) === 0) return;
  await p.page.locator('[data-testid=panel-dialogue] header button').last().tap();
  await talk(p).waitFor({ state: 'detached', timeout: 5000 });
}

function bannerHits(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const box = (el) => el.getBoundingClientRect();
    const shown = (el) => {
      const r = box(el);
      const s = globalThis.getComputedStyle(el);
      return r.width > 0 && r.height > 0 && s.display !== 'none' && s.visibility !== 'hidden';
    };
    const hit = (a, b) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
    const name = (el) => {
      const r = box(el);
      const n = el.id || el.className.split(' ').find((c) => c.startsWith('mmo-')) || el.className.split(' ')[0];
      return `${n}[${[r.left, r.top, r.right, r.bottom].map(Math.round)}]`;
    };
    const banners = [...d.querySelectorAll('.hud-center > *')].filter(shown);
    const fixed = [
      ...d.querySelectorAll(
        '#hotbar .slot, #stick .base, [data-testid=touch-attack], #tracker, #menu, #status, #compass, #chat',
      ),
    ].filter(shown);
    const hits = [];
    for (const b of banners)
      for (const f of fixed) if (!b.contains(f) && hit(box(b), box(f))) hits.push(`${name(b)}×${name(f)}`);
    // One line each: the guide, an invite (a line and its answers) and the target's frame are the exceptions.
    const tall = banners
      .filter((b) => !['guide', 'target'].includes(b.id) && !b.classList.contains('mmo-invite') && box(b).height > 48)
      .map(name);
    // The column cuts what would reach the action buttons: none of it may be cut.
    const col = d.querySelector('.hud-center');
    const cut = col ? banners.filter((b) => box(b).bottom > box(col).bottom + 0.5).map(name) : [];
    return { banners: banners.map(name), hits, tall, cut };
  });
}

/** The upright phones (client.md §9.5 "Upright"): an iPhone 14, an iPhone SE and an iPhone 15 Pro Max. */
const UPRIGHT_SIZES = [PORTRAIT, { width: 375, height: 667, touch: true }, { width: 430, height: 932, touch: true }];

/**
 * The upright HUD's layout on `p`: `hudOverlaps` (a plate over a control, two plates over each other, off the screen),
 * the round buttons over each other (by their circles), a banner or the prompt below the top of the controls (the
 * arc, the stick's base and the chat button), the canvas's height against the screen's, and what shows.
 */
async function uprightLayout(p) {
  const hits = await hudOverlaps(p);
  const more = await p.page.evaluate(() => {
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
    const out = [];
    const slots = [...d.querySelectorAll('#hotbar .slot')].filter(shown);
    for (let i = 0; i < slots.length; i++) {
      for (let j = i + 1; j < slots.length; j++) {
        const [a, b] = [box(slots[i]), box(slots[j])];
        const gap =
          Math.hypot(a.left + a.width / 2 - b.left - b.width / 2, a.top + a.height / 2 - b.top - b.height / 2) -
          a.width / 2 -
          b.width / 2;
        if (gap < 0) out.push(`${name(slots[i])}○${name(slots[j])}`);
      }
    }
    const controls = [...d.querySelectorAll('#hotbar .slot, #stick .base, #chat.folded .chat-toggle')].filter(shown);
    const top = Math.min(...controls.map((el) => box(el).top));
    const banners = [...d.querySelectorAll('.hud-center > *, #prompt')].filter(shown);
    for (const el of banners) if (box(el).bottom > top + 0.5) out.push(`under the controls: ${name(el)}`);
    const chat = d.querySelector('#chat.folded .chat-toggle');
    const base = d.querySelector('#stick .base');
    return {
      out,
      upright: d.body.classList.contains('upright'),
      canvas: Math.round(box(d.querySelector('canvas#view')).height),
      H: globalThis.innerHeight,
      guide: !!d.querySelector('#guide') && shown(d.querySelector('#guide')),
      prompt: !!d.querySelector('#prompt') && shown(d.querySelector('#prompt')),
      chatOverStick: !!chat && !!base && box(chat).bottom <= box(base).top,
      banners: banners.map((el) => el.id || el.className.split(' ')[0]),
    };
  });
  return { ...more, out: [...hits, ...more.out] };
}

/**
 * The upright step: a Threads page on an iPhone held sideways plays as ever, held upright gets the in-app card, and
 * Chơi dọc lays the upright HUD out. At each upright size: the first-steps card, the talk prompt by Bram, the bag,
 * map and chat sheets and the dialogue; then sideways again at 844x390, the landscape HUD.
 */
async function uprightStep(c, shot) {
  const rows = [];
  const u = await c.newPlayer({
    name: 'Uma',
    locale: 'vi',
    screen: PHONE,
    init: [IOS, ua(THREADS_IOS)],
    query: '&touch=1',
  });
  const at = (s) => `${s.width}x${s.height}`;
  const check = async (label, want = {}) => {
    const l = await uprightLayout(u);
    c.assert(l.upright, `${label}: no body.upright`);
    c.assert(l.out.length === 0, `${label}: ${l.out.join(', ')}`);
    c.assert(l.canvas >= l.H - 1, `${label}: the view is ${l.canvas} of ${l.H} px tall`);
    c.assert(l.chatOverStick, `${label}: the chat button is not over the stick`);
    if (want.guide) c.assert(l.guide, `${label}: no first-steps card`);
    if (want.prompt) c.assert(l.prompt, `${label}: no talk prompt`);
    return l;
  };
  const sheet = async (label) => {
    await sleep(700);
    const fit = await sheetFit(u);
    assertFit(c, fit, label);
    c.assert(fit.rect[3] >= (await u.page.evaluate(() => globalThis.innerHeight)) - 1, `${label}: not at the bottom`);
    return fit;
  };

  await sleep(1500);
  await shot(u, 'upright-0-landscape-before-844x390');
  const hint = u.page.locator('[data-testid=rotate-hint]');
  await u.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await u.page.locator('[data-testid=rotate-in-app]').waitFor({ state: 'visible', timeout: 5000 });
  await u.page.locator('[data-testid=rotate-play-upright]').tap();
  await hint.waitFor({ state: 'detached', timeout: 5000 });
  rows.push('the in-app card, Chơi dọc: upright');

  for (const s of UPRIGHT_SIZES) {
    await u.page.setViewportSize({ width: s.width, height: s.height });
    await settled(u);
    const guide = await u.page.locator('[data-testid=tutorial]').count();
    const l = await check(`${at(s)} field`, { guide: guide > 0 });
    await shot(u, `upright-${at(s)}-1-field-tutorial`);
    // The bag, the map and the chat as bottom sheets.
    await u.page.locator('#menu button[data-menu="inventory"]').tap();
    await sheet(`${at(s)} bag`);
    await shot(u, `upright-${at(s)}-2-sheet-bag`);
    await u.openPanel(false);
    await openMap(u);
    const m = await mapLayout(u);
    c.assert(m.panelIn, `${at(s)}: the map leaves the screen ${JSON.stringify(m.panel)}`);
    c.assert(!m.hitHint && !m.hitSide, `${at(s)}: the map covers ${m.hitHint ? 'the hint' : 'the list'}`);
    await shot(u, `upright-${at(s)}-3-sheet-map`);
    await u.page.locator('.map-panel header .btn:not(.map-share)').tap();
    await u.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
    await u.page.locator('[data-testid=chat-toggle]').tap();
    await u.page.locator('#chat.open').waitFor({ timeout: 5000 });
    await sleep(500);
    const chat = await u.page.evaluate(() => {
      const r = globalThis.document.querySelector('#chat.open').getBoundingClientRect();
      return { top: r.top, bottom: r.bottom, left: r.left, right: r.right };
    });
    c.assert(
      chat.top > 0 && chat.left >= 0 && chat.right <= s.width && Math.abs(chat.bottom - s.height) <= 1,
      `${at(s)}: the chat sheet ${JSON.stringify(chat)}`,
    );
    await shot(u, `upright-${at(s)}-4-sheet-chat`);
    await u.page.locator('#chat.open [data-testid=chat-toggle]').tap();
    await u.page.locator('#chat.folded').waitFor({ timeout: 5000 });
    rows.push(`${at(s)}: no overlap (${l.banners.join(', ') || 'no banners'}), bag, map and chat sheets fit`);
  }

  // The map pin upright (the owner's iPhone: no choice showed), with jittered finger taps.
  rows.push(...(await pinPhoneStep(c, u, shot, UPRIGHT_SIZES.slice(0, 2))));

  // By Bram: "Nói chuyện với Bram" over the controls, then the talk as a sheet.
  const bram = (await u.probe()).npcs.find((n) => n.key === 'bram') ?? { x: -4, z: -6 };
  await u.walkTo(bram.x + 1.6, bram.z + 1.2, { within: 1.2 });
  for (const s of UPRIGHT_SIZES) {
    await u.page.setViewportSize({ width: s.width, height: s.height });
    await settled(u);
    await check(`${at(s)} by Bram`, { prompt: true });
    await shot(u, `upright-${at(s)}-5-talk-prompt`);
    await u.page.locator('#prompt .mmo-prompt-use').tap();
    await untilTrue('the talk', async () => (await talk(u).count()) > 0, { timeoutMs: 10_000, everyMs: 250 });
    await sheet(`${at(s)} dialogue`);
    await shot(u, `upright-${at(s)}-6-dialogue`);
    await u.page.locator('[data-testid=panel-dialogue] [data-act=close]').tap();
    await untilTrue('the talk closed', async () => (await talk(u).count()) === 0, { timeoutMs: 5000 });
  }
  rows.push('by Bram: the prompt over the controls and the dialogue sheet at the three sizes');

  // Sideways again: the landscape HUD (no upright rule applies), as the HUD step checks it.
  await u.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await settled(u);
  const side = await hudOverlaps(u);
  c.assert(side.length === 0, `844x390 after upright: ${side.join(', ')}`);
  const flat = await u.page.evaluate(() => {
    const r = globalThis.document.querySelector('#status').getBoundingClientRect();
    return { top: Math.round(r.top), left: Math.round(r.left), w: Math.round(r.width) };
  });
  await shot(u, 'upright-7-landscape-after-844x390');
  rows.push(`844x390 again: landscape HUD, no overlap, strip at ${JSON.stringify(flat)}`);
  rows.push(...(await pinPhoneStep(c, u, shot, [PHONE])));
  await u.close();
  return rows.join('; ');
}

/** The upright sheets' sizes (client.md §9.5 "Sheets"): the two phones the owner plays on. */
const SHEET_SIZES = [PORTRAIT, { width: 375, height: 667, touch: true }];

/**
 * The open sheet's header and the skill tree's parts: the header's rows (its title, buttons and the points badge), a
 * cut title, buttons whose text wraps, and where the tree and the chosen node's card sit.
 */
function sheetParts(p) {
  return p.page.evaluate((sel) => {
    const d = globalThis.document;
    const box = (el) => el.getBoundingClientRect();
    const css = (el) => globalThis.getComputedStyle(el);
    const seen = (e) => box(e).width > 0 && box(e).height > 0 && css(e).display !== 'none';
    const el = d.querySelector(sel);
    if (!el) return null;
    const head = el.querySelector(':scope > header');
    const h2 = head?.querySelector('h2');
    const parts = head ? [...head.querySelectorAll('h2, button, [data-testid=skill-points]')].filter(seen) : [];
    // Rows: parts whose vertical middles are apart by more than half the tallest part.
    const mids = parts.map((e) => box(e).top + box(e).height / 2).sort((a, b) => a - b);
    const tall = Math.max(0, ...parts.map((e) => box(e).height));
    const rows = mids.filter((m, i) => i === 0 || m - mids[i - 1] > tall / 2).length;
    const lines = (e) => {
      const r = d.createRange();
      r.selectNodeContents(e);
      return new Set([...r.getClientRects()].filter((x) => x.width > 0).map((x) => Math.round(x.top))).size;
    };
    const tree = el.querySelector('.tree-layout .branches');
    const card = el.querySelector('.tree-layout .detail');
    const wrapped = [
      ...el.querySelectorAll(
        ':scope > header .tab, :scope > header [data-testid=skill-points], .node-detail .pair .btn, .bar-slots .slotpick span',
      ),
    ]
      .filter(seen)
      .filter((e) => lines(e) > 1 || e.scrollWidth > e.clientWidth + 1)
      .map((e) => e.textContent.trim().slice(0, 20));
    const r = (e) => (e ? [box(e).left, box(e).top, box(e).right, box(e).bottom].map(Math.round) : null);
    return {
      head: head ? Math.round(box(head).height) : 0,
      rows,
      cut: h2 ? h2.scrollWidth > h2.clientWidth + 1 || lines(h2) > 1 : false,
      wrapped,
      tree: r(tree),
      card: r(card),
      slots: el.querySelectorAll('.bar-slots .slotpick').length,
      icons: el.querySelectorAll('.bar-slots .slotpick .ico').length,
    };
  }, SHEETS);
}

/**
 * Every sheet held upright (client.md §9.5 "Sheets"): at 390x844 and 375x667 each fits the width with its header on
 * one row; the skill tree's header is two compact rows with the title whole, the tree on top and the chosen node's card
 * under it, its buttons and bar slots on one line. Held sideways the skill tree keeps its card beside the tree.
 */
async function uprightSheetsStep(c, shot) {
  const rows = [];
  const u = await c.newPlayer({
    name: 'Vy',
    locale: 'vi',
    preset: 'ch1-done',
    screen: PHONE,
    init: [IOS, ua(THREADS_IOS)],
    query: '&touch=1',
  });
  await c.debug.op(u.id, 'giveItem', { base: 'axe', ilvl: 5, rarity: 2 });
  await u.waitFor('s.economy && s.economy.bag >= 1', 10_000);
  const at = (s) => `${s.width}x${s.height}`;
  const open = async (name, tab) => {
    await u.openPanel(false);
    await sleep(150);
    await u.openPanel(name);
    await sleep(400);
    if (tab === 'craft') await atSmith(u);
    if (tab) await u.page.locator(`[data-tab=${tab}]`).first().tap();
    if (name === 'bag') await stores(u, (s) => (s.economy.picked.value = s.economy.bag.value.findIndex(Boolean)));
    if (name === 'skills') {
      // A learned skill (the card then has its bar slots); a tap on the chosen node would spend a point.
      const big = u.page.locator('.skilltree .node.big.has').first();
      if (!(await big.evaluate((e) => e.classList.contains('sel')))) await big.tap();
    }
    await sleep(500);
  };
  const social = async (panel) => {
    await u.openPanel(false);
    await stores(u, (s, p) => (s.social.panel.value = p), panel);
    await sleep(600);
  };

  // Held sideways first: the skill tree's card stays beside the tree.
  await sleep(1500);
  await open('skills');
  const side = await sheetParts(u);
  c.assert(side.card && side.card[0] >= side.tree[2] - 1, `844x390 skills: the card is not beside the tree`);
  await shot(u, 'upright-sheets-0-landscape-skills-844x390');
  await u.openPanel(false);
  rows.push(`844x390 skills: card beside the tree (${side.card.join(',')})`);

  await u.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await u.page.locator('[data-testid=rotate-in-app]').waitFor({ state: 'visible', timeout: 5000 });
  await u.page.locator('[data-testid=rotate-play-upright]').tap();
  await u.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'detached', timeout: 5000 });

  const sheets = [
    ...PANELS.map((name) => [name, () => open(name)]),
    ['craft', () => open('shop', 'craft')],
    ['mail', () => open('market', 'mail')],
    ['friends', () => social('friends')],
    ['online', () => social('online')],
  ];
  for (const s of SHEET_SIZES) {
    await u.page.setViewportSize({ width: s.width, height: s.height });
    await settled(u);
    const seen = [];
    for (const [name, show] of sheets) {
      await show();
      const label = `${at(s)} ${name}`;
      const fit = await sheetFit(u);
      assertFit(c, fit, label);
      const parts = await sheetParts(u);
      c.assert(!parts.cut, `${label}: the title is cut`);
      if (name === 'skills') {
        c.assert(parts.rows === 2, `${label}: the header has ${parts.rows} rows`);
        c.assert(parts.wrapped.length === 0, `${label}: wrapped: ${parts.wrapped.join(', ')}`);
        c.assert(parts.card && parts.card[1] >= parts.tree[3] - 1, `${label}: the card is not under the tree`);
        c.assert(parts.card[2] - parts.card[0] >= s.width - 2, `${label}: the card is ${parts.card} wide`);
        c.assert(parts.slots === 4 && parts.icons >= 1, `${label}: ${parts.slots} bar slots, ${parts.icons} icons`);
        await shot(u, `upright-sheets-skills-${at(s)}`);
        rows.push(
          `${label}: header ${parts.head} px in 2 rows, tree ${parts.tree.join(',')}, card ${parts.card.join(',')}`,
        );
      } else {
        c.assert(parts.rows <= 1, `${label}: the header has ${parts.rows} rows`);
        if (s === PORTRAIT) await shot(u, `upright-sheets-${name}-${at(s)}`);
        seen.push(name);
      }
    }
    await u.openPanel(false);
    await stores(u, (st) => (st.social.panel.value = ''));
    rows.push(`${at(s)}: ${seen.join(', ')} fit with a one-row header`);
  }
  await u.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await u.close();
  return rows.join('; ');
}

/**
 * The bag's compare sheet (client.md §9.5 "Sheets"): at every size a tap on a bag item brings its sheet up over the
 * bottom of the bag's body with no scroll, its buttons whole and clear of each other and of the cards; sideways the doll
 * is left of the bag and the sheet under half the screen. An empty worn slot names itself; ✕ and Equip close it.
 */
async function bagSheetStep(c, shot) {
  const rows = [];
  const u = await c.newPlayer({
    name: 'Tuyet',
    locale: 'vi',
    preset: 'ch1-done',
    screen: PHONE,
    init: [IOS, ua(THREADS_IOS)],
    query: '&touch=1',
  });
  // Two Legendary axes: the longest cards the sheet has to hold beside the worn weapon.
  for (let i = 0; i < 2; i++) await c.debug.op(u.id, 'giveItem', { base: 'axe', ilvl: 12, rarity: 4 });
  await u.waitFor('s.economy && s.economy.bag >= 2', 10_000);
  const sheet = u.page.locator('[data-testid=bag-sheet]');
  const item = u.page.locator('.mmo-doll-bag .mmo-grid button.mmo-cell').first();
  const read = () =>
    u.page.evaluate(() => {
      const d = globalThis.document;
      const box = (e) => {
        const r = e.getBoundingClientRect();
        return [r.left, r.top, r.right, r.bottom].map(Math.round);
      };
      const el = d.querySelector('.mmo-sheet');
      if (!el) return null;
      const s = box(el);
      const buttons = [...el.querySelectorAll('.mmo-actions button')].map((b) => ({ name: b.textContent, at: box(b) }));
      const cards = el.querySelector('.mmo-compare');
      const meet = (a, b) => a[0] < b[2] - 1 && b[0] < a[2] - 1 && a[1] < b[3] - 1 && b[1] < a[3] - 1;
      const bad = [];
      buttons.forEach((b, i) => {
        if (b.at[0] < s[0] || b.at[2] > s[2] || b.at[1] < s[1] || b.at[3] > s[3]) bad.push(`${b.name} is cut ${b.at}`);
        if (cards && meet(b.at, box(cards))) bad.push(`${b.name} is over the cards`);
        for (const o of buttons.slice(i + 1)) if (meet(b.at, o.at)) bad.push(`${b.name} meets ${o.name}`);
      });
      // The changes are what the tap is for: the first two lines show without a scroll.
      const change = el.querySelectorAll('.mmo-diff .up, .mmo-diff .down')[1];
      if (change && box(change)[3] > s[3]) bad.push(`the second change is under the sheet's edge ${box(change)}`);
      const tall = buttons.filter((b) => b.at[3] - b.at[1] > 42).map((b) => b.name);
      if (tall.length > 0) bad.push(`wrapped: ${tall.join(', ')}`);
      const doll = box(d.querySelector('[data-testid=paper-doll]'));
      const grid = box(d.querySelector('.mmo-doll-bag .mmo-grid'));
      const text = el.textContent.trim();
      return { s, bad, doll, grid, text, wide: el.scrollWidth > el.clientWidth + 1, h: globalThis.innerHeight };
    });
  const check = async (screen, upright) => {
    const at = `${screen.width}x${screen.height}`;
    await u.openPanel(false);
    await u.page.setViewportSize({ width: screen.width, height: screen.height });
    await sleep(1200);
    await u.openPanel('bag');
    await sleep(500);
    await item.tap();
    await sheet.waitFor({ timeout: 5000 });
    await sleep(300);
    const r = await read();
    await shot(u, `bag-sheet-${at}`);
    c.assert(r.s[1] >= 0 && r.s[3] <= r.h && r.s[3] - r.s[1] >= 90, `${at}: the sheet is at ${r.s}`);
    c.assert(r.bad.length === 0, `${at}: ${r.bad.join('; ')}`);
    c.assert(!r.wide, `${at}: the sheet overflows sideways`);
    if (!upright) {
      c.assert(r.doll[2] <= r.grid[0], `${at}: the doll ${r.doll} is not left of the bag ${r.grid}`);
      c.assert(r.s[3] - r.s[1] <= r.h / 2, `${at}: the sheet is ${r.s[3] - r.s[1]} of ${r.h} px`);
    }
    assertFit(c, await sheetFit(u), `bag with an item picked ${at}`);
    await sheet.locator('.mmo-sheet-x').tap();
    await sheet.waitFor({ state: 'detached', timeout: 5000 });
    // An empty worn slot has no hover title on touch: the sheet says which one it is.
    const ghost = u.page.locator('[data-testid=paper-doll] .mmo-ghost').first();
    const name = await ghost.getAttribute('aria-label');
    await ghost.tap();
    await sleep(300);
    const empty = await read();
    c.assert(empty?.text.startsWith(`${name}:`), `${at}: the empty ${name} slot says "${empty?.text}"`);
    await ghost.tap();
    rows.push(`${at}: sheet ${r.s.join(',')}`);
  };
  for (const screen of [PHONE, TINY]) await check(screen, false);
  await u.openPanel(false);
  await u.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await u.page.locator('[data-testid=rotate-play-upright]').tap();
  await u.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'detached', timeout: 5000 });
  for (const screen of [PORTRAIT, { width: 360, height: 740 }]) await check(screen, true);
  // Equip from the sheet wears it.
  await item.tap();
  const before = await stores(u, (s) => s.economy.worn.value.map((w) => w?.uid ?? w?.base ?? null).join());
  await sheet.locator('[data-act=equip]').tap();
  await untilTrue(
    'the axe worn',
    async () => (await stores(u, (s) => s.economy.worn.value.map((w) => w?.uid ?? w?.base ?? null).join())) !== before,
    { timeoutMs: 5000 },
  );
  await u.close();
  return `${rows.join('; ')}; an empty slot names itself, Equip wears it`;
}

/** The tamer's pet strip on `p`: its box, the order buttons' boxes (cut: past the strip's edges), the order in force,
 *  and what it overlaps among the stick's base, the skills, Attack, the chat button and the party frame. */
function petFit(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const el = d.querySelector('#pets');
    if (!el) return null;
    const r = el.getBoundingClientRect();
    const shown = (e) => {
      const b = e.getBoundingClientRect();
      return b.width > 0 && b.height > 0 && globalThis.getComputedStyle(e).display !== 'none';
    };
    const meet = (b) => r.left < b.right && b.left < r.right && r.top < b.bottom && b.top < r.bottom;
    const name = (e) => e.id || e.dataset.testid || e.className.split(' ')[0];
    const over = [
      ...d.querySelectorAll('#stick .base, #hotbar .slot, [data-testid=touch-attack], #chat .chat-toggle, #party'),
    ]
      .filter((e) => shown(e) && meet(e.getBoundingClientRect()))
      .map(name);
    const orders = [...el.querySelectorAll('[data-order]')].map((b) => {
      const q = b.getBoundingClientRect();
      return {
        order: b.dataset.order,
        on: b.classList.contains('on'),
        w: Math.round(q.width),
        h: Math.round(q.height),
        cut: q.left < r.left - 0.5 || q.right > r.right + 0.5 || q.top < r.top - 0.5 || q.bottom > r.bottom + 0.5,
        label: b.textContent.trim(),
        title: b.title,
      };
    });
    const party = d.querySelector('#party');
    const pr = party && shown(party) ? party.getBoundingClientRect() : null;
    return {
      shown: shown(el),
      rect: [r.left, r.top, r.right, r.bottom].map(Math.round),
      h: Math.round(r.height),
      w: Math.round(r.width),
      names: [...el.querySelectorAll('.mmo-pet:not(.empty) .who > :first-child')].map((e) => e.textContent),
      orders,
      over,
      underParty: pr ? Math.round(r.top - pr.bottom) : null,
    };
  });
}

/**
 * The pet strip (client.md §9.5 "Pet strip"): a tamer on a phone with its companion out (the starting summon cast if
 * none is), checked at 844x390 and upright at 390x844 and 375x667 (Chơi dọc from Threads on an iPhone), the orders
 * tapped, then in a party of three (the pill folded over the strip), and a tamer at 1280x720 with the mouse frame.
 */
export async function petStep(c, shot) {
  const rows = [];
  const t = await c.newPlayer({
    name: 'Tali',
    cls: 'tamer',
    locale: 'vi',
    screen: PHONE,
    init: [IOS, ua(THREADS_IOS)],
    query: '&touch=1',
  });
  const out = async () =>
    t.page.evaluate(() => !!globalThis.document.querySelector('#pets .mmo-pet:not(.empty):not(.away)'));
  await t.page.locator('#pets').waitFor({ timeout: 20_000 });
  // The tamer's first summon, if no companion walks with it yet: each skill slot in turn until one comes.
  for (let i = 1; i <= 5 && !(await out()); i++) {
    await t.cast(i);
    await sleep(1500);
  }
  await untilTrue('a companion out', out, { timeoutMs: 15_000 });
  await sleep(800);
  const at = (s) => `${s.width}x${s.height}`;
  const check = async (label, party) => {
    const f = await petFit(t);
    c.assert(f && f.shown, `${label}: no pet strip`);
    c.assert(f.h <= 80, `${label}: the pet strip is ${f.h} px tall`);
    c.assert(f.orders.length === 4 && f.orders.every((o) => !o.cut), `${label}: orders ${JSON.stringify(f.orders)}`);
    c.assert(
      f.orders.every((o) => o.label && o.title),
      `${label}: an order without its word or hint`,
    );
    c.assert(f.over.length === 0, `${label}: the pet strip lies over ${f.over.join(', ')}`);
    if (party)
      c.assert(f.underParty !== null && f.underParty >= 0, `${label}: not under the party pill (${f.underParty})`);
    const hits = (await hudOverlaps(t)).filter((h) => h.includes('pets'));
    c.assert(hits.length === 0, `${label}: ${hits.join('; ')}`);
    return `${label} ${f.w}x${f.h} at [${f.rect.join(',')}]`;
  };
  // Upright, the chat plate hangs under the left column (client.md §9.5 "Chat preview"): at least 240 px wide, below
  // the pet strip and the party frame, clear of them, the controls and the banners.
  const plate = async (label) => {
    const f = await chatPreviewBox(t);
    c.assert(f, `${label}: no chat preview`);
    const w = f.box[2] - f.box[0];
    c.assert(w >= 240, `${label}: the chat plate is ${w} px wide [${f.box.join(',')}]`);
    c.assert(f.over.length === 0, `${label}: the chat plate [${f.box.join(',')}] covers ${f.over.join(', ')}`);
    const col = await t.page.evaluate(() =>
      Math.round(
        Math.max(
          0,
          ...[...globalThis.document.querySelectorAll('#pets, #party')]
            .map((e) => e.getBoundingClientRect())
            .filter((r) => r.width > 0)
            .map((r) => r.bottom),
        ),
      ),
    );
    c.assert(f.box[1] >= col, `${label}: the chat plate starts at ${f.box[1]}, above the left column's end ${col}`);
    const hud = (await hudOverlaps(t)).filter((h) => h.includes('chat-preview'));
    c.assert(hud.length === 0, `${label}: ${hud.join('; ')}`);
    return `plate ${w}x${f.box[3] - f.box[1]} at [${f.box.join(',')}] under ${col}`;
  };
  // A long line of its own on the plate, so a cut line would show in the shots.
  await stores(t, async (s) => {
    s.social.openTab('world');
    s.social.draft.value = 'Có ai đi Đầm Sương với mình không? Chó của mình cắn đau lắm';
    await s.social.say();
    s.social.openTab('all');
  });
  // An order by a tap: the one tapped is in force (filled), the others not. Gọi về (heel) runs back, then guards.
  const order = async (label, which) => {
    const then = which === 'heel' ? ['heel', 'guard'] : [which];
    await t.page.locator(`#pets [data-order=${which}]`).tap();
    await untilTrue(
      `${label}: ${which} in force`,
      async () => {
        const on = (await petFit(t)).orders.filter((o) => o.on).map((o) => o.order);
        return on.length === 1 && then.includes(on[0]);
      },
      { timeoutMs: 5000, everyMs: 100 },
    );
  };

  await t.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await sleep(800);
  rows.push(await check(at(PHONE)));
  await shot(t, `pet-${at(PHONE)}`);
  await order(at(PHONE), 'guard');
  await shot(t, `pet-${at(PHONE)}-guard`);
  await order(at(PHONE), 'attack');
  rows.push(`${(await petFit(t)).names.join(', ')}: Phòng thủ then Tấn công by taps`);

  // The smaller phones held sideways, and the chat preview beside the strip, clear of the strip and the tonics.
  const sideways = async (label, party) => {
    for (const s of [SE, SMALL, TINY]) {
      await t.page.setViewportSize({ width: s.width, height: s.height });
      await sleep(1000);
      rows.push(await check(`${at(s)}${label}`, party));
      const chat = await chatPreviewBox(t);
      const over = chat?.over.filter((o) => !o.startsWith('banner')) ?? [];
      c.assert(chat && over.length === 0, `${at(s)}${label}: the chat preview covers ${over.join(', ')}`);
      await shot(t, `pet-${at(s)}${party ? '-party3' : ''}`);
    }
    await t.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
    await sleep(800);
  };
  await sideways('');

  const upright = [PORTRAIT, { width: 375, height: 667, touch: true }];
  await t.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
  await t.page.locator('[data-testid=rotate-in-app]').waitFor({ state: 'visible', timeout: 5000 });
  await t.page.locator('[data-testid=rotate-play-upright]').tap();
  await t.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'detached', timeout: 5000 });
  for (const s of upright) {
    await t.page.setViewportSize({ width: s.width, height: s.height });
    await sleep(1500);
    rows.push(`${await check(`${at(s)} upright`)}, ${await plate(`${at(s)} upright`)}`);
    await shot(t, `pet-upright-${at(s)}`);
  }
  await order('upright', 'heel');
  await order('upright', 'attack');
  rows.push('upright: Gọi về (then Phòng thủ) and Tấn công by taps');

  // A party of three: Tali invites a tamer on a PC (the mouse frame at 1280x720) and a warden.
  const pc = await c.newPlayer({ name: 'Taro', cls: 'tamer', locale: 'vi' });
  const pcPets = async () =>
    pc.page.evaluate(() => !!globalThis.document.querySelector('#pets .mmo-pet:not(.empty):not(.away)'));
  await pc.page.locator('#pets').waitFor({ timeout: 20_000 });
  for (let i = 1; i <= 5 && !(await pcPets()); i++) {
    await pc.cast(i);
    await sleep(1500);
  }
  await untilTrue('a companion out on the PC', pcPets, { timeoutMs: 15_000 });
  await sleep(800);
  const desk = await pc.page.evaluate(() => {
    const d = globalThis.document;
    const r = d.querySelector('#pets').getBoundingClientRect();
    const icons = [...d.querySelectorAll('#pets .ico')].filter((e) => e.getBoundingClientRect().width > 0).length;
    const words = [...d.querySelectorAll('#pets [data-order]')].map((b) => b.textContent.trim());
    return { w: Math.round(r.width), h: Math.round(r.height), icons, words, touch: d.body.classList.contains('touch') };
  });
  c.assert(!desk.touch && desk.icons === 0 && desk.words.every(Boolean), `1280x720: ${JSON.stringify(desk)}`);
  await shot(pc, 'pet-desktop-1280x720');
  rows.push(`1280x720 mouse frame ${desk.w}x${desk.h}, words ${desk.words.join(' / ')}, no icons`);

  const dee = await c.newPlayer({ name: 'Tdee', locale: 'vi' });
  for (const p of [pc, dee]) {
    c.assert(await stores(t, (s, n) => s.social.inviteToParty(n), p.character.name), `invite ${p.character.name}`);
  }
  for (const p of [pc, dee]) {
    const invite = await untilTrue(
      `the invite to reach ${p.character.name}`,
      async () => {
        await stores(p, (s) => s.social.refresh());
        return stores(p, (s) => s.social.overview.value?.invites?.find((i) => i.kind === 'party') ?? null);
      },
      { timeoutMs: 30_000, everyMs: 1_500 },
    );
    c.assert(await stores(p, (s, i) => s.social.accept(i), invite), `${p.character.name} could not accept`);
  }
  await untilTrue(
    'a party of three on the phone',
    async () => {
      await stores(t, (s) => s.social.refresh());
      return t.page.evaluate(() => {
        const d = globalThis.document;
        return d.querySelector('#party.folded')?.dataset.size === '3';
      });
    },
    { timeoutMs: 20_000, everyMs: 1_000 },
  );
  await sleep(1200);
  for (const s of upright) {
    await t.page.setViewportSize({ width: s.width, height: s.height });
    await sleep(1500);
    rows.push(
      `${await check(`${at(s)} upright, party of three`, true)}, ${await plate(`${at(s)} upright, party of three`)}`,
    );
    await shot(t, `pet-upright-${at(s)}-party3`);
  }
  // The party frame open upright: the plate under it, the frame's rows above the plate.
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.open').waitFor({ timeout: 3000 });
  for (const s of [...upright].reverse()) {
    await t.page.setViewportSize({ width: s.width, height: s.height });
    await sleep(1200);
    const fit = await partyFit(t);
    c.assert(fit && fit.overStick === false, `${at(s)} upright, party open: ${JSON.stringify(fit)}`);
    rows.push(
      `${at(s)} upright, party of three open [${fit.rect.join(',')}] head ${fit.head} rows ${fit.rows.join('/')}: ${await plate(`${at(s)} upright, party open`)}`,
    );
    await shot(t, `pet-upright-${at(s)}-party3-open`);
  }
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.folded').waitFor({ timeout: 3000 });
  await t.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
  await sleep(1500);
  rows.push(await check(`${at(PHONE)} party of three`, true));
  await shot(t, `pet-${at(PHONE)}-party3`);
  await order(`${at(PHONE)} party of three`, 'guard');
  await order(`${at(PHONE)} party of three`, 'attack');
  await sideways(' party of three', true);
  // Unfolded, the party frame takes the column and the strip steps aside.
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.open').waitFor({ timeout: 3000 });
  await sleep(400);
  c.assert(!(await petFit(t)).shown, 'the pet strip shows under the open party frame');
  await t.page.locator('[data-testid=party-head]').tap();
  await t.page.locator('#party.folded').waitFor({ timeout: 3000 });
  rows.push('party unfolded: the strip steps aside');
  for (const p of [t, pc, dee]) await p.close();
  return rows.join('; ');
}

/** The title cards' sizes (client.md §9.5 "Title cards"): upright phones, then the same phone held sideways. */
const TITLE_SIZES = [
  PORTRAIT,
  { width: 375, height: 667, touch: true },
  { width: 360, height: 740, touch: true },
  PHONE,
  TINY,
];

/**
 * The open title card's layout: the card inside the window, `sel` (the button that must stay reachable) inside the
 * card and the window and on top at its centre, the title on one line, the header's height, and whether the card's
 * scroll block (the hero list, the create choices) scrolls.
 */
function titleLayout(p, sel) {
  return p.page.evaluate((sel) => {
    const d = globalThis.document;
    const W = globalThis.innerWidth;
    const H = globalThis.innerHeight;
    const card = d.querySelector('#title .title-card');
    const btn = card.querySelector(sel);
    const r = card.getBoundingClientRect();
    const b = btn ? btn.getBoundingClientRect() : null;
    const h2 = card.querySelector('.row h2');
    const lh = parseFloat(globalThis.getComputedStyle(h2).lineHeight);
    const scroller = card.querySelector('.create-looks, .hero-list');
    const top = b ? d.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2) : null;
    const rect = (x) => [x.left, x.top, x.right, x.bottom].map(Math.round);
    return {
      W,
      H,
      card: rect(r),
      btn: b ? rect(b) : null,
      cardIn: r.left >= -0.5 && r.top >= -0.5 && r.right <= W + 0.5 && r.bottom <= H + 0.5,
      btnIn:
        !!b &&
        b.top >= Math.max(0, r.top) - 0.5 &&
        b.bottom <= Math.min(H, r.bottom) + 0.5 &&
        b.left >= 0 &&
        b.right <= W,
      onTop: !!top && !!btn && btn.contains(top),
      titleLines: Math.round(h2.getBoundingClientRect().height / lh),
      head: Math.round(card.querySelector('.row').getBoundingClientRect().height),
      scrolls: !!scroller && scroller.scrollHeight > scroller.clientHeight + 1,
      sideways: d.documentElement.scrollWidth > W + 0.5,
    };
  }, sel);
}

/**
 * The title cards on a phone: a Threads page on an iPhone (the owner's in-app browser case) held upright, Chơi dọc,
 * then Chọn nhân vật and Tạo nhân vật at each size, Vào game and the create button inside the window and the card;
 * last a 1280x720 PC page, where the create card's choices block lays out exactly as the card's own rows did.
 */
export async function titleStep(c, shot) {
  const rows = [];
  const email = `e2e-${c.suffix}-tess@example.test`;
  const account = await new Account(c.stack.apiBase, email, 'vi').signIn(c.debug);
  const character = await account.createCharacter({ name: `Tess${c.suffix}`.slice(0, 16) });
  const p = new Player({
    browser: c.browser,
    stack: c.stack,
    account,
    character,
    report: c.report,
    name: 'Tess',
    locale: 'vi',
    screen: PORTRAIT,
    init: [IOS, ua(THREADS_IOS)],
  });
  await p.open();
  c.players.push(p);
  await p.page.goto(c.stack.pageUrl('&touch=1'), { waitUntil: 'domcontentloaded' });
  await p.page.locator('[data-testid=rotate-play-upright]').tap({ timeout: 30_000 });
  await p.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'detached', timeout: 5000 });
  await p.page.locator('.mmo-realm-card:not([disabled])').first().tap({ timeout: 30_000 });
  await p.page.locator('.title-card.heroes .mmo-hero-enter').first().waitFor({ timeout: 15_000 });
  const at = (s) => `${s.width}x${s.height}`;
  const check = (label, l) => {
    c.assert(l.cardIn, `${label}: the card leaves the window ${JSON.stringify(l)}`);
    c.assert(l.btnIn && l.onTop, `${label}: the button is not in view ${JSON.stringify(l)}`);
    c.assert(l.titleLines === 1, `${label}: the title takes ${l.titleLines} lines`);
    c.assert(!l.sideways, `${label}: the page scrolls sideways`);
  };
  const line = (l) => `card ${l.card.join(',')}, button ${l.btn.join(',')}, header ${l.head}px`;

  const select = [];
  for (const s of TITLE_SIZES) {
    await p.page.setViewportSize({ width: s.width, height: s.height });
    await settled(p);
    const l = await titleLayout(p, '.mmo-hero-enter');
    check(`${at(s)} Chọn nhân vật`, l);
    await shot(p, `title-${at(s)}-select`);
    select.push(`${at(s)} ${line(l)}`);
  }
  rows.push(`Chọn nhân vật: ${select.join('; ')}`);

  await p.page.locator('.title-card.heroes .title-actions button').tap();
  await p.page.locator('.title-card.create').waitFor({ timeout: 10_000 });
  const create = [];
  for (const s of TITLE_SIZES) {
    await p.page.setViewportSize({ width: s.width, height: s.height });
    await settled(p);
    const l = await titleLayout(p, 'button[type=submit]');
    check(`${at(s)} Tạo nhân vật`, l);
    const locked = await p.page.evaluate(() => {
      const badge = globalThis.document.querySelector('.class-card.locked .class-level');
      if (!badge) return null;
      const b = badge.getBoundingClientRect();
      const card = badge.closest('.class-card').getBoundingClientRect();
      return b.width > 0 && b.left >= card.left - 0.5 && b.right <= card.right + 0.5 && b.bottom <= card.bottom + 0.5;
    });
    c.assert(locked !== false, `${at(s)}: the locked class's level badge leaves its card`);
    await shot(p, `title-${at(s)}-create`);
    // The choices scroll inside the card: at the end of them the create button is still in view.
    await p.page.evaluate(() => {
      const el = globalThis.document.querySelector('.create-looks');
      el.scrollTop = el.scrollHeight;
    });
    await sleep(300);
    const end = await titleLayout(p, 'button[type=submit]');
    check(`${at(s)} Tạo nhân vật scrolled`, end);
    if (l.scrolls) await shot(p, `title-${at(s)}-create-scrolled`);
    await p.page.evaluate(() => {
      globalThis.document.querySelector('.create-looks').scrollTop = 0;
    });
    create.push(`${at(s)} ${line(l)}${l.scrolls ? ', choices scroll' : ''}`);
  }
  rows.push(`Tạo nhân vật: ${create.join('; ')}`);
  await p.close();
  c.players.splice(c.players.indexOf(p), 1);

  // A PC: the select and create cards as before. The choices block laid out as the card's rows (`display: contents`
  // puts its children back in the card) gives the same boxes as the block itself.
  const pc = new Player({
    browser: c.browser,
    stack: c.stack,
    account,
    character,
    report: c.report,
    name: 'TessPC',
    locale: 'vi',
  });
  await pc.open();
  c.players.push(pc);
  await pc.page.goto(c.stack.pageUrl(), { waitUntil: 'domcontentloaded' });
  await pc.page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: 30_000 });
  await pc.page.locator('.title-card.heroes .mmo-hero-enter').first().waitFor({ timeout: 15_000 });
  await sleep(900);
  await shot(pc, 'title-1280x720-select');
  await pc.page.locator('.title-card.heroes .title-actions button').click();
  await pc.page.locator('.title-card.create').waitFor({ timeout: 10_000 });
  await sleep(900);
  await shot(pc, 'title-1280x720-create');
  const boxes = () =>
    pc.page.evaluate(() =>
      [
        ...globalThis.document.querySelectorAll(
          '.title-card.create, .title-card.create .create-looks > *, .title-card.create form',
        ),
      ]
        .map((el) => {
          const r = el.getBoundingClientRect();
          return [r.left, r.top, r.width, r.height].map(Math.round).join(',');
        })
        .join(' '),
    );
  const ours = await boxes();
  await pc.page.addStyleTag({ content: '.create-looks { display: contents !important; }' });
  await sleep(300);
  const before = await boxes();
  c.assert(ours === before, `1280x720: the create card moved: ${ours} vs ${before}`);
  rows.push('1280x720: the select card as before, the create card the same boxes as without the choices block');
  await pc.close();
  c.players.splice(c.players.indexOf(pc), 1);
  return rows.join('; ');
}
