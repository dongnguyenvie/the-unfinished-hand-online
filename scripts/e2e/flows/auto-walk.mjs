// Auto-walk (docs/specs/client.md §9.6), in Vietnamese: a pin dropped on the zone map with its choice, the guide's
// dashed trail on the ground and the minimap, a walk to the pin that clears it on arrival, the clickable quest arrow,
// a tracker row and the badge's cancel, and a quest mark clicked on the map that the hero walks to and reaches.
// The map's canvas exposes `toPx(x, z)` in a debug build only (zone-map.tsx), so the clicks land where a player's would.
import { sleep } from '../lib/stack.mjs';
import { untilTrue } from '../lib/page.mjs';

/** Opens the map with M and waits for the chart to finish painting (`.map-drawing` goes away). */
async function openMap(p) {
  await p.page.keyboard.press('KeyM');
  await p.page.locator('[data-testid=map-canvas]').waitFor({ timeout: 10_000 });
  await p.page.locator('.map-drawing').waitFor({ state: 'detached', timeout: 30_000 });
  await sleep(300);
}

/** Page pixel of world point (x, z) on the open map, or null when it is off the canvas. */
async function mapPixel(p, x, z) {
  return p.page.locator('[data-testid=map-canvas] canvas.map-top').evaluate(
    (el, a) => {
      const r = el.getBoundingClientRect();
      const at = el.toPx(a.x, a.z);
      if (at.x < 4 || at.y < 4 || at.x > r.width - 4 || at.y > r.height - 4) return null;
      return { x: r.left + at.x, y: r.top + at.y };
    },
    { x, z },
  );
}

async function clickMap(p, x, z) {
  const at = await mapPixel(p, x, z);
  if (!at) return false;
  await p.page.mouse.click(at.x, at.y);
  return true;
}

const walkOf = async (p) => (await p.probe()).walk;

/** Waits for the walk to end and returns how (`arrived`, `failed`). */
const ended = (p, what, timeoutMs = 60_000) =>
  untilTrue(
    what,
    async () => {
      const w = await walkOf(p);
      return w.mode === null && w.ended ? w.ended : null;
    },
    { timeoutMs, everyMs: 300 },
  );

/** Drops the pin on the first open ground among a ring of points around the hero; returns it. */
async function dropPin(c, p, dist) {
  const h = await p.probe();
  for (let i = 0; i < 12; i++) {
    const a = (i / 12) * Math.PI * 2;
    const x = h.x + Math.cos(a) * dist;
    const z = h.z + Math.sin(a) * dist;
    if (!(await clickMap(p, x, z))) continue;
    const up = await p.page
      .locator('[data-testid=pin-choice]')
      .waitFor({ timeout: 2500 })
      .then(() => true)
      .catch(() => false);
    if (up) return (await walkOf(p)).pin;
  }
  c.assert(false, `no open ground ${dist} m around (${h.x.toFixed(0)}, ${h.z.toFixed(0)}) took a pin`);
  return null;
}

const mapClosed = (p) => p.page.locator('[data-testid=map-canvas]').waitFor({ state: 'detached', timeout: 5_000 });

export default {
  title: 'Auto-walk in Vietnamese: a map pin, the guide trail, the quest arrow, the tracker, a quest walked to.',
  async run(c) {
    let a;
    let first; // the first quest mark, where the story sends a new hero
    await c.step('A Vietnamese hero in hearthmere with a quest mark to go to', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Vy', locale: 'vi' });
      const s = await untilTrue('a quest mark', async () => {
        const snap = await a.snap();
        return snap.quests?.marks?.length ? snap : null;
      });
      first = s.quests.marks[0];
      c.assert((await walkOf(a)).mode === null, 'a walk is running on arrival');
      await shot(a, 'arrival');
      return `zone ${s.zone.key}; first mark "${first.label}" at (${first.x.toFixed(1)}, ${first.z.toFixed(1)})`;
    });

    let pin;
    await c.step('A left click on open ground on the map drops a pin and asks what to do with it', async ({ shot }) => {
      await openMap(a);
      pin = await dropPin(c, a, 28);
      c.assert(pin, 'no pin');
      await shot(a, 'pin-choice');
      const words = await a.page.locator('[data-testid=pin-choice]').innerText();
      c.assert(words.includes('Tự đi tới đó') && words.includes('Chỉ đường thôi'), `choice reads "${words}"`);
      return `pin at (${pin.x.toFixed(1)}, ${pin.z.toFixed(1)}); the choice offers "${words.replace(/\s+/g, ' ')}"`;
    });

    await c.step(
      '"Just show the way": the dashed trail on the ground and minimap, the hero stays put',
      async ({ shot }) => {
        const p0 = await a.probe();
        await a.page.locator('[data-act=pin-guide]').click();
        await mapClosed(a);
        const badge = a.page.locator('[data-testid=auto-walk]');
        await badge.waitFor({ timeout: 5_000 });
        await untilTrue('a route', async () => (await walkOf(a)).points > 0, { timeoutMs: 10_000, everyMs: 200 });
        await sleep(1200);
        const p1 = await a.probe();
        c.assert(p1.walk.mode === 'guide', `mode ${p1.walk.mode}`);
        c.assert(Math.hypot(p1.x - p0.x, p1.z - p0.z) < 0.5, 'the guide moved the hero');
        c.assert((await badge.getAttribute('data-mode')) === 'guide', 'the badge is not in guide mode');
        await shot(a, 'guide-trail');
        return `${p1.walk.points} route points; badge "${(await badge.innerText()).replace(/\s+/g, ' ')}"`;
      },
    );

    await c.step('A click on the pin on the map clears it and ends the guide', async ({ shot }) => {
      await openMap(a);
      const at = await mapPixel(a, pin.x, pin.z);
      c.assert(at, 'the pin is off the map');
      await a.page.mouse.click(at.x, at.y - 10);
      await untilTrue('the pin to go', async () => (await walkOf(a)).pin === null, { timeoutMs: 5_000, everyMs: 200 });
      await shot(a, 'pin-cleared');
      c.assert((await walkOf(a)).mode === null, 'the guide outlived its pin');
      return 'pin removed, guide over';
    });

    await c.step('"Walk there": the hero walks the route to a new pin and arrival clears it', async ({ shot }) => {
      pin = await dropPin(c, a, 30);
      const p0 = await a.probe();
      await a.page.locator('[data-act=pin-walk]').click();
      await mapClosed(a);
      await a.page.locator('[data-testid=auto-walk][data-mode=walk]').waitFor({ timeout: 5_000 });
      await sleep(1500);
      await shot(a, 'walk-badge');
      const how = await ended(a, 'the walk to the pin');
      const p1 = await a.probe();
      c.assert(how === 'arrived', `the walk ${how}`);
      c.assert(Math.hypot(p1.x - pin.x, p1.z - pin.z) < 1.5, `stopped ${Math.hypot(p1.x - pin.x, p1.z - pin.z)} m off`);
      c.assert(p1.walk.pin === null, 'arrival left the pin');
      await sleep(300);
      await shot(a, 'walk-arrived');
      return `from (${p0.x.toFixed(1)}, ${p0.z.toFixed(1)}) to (${p1.x.toFixed(1)}, ${p1.z.toFixed(1)}), pin cleared`;
    });

    await c.step(
      'The quest arrow is a button: a click walks towards the goal, a movement key takes over',
      async ({ shot }) => {
        const arrow = a.page.locator('#guide-arrow');
        const shown = await arrow
          .waitFor({ state: 'visible', timeout: 5_000 })
          .then(() => true)
          .catch(() => false);
        if (!shown) {
          c.gap('The quest arrow', 'the quest goal is on screen from here, so there is no arrow to click');
          return 'no arrow from here (see the gap)';
        }
        // The arrival toast sits over the top of the screen, where the arrow points: let it fade for the picture.
        await a.page
          .locator('#toast.show')
          .waitFor({ state: 'detached', timeout: 10_000 })
          .catch(() => {});
        await sleep(700);
        await shot(a, 'quest-arrow');
        c.assert((await arrow.getAttribute('role')) === 'button', 'the arrow has no button role');
        await arrow.click();
        await a.page.locator('[data-testid=auto-walk][data-mode=walk]').waitFor({ timeout: 5_000 });
        await sleep(1200);
        await shot(a, 'arrow-walk');
        const label = (await walkOf(a)).label;
        await a.page.keyboard.down('KeyS');
        await sleep(250);
        await a.page.keyboard.up('KeyS');
        await untilTrue('the key to end the walk', async () => (await walkOf(a)).mode === null, { timeoutMs: 3_000 });
        return `the arrow walked to "${label}"; S ended the walk`;
      },
    );

    await c.step('A tracker row walks to its quest; the badge’s cancel stops it', async ({ shot }) => {
      const row = a.page.locator('[data-act=walk-quest]').first();
      const there = await row
        .waitFor({ timeout: 3_000 })
        .then(() => true)
        .catch(() => false);
      if (!there) {
        c.gap('The tracker row', 'the tracker shows no quest row');
        return 'no tracker row (see the gap)';
      }
      await row.click();
      await a.page.locator('[data-testid=auto-walk][data-mode=walk]').waitFor({ timeout: 5_000 });
      await a.page.locator('[data-act=walk-cancel]').click();
      await a.page.locator('[data-testid=auto-walk]').waitFor({ state: 'detached', timeout: 3_000 });
      await shot(a, 'tracker-cancelled');
      c.assert((await walkOf(a)).mode === null, 'cancel left the walk running');
      return 'walked from the tracker, cancelled from the badge';
    });

    await c.step(
      'A quest mark clicked on the map: the map closes and the hero walks there and arrives',
      async ({ shot }) => {
        const mark = (await a.snap()).quests.marks[0];
        await openMap(a);
        await shot(a, 'map-quests');
        c.assert(await clickMap(a, mark.x, mark.z - 0.01), `mark "${mark.label}" is off the map`);
        await mapClosed(a);
        await a.page.locator('[data-testid=auto-walk][data-mode=walk]').waitFor({ timeout: 5_000 });
        const how = await ended(a, `the walk to ${mark.label}`);
        const p = await a.probe();
        const off = Math.hypot(p.x - mark.x, p.z - mark.z);
        c.assert(how === 'arrived', `the walk ${how}`);
        c.assert(off < 4.5, `stopped ${off.toFixed(1)} m from the mark`);
        await sleep(400);
        await shot(a, 'quest-arrived');
        return `walked to "${mark.label}" and stopped ${off.toFixed(1)} m from it`;
      },
    );

    await c.step('No page errors', async () => {
      c.assert(a.consoleErrors.length === 0, a.consoleErrors.slice(0, 3).join(' | '));
      return 'none';
    });
  },
};
