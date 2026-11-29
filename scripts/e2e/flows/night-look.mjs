// The night look (issue 106): the world drawn at noon, dusk, midnight and dawn (`__debug.pinHour`) in Hearthmere and a
// field, with Dark nights off (the default: the drawn night held light) and on (the full night); a dungeon at
// midnight, which keeps the full dark; and the Settings panel in Vietnamese with the toggle.
import { sleep } from '../lib/stack.mjs';

const HOURS = [
  ['noon', 12],
  ['dusk', 19.5],
  ['midnight', 0],
  ['dawn', 5.5],
];
const PLACES = [
  ['hearthmere', 0, 0, 'hearthmere_square'],
  ['larkmeadow', 0, -1, 'ghost_road'],
];

async function toZone(c, p, zx, zz, area) {
  const key = `ow:${zx}:${zz}`;
  if ((await p.snap()).zone.key !== key) {
    await c.debug.op(p.id, 'zone', { zx, zz });
    await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 45_000);
  }
  if (area) await c.debug.op(p.id, 'teleportArea', { area });
  await c.debug.op(p.id, 'god', { on: true });
  await sleep(2500);
}

/** Pins the hour and the setting; returns whether the night is held light. */
const look = (p, hour, dark) =>
  p.dbg(
    (d, [h, on]) => {
      d.pinHour(h);
      return d.darkNights(on);
    },
    [hour, dark],
  );

export default {
  title: 'The night look: noon, dusk, midnight and dawn outdoors with Dark nights off and on, a dungeon at midnight.',
  async run(c) {
    let a;
    await c.step('A level 30 hero (Vietnamese UI) walks the world', async () => {
      a = await c.newPlayer({ name: 'Night', preset: 'lvl30-geared', locale: 'vi' });
      await c.debug.op(a.id, 'god', { on: true });
      return `zone ${(await a.snap()).zone.key}`;
    });

    for (const [place, zx, zz, area] of PLACES) {
      for (const dark of [false, true]) {
        await c.step(`${place}, Dark nights ${dark ? 'on' : 'off'}: noon, dusk, midnight, dawn`, async ({ shot }) => {
          await toZone(c, a, zx, zz, area);
          const out = [];
          for (const [name, hour] of HOURS) {
            const held = await look(a, hour, dark);
            await sleep(900);
            await shot(a, `${place}-${name}-${dark ? 'dark' : 'light'}`);
            out.push(`${name} ${hour}h held=${held}`);
          }
          return out.join(', ');
        });
      }
    }

    await c.step('Settings in Vietnamese: the Dark nights (Đêm tối) toggle, Off by default', async ({ shot }) => {
      await look(a, 0, false);
      await a.openPanel('settings');
      await sleep(600);
      await a.page.evaluate(() =>
        globalThis.document.querySelector('[data-testid="dark-nights-off"]')?.scrollIntoView({ block: 'center' }),
      );
      await sleep(400);
      await shot(a, 'settings-vi');
      const on = await a.page.evaluate(() =>
        globalThis.document.querySelector('[data-testid="dark-nights-off"]')?.getAttribute('aria-pressed'),
      );
      await a.openPanel(false);
      return `Off pressed: ${on}`;
    });

    await c.step('A dungeon behind the nearest hoarwood door at midnight, Dark nights off', async ({ shot }) => {
      await toZone(c, a, 2, -1);
      const outer = (await a.snap()).zone.key;
      await c.debug.op(a.id, 'dungeon');
      await a.waitFor(`s.zone.key !== '${outer}' && s.probe && s.probe.tick > 0`, 45_000);
      await sleep(2000);
      const held = await look(a, 0, false);
      await sleep(900);
      await shot(a, 'dungeon-midnight');
      await look(a, 12, false);
      await sleep(900);
      await shot(a, 'dungeon-noon');
      return `zone ${(await a.snap()).zone.key}, held=${held}`;
    });
  },
};
