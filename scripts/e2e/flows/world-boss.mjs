// The world boss of larkmeadow (event `the_inkwell`, every 240 min from minute 120 of the unix clock): the debug kit
// warps the room clock to the minute of the 20 minute warning, then into the window; the event raises the boss in the
// spill basin (told by its `inkwell` figure) and a geared pair kills it.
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

    // The warning is raised on the minute `warn_min` before a scheduled start, so the warp lands inside that minute.
    const now = Date.now();
    let start = now - (now % PERIOD) + OFFSET;
    if (start - WARN < now) start += PERIOD;

    await c.step(
      'Time warp to 20 minutes before the next the_inkwell window; the boss warning shows',
      async ({ shot }) => {
        const ms = start - WARN + 5_000 - now;
        await c.debug.op(a.id, 'warp', { ms });
        await Promise.all([a, b].map((p) => p.waitFor('s.endgame && s.endgame.bossWarning', 20_000)));
        await shot(a, 'warning');
        return `warped ${(ms / 3_600_000).toFixed(2)} h; both heroes see the 20 minute warning`;
      },
    );

    let boss;
    await c.step(
      'Both heroes go to the spill basin; warp into the window; the event boss rises there',
      async ({ shot }) => {
        await Promise.all([a, b].map((p) => c.debug.op(p.id, 'teleportArea', { area: 'spill_basin' })));
        await c.sleep(1500);
        const quiet = new Set((await a.probe()).mobs.filter((m) => m.archetype === 'inkwell').map((m) => m.slot));
        c.assert(quiet.size === 0, 'no inkwell boss before the window');
        await c.debug.op(a.id, 'warp', { ms: WARN });
        boss = await untilTrue(
          'the event boss in view',
          async () => (await a.probe()).mobs.find((m) => m.archetype === 'inkwell') ?? null,
          { timeoutMs: 30_000 },
        );
        await shot(a, 'boss');
        return `the_inkwell boss in slot ${boss.slot}, rose by the event`;
      },
    );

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
