// The network goes and comes back (docs/specs/mmo.md §9.5): a short dip, a wifi switch, a long outage past the
// session timeout and the ticket's life, and a sleeping tab. After each, the hero must see the other player and the
// monsters again by themselves, without leaving the zone. The faults are the debug kit's `__debug.net` (the socket is
// held silent, closed, or every socket and fetch fails) and Chrome's own page freeze.
import { seeOther, untilTrue } from '../lib/page.mjs';

/** Seconds the world may take to come back after the network does. */
const BACK_WITHIN_S = 10;

/** What `p` sees: other players and monsters in the probe, and the net state. */
async function seen(p, other) {
  const pr = await p.probe();
  const mobs = pr.mobs ?? [];
  return {
    players: mobs.filter((m) => m.kind === 'player' && m.name.includes(other)).length,
    monsters: mobs.filter((m) => m.kind === 'monster').length,
    netState: pr.netState,
    netClose: pr.netClose,
    reconnects: pr.reconnects ?? 0,
    tick: pr.tick,
  };
}

/** Waits until `p` sees `other` and at least one monster again, with the socket running; the seconds it took. */
async function back(c, p, other, { from = Date.now(), within = BACK_WITHIN_S } = {}) {
  let last = null;
  try {
    await untilTrue(
      `${p.name} to see ${other} and the monsters again`,
      async () => {
        last = await seen(p, other);
        return last.players > 0 && last.monsters > 0 && last.netState === 3;
      },
      { timeoutMs: within * 1000, everyMs: 250 },
    );
  } catch (e) {
    throw new Error(`${e.message}; last probe ${JSON.stringify(last)}`);
  }
  return { secs: (Date.now() - from) / 1000, ...last };
}

export default {
  title: 'The network drops and comes back: the hero sees the other players and the monsters again by themselves.',
  async run(c) {
    let a;
    let b;
    let other;
    const keepMonsters = async () => {
      const me = await a.probe();
      if ((me.mobs ?? []).some((m) => m.kind === 'monster')) return;
      await c.debug.op(a.id, 'spawn', { monster: 'bristlehog', level: 1, count: 3, x: me.x + 7, z: me.z + 2 });
    };

    await c.step('Two heroes in hearthmere see each other; monsters stand by A', async ({ shot }) => {
      [a, b] = await Promise.all([c.newPlayer({ name: 'Ada' }), c.newPlayer({ name: 'Bex' })]);
      other = b.character.name;
      await seeOther(a, other);
      await seeOther(b, a.character.name);
      await c.debug.op(a.id, 'god', { on: true });
      await keepMonsters();
      const s = await back(c, a, other);
      await shot(a, 'before');
      return `A sees ${s.players} of B and ${s.monsters} monsters`;
    });

    const fault = async (title, op, ms, label) => {
      await c.step(title, async ({ shot }) => {
        await keepMonsters();
        await back(c, a, other);
        await a.dbg((d, x) => d.net(x.op, x.ms), { op, ms });
        await c.sleep(ms + 250);
        const s = await back(c, a, other, { from: Date.now() });
        await seeOther(b, a.character.name);
        // The hero still walks: the prediction agrees with the server again.
        const p0 = await a.probe();
        await a.walkTo(p0.x + 3, p0.z, { within: 1, timeoutMs: 10_000 });
        await shot(a, label);
        return `back in ${s.secs.toFixed(1)} s: ${s.players} of B, ${s.monsters} monsters, ${s.reconnects} reconnects`;
      });
    };

    await fault('A short dip (3 s): the socket stays open but silent', 'stall', 3_000, 'dip');
    await fault('A wifi switch: the socket closes at once', 'drop', 0, 'switch');
    await fault('A long silence (15 s), past the server session timeout', 'stall', 15_000, 'silence');
    await fault('Offline for 45 s: no socket, no fetch, the ticket expires', 'offline', 45_000, 'offline');

    await c.step('A sleeping tab (20 s, the page frozen by Chrome)', async ({ shot }) => {
      await keepMonsters();
      await back(c, a, other);
      const cdp = await a.context.newCDPSession(a.page);
      await cdp.send('Page.setWebLifecycleState', { state: 'frozen' });
      await c.sleep(20_000);
      await cdp.send('Page.setWebLifecycleState', { state: 'active' });
      const s = await back(c, a, other, { from: Date.now() });
      await seeOther(b, a.character.name);
      await shot(a, 'woken');
      return `back in ${s.secs.toFixed(1)} s: ${s.players} of B, ${s.monsters} monsters, ${s.reconnects} reconnects`;
    });
  },
};
