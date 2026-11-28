// A dungeon run: a geared hero goes to hoarwood, the debug kit opens the dungeon behind the nearest door, the hero
// fights a monster inside (the pve zone), then leaves by the exit.
import { untilTrue } from '../lib/page.mjs';

export default {
  title: 'A level 30 hero enters a dungeon, kills a monster in it and walks out.',
  async run(c) {
    let a;
    await c.step('Level 30 hero with gear, sent to hoarwood by the debug kit', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria', preset: 'lvl30-geared' });
      await c.debug.op(a.id, 'zone', { zx: 2, zz: -1 });
      await a.waitFor("s.zone.key === 'ow:2:-1' && s.probe && s.probe.tick > 0", 45_000);
      await shot(a, 'hoarwood');
      return `zone ${(await a.snap()).zone.key}`;
    });

    let outer;
    await c.step(
      'The debug kit opens the dungeon behind the nearest door; the hero arrives in a dungeon zone',
      async ({ shot }) => {
        outer = (await a.snap()).zone.key;
        await c.debug.op(a.id, 'dungeon');
        await a.waitFor(`s.zone.key !== '${outer}' && s.probe && s.probe.tick > 0`, 45_000);
        await c.sleep(1500);
        await shot(a, 'inside');
        return `zone ${outer} to ${(await a.snap()).zone.key}`;
      },
    );

    await c.step('Spawn a sproutling beside the hero and kill it with the hotbar', async ({ shot }) => {
      const before = new Set((await a.probe()).mobs.map((m) => m.slot));
      await c.debug.op(a.id, 'spawn', { monster: 'sproutling', level: 5 });
      const mob = await untilTrue(
        'the spawned monster in view',
        async () => (await a.probe()).mobs.find((m) => m.kind === 'monster' && !before.has(m.slot)) ?? null,
      );
      await a.target(mob.slot);
      await untilTrue(
        'the monster to die',
        async () => {
          await a.target(mob.slot);
          await a.cast(0);
          return !(await a.probe()).mobs.some((m) => m.slot === mob.slot && m.gen === mob.gen);
        },
        { timeoutMs: 40_000, everyMs: 800 },
      );
      await shot(a, 'killed');
      return `${mob.name || 'monster'} (slot ${mob.slot}) died`;
    });

    await c.step('Leave by the exit; the hero is back in the overworld', async ({ shot }) => {
      await c.debug.op(a.id, 'exitZone');
      await a.waitFor(`s.zone.key === '${outer}' && s.probe && s.probe.tick > 0`, 45_000);
      await shot(a, 'outside');
      return `back in ${outer}`;
    });
  },
};
