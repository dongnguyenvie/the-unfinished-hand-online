// Auto-walk (docs/specs/client.md §9.6), in Vietnamese: a pin dropped on the zone map with its choice, the guide's
// dashed trail on the ground and the minimap, a walk to the pin that clears it on arrival, the clickable quest arrow,
// a tracker row and the badge's cancel, and a quest mark clicked on the map that the hero walks to and reaches. Then
// a quest two zones away (issue 102): a level gate on the way stops the walk with its level, and at that level a
// click on the tracker row walks the hero through two gates and on to the goal by itself. Last, a dungeon door on the
// road: it takes the hero in only when they stand still in it, as a walk whose goal is the door does.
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

/** A side quest whose goal (`kite_gilt_field`) is in Kitefield, `ow:1:-1`: two gates from Hearthmere either way. */
const FAR_QUEST = 'variety_a_long_string';
const FAR_ZONE = 'ow:1:-1';
/** The level the zones between open at (`min_level` of Larkmeadow and Petalwood Verge). */
const RING_1 = 10;
/** One zone's walk at 5.4 m/s, with room for the monsters on the way. */
const LEG_MS = 6 * 60_000;

/** A quest west of Hearthmere, and the shore beside its islet, whose gate is the nearest one but cannot be walked to. */
const ISLET_QUEST = 'm6_09_not_him';
const ISLET_SHORE = [-500, 176];

/** The dungeon door of Hearthmere on the road from its south gate to the town (mmo.md §7.1). */
const DOOR = [0, -254];

const zoneOf = async (p) => (await p.snap()).zone.key;
const badgeLine = async (p) => (await p.page.locator('[data-testid=auto-walk]').innerText()).replace(/\s+/g, ' ');

const mapClosed = (p) => p.page.locator('[data-testid=map-canvas]').waitFor({ state: 'detached', timeout: 5_000 });

export default {
  title:
    'Auto-walk in Vietnamese: a map pin, the guide trail, the quest arrow, the tracker, a quest walked to, and one two zones away.',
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

    await c.step(
      'A click on the pin opens its choice again; Bỏ ghim clears it and ends the guide',
      async ({ shot }) => {
        await openMap(a);
        const choice = a.page.locator('[data-testid=pin-choice]');
        c.assert((await choice.count()) === 0, 'the choice is open again before the pin was clicked');
        const at = await mapPixel(a, pin.x, pin.z);
        c.assert(at, 'the pin is off the map');
        await a.page.mouse.click(at.x, at.y - 10);
        await choice.waitFor({ timeout: 3_000 });
        c.assert((await walkOf(a)).pin !== null, 'the click removed the pin');
        await shot(a, 'pin-asked-again');
        await a.page.locator('[data-act=pin-remove]').click();
        await untilTrue('the pin to go', async () => (await walkOf(a)).pin === null, {
          timeoutMs: 5_000,
          everyMs: 200,
        });
        await shot(a, 'pin-cleared');
        c.assert((await walkOf(a)).mode === null, 'the guide outlived its pin');
        return 'the pin asked again, Bỏ ghim removed it, guide over';
      },
    );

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

    let farRow;
    await c.step(
      'A quest two zones away with a level gate on the way: the walk stops at once and names the zone and its level',
      async ({ shot }) => {
        await c.debug.ops(a.id, [{ op: 'setQuest', quest: FAR_QUEST, state: 'active' }]);
        // Track it in the journal, so the tracker leads with it.
        await a.openPanel('journal');
        const track = a.page.locator(`[data-quest=${FAR_QUEST}] [data-act=track]`);
        await track.waitFor({ timeout: 10_000 });
        await track.click();
        await a.openPanel(false);
        farRow = a.page.locator(`#tracker [data-act=walk-quest][data-quest=${FAR_QUEST}]`);
        await farRow.waitFor({ timeout: 10_000 });
        const level = (await a.snap()).hud.level;
        c.assert(level < RING_1, `the hero is already level ${level}`);
        await farRow.click();
        const how = await ended(a, 'the walk to refuse', 10_000);
        c.assert(how === 'failed', `the walk ${how}`);
        const toast = (await a.page.locator('#toast').innerText()).replace(/\s+/g, ' ');
        c.assert(toast.includes(`cần cấp ${RING_1}`), `toast reads "${toast}"`);
        c.assert((await zoneOf(a)) === 'ow:0:0', 'the hero left Hearthmere');
        await shot(a, 'level-gate');
        return `level ${level}: no step taken, toast "${toast}"`;
      },
    );

    let far;
    await c.step(
      'At level 10 a click on the tracker row walks the hero to the first gate; the badge names the goal zone and the gates left',
      async ({ shot }) => {
        // Monsters of the zones on the way hit a passing hero: it must not die on the way (death ends a walk).
        await c.debug.ops(a.id, [
          { op: 'setLevel', level: RING_1 },
          { op: 'god', on: true },
        ]);
        await a.waitFor(`s.hud.level === ${RING_1}`, 15_000);
        const p0 = await a.probe();
        await farRow.click();
        const badge = a.page.locator('[data-testid=auto-walk][data-mode=walk]');
        await badge.waitFor({ timeout: 5_000 });
        const w = await untilTrue('a route to a gate', async () => {
          const x = await walkOf(a);
          if (x.mode === null) {
            const toast = await a.page
              .locator('#toast')
              .innerText()
              .catch(() => '');
            throw new Error(`the walk ended (${JSON.stringify(x)}); toast "${toast.replace(/\s+/g, ' ')}"`);
          }
          return x.toGate && x.points > 0 ? x : null;
        });
        c.assert(w.hops === 2, `${w.hops} gates to go`);
        c.assert((await badge.getAttribute('data-hops')) === '2', 'the badge does not say 2 gates');
        const line = await badgeLine(a);
        c.assert(line.includes('còn 2 cổng'), `badge reads "${line}"`);
        await sleep(1500);
        await shot(a, 'far-badge');
        far = { t0: Date.now(), x: p0.x, z: p0.z, label: w.label, first: w.nextZone };
        return `"${w.label}" in ${FAR_ZONE}: ${w.hops} gates, the first into ${w.nextZone}; badge "${line}"`;
      },
    );

    await c.step(
      'Through the first gate the walk goes on by itself in the next zone, towards the second gate',
      async ({ shot }) => {
        const key = await untilTrue(
          'the first transfer',
          async () => {
            const k = await zoneOf(a);
            return k !== 'ow:0:0' ? k : null;
          },
          { timeoutMs: LEG_MS, everyMs: 1000 },
        );
        c.assert(key === far.first, `the hero came out in ${key}, not ${far.first}`);
        const w = await untilTrue(
          'the walk to go on',
          async () => {
            const x = await walkOf(a);
            if (x.mode === null && !x.carried) {
              const toast = (
                await a.page
                  .locator('#toast')
                  .innerText()
                  .catch(() => '')
              ).replace(/\s+/g, ' ');
              throw new Error(
                `the walk ended in ${key}: ${JSON.stringify(x)}, toast "${toast}", hero ${JSON.stringify(await a.probe().then((p) => [p.x, p.z]))}`,
              );
            }
            return x.mode === 'walk' && x.toGate && x.points > 0 ? x : null;
          },
          { timeoutMs: 20_000, everyMs: 300 },
        );
        c.assert(w.hops === 1 && w.nextZone === FAR_ZONE, `${w.hops} gates left, next ${w.nextZone}`);
        c.assert(w.label === far.label, `the walk now goes to "${w.label}"`);
        const line = await badgeLine(a);
        await sleep(1500);
        await shot(a, 'next-zone');
        far.t1 = Date.now();
        return `in ${key} after ${Math.round((far.t1 - far.t0) / 1000)} s, walking on to the gate into ${w.nextZone}; badge "${line}"`;
      },
    );

    await c.step(
      'Through the second gate it walks on to the quest goal and arrives, no key pressed',
      async ({ shot }) => {
        await untilTrue('the second transfer', async () => ((await zoneOf(a)) === FAR_ZONE ? true : null), {
          timeoutMs: LEG_MS,
          everyMs: 1000,
        });
        far.t2 = Date.now();
        await untilTrue(
          'the walk to go on',
          async () => {
            const x = await walkOf(a);
            return x.mode === 'walk' && !x.toGate && x.points > 0 ? x : null;
          },
          { timeoutMs: 20_000, everyMs: 300 },
        );
        await sleep(1000);
        await shot(a, 'goal-zone');
        const how = await ended(a, `the walk to ${far.label}`, LEG_MS);
        c.assert(how === 'arrived', `the walk ${how}`);
        const p = await a.probe();
        const mark = (await a.snap()).quests.marks.find((m) => m.label === far.label);
        const off = mark ? Math.hypot(p.x - mark.x, p.z - mark.z) : -1;
        c.assert(!mark || off < mark.r + 1, `stopped ${off.toFixed(1)} m from "${far.label}"`);
        await sleep(400);
        await shot(a, 'far-arrived');
        const secs = (t) => Math.round(t / 1000);
        return (
          `arrived in ${FAR_ZONE} at (${p.x.toFixed(0)}, ${p.z.toFixed(0)})` +
          (mark
            ? `, ${off.toFixed(1)} m from the middle of "${far.label}" (radius ${mark.r})`
            : ' (its goal is done: no mark left)') +
          `; legs ${secs(far.t1 - far.t0)} s, ${secs(far.t2 - far.t1)} s, ${secs(Date.now() - far.t2)} s`
        );
      },
    );

    await c.step(
      'The nearest gate is across the water (m6_09_not_him): the walk takes one on its own land and goes on behind it',
      async ({ shot }) => {
        const b = await c.newPlayer({ name: 'Bien', locale: 'vi', preset: 'lvl60-tier3' });
        await c.debug.ops(b.id, [
          { op: 'god', on: true },
          { op: 'setQuest', quest: ISLET_QUEST, state: 'active' },
          { op: 'teleportArea', area: 'atelier' },
        ]);
        // Its first stage is a word with Grisaille; the next one is the spot in The Overdraw.
        await sleep(1500);
        await b.talk('grisaille');
        await b.page.locator('#tracker', { hasText: 'Ụ Đá Chuyến Đi' }).waitFor({ timeout: 20_000 });
        await b.page.keyboard.press('Escape');
        await c.debug.op(b.id, 'teleport', { x: ISLET_SHORE[0], z: ISLET_SHORE[1] });
        await untilTrue('the hero on the shore', async () => Math.abs((await b.probe()).x - ISLET_SHORE[0]) < 12, {
          everyMs: 200,
        });
        await b.openPanel('journal');
        await b.page.locator(`[data-quest=${ISLET_QUEST}] [data-act=track]`).click();
        await b.openPanel(false);
        await b.page.locator(`#tracker [data-act=walk-quest][data-quest=${ISLET_QUEST}]`).click();
        const t0 = Date.now();
        const w = await untilTrue(
          'the first leg',
          async () => {
            const x = await walkOf(b);
            return x.mode === 'walk' && x.toGate && x.points > 0 ? x : null;
          },
          { timeoutMs: 10_000, everyMs: 200 },
        );
        await shot(b, 'islet-shore');
        await untilTrue(
          'the transfer',
          async () => {
            const key = await zoneOf(b);
            if (key === 'ow:0:0') c.assert((await walkOf(b))?.ended !== 'failed', 'the walk gave up in Hearthmere');
            return key === w.nextZone;
          },
          { timeoutMs: LEG_MS, everyMs: 1000 },
        );
        const on = await untilTrue(
          'the walk to go on',
          async () => {
            const x = await walkOf(b);
            return x?.mode === 'walk' && x.points > 0 ? x : null;
          },
          { timeoutMs: 20_000, everyMs: 300 },
        );
        await shot(b, 'islet-past');
        await b.close();
        return `${w.hops} gates to The Overdraw: through one into ${w.nextZone} after ${Math.round((Date.now() - t0) / 1000)} s, then on to ${on.nextZone || 'the goal'}`;
      },
    );

    await c.step(
      'A dungeon door on the road: walking through it stays outside; an auto-walk to it stops, is told, and goes in',
      async ({ shot }) => {
        const d = await c.newPlayer({ name: 'Dung', locale: 'vi', preset: 'ch1-done' });
        await c.debug.op(d.id, 'god', { on: true });
        const [x, z] = DOOR;
        await c.debug.op(d.id, 'teleport', { x: x - 12, z });
        await untilTrue('the hero by the door', async () => Math.abs((await d.probe()).x - (x - 12)) < 3, {
          everyMs: 200,
        });
        let nearest = Infinity;
        const told = [];
        const watch = async () => {
          const snap = await d.snap();
          const p = await d.probe();
          c.assert(Number.isFinite(p.x), `the hero left ${snap.zone.key}: "${snap.hud.toast?.title}"`);
          nearest = Math.min(nearest, Math.hypot(p.x - x, p.z - z));
          if (snap.hud.toast?.title.includes('Hầm Ngục')) told.push(snap.hud.toast.title);
          return { key: snap.zone.key, p };
        };
        const walkTo = async (tx, tz) => {
          await openMap(d);
          c.assert(await clickMap(d, tx, tz), `(${tx}, ${tz}) is off the map`);
          await d.page.locator('[data-act=pin-walk]').click();
          await mapClosed(d);
        };
        // Across the door, along the road it stands on (a straight line runs into the gate's posts).
        await walkTo(x + 14, z);
        await untilTrue('the hero past the door', async () => (await watch()).p.x > x + 10, { everyMs: 60 });
        await sleep(2500);
        const past = await watch();
        c.assert(nearest < 4, `the hero passed ${nearest.toFixed(1)} m from the door`);
        c.assert(past.key === 'ow:0:0' && told.length === 0, `walked through: ${past.key}, told "${told[0] ?? ''}"`);

        await walkTo(x, z);
        await untilTrue('the notice', async () => (await watch()) && told[0], { timeoutMs: 20_000, everyMs: 60 });
        await shot(d, 'door-wait');
        const t0 = Date.now();
        await d.waitFor("s.zone.key !== 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
        const key = await zoneOf(d);
        c.assert(!key.startsWith('ow:'), `went to ${key}`);
        await shot(d, 'door-inside');
        await d.close();
        return `passed ${nearest.toFixed(1)} m from it and stayed in ow:0:0; the walk to it: "${told[0]}", in ${key} ${((Date.now() - t0) / 1000).toFixed(1)} s later`;
      },
    );

    await c.step('No page errors', async () => {
      c.assert(a.consoleErrors.length === 0, a.consoleErrors.slice(0, 3).join(' | '));
      return 'none';
    });
  },
};
