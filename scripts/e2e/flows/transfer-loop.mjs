// Zone changes in a loop (the smooth-play route: Hearthmere, Larkmeadow, Kitefield) with level 30 fights between,
// each change timed from the debug `zone` op to the new zone ticking. God mode is on in the first room only, so the
// hero falls now and then and some ops reach the room while it lies dead: the smooth-play stall of 2026-12-01 (the op
// was refused and dropped, and the runner waited 120 s). A change that has not landed in 30 s fails the flow.
/* global window */
const ROUTE = [
  { zx: 0, zz: 0, area: 'hearthmere_market', fight: ['inkblot', 'wisp', 'puffcap'] },
  { zx: 0, zz: -1, area: 'spill_basin', fight: ['bristlehog', 'cragling', 'shellsnap'], boss: 'inkwell' },
  { zx: 1, zz: -1, area: 'kite_gilt_field', fight: ['scrawlhorn', 'inkblot', 'wisp'] },
];
/** A change slower than this is a stall. */
const STALL_MS = 30_000;

export default {
  title: 'Zone changes in a loop through Hearthmere, Larkmeadow and Kitefield with fights between: none stalls.',
  async run(c) {
    const rounds = Number(process.env.LOOP_ROUNDS ?? 8);
    const fightMs = Number(process.env.LOOP_FIGHT_MS ?? 8000);
    const p = await c.newPlayer({ name: 'Loop', cls: 'tamer', preset: 'lvl30-geared' });

    await c.step(`${rounds} rounds of the route, a fight in each zone`, async () => {
      // The hero's deaths as the page sees them, beside the ops.
      await p.page.evaluate(() => {
        const w = /** @type {any} */ (window);
        w.__falls = 0;
        let was = false;
        setInterval(() => {
          const d = !!globalThis.__debug?.probe()?.dead;
          if (d && !was) w.__falls++;
          was = d;
        }, 50);
      });
      await c.debug.op(p.id, 'god', { on: true });
      const times = [];
      for (let r = 1; r <= rounds; r++) {
        for (const z of ROUTE) {
          const key = `ow:${z.zx}:${z.zz}`;
          if ((await p.snap()).zone.key === key) continue;
          const t0 = Date.now();
          await c.debug.op(p.id, 'zone', { zx: z.zx, zz: z.zz, x: 0, z: 0 });
          try {
            await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, STALL_MS);
          } catch {
            const s = await p.snap();
            throw new Error(
              `round ${r}: no change into ${key} in ${STALL_MS} ms (in ${s.zone.key}, dead ${s.probe?.dead})`,
            );
          }
          times.push(Date.now() - t0);
          await c.debug.op(p.id, 'teleportArea', { area: z.area });
          if (z.boss && r === 1) await c.debug.op(p.id, 'spawn', { monster: z.boss, rank: 2, level: 30, count: 1 });
          for (const monster of z.fight) await c.debug.op(p.id, 'spawn', { monster, rank: 0, level: 30, count: 2 });
          const end = Date.now() + fightMs;
          while (Date.now() < end) {
            await c.debug.op(p.id, 'clearCooldowns', {});
            // A cast can land as the hero falls; the fight goes on.
            await p.target('nearest').catch(() => {});
            await p.cast('mastiff').catch(() => {});
            for (let i = 0; i < 6; i++) await p.cast(i).catch(() => {});
            await c.sleep(400);
          }
        }
      }
      const falls = await p.page.evaluate(() => /** @type {any} */ (window).__falls);
      times.sort((a, b) => a - b);
      const median = times[Math.floor(times.length / 2)];
      return `${times.length} changes, median ${median} ms, worst ${times[times.length - 1]} ms; the hero fell ${falls} times`;
    });
  },
};
