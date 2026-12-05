// Map overlay, pin placement and touch gesture checks for flows/mobile.mjs.
import { settled, untilTrue } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';

/** Opens the map with the minimap's ring, as a finger does, and waits for the chart to finish painting. */
export async function openMap(p) {
  await p.page.locator('#map-ring').tap();
  await p.page.locator('[data-testid=map-canvas]').waitFor({ timeout: 10_000 });
  await p.page.locator('.map-drawing').waitFor({ state: 'detached', timeout: 30_000 });
  await sleep(400);
}

/** Where world point (x, z) is drawn on the open map, in CSS px from the canvas's top left (debug build `toPx`). */
export const mapPx = (p, x, z) =>
  p.page.locator('[data-testid=map-canvas] canvas.map-top').evaluate((el, a) => el.toPx(a.x, a.z), { x, z });

/**
 * A finger tap at game point (x, y) as a real one lands: down, a wobble of up to 7 px (past a mouse's 5 px click
 * slop), up, through CDP touch events on `page`. `at` turns a game point into the page's (identity unless given).
 */
export async function jitterTap(page, x, y, at = (gx, gy) => ({ x: gx, y: gy })) {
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
export function pinChoiceLayout(p) {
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
 * (a frame's page, if any); `tapOn` taps a control and `open` opens the map again after a tap that hit
 * a quest mark (it walks there and closes the map).
 */
export async function tapPin(c, p, label, page = p.page, at = undefined, tapOn = undefined, open = () => openMap(p)) {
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

export async function checkPinChoice(c, p, label) {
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
export async function walkStarted(p, tapOn = undefined, closes = true) {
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
export async function pinPhoneStep(c, p, shot, sizes) {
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
export function mapLayout(p) {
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
