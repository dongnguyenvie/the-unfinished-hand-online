// The Strider's three branches as a player sees them (docs/content/skill-effects.md §4.12, issue #403): the Needle's
// thread, the Wind-Bow's paper and air, the Bramble's cords, traps and venom, the legs of a hero that runs one way and
// faces another, and all of it as a second player sees it. The harness and its variables: lib/class-fx.mjs.
//
//   pnpm e2e strider-fx --out .local/strider-fx
//   E2E_PHONE=1 pnpm e2e strider-fx --out .local/strider-fx-phone      844x390 with touch
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { audio, clear, spawn } from '../lib/audio.mjs';
import { classFx } from '../lib/class-fx.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';

const BRANCHES = JSON.parse(readFileSync(join(ROOT, 'content/branches.json'), 'utf8'));
const branch = (id) => BRANCHES.findIndex((b) => b.id === id);

export default classFx({
  cls: 'strider',
  requires: 'thread_through',
  title: "The Strider's branches: needle and thread, paper and air, thorns and venom, in pictures.",
  async steps(c, k) {
    const { row, node, bar, mob, film, next, hero, build } = k;
    await k.start('strider-needle');
    const p = k.p;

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
      const [x, z] = [k.at.x, k.at.z];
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

    /** The camera of `who` as far out as `far` metres. */
    const zoom = (far, who = p) => who.dbg((d, f) => d.camera(0.75, f, 0.12), far);
    /** The build with `keys` on slots 1 and on, on a clean field, seen from `far`. */
    const wind = async (far, ...keys) => {
      await next();
      await build('strider-wind');
      for (let i = 0; i < keys.length; i++) await bar(i + 1, keys[i]);
      await zoom(far);
      await k.ready();
    };
    /** `keys` held for `ms`, one after the other. */
    const hold = async (who, ...legs) => {
      for (const [key, ms] of legs) {
        await who.page.keyboard.down(key);
        await sleep(ms);
        await who.page.keyboard.up(key);
      }
    };

    await c.step('Wind-Bow: Folded Arrow out, hanging and back, twice', async () => {
      await wind(21, 'folded_arrow');
      const m = await dummy(-4, -2.6);
      await p.target(m.slot);
      await sleep(400);
      await k.ready();
      await clear(p);
      const a = await film(
        'fold',
        [150, 520, 660, 850, 1000, 1300, 1700, 1850, 2000, 2150, 2300, 2700, 3200, 3600, 3800, 4200],
        () => k.cast(1),
      );
      const { heard } = await audio(p);
      return `${a} (wind:back heard ${heard['wind:back'] ?? 0} times)`;
    });

    await c.step('Wind-Bow: Folded Arrow comes back where the archer has moved to', async () => {
      await wind(21, 'folded_arrow');
      const m = await dummy(-4, -2.6);
      await p.target(m.slot);
      await sleep(400);
      await k.ready();
      const a = await film('fold-moved', [700, 1100, 1500, 1750, 1950, 2100, 2250, 2400, 2700], async () => {
        await k.cast(1);
        await sleep(650);
        await hold(p, ['KeyS', 800]);
      });
      return a;
    });

    await c.step('Wind-Bow: Run the Wind while running, then standing', async () => {
      await wind(10, 'run_wind');
      const a = await film('run', [150, 350, 550, 800, 1100, 1500, 1900, 2600, 3200], async () => {
        await k.cast(1);
        await sleep(300);
        await hold(p, ['KeyD', 900], ['KeyS', 800]);
      });
      return a;
    });

    await c.step('Wind-Bow: Piercing Shot with Twin Draw', async () => {
      await wind(14, 'piercingshot');
      const m = await dummy(4, 0);
      await dummy(6.5, 0.1);
      await p.target(m.slot);
      await sleep(400);
      await k.fill(40);
      return film('pierce', [250, 550, 800, 880, 950, 1050, 1150, 1300, 1500], () => k.cast(1));
    });

    await c.step('Wind-Bow: Hundred Arrows', async () => {
      await wind(18, 'hundredarrows');
      for (let i = 0; i < 4; i++) await dummy(4 * Math.cos(i * 1.7), 4 * Math.sin(i * 1.7));
      await sleep(400);
      await k.ready();
      return film('hundred', [250, 600, 900, 1400, 2100, 2800, 3500], () => k.cast(1));
    });

    await c.step('Wind-Bow: a loaded shot after a long run', async () => {
      await wind(11, 'piercingshot');
      await clear(p);
      await hold(p, ['KeyD', 1700], ['KeyA', 1700], ['KeyD', 900], ['KeyA', 900]);
      const at = await p.probe();
      const { heard } = await audio(p);
      const a = await film('loaded', [100], async () => {});
      return `${a} (loadedShot ${at.loadedShot}; wind:loaded heard ${heard['wind:loaded'] ?? 0} times)`;
    });

    /** A Strider who learned what the build lacks: Longdraw, Hawk's Eye and the Held Fold. */
    let cass = null;
    const archer = async () => {
      if (cass) return cass;
      cass = await hero('Cass');
      await c.debug.op(cass.id, 'god', { on: true });
      await cass.dbg((d, to) => d.stores().economy.chooseBranches(to), { main: branch('wind_bow'), second: -1 });
      await sleep(800);
      const keys = ['quickshot', 'piercingshot', 'folded_arrow', 'run_wind', 'longdraw', 'hawkseye'];
      const learn = keys.flatMap((key) => Array(5).fill(node(key)));
      for (const id of [...learn, node('folded_arrow') + 1, node('folded_arrow') + 3, node('longdraw') + 1]) {
        await cass.dbg((d, at) => d.stores().economy.learnSkill(at), id);
        await sleep(150);
      }
      const keysOn = ['longdraw', 'hawkseye', 'folded_arrow', 'run_wind', 'piercingshot'];
      for (let i = 0; i < keysOn.length; i++) await bar(i + 1, keysOn[i], cass);
      const held = await cass.dbg((d) => d.stores().economy.bar.value.slice(1, 6));
      c.assert(
        keysOn.every((key, i) => held[i] === row(key)),
        `the bar holds ${held}`,
      );
      return cass;
    };

    /** Full life and no cooldowns, and Breath for a cast: a Wind-Bow's quiver fills only on the run. Back to (x, z). */
    const refill = async (who, x, z, least = 45) => {
      await c.debug.op(who.id, 'heal');
      for (let i = 0; i < 14 && (await who.snap()).hud.mana < least; i++)
        await hold(who, [i & 1 ? 'KeyS' : 'KeyW', 700]);
      await c.debug.op(who.id, 'teleport', { x, z });
      await k.ready(who);
      await sleep(900);
    };

    await c.step("Wind-Bow: Longdraw, Hawk's Eye and the Held Fold", async () => {
      const a = await archer();
      await zoom(21, a);
      const [x, z] = [-36, -130];
      await c.debug.op(p.id, 'teleport', { x: x - 40, z });
      await c.debug.op(a.id, 'teleport', { x, z });
      await sleep(1500);
      const m = await spawn(c, a, { monster: 'sproutling', rank: 2, level: 60, x: x + 6, z });
      await a.target(m.slot);
      await sleep(400);
      await refill(a, x, z);
      await a.target(m.slot);
      const long = await film('longdraw', [200, 500, 780, 920, 980, 1060, 1200, 1400], () => k.cast(1, a), a);
      await sleep(900);
      await k.ready(a);
      const eye = await film('hawkseye', [350, 500, 900, 2000], () => k.cast(2, a), a);
      await sleep(900);
      // Fresh ground, and the foe to the left, so that the far end is on the picture.
      await refill(a, x - 64, z);
      const far = await spawn(c, a, { monster: 'sproutling', rank: 2, level: 60, x: x - 71, z: z - 3 });
      await a.target(far.slot);
      const fold = await film(
        'heldfold',
        [700, 1100, 1700, 2400, 3000, 3350, 3550, 3750, 3950],
        async () => {
          // Walking from before the cast keeps it waiting; a second of standing calls it home.
          await a.page.keyboard.down('KeyS');
          await k.cast(3, a);
          await sleep(500);
          await a.page.keyboard.up('KeyS');
          await hold(a, ['KeyW', 800], ['KeyS', 600]);
        },
        a,
      );
      return [long, eye, fold].join(', ');
    });

    for (const foe of [false, true]) {
      await c.step(`Wind-Bow: ${foe ? "an enemy's" : "a stranger's"} arrows and air`, async () => {
        const a = await archer();
        // The start ground: open, and where a duel is fought.
        [k.at.x, k.at.z] = [k.ground.x, k.ground.z];
        await k.home();
        await zoom(18);
        const [x, z] = [k.at.x, k.at.z];
        // Where the other stands: east of the hero, so what it casts flies west across the picture.
        let stand;
        let aim;
        if (foe) {
          // Untouchable players are in no list of rivals: a duellist in god mode would be drawn as a stranger.
          await c.debug.op(a.id, 'god', { on: false });
          await c.debug.op(p.id, 'god', { on: false });
          const { me } = await k.duel(a);
          aim = me.slot;
          stand = [k.ground.x + 2, k.ground.z];
        } else {
          stand = [x + 3, z - 1];
          await c.debug.op(a.id, 'teleport', { x: stand[0], z: stand[1] });
          await sleep(1500);
          const m = await dummy(-3, -2);
          await sleep(600);
          const seen = (await a.probe()).mobs
            .filter((e) => e.kind === 'monster')
            .sort((l, r) => Math.hypot(l.x - m.x, l.z - m.z) - Math.hypot(r.x - m.x, r.z - m.z))[0];
          aim = seen.slot;
        }
        const name = foe ? 'enemy' : 'stranger';
        const shot = async (slot, label, times) => {
          if (foe) await c.debug.op(p.id, 'heal');
          await refill(a, ...stand);
          await a.target(aim);
          const out = await film(`${name}-${label}`, times, () => k.cast(slot, a));
          await sleep(700);
          return out;
        };
        const out = [
          await shot(2, 'eye-run', [500, 1000]),
          await shot(4, 'run', [500, 900]),
          await shot(1, 'longdraw', [400, 750, 950, 1050, 1200]),
          await shot(3, 'fold', [700, 1100, 1500, 1900, 2200]),
          await shot(5, 'pierce', [450, 780, 840, 900, 980]),
        ];
        if (foe) await c.debug.op(p.id, 'god', { on: true });
        await c.debug.op(a.id, 'god', { on: true });
        return out.join(', ');
      });
    }

    await c.step('Wind-Bow: running one way while shooting the other', async () => {
      await wind(7);
      const out = [];
      // The foe is east, to the right: up the screen is across the line to it, left is away from it.
      for (const [name, key, dx, dz] of [
        ['legs-aside', 'KeyW', 5, -1],
        ['legs-back', 'KeyA', 3, 0],
        ['legs-aside-down', 'KeyS', 5, 1],
      ]) {
        await next();
        const m = await dummy(dx, dz);
        await p.target(m.slot);
        await sleep(500);
        await k.ready();
        out.push(
          await film(name, [450, 560, 650, 740, 830, 920, 1010, 1100], async () => {
            await p.page.keyboard.down(key);
            for (let i = 0; i < 3; i++) {
              await k.cast(0);
              await sleep(360);
            }
            await p.page.keyboard.up(key);
          }),
        );
        await sleep(600);
      }
      await zoom(12);
      return out.join(', ');
    });

    // The Bramble -----------------------------------------------------------------------------------------------
  },
});
