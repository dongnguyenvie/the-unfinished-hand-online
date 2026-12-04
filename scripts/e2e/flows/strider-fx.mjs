// The Strider's three branches as a player sees them (docs/content/skill-effects.md §4.13, issue #403): the Needle's
// thread, the Wind-Bow's paper and air, the Bramble's cords, traps and venom, the legs of a hero that runs one way and
// faces another, and all of it as a second player sees it. The harness and its variables: lib/class-fx.mjs.
//
//   pnpm e2e strider-fx --out .local/strider-fx
//   E2E_PHONE=1 pnpm e2e strider-fx --out .local/strider-fx-phone      844x390 with touch
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { audio, clear, spawn } from '../lib/audio.mjs';
import { classFx } from '../lib/class-fx.mjs';
import { seeOther } from '../lib/page.mjs';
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

    /** A Bramble hero's bar slots in its build: Thorn Shot, Venom Burst, Snare Trap, Trip Cord, Rain, Dead End. */
    const [SHOT, BURST, SNARE, CORD, RAIN, DEAD] = [0, 1, 2, 3, 4, 5];
    /** Fields no other step has used: a foe left over would take the aim of a trap laid with none picked. */
    const ROADS = [
      [-68, -160],
      [24, -100],
      [92, -92],
      [-68, -96],
      [24, -156],
      [150, -88],
      [-130, -100],
      [-130, -160],
      [92, -150],
      [24, -64],
      [-160, -92],
      [150, -150],
    ];
    let road = 0;
    /** The Bramble's build on a clean field, facing east, seen from `far`. */
    const bramble = async (far) => {
      await k.go(...ROADS[road++ % ROADS.length]);
      await build('strider-bramble');
      await zoom(far);
      await clear(p);
      await hold(p, ['KeyD', 220]);
      await sleep(500);
      const me = await p.probe();
      [k.at.x, k.at.z] = [me.x, me.z];
      await k.ready();
    };
    const heardOf = async (...names) => {
      const { heard } = await audio(p);
      return names.map((n) => `${n}×${heard[n] ?? 0}`).join(', ');
    };
    /** Presses `slot` until something is laid (it holds Breath back): a press during another cast is dropped. */
    const lay = async (slot, who = p) => {
      const most = (await who.snap()).hud.maxMana;
      for (let i = 0; i < 12 && (await who.snap()).hud.maxMana >= most; i++) {
        await k.cast(slot, who);
        await sleep(110);
      }
    };
    /** Breath and no cooldowns. */
    const rested = async (who = p) => {
      await sleep(2500);
      await k.ready(who);
    };

    await c.step('Bramble: Thorn Shot in flight', async () => {
      await bramble(17);
      const m = await dummy(5.6, -1.5);
      await p.target(m.slot, false);
      await sleep(500);
      await k.ready();
      return film('br-thorn', [560, 620, 700, 780, 860, 960, 1100], () => k.cast(SHOT));
    });

    await c.step('Bramble: doses growing on a foe, then Venom Burst pops them', async () => {
      await bramble(14);
      const m = await dummy(3.4, -1.4);
      await p.target(m.slot, false);
      await sleep(500);
      const out = [];
      for (let i = 1; i <= 6; i++) {
        await k.ready();
        await k.cast(SHOT);
        await sleep(1100);
        if (i === 1 || i === 3 || i === 6) out.push(await film(`br-dose-${i}`, [100], async () => {}));
      }
      await rested();
      out.push(await film('br-pop', [650, 750, 850, 950, 1100, 1300, 1600], () => k.cast(BURST)));
      return `${out.join(', ')} (${await heardOf('bramble:dose', 'bramble:pop')})`;
    });

    await c.step('Bramble: doses at one, five, ten and fading, and ten landing at once', async () => {
      await bramble(12);
      // West of the hero: its mark stands on the far side, clear of the quest sheet.
      const m = await dummy(-3, 0.3);
      await sleep(600);
      const out = [];
      for (const [n, fading] of [
        [1, false],
        [5, false],
        [7, false],
        [10, false],
        [4, true],
      ]) {
        await p.dbg((d, [slot, count, f]) => d.tally([[slot, count, f]]), [m.slot, n, fading]);
        out.push(await film(`br-tally-${n}${fading ? '-fading' : ''}`, [450], () => sleep(50)));
      }
      await p.dbg((d, slot) => d.tally([[slot, 10, false]]), m.slot);
      await sleep(500);
      // The entry gone without a lapse: what a foe that stepped into something looks like.
      out.push(await film('br-pop-ten', [80, 180, 300, 450, 650], () => p.dbg((d) => d.tally([]))));
      await p.dbg((d) => d.tally(null));
      return out.join(', ');
    });

    await c.step('Bramble: Venom Burst on a dosed pack, and the rain over it', async () => {
      await bramble(17);
      const foes = [];
      for (const [dx, dz] of [
        [4.2, -1.2],
        [4.6, 0.9],
        [5.8, -0.3],
      ]) {
        foes.push(await dummy(dx, dz));
      }
      await p.target(foes[0].slot, false);
      for (let i = 0; i < 3; i++) {
        await k.ready();
        await k.cast(SHOT);
        await sleep(950);
      }
      await rested();
      // A press that comes during an attack is dropped: pressed again until the Breath is spent.
      const a = await film('br-rain', [900, 1200, 1700, 2200, 2900], async () => {
        for (let i = 0; i < 10 && (await p.snap()).hud.mana > 70; i++) {
          await k.cast(RAIN);
          await sleep(110);
        }
      });
      await rested();
      const b = await film('br-burst', [300, 520, 700, 850, 1000, 1250], () => k.cast(BURST));
      return `${a}, ${b}`;
    });

    /**
     * `who`'s foe stands on the cord it was laid to: the hero steps south, so the foe leaves the line after it, then
     * north, so the foe has to cross it. Frames of the crossing.
     */
    const drawAcross = async (name, who) => {
      const times = [200, ...Array.from({ length: 18 }, (_, i) => 600 + i * 120)];
      const at = await who.probe();
      await c.debug.op(who.id, 'teleport', { x: at.x + 1.5, z: at.z + 3.8 });
      await sleep(3800);
      await clear(who);
      return film(name, times, () => c.debug.op(who.id, 'teleport', { x: at.x + 1.5, z: at.z - 2.8 }), who);
    };

    await c.step('Bramble: a Trip Cord laid, crossed and gone', async () => {
      await bramble(16);
      const m = await dummy(5.5, -0.4);
      await p.target(m.slot, false);
      await sleep(500);
      await k.ready();
      const a = await film('br-cord', [420, 520, 650, 900, 1300], () => k.cast(CORD));
      const b = await drawAcross('br-cross', p);
      return `${a}, ${b} (${await heardOf('bramble:trip')})`;
    });

    await c.step('Bramble: several traps live, one sprung', async () => {
      await bramble(17);
      const [x, z] = [k.at.x, k.at.z];
      // A cord to the west first, then Noose Line on a foe in the east: its middle snare goes off under that one.
      const west = await dummy(-5, -1.5);
      await p.target(west.slot, false);
      await sleep(300);
      await k.ready();
      await k.cast(CORD);
      await sleep(900);
      await c.debug.op(p.id, 'teleport', { x, z });
      // A small foe: the elite's body would reach the two other snares.
      const east = await dummy(4.6, 0, { rank: 0 });
      await p.target(east.slot, false);
      await sleep(250);
      await k.ready();
      await clear(p);
      const a = await film('br-traps', [450, 600, 750, 850, 1000, 1100, 1200, 1350, 1550, 2000, 2600], () =>
        lay(SNARE),
      );
      return a;
    });

    await c.step('Bramble: Dead End closes round them, and a sprung trap is laid again', async () => {
      await bramble(17);
      // A small foe: the elite's body would reach the two other snares.
      const east = await dummy(4.6, 0, { rank: 0 });
      await p.target(east.slot, false);
      await sleep(250);
      await k.ready();
      await lay(SNARE);
      await sleep(1700);
      await k.ready();
      const a = await film('br-dead', [450, 600, 750, 1000, 1500], () => k.cast(DEAD));
      await clear(p);
      // One more foe off the traps, then one on the south snare: what springs is laid under the first.
      const b = await film('br-relay', [200, 400, 600, 800, 1000, 1300, 1700, 2300, 3000], async () => {
        await dummy(6.8, -0.6, { rank: 2 });
        await dummy(4.6, 2.4, { rank: 2 });
      });
      const said = await heardOf('bramble:relay');
      // And a cord: Snag is spent on its first catch, and in Dead End laid again.
      await bramble(16);
      const m = await dummy(5.5, -0.4);
      await p.target(m.slot, false);
      await sleep(400);
      await k.ready();
      await k.cast(DEAD);
      await sleep(800);
      await k.cast(CORD);
      await sleep(900);
      const d = await drawAcross('br-relay-cord', p);
      return `${a}, ${b}, ${d} (${said}; then ${await heardOf('bramble:relay', 'bramble:trip')})`;
    });

    /** A Bramble who learned what the build lacks: Caltrops and the Trap Shower. */
    let tess = null;
    await c.step('Bramble: Caltrops, and a Trap Shower on what lies', async () => {
      tess = await hero('Tess');
      await c.debug.op(tess.id, 'god', { on: true });
      await tess.dbg((d, to) => d.stores().economy.chooseBranches(to), { main: branch('bramble'), second: -1 });
      await sleep(800);
      const keys = ['thornshot', 'venomburst', 'snaretrap', 'caltrops', 'trip_cord', 'rainofarrows'];
      const learn = keys.flatMap((key) => Array(5).fill(node(key)));
      for (const id of [...learn, node('caltrops') + 1, node('rainofarrows') + 3]) {
        await tess.dbg((d, at) => d.stores().economy.learnSkill(at), id);
        await sleep(150);
      }
      await bar(1, 'caltrops', tess);
      await bar(2, 'snaretrap', tess);
      await bar(3, 'rainofarrows', tess);
      await bar(4, 'trip_cord', tess);
      const held = await tess.dbg((d) => d.stores().economy.bar.value.slice(1, 4));
      c.assert(held[0] === row('caltrops') && held[2] === row('rainofarrows'), `the bar holds ${held}`);
      await zoom(15, tess);
      const [x, z] = [-150, -130];
      await c.debug.op(p.id, 'teleport', { x: x - 40, z });
      await c.debug.op(tess.id, 'teleport', { x: x - 2, z });
      await sleep(1500);
      await hold(tess, ['KeyD', 220]);
      await sleep(500);
      await k.ready(tess);
      const a = await film('br-caltrops', [450, 600, 1100], () => k.cast(1, tess), tess);
      await hold(tess, ['KeyA', 900], ['KeyD', 120]);
      await sleep(900);
      await k.ready(tess);
      await k.cast(2, tess);
      await sleep(1300);
      const b = await film('br-shower', [100], async () => {}, tess);
      await c.debug.op(tess.id, 'heal');
      await k.ready(tess);
      const d = await film('br-shower-falls', [600, 900, 1500, 2200], () => k.cast(3, tess), tess);
      return `${a}, ${b}, ${d}`;
    });

    await c.step('Bramble: a plain Trip Cord jerks as a foe crosses it, and stays', async () => {
      await c.debug.op(tess.id, 'teleport', { x: -190, z: -96 });
      await sleep(1800);
      await zoom(14, tess);
      const at = await tess.probe();
      const m = await spawn(c, tess, { monster: 'sproutling', rank: 2, level: 60, x: at.x + 5.5, z: at.z - 0.4 });
      await tess.target(m.slot, false);
      await sleep(400);
      await k.ready(tess);
      await k.cast(4, tess);
      await sleep(900);
      const out = await drawAcross('br-jerk', tess);
      const { heard } = await audio(tess);
      return `${out} (bramble:trip×${heard['bramble:trip'] ?? 0})`;
    });

    /** The second Strider of the Bramble's last steps. */
    let rook = null;
    const other = async () => {
      if (rook) return rook;
      rook = await hero('Rook');
      await c.debug.op(rook.id, 'god', { on: true });
      return rook;
    };

    await c.step('Bramble: doses waiting on the hero, with Debt and alone', async () => {
      const q = await other();
      await bramble(12);
      await build('strider-bramble', q);
      // A phone's buttons lie over the east: the writer whose mark must be seen stands to the west there.
      const side = k.phone ? -1 : 1;
      await c.debug.op(q.id, 'teleport', { x: k.at.x + 3 * side, z: k.at.z - 0.5 });
      await sleep(1500);
      const them = await seeOther(p, q.character.name);
      const m = await dummy(-3 * side, -1);
      await sleep(400);
      await p.dbg(
        (d, [w, mob]) =>
          d.tally(
            [],
            [
              [w, 7, false],
              [mob, 4, false],
            ],
          ),
        [them.slot, m.slot],
      );
      const a = await film('br-onme-mixed', [500], () => sleep(50));
      await p.dbg((d, w) => d.tally([], [[w, 10, false]]), them.slot);
      const b = await film('br-onme-ten', [500], () => sleep(50));
      await p.dbg((d, w) => d.tally([], [[w, 3, true]]), them.slot);
      const f = await film('br-onme-fading', [500], () => sleep(50));
      await p.dbg((d) => d.tally(null));
      return `${a}, ${b}, ${f}`;
    });

    for (const foe of [false, true]) {
      await c.step(`Bramble: ${foe ? "an enemy's" : "a stranger's"} cords, traps and brambles`, async () => {
        const q = await other();
        await bramble(15);
        await build('strider-bramble', q);
        const [x, z] = [k.at.x, k.at.z];
        const name = foe ? 'br-enemy' : 'br-stranger';
        let target = null;
        if (foe) {
          // Untouchable players are in no list of rivals: a duellist in god mode would be drawn as a stranger.
          await c.debug.op(q.id, 'god', { on: false });
          await c.debug.op(p.id, 'god', { on: false });
          const { me } = await k.duel(q);
          [k.at.x, k.at.z] = [k.ground.x, k.ground.z];
          await c.debug.op(p.id, 'teleport', { x: k.ground.x - 3, z: k.ground.z });
          await c.debug.op(q.id, 'teleport', { x: k.ground.x + 4, z: k.ground.z });
          await sleep(1500);
          target = me.slot;
          await q.target(target, false);
        } else {
          // East of the hero and facing west: what it lays with no foe in view lands between them.
          await c.debug.op(q.id, 'teleport', { x: x + 6, z: z - 0.5 });
          await sleep(1500);
          await hold(q, ['KeyA', 160]);
          await sleep(500);
        }
        const heal = async () => {
          if (foe) await c.debug.op(p.id, 'heal');
          await k.ready(q);
        };
        await heal();
        const here = await p.probe();
        // In a duel: laid at the hero's spot, who steps away before it arms.
        const b = await film(`${name}-traps`, [600, 900, 1400, 2000], async () => {
          await k.cast(SNARE, q);
          await sleep(120);
          if (foe) await c.debug.op(p.id, 'teleport', { x: here.x - 4.5, z: here.z });
        });
        await sleep(300);
        await heal();
        const d = await film(`${name}-dead`, [700, 1400], () => k.cast(DEAD, q));
        await sleep(600);
        if (!foe) {
          const m = await dummy(-1.5, -4);
          await sleep(600);
          const seen = (await q.probe()).mobs
            .filter((e) => e.kind === 'monster')
            .sort((l, r) => Math.hypot(l.x - m.x, l.z - m.z) - Math.hypot(r.x - m.x, r.z - m.z))[0];
          target = seen.slot;
        }
        await q.target(target, false);
        await heal();
        const a = await film(`${name}-cord`, [500, 1000], () => k.cast(CORD, q));
        await sleep(600);
        await heal();
        await q.target(target, false);
        const e = await film(`${name}-shot`, [650, 750, 850, 1100], () => k.cast(SHOT, q));
        await sleep(900);
        const out = [b, d, a, e];
        if (foe) {
          out.push(await film('br-enemy-doses', [300], async () => {}));
          await heal();
          await clear(p);
          out.push(
            await film('br-enemy-spring', [200, 350, 500, 700, 900, 1400], () =>
              c.debug.op(p.id, 'teleport', { x: here.x, z: here.z }),
            ),
          );
          out.push(`(${await heardOf('bramble:trip', 'bramble:relay')})`);
          await c.debug.op(p.id, 'heal');
          await c.debug.op(p.id, 'god', { on: true });
        }
        await c.debug.op(q.id, 'god', { on: true });
        return out.join(', ');
      });
    }
  },
});
