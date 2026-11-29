// Click a person from afar (mouse-first guidance): the hero walks up and the talk opens with no E key. Bram (the first
// quest giver) and Pell (the stash counter), in Vietnamese, with the real mouse on the figure drawn on screen.
import { sleep } from '../lib/stack.mjs';
import { untilTrue } from '../lib/page.mjs';

const talk = (p) => p.page.locator('[data-testid=panel-dialogue]');

/** Where NPC `key` is drawn, or null when it is off screen or under the HUD (the click must land on the canvas). */
async function drawn(p, key) {
  const q = (await p.probe()).npcs.find((x) => x.key === key);
  if (!q || q.sx <= 0) return null;
  const free = await p.page.evaluate(({ x, y }) => globalThis.document.elementFromPoint(x, y)?.tagName === 'CANVAS', {
    x: q.sx,
    y: q.sy,
  });
  return free ? q : null;
}

/** Stands the hero 11 units from NPC `key` at an angle where it is drawn clear of the HUD; returns that NPC. */
async function standAway(c, p, key) {
  const at = (await p.probe()).npcs.find((x) => x.key === key) ?? SPOTS[key];
  c.assert(at, `${key} is not in view`);
  for (let i = 0; i < 72; i++) {
    const a = ((i % 24) / 24) * Math.PI * 2;
    const r = [11, 10.6, 11.4][Math.floor(i / 24)];
    await c.debug.op(p.id, 'teleport', {
      x: Math.round(at.x + Math.cos(a) * r),
      z: Math.round(at.z + Math.sin(a) * r),
    });
    await sleep(700);
    const n = await drawn(p, key);
    const h = await p.probe();
    if (n && Math.hypot(n.x - h.x, n.z - h.z) >= 10) return n;
  }
  throw new Error(`no spot 11 units from ${key} draws it clear of the HUD`);
}

/** The people's spots in Hearthmere's square (`content/npcs.json`, `areas.json`), for when one is out of view. */
const SPOTS = { bram: { x: -4, z: -6 }, pell: { x: 4, z: -2 } };

export default {
  title: 'A click on Bram and on the stash keeper Pell from 10+ units walks up and opens the talk, with no E.',
  async run(c) {
    let a;
    await c.step('A new warden in Vietnamese in Hearthmere', async () => {
      a = await c.newPlayer({ name: 'Aria', locale: 'vi' });
      return 'in the square';
    });

    for (const [key, name] of [
      ['bram', 'Bram'],
      ['pell', 'Pell'],
    ]) {
      await c.step(`Click ${name} from afar: the hero walks up and the talk opens without E`, async ({ shot }) => {
        c.assert(!(await talk(a).count()), 'a talk window is already open');
        const n = await standAway(c, a, key);
        const h = await a.probe();
        const d = Math.hypot(n.x - h.x, n.z - h.z);
        c.assert(d >= 10, `${name} is only ${d.toFixed(1)} away`);
        await a.page.mouse.click(n.sx, n.sy);
        await shot(a, `${key}-clicked`);
        await untilTrue(`${name}'s talk opens`, async () => (await talk(a).count()) > 0, {
          timeoutMs: 15_000,
          everyMs: 250,
        });
        await sleep(600);
        await shot(a, `${key}-talk`);
        const after = await a.probe();
        const m = after.npcs.find((x) => x.key === key);
        const near = Math.hypot(m.x - after.x, m.z - after.z);
        await a.page.keyboard.press('Escape');
        await sleep(500);
        return `clicked from ${d.toFixed(1)}, talk opened at ${near.toFixed(1)}`;
      });
    }
  },
};
