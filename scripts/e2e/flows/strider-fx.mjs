// The Strider's three branches as a player sees them (docs/content/skill-effects.md §4.10, issue #403): the Needle's
// thread, the Wind-Bow's paper and air, the Bramble's cords, traps and venom, the legs of a hero that runs one way and
// faces another, and all of it as a second player sees it. The screens and settings are lib/class-fx.mjs' own.
//
//   pnpm e2e strider-fx --out .local/strider-fx
import { classFx } from '../lib/class-fx.mjs';
import { sleep } from '../lib/stack.mjs';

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

    // The Wind-Bow ----------------------------------------------------------------------------------------------

    // The Bramble -----------------------------------------------------------------------------------------------
  },
});
