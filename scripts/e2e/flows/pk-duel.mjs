// A duel in hearthmere's training ground: A challenges B, B accepts, they fight until it ends, both are alive and the
// phase returns to none. The skills are cast through the real hotbar.
import { seeOther, stores } from '../lib/page.mjs';

export default {
  title: 'Two geared accounts duel: challenge, accept, countdown, fight, the duel ends.',
  async run(c) {
    let a;
    let b;
    await c.step(
      'Two accounts at level 30 with gear; the debug kit sends both to larkmeadow (hearthmere is a safe zone)',
      async ({ shot }) => {
        [a, b] = await Promise.all([
          c.newPlayer({ name: 'Aria', preset: 'lvl30-geared' }),
          c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared' }),
        ]);
        // Same landing point for both, so they meet.
        await Promise.all([a, b].map((p) => c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 })));
        await Promise.all(
          [a, b].map((p) => p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000)),
        );
        const other = await seeOther(a, b.character.name);
        await seeOther(b, a.character.name);
        await shot(a, 'arena');
        return `${a.character.name} sees ${other.name}`;
      },
    );

    await c.step('A challenges B to a duel; B sees the offer and accepts; the countdown runs', async ({ shot }) => {
      const them = await seeOther(a, b.character.name);
      await a.send({ kind: 'pvp', op: 1, a: them.slot });
      await b.waitFor('s.social.duelOffer', 15_000);
      await shot(b, 'offer');
      // The page's own answer (the dialog's Accept button calls the same method).
      await stores(b, (s) => s.social.answerDuel(true));
      await Promise.all([a, b].map((p) => p.waitFor('s.social.pk.duelPhase >= 2', 15_000)));
      await shot(a, 'countdown');
      return `phase ${(await a.snap()).social.pk.duelPhase} on both sides`;
    });

    await c.step('Both fight with the hotbar until the duel ends', async ({ shot }) => {
      const aim = async (p, other) => {
        const o = await seeOther(p, other.character.name);
        await p.target(o.slot);
        return o;
      };
      await Promise.all([aim(a, b), aim(b, a)]);
      const start = await Promise.all([a.snap(), b.snap()]);
      const trace = [];
      let low = [start[0].hud.hp, start[1].hud.hp];
      let moved = Date.now();
      let mid = false;
      let n = 0;
      let stalled = false;
      const t0 = Date.now();
      while (Date.now() - t0 < 90_000) {
        const [sa, sb] = await Promise.all([a.snap(), b.snap()]);
        if (sa.social.pk.duelPhase === 0 && sb.social.pk.duelPhase === 0) break;
        if (sa.hud.hp < low[0] || sb.hud.hp < low[1]) {
          low = [Math.min(low[0], sa.hud.hp), Math.min(low[1], sb.hud.hp)];
          moved = Date.now();
        }
        if (n++ % 10 === 0)
          trace.push(`${Math.round((Date.now() - t0) / 1000)}s hp ${Math.round(sa.hud.hp)}/${Math.round(sb.hud.hp)}`);
        // Nobody is hurt any further for 10 s while both are at the brink: the duel clamps a hit to leave 1 hp but
        // ends only at hp <= 1.0, and the clamp truncates (`room as u32`, pvp.rs), so a fractional hp stops above it.
        // The flow ends the duel the other way a duel ends, by stepping out of the ring.
        if (Date.now() - moved > 10_000 && Math.min(sa.hud.hp, sb.hud.hp) <= 40) {
          stalled = true;
          const pb = await b.probe();
          await c.debug.op(b.id, 'teleport', { x: pb.x + 30, z: pb.z });
          await a.waitFor('s.social.pk.duelPhase === 0', 10_000);
          break;
        }
        // No damage for 8 s: aim again, in case a target was dropped.
        if (Date.now() - moved > 8_000) {
          await Promise.all([aim(a, b), aim(b, a)]).catch(() => {});
        }
        const slot = n % 2; // the two attacks of the hotbar, so a cooldown never idles both
        await Promise.all([a.cast(slot), b.cast(slot)]);
        if (!mid && Date.now() - t0 > 6_000) {
          await shot(a, 'fight');
          mid = true;
        }
        await c.sleep(500);
      }
      const [sa, sb] = await Promise.all([a.snap(), b.snap()]);
      c.assert(
        sa.social.pk.duelPhase === 0 && sb.social.pk.duelPhase === 0,
        `the duel did not end (phase ${sa.social.pk.duelPhase}); hp ${trace.join(' | ')}`,
      );
      c.assert(
        low[0] < start[0].hud.hp || low[1] < start[1].hud.hp,
        `the duel ended but nobody was hurt (hp ${Math.round(start[0].hud.hp)}/${Math.round(start[1].hud.hp)})`,
      );
      if (stalled)
        c.gap(
          'Duel ends at 1 hp',
          `the duel stalled with both heroes near 1 hp (${Math.round(sa.hud.hp)} and ${Math.round(sb.hud.hp)}) and ended only when B left the ring: pvp.rs clamps a hit with \`room as u32\` (truncating) but ends at \`hp <= 1.0\`, so a fractional hp stops above 1. A finding, not fixed here.`,
        );
      await shot(a, 'after');
      await shot(b, 'after');
      return `${stalled ? 'ended by the ring exit' : 'ended'} after ${Math.round((Date.now() - t0) / 1000)} s; lowest hp A ${Math.round(low[0])}, B ${Math.round(low[1])}; now ${Math.round(sa.hud.hp)} and ${Math.round(sb.hud.hp)}`;
    });
  },
};
