// What the audio flow's parts share, over `__debug.audio()`.
import { untilTrue } from './page.mjs';
import { sleep } from './stack.mjs';

export const audio = (p, reset = false) => p.dbg((d, r) => d.audio(r), reset);
export const clear = (p) => audio(p, true);

/** Waits until every sound of `names` has started a voice since the last `clear`. A timeout says what did sound. */
export async function hear(p, names, timeoutMs = 20_000) {
  try {
    return await untilTrue(
      `${p.name} to hear ${names.join(', ')}`,
      async () => {
        const { heard } = await audio(p);
        return names.every((n) => heard[n] > 0) ? heard : null;
      },
      { timeoutMs, everyMs: 250 },
    );
  } catch (e) {
    const { heard } = await audio(p);
    const got = Object.entries(heard)
      .map(([n, k]) => `${n}×${k}`)
      .join(', ');
    throw new Error(`${e.message}; heard: ${got || 'nothing'}`, { cause: e });
  }
}

export const counts = (heard, names) => names.map((n) => `${n}×${heard[n] ?? 0}`).join(', ');

/** The loudest sample of the mix over the next `ms`. */
export async function level(p, ms) {
  await clear(p);
  await sleep(ms);
  return (await audio(p)).peak;
}

/**
 * A monster beside the hero (`within` metres); resolves with its probe row: of those new to the view, the nearest (a
 * dungeon's own monsters may come into view at the same time).
 */
export async function spawn(c, p, fields, { within = 8 } = {}) {
  // A slot is reused: only with its generation does it name one monster.
  const id = (m) => `${m.slot}:${m.gen}`;
  const before = new Set((await p.probe()).mobs.map(id));
  await c.debug.op(p.id, 'spawn', fields);
  return untilTrue('the spawned monster in view', async () => {
    const at = await p.probe();
    const far = (m) => Math.hypot(m.x - at.x, m.z - at.z);
    const fresh = at.mobs.filter((m) => m.kind === 'monster' && !before.has(id(m)) && far(m) < within);
    return fresh.sort((a, b) => far(a) - far(b))[0] ?? null;
  });
}
