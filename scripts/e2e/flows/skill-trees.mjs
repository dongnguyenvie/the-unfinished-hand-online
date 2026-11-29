// The skill tree and mastery screens of every class a hero can be made of: one account, one hero per class, level 20, K, a point spent by
// clicks, and the mastery tab with only the boards that class may use.
import { sleep } from '../lib/stack.mjs';

// The sixth class, Cyborg, is locked: character creation refuses it, so no hero of it exists to look at.
const CLASSES = ['warden', 'emberwright', 'strider', 'tamer', 'glossator'];

export default {
  title: 'Every creatable class opens its skill tree, learns a skill and sees its mastery boards.',
  async run(c) {
    c.gap('Cyborg', 'a locked class: `POST /mmo/characters` answers UNKNOWN_CLASS, so its screens are not walked.');
    let first;
    for (const cls of CLASSES) {
      await c.step(`${cls}: skill tree and mastery`, async ({ shot }) => {
        const p = first
          ? await c.newHero(first, { name: cls, cls })
          : await c.newPlayer({ name: cls, cls, preset: 'fresh' });
        first ??= p;
        await c.debug.op(p.id, 'setLevel', { level: 20 });
        await p.waitFor('s.hud.level === 20', 15_000);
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
