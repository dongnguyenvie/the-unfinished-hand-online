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
