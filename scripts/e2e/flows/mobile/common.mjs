// Shared viewport sizes, constants and DOM/gesture helpers for flows/mobile.mjs.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { hudOverlaps, partyFit, settled, stores } from '../../lib/page.mjs';
import { ROOT, sleep } from '../../lib/stack.mjs';

export const PHONE = { width: 844, height: 390, touch: true };
/** iPhone Safari in landscape with its toolbars: a short game area the HUD is laid out for. */
export const SHORT = { width: 844, height: 300, touch: true };
/** A small phone (iPhone SE class) in Safari with its toolbars: the smallest game area the sheets must fit. */
export const TINY = { width: 667, height: 290, touch: true };
export const BIG = { width: 932, height: 430, touch: true };
export const TABLET = { width: 1180, height: 820, touch: true };
/** The phone HUD's three sizes of issue #258: with PHONE, an iPhone SE in an app and the smallest landscape phone. */
export const SE = { width: 667, height: 375, touch: true };
export const SMALL = { width: 568, height: 320, touch: true };
export const SIZES = [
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
export const BANNER_SIZES = SIZES.slice(0, 5);
/** At most this share (%) of a 667x290 screen under the compact HUD, the stick and the action buttons apart. */
export const COMPACT_COVER = 13;
/** Every panel the debug kit opens (`__debug.openPanel`); the map has a step of its own. */
export const PANELS = [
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
export const IOS = () =>
  Object.defineProperty(Navigator.prototype, 'standalone', { get: () => false, configurable: true });
/** The same page opened from the home screen. */
export const IOS_APP = () =>
  Object.defineProperty(Navigator.prototype, 'standalone', { get: () => true, configurable: true });
/** The browser inside Zalo, as its user agent says. */
export const ZALO = () =>
  Object.defineProperty(Navigator.prototype, 'userAgent', {
    get: () =>
      'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Zalo iOS',
    configurable: true,
  });
export const PORTRAIT = { width: 390, height: 844, touch: true };
/** The upright phones (client.md §9.5 "Upright"): an iPhone 14, an iPhone SE and an iPhone 15 Pro Max. */
export const UPRIGHT_SIZES = [
  PORTRAIT,
  { width: 375, height: 667, touch: true },
  { width: 430, height: 932, touch: true },
];
export const guide = (p) => p.page.locator('[data-testid=install-guide]');

/**
 * The open guide's layout: inside the viewport, on top (the point at its centre is the guide's), the
 * step lines' print size, and the steps of which platform are drawn with a picture each.
 */
export function guideLayout(p) {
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
export const FIELD = { x: 90, z: 60 };
/** The notice board of m1_05_the_board (`content/areas.json` bram_board). */
export const BOARD = { x: 6, z: 4 };
export const BOARD_QUEST = 'm1_05_the_board';
/** The warden's skill 2 (`content/classes.json` start) and the fury it costs (`content/skills.json`). */
export const SKILL2 = 'cleave';
export const SKILL2_COST = JSON.parse(readFileSync(join(ROOT, 'content/skills.json'), 'utf8')).find(
  (k) => k.id === SKILL2,
).params.cost;

export const talk = (p) => p.page.locator('[data-testid=panel-dialogue]');
export const bodyTouch = (p) => p.page.evaluate(() => globalThis.document.body.classList.contains('touch'));
export const dist = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);

/** What is under a page point: the canvas, or the touch stick's area over it (a tap there is a tap on the ground). */
export const ground = (p, x, y) =>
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
export async function standAway(c, p, spot, r, at, from = 0) {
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
export async function pushStick(p, dy, ms) {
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

/** The camera pitch of each preset (camera-view.ts `PRESETS`). */
export const CAMERA_PITCH = { default: 0.8, top: 1.15, free: 0.8 };
export const near = (a, b) => Math.abs(a - b) < 0.02;
/** An angle brought into (-π, π]: 0 is north up. */
export const north = (y) => Math.atan2(Math.sin(y), Math.cos(y));

/** Fingers down at `start`, moved through `at(1..8)`, then lifted, through CDP touch events. */
export async function touches(p, start, at) {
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

/** One finger dragged `dx`, `dy` px across open ground right of the hero (no stick, no plate), then a settle. */
export async function dragView(p, dx, dy = 0) {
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

export const targetHp = async (p) => (await p.snap()).hud.target?.hp ?? null;

/** A shop the debug kit opened has no keeper, and only the smith's shop has the forge tab (`ShopPanel`): stand it at
 *  the smith's. */
export const atSmith = (p) =>
  stores(p, (s) => {
    s.economy.role.value = 0; // `ROLE.smith` (economy.ts)
  });

/** The phone sizes the party frame is checked at (the owner's report, 2026-11-30). */
export const PARTY_SIZES = [PHONE, TINY, BIG];

/** The touch party frame, unfolded, at each of `PARTY_SIZES`: nothing past its sides, no scroll bar, one line of hint,
 *  clear of the stick and of the other plates; a shot of each. */
export async function partySizes(c, p, shot, label) {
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
export async function compactHud(p, on) {
  await p.openPanel('settings');
  await p.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
  await p.page.locator(`[data-testid=touch-compactHud-${on ? 'on' : 'off'}]`).tap();
  await p.openPanel(false);
  await sleep(400);
}

/** Every sheet and dialog card the touch UI opens (one at a time). */
export const SHEETS =
  '#panels > .panel, #panels > .overlay, .mmo-panel, .scrim > .panel, .scrim > .overlay, .mmo-quest-sheet, ' +
  '.mmo-dialog .plate, .mmo-death-card';

/**
 * The open sheet: its box inside the screen, no sideways overflow, its body scrolling (or able to), nothing of the HUD
 * visible over it, buttons of 36 px or more and the size of its ✕.
 */
export function sheetFit(p) {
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

export function assertFit(c, fit, at) {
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
export function hudCover(p) {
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
export async function closeTalk(p) {
  if ((await talk(p).count()) === 0) return;
  await p.page.locator('[data-testid=panel-dialogue] header button').last().tap();
  await talk(p).waitFor({ state: 'detached', timeout: 5000 });
}

export function bannerHits(p) {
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
