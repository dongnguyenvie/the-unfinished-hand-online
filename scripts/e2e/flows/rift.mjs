// A rift from the tier statue: a tier 3 hero with a keystone opens a rift in the town, arrives in the rift zone with a
// timer, kills a monster there and leaves.
import { stores, untilTrue } from '../lib/page.mjs';

export default {
  title: 'A level 60 hero at world tier 3 opens a rift with a keystone, fights inside and leaves.',
  async run(c) {
    let a;
    let home;
    await c.step('Level 60 hero at world tier 3 (preset lvl60-tier3), in hearthmere', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria', preset: 'lvl60-tier3' });
      await c.debug.op(a.id, 'setKeystone', { level: 3 });
      home = (await a.snap()).zone.key;
      const s = await a.waitFor('s.endgame && s.endgame.tierOpen >= 3', 15_000);
      await shot(a, 'town');
      return `zone ${home}, tier ${s.endgame.tier}, tier open ${s.endgame.tierOpen}`;
    });

    await c.step('Open the rift panel at the statue and open a rift with the keystone', async ({ shot }) => {
      await a.openPanel('rift');
      await shot(a, 'panel');
      await stores(a, (s) => s.endgame.openRift(true));
      await a.waitFor(`s.zone.key !== '${home}' && s.probe && s.probe.tick > 0`, 45_000);
      await a.waitFor('s.endgame.riftSeconds > 0', 15_000).catch(() => {});
      const s = await a.snap();
      await shot(a, 'inside');
      return `zone ${s.zone.key}, rift level ${s.endgame.riftLevel}, ${s.endgame.riftSeconds} s left`;
    });

    await c.step('Kill a monster inside the rift', async ({ shot }) => {
      const before = new Set((await a.probe()).mobs.map((m) => m.slot));
      await c.debug.op(a.id, 'spawn', { monster: 'sproutling', level: 40 });
      const mob = await untilTrue(
        'the spawned monster in view',
        async () => (await a.probe()).mobs.find((m) => m.kind === 'monster' && !before.has(m.slot)) ?? null,
      );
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
      return `monster in slot ${mob.slot} died; rift ${(await a.snap()).endgame.riftPercent}%`;
    });

    await c.step('Leave the rift', async ({ shot }) => {
      await c.debug.op(a.id, 'exitZone');
      await a.waitFor(`s.zone.key === '${home}' && s.probe && s.probe.tick > 0`, 45_000);
      await shot(a, 'outside');
      return `back in ${home}`;
    });
  },
};
