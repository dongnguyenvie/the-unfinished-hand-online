// The Glossator's branch mechanics as a player sees them (docs/content/skill-effects.md §4.10, issue #403). Frames of
// each as JPEG, and the step's report names them. The harness and its variables: lib/class-flow.mjs.
//
//   pnpm e2e glossator-fx --out .local/glossator-fx
//   E2E_PHONE=1 pnpm e2e glossator-fx --out .local/glossator-fx-phone      844x390 with touch
import { PLACED, classFx } from '../lib/class-flow.mjs';
import { sleep } from '../lib/stack.mjs';

export default classFx({
  cls: 'glossator',
  title: "The Glossator's branch mechanics: corrections, formations, erasing and Words for the party, in pictures.",
  requires: 'hand_back',
  async steps(c, k) {
    const { row, side, bar, ready, god, heal, duel, tally, blow, panelStep, cast, next, film, mob, hero, build } = k;
    await k.start('glossator-red');
    const p = k.p;

    /** The three corrections on `m` by real casts: Two Strokes, Rubric and Circle It on bar slots 0 to 2. */
    const writeSet = async (m, count = 3) => {
      await p.target(m.slot);
      for (let i = 0; i < count; i++) {
        await ready();
        await cast(i);
        await sleep(700);
      }
    };

    await c.step('Corrections: one, two and all three on a foe, by real casts', async () => {
      await bar(0, 'nibstroke');
      await bar(1, 'rubric');
      await bar(2, 'circle');
      await bar(3, 'strikethrough');
      const m = await mob(2, 0, { rank: 2 });
      await p.target(m.slot);
      const out = [];
      for (const slot of [0, 1, 2]) {
        await ready();
        out.push(await film(`correction-${slot + 1}`, [250, 450, 900], () => cast(slot)));
        await sleep(300);
      }
      await ready();
      out.push(await film('strike-now', [200, 450, 600, 900], () => cast(3)));
      return out.join(', ');
    });

    await c.step('Hand It Back writes the missing sign, and The Red Pen strikes', async () => {
      await next();
      await bar(4, 'hand_back');
      await bar(5, 'redpen');
      const m = await mob(3, 0, { rank: 2 });
      const second = await mob(3, 2.2, { rank: 2 });
      await writeSet(second, 1);
      await writeSet(m, 2);
      await ready();
      const a = await film('hand-back', [150, 350, 600, 900], () => cast(4));
      await sleep(600);
      await p.target(m.slot);
      await ready();
      const b = await film('red-pen', [500, 800, 950, 1100, 1400], () => cast(5));
      return `${a}, ${b}`;
    });

    await c.step('Corrections: a fading one, and six foes with mixed sets', async () => {
      await next();
      const ids = [];
      for (let i = 0; i < 6; i++) ids.push((await mob(2 + (i % 3) * 1.6, -4 + Math.floor(i / 3) * 4)).slot);
      const sets = [1, 2, 4, 3, 5, 6];
      await tally(ids.map((slot, i) => [slot, 0, i === 0, sets[i]]));
      const a = await film('mixed-sets', [200, 400, 700], () => sleep(50));
      await tally(null);
      return a;
    });

    await c.step('Circle on five foes', async () => {
      await bar(2, 'circle');
      const ids = [];
      for (let i = 0; i < 5; i++) ids.push((await mob(3, -6 + i * 3)).slot);
      await tally(ids.map((slot) => [slot, 0, false, 4]));
      await p.target(ids[0]);
      await ready();
      const a = await film('ring-five', [250, 600], () => cast(2));
      await tally(null);
      return a;
    });

    await c.step('Redline copies the set to a foe beside its target', async () => {
      await bar(4, 'redline');
      const m1 = await mob(3, -2);
      const m2 = await mob(5, -2);
      await p.target(m1.slot);
      await ready();
      await tally([[m1.slot, 0, false, 2]]);
      const a = await film('redline-copy', [250, 600], () => cast(4));
      await tally([[m2.slot, 0, false, 4]]);
      const b = await film('redline-pull', [250, 600], () => sleep(50));
      await tally(null);
      return `${a}, ${b}`;
    });

    await c.step('Corrections on the hero: one writer with three, one with a missing sign', async () => {
      const m = (await p.probe()).mobs.find((e) => e.kind === 'monster');
      const slot = m?.slot ?? 1;
      await tally(
        [],
        [
          [slot, 0, false, 5],
          [1, 0, true, 2],
        ],
      );
      const out = await film('marks-on-me', [400], () => sleep(50));
      await tally(null);
      return out;
    });

    await c.step("Blotch puddles: the hero's, a stranger's and an enemy's, then one drying", async () => {
      await next();
      const skill = row('rubric');
      const hz = 20;
      const at = await p.probe();
      const own = await p.dbg((d) => d.probe().ownId ?? 0);
      // The puddle's radius in tenths of a metre, the element fire.
      const radius = 1.6;
      const value = (left, no) =>
        ((Math.round(left * hz) & 0xffff) | (no << 16) | (1 << 18) | (Math.round(radius * 10) << 21)) >>> 0;
      const place = (actor, no, dx, dz, left) => ({
        kind: PLACED,
        actor,
        other: skill,
        x: at.x + dx,
        z: at.z + dz,
        a: at.x + dx,
        b: at.z + dz,
        value: value(left, no),
      });
      const a = await film('puddles', [400, 900], () =>
        p.dbg(
          (d, l) => d.zoneEvents(l),
          [
            // An enemy is somebody whose blow the hero just took.
            blow(own, at),
            place(own, 0, -4, -1.5, 8),
            place(91, 0, 0, -3, 8),
            place(90, 0, 4, -1.5, 8),
          ],
        ),
      );
      const b = await film('drying', [300, 700], () =>
        p.dbg((d, l) => d.zoneEvents(l), [place(own, 0, -4, -1.5, 0.6), place(91, 0, 0, -3, 0.4)]),
      );
      return `${a}, ${b}`;
    });

    await c.step(
      'Sketch-Guard: soldiers drafted, a Wall snapping to, a Volley, and Rub Out on the weakest',
      async () => {
        await k.build('glossator-guard');
        await k.next();
        await k.mob(2, 0, { rank: 2 });
        await k.fill(80);
        // Two swordsmen and an archer, a ready moment between each cast.
        await k.ready();
        await k.cast(1);
        await sleep(600);
        await k.ready();
        await k.cast(1);
        await sleep(600);
        await k.ready();
        await k.cast(2);
        await sleep(900);
        // Clean ground for the line's picture: the army comes along, and its Wall stands toward the one target.
        await k.next();
        await sleep(1500);
        const target = await k.mob(6 * side, 0, { rank: 2 });
        await k.p.target(target.slot);
        await k.ready();
        const wall = await k.film('form-up-wall', [150, 500, 1500, 2600], () => k.cast(4));
        await sleep(800);
        await k.ready();
        const volley = await k.film('form-up-volley', [300, 1200, 2100, 2600, 4200], () => k.cast(4));
        // Three monsters at the soldiers' feet: they are hurt, and the weakest is tagged for Rub Out.
        for (const [dx, dz] of [
          [4, -2],
          [4, 2],
        ]) {
          await k.mob(dx * side, dz, { rank: 1, level: 66, monster: 'cragling' });
        }
        // Rub Out marks the weakest soldier once one is under half its life.
        const tag = await k.film('hurt', [1500, 2600], () => sleep(50));
        await k.ready();
        const erase = await k.film('rub-out', [100, 300, 500, 800, 1200], () => k.cast(3));
        return `${wall}, ${volley}, ${tag}, ${erase}`;
      },
    );

    await c.step("Blank Page: mending Words, Stand By You, a reading, drying ink and other heroes' Words", async () => {
      await k.build('glossator-blank');
      await k.next();
      const m = await k.mob(5 * side, -1, { rank: 2 });
      await k.p.target(m.slot);
      await k.fill(60);
      await k.ready();
      const mend = await k.film('word-mending', [300, 900], () => k.cast(2));
      await sleep(800);
      await k.ready();
      const stand = await k.film('stand-by-you', [150, 500, 1500], () => k.cast(3));
      await sleep(800);
      await k.ready();
      const read = await k.film('read-aloud', [200, 450, 700, 1000], () => k.cast(4));
      await sleep(600);
      // A Word left unread, then idle: the ink dries into it, a trickle from the hero to it.
      await k.fill(60);
      await k.ready();
      await k.cast(2);
      await sleep(3200);
      const drying = await k.film('drying', [100, 1200], () => sleep(50));
      await k.fill(60);
      await k.ready();
      const pal = await k.film('palimpsest', [500, 900, 1300], () => k.cast(5));
      await sleep(1500);
      // Other heroes' Words: a stranger's and an enemy's mending Word (an enemy is somebody whose blow the hero took).
      const at = await k.p.probe();
      const own = await k.p.dbg((d) => d.probe().ownId ?? 0);
      const skill = row('word_mending');
      const castAt = (actor, dx, dz) => ({
        kind: 32,
        actor,
        other: own,
        x: at.x + dx,
        z: at.z + dz,
        a: at.x + dx + 2,
        b: at.z + dz,
        value: skill,
        flags: 0,
      });
      const others = await k.film('others-words', [500, 900], () =>
        k.p.dbg((d, l) => d.zoneEvents(l), [blow(own, at), castAt(91, -2, -3), castAt(90, k.phone ? -6 : 4, -1.5)]),
      );
      return `${mend}, ${stand}, ${read}, ${pal}, ${drying}, ${others}`;
    });

    await c.step('A duel: a Red-Pen writes on the hero, and each sees the other', async ({ shot }) => {
      const q = await hero('Bryn');
      await build('glossator-red', q);
      for (const [slot, key] of ['nibstroke', 'rubric', 'circle'].entries()) await bar(slot, key, q);
      await build('glossator-red');
      await god(false);
      const { me } = await duel(q);
      await q.target(me.slot);
      for (const slot of [0, 1]) {
        await ready(q);
        await q.cast(slot);
        await sleep(750);
        await heal();
      }
      await shot(q, 'writer');
      const a = await film('on-me-two', [100], () => sleep(50));
      await ready(q);
      const b = await film('on-me-three', [300, 900], () => q.cast(2));
      await god(true);
      await q.close();
      return `${a}, ${b}`;
    });

    await panelStep('The skill panel of each branch, and the branch tab', [
      'glossator-guard',
      'glossator-red',
      'glossator-blank',
    ]);
  },
});
