// The Strider's three branches as a player sees them (docs/content/skill-effects.md §4.10, issue #403): the Needle's
// thread, the Wind-Bow's paper and air, the Bramble's cords, traps and venom, the legs of a hero that runs one way and
// faces another, and all of it as a second player sees it. The screens and settings are lib/class-fx.mjs' own.
//
//   pnpm e2e strider-fx --out .local/strider-fx
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { audio, clear, spawn } from '../lib/audio.mjs';
import { classFx, node, row } from '../lib/class-fx.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';

const BRANCHES = JSON.parse(readFileSync(join(ROOT, 'content/branches.json'), 'utf8'));
const branch = (id) => BRANCHES.findIndex((b) => b.id === id);

export default classFx({
  cls: 'strider',
  needs: 'thread_through',
  title: "The Strider's branches: needle and thread, paper and air, thorns and venom, in pictures.",
  async steps(c, k) {
    const { SCREEN, MESH, bar, mob, film, next, hero, build } = k;
    let p;

    await c.step('A level 60 Strider in god mode on open ground', async () => {
      p = await hero('Aria');
      await c.debug.op(p.id, 'god', { on: true });
      await build('strider-needle');
      await next();
      return `${SCREEN.width}x${SCREEN.height}, meshfigs ${MESH ?? 'default'}`;
    });

    // The Needle ------------------------------------------------------------------------------------------------

    /** Foes of the pictures: elite, so they outlast them. */
    const dummy = (dx, dz, more = {}) => mob(dx, dz, { rank: 2, ...more });
    /** The build with `keys` on slots 1 and on, on a clean field. */
    const needle = async (...keys) => {
      await next();
      await build('strider-needle');
      for (let i = 0; i < keys.length; i++) await bar(i + 1, keys[i]);
      await k.ready();
    };

    await c.step('Needle: Thread Through, the stroke, the trailing thread and the stitches', async () => {
      await needle('thread_through');
      const out = [];
      for (const [name, dx, dz] of [
        ['thread', 3.2, 0],
        ['thread-slant', 2.8, 2],
      ]) {
        await k.home();
        const m = await dummy(dx, dz);
        await p.target(m.slot);
        await sleep(300);
        await k.ready();
        out.push(await film(name, [80, 160, 240, 330, 450, 600, 780, 1100], () => k.cast(1)));
        await sleep(900);
      }
      return out.join(', ');
    });

    await c.step('Needle: Twin Cut', async () => {
      await needle();
      await bar(0, 'twincut');
      const m = await dummy(1.4, 0);
      await p.target(m.slot);
      await sleep(500);
      return film('twincut', [80, 170, 240, 300, 370, 450, 560], () => k.cast(0));
    });

    await c.step('Needle: Shadow Fang on foes that are not open', async () => {
      await needle('shadowfang');
      const m = await dummy(1.6, 0);
      await dummy(1.5, 0.9);
      await dummy(1.5, -0.9);
      await p.target(m.slot);
      await k.fill(30);
      return film('fang-spread', [100, 220, 300, 380, 460, 600, 800], () => k.cast(1));
    });

    await c.step('Needle: Smoke Pouch, then Shadow Fang into the Opening', async () => {
      await needle('shadowfang', 'smokepouch');
      const m = await dummy(1.6, 0);
      await dummy(0, 2.2);
      await p.target(m.slot);
      await k.fill(60);
      const a = await film('smoke', [200, 350, 500, 700, 1000], () => k.cast(2));
      await p.target(m.slot);
      const open = await p.probe();
      const b = await film('fang-open', [100, 220, 300, 380, 460, 560, 700, 950], () => k.cast(1));
      return `${a}, ${b} (target ${m.slot}, open: ${JSON.stringify(open.openings)})`;
    });

    await c.step('Needle: an Opening after a foe has struck', async () => {
      await needle('thread_through');
      const m = await dummy(1.5, 0, { monster: 'cragling' });
      await clear(p);
      await p.target(m.slot);
      const until = Date.now() + 30_000;
      let seen = null;
      while (Date.now() < until && !seen) {
        const at = await p.probe();
        if (at.openings?.length) seen = at.openings;
        else await sleep(60);
      }
      await k.ready();
      const a = await film('after-blow', [60, 200, 330, 500, 750], () => k.cast(1));
      const { heard } = await audio(p);
      return `${a} (open: ${JSON.stringify(seen)}; needle:open heard ${heard['needle:open'] ?? 0} times)`;
    });

    /** The second player, made by the first step that needs it. */
    let q = null;
    await c.step('Needle: Hook and Line, with Taut Line', async () => {
      // The builds have no Hook: a fresh Strider chooses the branch and learns it with its Taut Line.
      q = await hero('Bryn');
      await c.debug.op(q.id, 'god', { on: true });
      await q.dbg((d, to) => d.stores().economy.chooseBranches(to), { main: branch('needle'), second: -1 });
      await sleep(800);
      // The Hook opens only after points in the rows before it.
      const learn = ['twincut', 'shadowfang', 'smokepouch', 'grapple'].flatMap((key) => Array(5).fill(node(key)));
      for (const id of [...learn, node('grapple') + 1, node('grapple') + 3]) {
        await q.dbg((d, at) => d.stores().economy.learnSkill(at), id);
        await sleep(150);
      }
      await bar(1, 'grapple', q);
      await bar(2, 'thread_through', q);
      const held = await q.dbg((d) => d.stores().economy.bar.value[1]);
      c.assert(held === row('grapple'), `the bar holds skill ${held}, not the Hook`);
      // Open ground, and the first player out of the way.
      const [x, z] = [-36, -130];
      await c.debug.op(p.id, 'teleport', { x: x - 30, z });
      await c.debug.op(q.id, 'teleport', { x, z });
      await sleep(1500);
      const m = await spawn(c, q, { monster: 'sproutling', rank: 2, level: 60, x: x + 5, z: z + 0.4 });
      await q.target(m.slot);
      await sleep(300);
      await k.ready(q);
      const from = await q.probe();
      const a = await film('hook', [150, 250, 330, 420, 520, 620, 750, 900, 1600], () => k.cast(1, q), q);
      const to = await q.probe();
      const where = (e) => `${e.x.toFixed(1)},${e.z.toFixed(1)}`;
      return `${a} (hero ${where(from)} to ${where(to)}; foe at ${where(m)})`;
    });

    await c.step("Needle: Shadow Fang's three cuts, spread and then all into an Opening", async () => {
      // The Strider of the step before has no fork on Shadow Fang: three cuts.
      await bar(1, 'shadowfang', q);
      await bar(2, 'smokepouch', q);
      const [x, z] = [-100, -130];
      await c.debug.op(q.id, 'teleport', { x, z });
      await sleep(1500);
      const foes = [];
      for (const dz of [0, 1, -1]) {
        foes.push(await spawn(c, q, { monster: 'sproutling', rank: 2, level: 60, x: x + 1.7, z: z + dz }));
      }
      await q.target(foes[0].slot);
      await sleep(400);
      await k.ready(q);
      const a = await film('cuts-spread', [220, 300, 380, 460, 600], () => k.cast(1, q), q);
      await sleep(1700);
      await k.ready(q);
      await k.cast(2, q);
      await sleep(600);
      await q.target(foes[0].slot);
      const open = (await q.probe()).openings;
      const b = await film('cuts-open', [220, 300, 380, 460, 600, 800], () => k.cast(1, q), q);
      return `${a}, ${b} (target ${foes[0].slot}, open: ${JSON.stringify(open)})`;
    });

    await c.step('Needle: Nightfall', async () => {
      await needle('nightfall');
      for (let i = 0; i < 4; i++) await dummy(3 * Math.cos(i * 1.6), 3 * Math.sin(i * 1.6));
      await sleep(400);
      return film('nightfall', [100, 280, 400, 500, 650, 850, 1200, 1700], () => k.cast(1));
    });

    await c.step("Needle: a stranger's thread and dusk, then an enemy's", async () => {
      await next();
      q ??= await hero('Bryn');
      await build('strider-needle', q);
      // Untouchable players are in no list of rivals: a duellist in god mode would be drawn as a stranger.
      await c.debug.op(q.id, 'god', { on: false });
      await bar(1, 'thread_through', q);
      await bar(2, 'nightfall', q);
      await bar(3, 'shadowfang', q);
      const [x, z] = [k.AT.x, k.AT.z];
      await c.debug.op(q.id, 'teleport', { x: x - 1.5, z: z - 1.5 });
      await sleep(1500);
      const m = await dummy(2, -1.5);
      await sleep(600);
      const seen = (await q.probe()).mobs
        .filter((e) => e.kind === 'monster')
        .sort((a, b) => Math.hypot(a.x - m.x, a.z - m.z) - Math.hypot(b.x - m.x, b.z - m.z))[0];
      await q.target(seen.slot);
      await k.ready(q);
      const a = await film('stranger-thread', [150, 300, 450, 650], () => k.cast(1, q));
      await sleep(900);
      await k.ready(q);
      const b = await film('stranger-nightfall', [350, 600, 900], () => k.cast(2, q));
      await sleep(900);
      await c.debug.op(p.id, 'god', { on: false });
      const { me } = await k.duel(q);
      await q.target(me.slot);
      await k.ready(q);
      const d = await film('enemy-thread', [150, 300, 450, 650, 800], () => k.cast(1, q));
      await sleep(900);
      await c.debug.op(p.id, 'heal');
      await k.ready(q);
      const e = await film('enemy-nightfall', [350, 600, 900, 1300], () => k.cast(2, q));
      await c.debug.op(p.id, 'god', { on: true });
      return [a, b, d, e].join(', ');
    });

    // The Wind-Bow ----------------------------------------------------------------------------------------------

    // The Bramble -----------------------------------------------------------------------------------------------
  },
});
