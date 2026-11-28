// A duel in hearthmere's training ground: A challenges B, B accepts, they fight until it ends, both are alive and the
// phase returns to none. The skills are cast through the real hotbar.
import { seeOther, stores, untilTrue } from '../lib/page.mjs';

export default {
  title: 'Two geared accounts duel: challenge, accept, countdown, fight, the duel ends.',
  async run(c) {
    let a;
    let b;
    await c.step('Two accounts at level 30 with gear; the debug kit sends both to larkmeadow (hearthmere is a safe zone)', async ({ shot }) => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria', preset: 'lvl30-geared' }),
        c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared' }),
      ]);
      // Same landing point for both, so they meet.
      await Promise.all([a, b].map((p) => c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 })));
      await Promise.all([a, b].map((p) => p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000)));
      const other = await seeOther(a, b.character.name);
      await seeOther(b, a.character.name);
      await shot(a, 'arena');
      return `${a.character.name} sees ${other.name}`;
    });

    await c.step('A challenges B to a duel; B sees the offer and accepts', async ({ shot }) => {
      const them = await seeOther(a, b.character.name);
      await a.send({ kind: 'pvp', op: 1, a: them.slot });
      await b.waitFor('s.social.duelOffer', 15_000);
      await shot(b, 'offer');
      await stores(b, (s) => s.social.answerDuel(true));
      await a.waitFor('s.social.pk.duelPhase !== 0', 15_000);
      await shot(a, 'countdown');
      return `phase ${(await a.snap()).social.pk.duelPhase}`;
    });

    await c.step('Both fight with the hotbar until the duel ends', async ({ shot }) => {
      const aim = async (p, other) => {
        const o = await seeOther(p, other.character.name);
        await p.target(o.slot);
        return o;
      };
      await untilTrue('the fight phase', async () => (await a.snap()).social.pk.duelPhase >= 2, { timeoutMs: 30_000, everyMs: 500 }).catch(() => {});
      let mid = false;
      const t0 = Date.now();
      while (Date.now() - t0 < 90_000) {
        const sa = await a.snap();
        if (sa.social.pk.duelPhase === 0) break;
        await Promise.all([aim(a, b).then(() => a.cast(0)), aim(b, a).then(() => b.cast(0))]).catch(() => {});
        if (!mid && Date.now() - t0 > 6_000) {
          await shot(a, 'fight');
          mid = true;
        }
        await c.sleep(700);
      }
      const sa = await a.snap();
      const sb = await b.snap();
      c.assert(sa.social.pk.duelPhase === 0 && sb.social.pk.duelPhase === 0, `the duel did not end (phase ${sa.social.pk.duelPhase})`);
      await shot(a, 'after');
      await shot(b, 'after');
      return `ended after ${Math.round((Date.now() - t0) / 1000)} s; hp A ${Math.round(sa.hud.hp)}, B ${Math.round(sb.hud.hp)}`;
    });
  },
};
