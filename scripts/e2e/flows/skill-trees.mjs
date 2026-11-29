// The skill tree and mastery screens of every class: one account, one hero per class, level 20, K, a point spent by
// clicks, and the mastery tab with only the boards that class may use. Cyborg is locked in the game (mmo.md §20): the
// debug kit opens it to this account, and its hero begins at 99.
import { sleep } from '../lib/stack.mjs';

const CLASSES = ['warden', 'emberwright', 'strider', 'cyborg', 'tamer', 'glossator'];

export default {
  title: 'All six classes open their skill tree, learn a skill and see their mastery boards.',
  async run(c) {
    let first;
    for (const cls of CLASSES) {
      if (cls === 'cyborg') {
        await c.step('Cyborg: refused as the game ships it, then opened by the debug kit', async () => {
          const email = first.account.email;
          const refused = await first.account.createCharacter({ name: 'Lockedcy', cls }).then(
            () => '',
            (e) => String(e.message ?? e),
          );
          c.assert(refused.includes('UNKNOWN_CLASS'), `creating a locked class answered ${refused || 'a hero'}`);
          await c.debug.unlock(email, cls);
          return 'UNKNOWN_CLASS before the unlock';
        });
      }
      await c.step(`${cls}: skill tree and mastery`, async ({ shot }) => {
        const p = first
          ? await c.newHero(first, { name: cls, cls })
          : await c.newPlayer({ name: cls, cls, preset: 'fresh' });
        first ??= p;
        if (cls === 'cyborg') await p.waitFor('s.hud.level === 99', 15_000);
        else {
          await c.debug.op(p.id, 'setLevel', { level: 20 });
          await p.waitFor('s.hud.level === 20', 15_000);
        }
        const { page } = p;
        await page.keyboard.press('k');
        await page.locator('[data-testid=panel-skills] .node').first().waitFor({ timeout: 10_000 });
        await sleep(500);
        const nodes = await page.locator('[data-testid=panel-skills] .node').count();
        const left = () => page.locator('[data-testid=skill-points]').getAttribute('data-left');
        const before = Number(await left());
        await page.locator('.skilltree .node.can').first().click();
        const learn = page.locator('[data-testid=node-detail] [data-act=learn]');
        // A click on the node already selected learns it, as in the reference: else the card's button does.
        await sleep(600);
        if (Number(await left()) === before) await learn.click();
        await sleep(800);
        const after = Number(await left());
        c.assert(after === before - 1, `${cls}: skill points ${before} to ${after}`);
        await shot(p, 'tree');
        await page.locator('[data-testid=panel-skills] [data-tab=mastery]').click();
        await sleep(400);
        const boards = await page
          .locator('[data-testid=mastery] [data-board]')
          .evaluateAll((els) => els.map((e) => e.getAttribute('data-board')));
        c.assert(boards.length > 0, `${cls}: no mastery board`);
        await shot(p, 'mastery');
        await p.close();
        return `${nodes} nodes, skill points ${before} to ${after}, boards: ${boards.join(', ')}`;
      });
    }
  },
};
