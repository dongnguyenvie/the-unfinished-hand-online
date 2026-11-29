// Health bars over heroes (issue 110) in Vietnamese: our own hero and another player with the bar at full and at
// partial health, Settings > Health bars over heroes On (the default) and Off, and the Settings panel.
import { sleep } from '../lib/stack.mjs';

/** Sets the setting through the real toggle in the Settings panel. */
async function toggle(p, on) {
  await p.openPanel('settings');
  await sleep(400);
  await p.page.evaluate(
    (id) => globalThis.document.querySelector(`[data-testid="${id}"]`)?.click(),
    on ? 'health-bars-on' : 'health-bars-off',
  );
  await sleep(300);
  await p.openPanel(false);
  await sleep(500);
}

/** Visible plate bars on the page: [shown, total]. */
const bars = (p) =>
  p.page.evaluate(() => {
    const all = [...globalThis.document.querySelectorAll('.np.pc .mini')];
    return [
      all.filter((b) => b.style.display !== 'none' && b.parentElement.style.visibility !== 'hidden').length,
      all.length,
    ];
  });

export default {
  title:
    'Health bars over heroes: own and another hero, full and partial health, the setting On and Off, in Vietnamese.',
  async run(c) {
    let a;
    let b;
    await c.step('Two level 30 heroes (Vietnamese UI), B beside A', async () => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria', preset: 'lvl30-geared', locale: 'vi' }),
        c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared', locale: 'vi' }),
      ]);
      // The town is safe: a field outside it, where monsters fight back.
      await Promise.all(
        [a, b].map(async (p) => {
          await c.debug.op(p.id, 'zone', { zx: 0, zz: -1 });
          await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
          await c.debug.op(p.id, 'teleportArea', { area: 'ghost_road' });
        }),
      );
      await sleep(2500);
      const at = await a.probe();
      await c.debug.op(b.id, 'teleport', { x: at.x + 4, z: at.z });
      await sleep(2500);
      return `A at ${at.x.toFixed(0)},${at.z.toFixed(0)}`;
    });

    for (const on of [true, false]) {
      await c.step(`Full health, Health bars ${on ? 'On' : 'Off'}`, async ({ shot }) => {
        await toggle(a, on);
        await sleep(600);
        await shot(a, `full-${on ? 'on' : 'off'}`);
        const [shown, total] = await bars(a);
        return `bars shown ${shown} of ${total} plates`;
      });
    }

    await c.step('Both heroes hurt by a monster each', async () => {
      // Away from the camp's safe ground.
      const at = await a.probe();
      for (const [p, dx] of [
        [a, 0],
        [b, 4],
      ])
        await c.debug.op(p.id, 'teleport', { x: at.x + 70 + dx, z: at.z + 70 });
      await sleep(2500);
      const [h0a, h0b] = (await Promise.all([a.snap(), b.snap()])).map((x) => x.hud.hp);
      await c.debug.op(a.id, 'spawn', { monster: 'cragling', level: 45, count: 3 });
      const t0 = Date.now();
      for (;;) {
        const [sa, sb] = await Promise.all([a.snap(), b.snap()]);
        const ra = sa.hud.hp / h0a;
        const rb = sb.hud.hp / h0b;
        if (Math.min(ra, rb) < 0.8 && (Math.max(ra, rb) < 0.92 || Date.now() - t0 > 25_000))
          return `A ${sa.hud.hp}/${h0a}, B ${sb.hud.hp}/${h0b}`;
        if (Date.now() - t0 > 60_000) throw new Error(`still at ${sa.hud.hp}/${sb.hud.hp} (was ${h0a}/${h0b})`);
        await sleep(300);
      }
    });

    for (const on of [false, true]) {
      await c.step(`Partial health, Health bars ${on ? 'On' : 'Off'}`, async ({ shot }) => {
        await toggle(a, on);
        await shot(a, `partial-${on ? 'on' : 'off'}`);
        const [shown, total] = await bars(a);
        return `bars shown ${shown} of ${total} plates`;
      });
    }

    await c.step('Settings panel in Vietnamese', async ({ shot }) => {
      await a.openPanel('settings');
      await sleep(600);
      await a.page.evaluate(() =>
        globalThis.document.querySelector('[data-testid="health-bars-on"]')?.scrollIntoView({ block: 'center' }),
      );
      await sleep(400);
      await shot(a, 'settings-vi');
      await a.openPanel(false);
      return 'shot';
    });
  },
};
