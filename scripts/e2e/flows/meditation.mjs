// Meditation, on a server that allows it (`MMO_AFK_XP=true`, off by default): the account's highest hero is refused;
// then an alt sits in town, the day's count runs and walking gets them up. The experience itself pays once every ten
// minutes of sitting; the sim's tests cover it (crates/sim/world/tests/progression.rs).
import { sleep } from '../lib/stack.mjs';
import { untilTrue } from '../lib/page.mjs';

const panel = (p) => p.page.locator('[data-testid=meditation]');

export default {
  title: 'An alt meditates in town where the server allows it.',
  env: { MMO_AFK_XP: 'true' },
  async run(c) {
    let main;
    let alt;

    await c.step('A level 20 hero on the account, saved', async () => {
      main = await c.newPlayer({ name: 'Aria' });
      await c.debug.op(main.id, 'setLevel', { level: 20 });
      await main.waitFor('s.hud.level === 20', 15_000);
      await untilTrue(
        'level 20 in the database',
        async () => (await c.debug.characters(main.account.email)).characters.some((x) => x.level === 20),
        { timeoutMs: 90_000, everyMs: 2000 },
      );
      return 'level 20';
    });

    await c.step('The account’s highest hero is refused', async ({ shot }) => {
      await main.page.keyboard.press('c');
      await panel(main).locator('[data-act=meditate]').click();
      await main.page.getByText('You are too high a level for that.').waitFor({ timeout: 8000 });
      c.assert((await panel(main).getAttribute('data-sitting')) === '0', 'the main sat down');
      await shot(main, 'refused');
      return 'too high a level';
    });

    await c.step('A level 1 alt sits down: the sheet counts the day', async ({ shot }) => {
      // An account has one hero in the world at a time.
      await main.close();
      alt = await c.newHero(main, { name: 'Sitter', cls: 'warden' });
      await alt.page.keyboard.press('c');
      await panel(alt).waitFor({ timeout: 8000 });
      await panel(alt).locator('[data-act=meditate]').click();
      await untilTrue('sitting', async () => (await panel(alt).getAttribute('data-sitting')) === '1');
      await untilTrue('15 seconds counted', async () => Number(await panel(alt).getAttribute('data-today')) >= 15, {
        timeoutMs: 40_000,
      });
      await panel(alt).scrollIntoViewIfNeeded();
      await shot(alt, 'sitting');
      return `data-today ${await panel(alt).getAttribute('data-today')} s`;
    });

    await c.step('Walking gets them up', async ({ shot }) => {
      await alt.page.keyboard.down('a');
      await sleep(500);
      await alt.page.keyboard.up('a');
      await untilTrue('up', async () => (await panel(alt).getAttribute('data-sitting')) === '0');
      await shot(alt, 'up');
      return 'sitting ended';
    });
  },
};
