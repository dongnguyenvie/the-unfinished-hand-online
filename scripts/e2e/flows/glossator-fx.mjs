// The Glossator's branch mechanics as a player sees them (docs/content/skill-effects.md §4.10, issue #403). Frames of
// each as JPEG, and the step's report names them. The harness and its variables: lib/class-fx.mjs.
//
//   pnpm e2e glossator-fx --out .local/glossator-fx
//   E2E_PHONE=1 pnpm e2e glossator-fx --out .local/glossator-fx-phone      844x390 with touch
import { classFx } from '../lib/class-fx.mjs';
import { sleep } from '../lib/stack.mjs';

export default classFx({
  cls: 'glossator',
  title: "The Glossator's branch mechanics: corrections, formations, erasing and Words for the party, in pictures.",
  requires: 'hand_back',
  async steps(c, k) {
    const { bar, ready, cast, next, film, mob } = k;
    await k.start('glossator-red');
    const p = k.p;

    await c.step('Corrections: one, two and all three on a foe', async () => {
      await bar(0, 'nibstroke');
      await bar(1, 'rubric');
      await bar(2, 'circle');
      const m = await mob(2, 0, { rank: 2 });
      await p.target(m.slot);
      const out = [];
      for (const slot of [0, 1, 2]) {
        await ready();
        out.push(await film(`correction-${slot + 1}`, [250, 900], () => cast(slot)));
        await sleep(300);
      }
      return out.join(', ');
    });
  },
});
