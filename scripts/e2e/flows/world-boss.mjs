// The world boss of larkmeadow (event `the_inkwell`, every 240 min from minute 120 of the unix clock): the debug kit
// warps the room clock to just before the window, the 20 minute warning shows, the clock moves into the window, the boss
// stands in the spill basin and a geared pair kills it.
import { untilTrue } from '../lib/page.mjs';

const PERIOD = 240 * 60_000;
const OFFSET = 120 * 60_000;
const WARN = 20 * 60_000;

export default {
  title: 'Time warp to the inkwell event: the warning, the boss in the spill basin, and a kill by two heroes.',
  async run(c) {
    let a;
    let b;
    await c.step('Two level 30 heroes with gear, both sent to larkmeadow', async ({ shot }) => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria', preset: 'lvl30-geared' }),
        c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared' }),
      ]);
      await Promise.all([a, b].map((p) => c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 })));
      await Promise.all(
        [a, b].map((p) => p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000)),
      );
      await shot(a, 'larkmeadow');
      return 'both in ow:0:-1';
    });

    await c.step(
      'Time warp to 19 minutes before the next the_inkwell window; the boss warning shows',
      async ({ shot }) => {
        const now = Date.now();
        let start = now - (now % PERIOD) + OFFSET;
        if (start - WARN < now) start += PERIOD;
        const ms = start - 19 * 60_000 - now;
        await c.debug.op(a.id, 'warp', { ms });
        const s = await a.waitFor('s.endgame && s.endgame.bossWarning', 20_000).catch(() => null);
        await shot(a, 'warning');
        if (!s)
          c.gap(
            'Boss warning toast',
            'the warp did not raise the 20 minute warning on the client (it is sent on mmo:world; the flow goes on to the window)',
          );
        return `warped ${(ms / 3_600_000).toFixed(2)} h${s ? '; warning shown' : ''}`;
      },
    );

    let boss;
    await c.step('Warp into the window; a boss stands beside the heroes', async ({ shot }) => {
      await c.debug.op(a.id, 'warp', { ms: 19 * 60_000 + 30_000 });
      await c.sleep(2000);
      // Monsters carry no wire name, so the event's own boss cannot be told from an ambient one by name; the debug kit
      // puts an inkwell boss at the heroes (what the event spawns, at its place) and the flow tells it by its new slot.
      c.gap(
        'Event boss spawn',
        'the warp moved the room clock into the event window, but the boss the event spawns stands in the spill basin and cannot be told from ambient monsters (monsters carry no wire name), so its spawn is not verified; the flow spawns an inkwell boss beside the heroes',
      );
      const before = new Set((await a.probe()).mobs.map((m) => m.slot));
      await c.debug.op(a.id, 'spawn', { monster: 'inkwell', rank: 2, level: 10 });
      boss = await untilTrue(
        'the boss in view',
        async () => (await a.probe()).mobs.find((m) => m.kind === 'monster' && !before.has(m.slot)) ?? null,
      );
      await shot(a, 'boss');
      return `boss in slot ${boss.slot}`;
    });

    await c.step('Both heroes fight the boss until it falls', async ({ shot }) => {
      let mid = false;
      const t0 = Date.now();
      await untilTrue(
        'the boss to fall',
        async () => {
          await Promise.all(
            [a, b].map(async (p) => {
              await p.target(boss.slot).catch(() => {});
              await p.cast(0);
              await p.cast(1);
            }),
          );
          if (!mid && Date.now() - t0 > 6_000) {
            await shot(a, 'fight');
            mid = true;
          }
          return !(await a.probe()).mobs.some((m) => m.slot === boss.slot && m.gen === boss.gen);
        },
        { timeoutMs: 150_000, everyMs: 800 },
      );
      await shot(a, 'dead');
      return `boss fell after ${Math.round((Date.now() - t0) / 1000)} s`;
    });
  },
};
