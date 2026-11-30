// Small helpers flows share: run code against a page's stores, and poll.
import { sleep } from './stack.mjs';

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
