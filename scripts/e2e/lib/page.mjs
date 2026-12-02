// Small helpers flows share: run code against a page's stores, and poll.
import { sleep } from './stack.mjs';

/** `promise`, or `undefined` after `ms` (the timer does not keep the process alive, and stops when the promise is done). */
export function orTimeout(promise, ms) {
  let timer;
  const late = new Promise((resolve) => {
    timer = setTimeout(resolve, ms);
    timer.unref();
  });
  return Promise.race([promise, late]).finally(() => clearTimeout(timer));
}

/** Runs `fn(stores, arg)` in the page; `stores` is `window.__debug.stores()` (economy, social, endgame). */
export const stores = (p, fn, arg) =>
  p.dbg((d, a) => new Function('s', 'arg', `return (${a.src})(s, arg)`)(d.stores(), a.arg), {
    src: fn.toString(),
    arg,
  });

/** Polls `fn` until it returns something truthy. */
export async function untilTrue(what, fn, { timeoutMs = 20_000, everyMs = 500 } = {}) {
  const t0 = Date.now();
  while (Date.now() - t0 < timeoutMs) {
    const v = await fn();
    if (v) return v;
    await sleep(everyMs);
  }
  throw new Error(`timed out after ${timeoutMs} ms waiting for ${what}`);
}

/**
 * Resolves when the page's layout has stopped moving: the window size, the scroll and the boxes of the canvas and of every
 * element with an id or a test id hold still for `quiet` frames in a row (about a tenth of a second), or after `maxMs`.
 * What a fixed `sleep` after a resize, a panel opening or a camera view change stood for: it waits as long as the page
 * moves and no longer. Resolves true when the layout settled, false when `maxMs` ran out (the checks after it say what
 * is wrong, as they did after the sleep).
 */
export function settled(p, { quiet = 6, maxMs = 3000 } = {}) {
  return p.page.evaluate(
    ({ quiet: q, maxMs: max }) =>
      new Promise((resolve) => {
        const w = globalThis;
        const t0 = w.performance.now();
        let last = '';
        let still = 0;
        const frame = () => {
          let key = `${w.innerWidth}x${w.innerHeight}@${w.scrollX},${w.scrollY}`;
          for (const el of w.document.querySelectorAll('canvas, [id], [data-testid]')) {
            const r = el.getBoundingClientRect();
            key += `|${Math.round(r.left)},${Math.round(r.top)},${Math.round(r.width)},${Math.round(r.height)}`;
          }
          still = key === last ? still + 1 : 0;
          last = key;
          if (still >= q) resolve(true);
          else if (w.performance.now() - t0 > max) resolve(false);
          else w.requestAnimationFrame(frame);
        };
        w.requestAnimationFrame(frame);
      }),
    { quiet, maxMs },
  );
}

/** Another player in `p`'s view, by name part (a `player` entity of the probe). */
export const seeOther = (p, name) =>
  untilTrue(
    `${p.name} to see ${name}`,
    async () => (await p.probe()).mobs.find((m) => m.kind === 'player' && m.name.includes(name)) ?? null,
    {
      timeoutMs: 20_000,
    },
  );

/**
 * What overlaps on the touch HUD: a plate over a control (the skills, Attack, potions and the stick's resting base;
 * the stick's area excepted, it lies under the HUD on purpose), two plates over each other, or anything off the screen.
 */
export function hudOverlaps(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    // The place name may give way (hidden, its box kept) under the Talk / Use button: the minimap above it is what counts.
    const box = (el) => {
      const r = el.getBoundingClientRect();
      const place = el.id === 'compass' ? el.querySelector('#place') : null;
      if (!place || globalThis.getComputedStyle(place).visibility !== 'hidden') return r;
      return {
        left: r.left,
        right: r.right,
        top: r.top,
        bottom: place.getBoundingClientRect().top,
        width: r.width,
        height: r.height,
      };
    };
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
          '#target, #party, #pets, .chat-preview',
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

/**
 * The HUD party frame's fit on `p` (client.md §11.1): its box, whether it overflows sideways (`scrollWidth` over
 * `clientWidth`) or shows a scroll bar, the parts of it cut by its sides (header buttons, rows, the alone hint's text
 * on more than one line), the gap down to the stick's base (negative: over it) and whether it is over the stick.
 * null without a frame.
 */
export function partyFit(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const el = d.querySelector('#party');
    if (!el) return null;
    const r = el.getBoundingClientRect();
    const label = (e) => e.dataset.testid || e.dataset.act || e.dataset.name || e.className.split(' ').pop();
    const cut = [...el.querySelectorAll('button, .mmo-party-alone > span')]
      .filter((e) => {
        const b = e.getBoundingClientRect();
        return b.width > 0 && (b.left < r.left - 0.5 || b.right > r.right + 0.5);
      })
      .map(label);
    const hint = el.querySelector('.mmo-party-alone > span');
    let lines = 0;
    if (hint) {
      const range = d.createRange();
      range.selectNodeContents(hint);
      lines = new Set([...range.getClientRects()].map((q) => Math.round(q.top))).size;
    }
    const cs = globalThis.getComputedStyle(el);
    const bw = parseFloat(cs.borderLeftWidth) + parseFloat(cs.borderRightWidth);
    const bh = parseFloat(cs.borderTopWidth) + parseFloat(cs.borderBottomWidth);
    const base = d.querySelector('#stick .base');
    const s = base?.getBoundingClientRect();
    const shown = s && s.width > 0 && globalThis.getComputedStyle(base).display !== 'none';
    const over = shown && r.left < s.right && s.left < r.right && r.top < s.bottom && s.top < r.bottom;
    return {
      cls: el.className,
      rect: [r.left, r.top, r.right, r.bottom].map(Math.round),
      wide: el.scrollWidth > el.clientWidth + 0.5,
      bar: el.offsetWidth - el.clientWidth - bw > 1 || el.offsetHeight - el.clientHeight - bh > 1,
      cut,
      hintLines: lines,
      head: Math.round(el.querySelector('.mmo-party-head')?.getBoundingClientRect().height ?? 0),
      rows: [...el.querySelectorAll('.mmo-member')].map((m) => Math.round(m.getBoundingClientRect().height)),
      stickGap: shown ? Math.round(s.top - r.bottom) : null,
      overStick: !!over,
    };
  });
}

/**
 * The open Details card (`#person-card`, client.md §11.2) on `p`: inside the screen, its buttons by `data-act` (the
 * shown, enabled ones), the smallest button's height, any button cut off by the card's sides, and its text.
 */
export function personCard(p) {
  return p.page.evaluate(() => {
    const card = globalThis.document.querySelector('#person-card');
    if (!card) return { open: false };
    const r = card.getBoundingClientRect();
    const buttons = [...card.querySelectorAll('.mmo-actions .btn')];
    const boxes = buttons.map((b) => b.getBoundingClientRect());
    return {
      open: true,
      name: card.getAttribute('data-name'),
      inside:
        r.left >= 0 && r.top >= 0 && r.right <= globalThis.innerWidth + 0.5 && r.bottom <= globalThis.innerHeight + 0.5,
      acts: buttons.filter((b) => !b.disabled).map((b) => b.getAttribute('data-act')),
      off: buttons.filter((b) => b.disabled).map((b) => b.getAttribute('data-act')),
      minHeight: Math.round(Math.min(...boxes.map((b) => b.height))),
      clipped: boxes.filter((b) => b.left < r.left - 0.5 || b.right > r.right + 0.5 || b.bottom > r.bottom + 0.5)
        .length,
      text: card.innerText,
    };
  });
}

/** Opens the Details card on `name` from a row (`rowSelector` must hold `[data-act=details]`) and waits for it. */
export async function openCard(p, rowSelector, name, { tap = false } = {}) {
  const button = p.page.locator(`${rowSelector} [data-act=details]`).first();
  await button.waitFor({ state: 'visible', timeout: 8000 });
  if (tap) await button.tap();
  else await button.click();
  await p.page.locator(`#person-card[data-name=${JSON.stringify(name)}]`).waitFor({ state: 'visible', timeout: 5000 });
  return personCard(p);
}

/** The phone's chat preview (chat-preview.tsx): its lines (`cut`: hidden, not fitting), its box, the controls and
 *  plates it overlaps and the banners a shown line lies under, whether it takes taps and paints a plate, the hint, the
 *  "+N" count and the fold. null without one. */
export function chatPreviewBox(p) {
  return p.page.evaluate(() => {
    const d = globalThis.document;
    const box = d.querySelector('[data-testid=chat-preview]');
    if (!box) return null;
    const r = box.getBoundingClientRect();
    const cs = globalThis.getComputedStyle(box);
    const meet = (a, b) => b.width > 0 && a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
    const hit = (b) => meet(r, b);
    const sel =
      '#stick .base, #hotbar .slot, [data-testid=touch-attack], #tracker, #status, #menu, #party, #pets, #target, ' +
      '#compass, #prompt, #chat .chat-toggle';
    const over = [...d.querySelectorAll(sel)]
      .filter((el) => hit(el.getBoundingClientRect()))
      .map((el) => el.id || el.dataset.testid || el.className);
    const rows = [...box.querySelectorAll('.chat-preview-line')];
    const shownLines = rows.filter((el) => !el.classList.contains('cut')).map((el) => el.getBoundingClientRect());
    for (const el of d.querySelectorAll('.hud-center > *')) {
      const b = el.getBoundingClientRect();
      if (shownLines.some((l) => meet(l, b))) over.push(`banner ${el.id || el.className}`);
    }
    const hint = box.querySelector('.chat-preview-line.hint');
    return {
      box: [r.left, r.top, r.right, r.bottom].map(Math.round),
      lines: rows
        .filter((el) => !el.classList.contains('hint'))
        .map((el) => ({
          text: el.textContent,
          cls: [...el.classList].find((c) => c !== 'chat-preview-line' && c !== 'fresh' && c !== 'cut') ?? '',
          cut: el.classList.contains('cut'),
          rows: Math.round(
            el.getBoundingClientRect().height / Number.parseFloat(globalThis.getComputedStyle(el).lineHeight),
          ),
          ellipsis: el.scrollWidth > el.clientWidth,
        })),
      hint: hint?.textContent ?? '',
      more: box.querySelector('[data-testid=chat-preview-more]')?.textContent ?? '',
      folded: box.classList.contains('one'),
      over,
      taps: cs.pointerEvents !== 'none',
      plate: cs.backgroundColor !== 'rgba(0, 0, 0, 0)' || Number.parseFloat(cs.borderTopWidth) > 0,
    };
  });
}
