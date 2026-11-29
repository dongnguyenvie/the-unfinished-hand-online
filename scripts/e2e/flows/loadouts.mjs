// Loadouts: two saved sets of skill bar and worn gear, saved and switched by clicks on the character sheet, kept
// across a reload. Meditation stays hidden on a server that does not allow it (the default).
import { sleep } from '../lib/stack.mjs';
import { stores, untilTrue } from '../lib/page.mjs';

const state = (p) =>
  stores(p, (s) => ({
    bar: s.economy.bar.value.filter((id) => id >= 0),
    worn: s.economy.worn.value.filter(Boolean).length,
    saved: s.economy.loadouts.value.map((l) => l.saved),
  }));
const slot = (p, i) => p.page.locator(`[data-testid=loadouts] [data-slot="${i}"]`);

export default {
  title: 'Two loadouts are saved and switched, and kept across a reload.',
  async run(c) {
    let a;
    let one;
    let two;

    await c.step('The sheet shows two empty loadouts and no meditation', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria' });
      await c.debug.op(a.id, 'setLevel', { level: 20 });
      await a.waitFor('s.hud.level === 20', 15_000);
      await a.page.keyboard.press('c');
      await slot(a, 0).waitFor({ timeout: 8000 });
      c.assert((await slot(a, 0).getAttribute('data-saved')) === '0', 'loadout 1 is not empty');
      c.assert(await slot(a, 0).locator('[data-act=loadout-use]').isDisabled(), 'an empty loadout can be used');
      c.assert((await a.page.locator('[data-testid=meditation]').count()) === 0, 'meditation shows while off');
      await shot(a, 'empty');
      return 'two empty slots';
    });

    await c.step('Save the starting set as loadout 1', async ({ shot }) => {
      await slot(a, 0).locator('[data-act=loadout-save]').click();
      await untilTrue('loadout 1', async () => (await state(a)).saved[0]);
      one = await state(a);
      await slot(a, 0).scrollIntoViewIfNeeded();
      await shot(a, 'saved-1');
      return `${await slot(a, 0).locator('[data-testid=loadout-bar]').innerText()}`;
    });

    await c.step('Change the bar and take the jerkin off, then save that as loadout 2', async ({ shot }) => {
      const page = a.page;
      await page.keyboard.press('c');
      await page.keyboard.press('k');
      // The first learned skill (Strike) into the third bar slot.
      await page.locator('.skilltree .node.k-skill.has').first().click();
      await page.locator('[data-testid=node-detail] [data-act=bar][data-slot="2"]').click();
      await sleep(800);
      await page.keyboard.press('k');
      await page.keyboard.press('i');
      await page.locator('.mmo-panel .mmo-cell[title*="Jerkin"]').first().click();
      await page.locator('.mmo-panel [data-act=unequip]').click();
      await untilTrue('the jerkin in the bag', async () => (await state(a)).worn === one.worn - 1);
      await page.keyboard.press('i');
      await page.keyboard.press('c');
      await slot(a, 1).locator('[data-act=loadout-save]').click();
      await untilTrue('loadout 2', async () => (await state(a)).saved[1]);
      two = await state(a);
      c.assert(JSON.stringify(two.bar) !== JSON.stringify(one.bar), `the bar did not change: ${two.bar}`);
      await slot(a, 1).scrollIntoViewIfNeeded();
      await shot(a, 'saved-2');
      return `bar ${one.bar} → ${two.bar}, worn ${one.worn} → ${two.worn}`;
    });

    await c.step('Switch to 1 and back to 2: bar and gear follow', async ({ shot }) => {
      await slot(a, 0).locator('[data-act=loadout-use]').click();
      await untilTrue('loadout 1 on', async () => {
        const s = await state(a);
        return JSON.stringify(s.bar) === JSON.stringify(one.bar) && s.worn === one.worn;
      });
      await shot(a, 'on-1');
      await slot(a, 1).locator('[data-act=loadout-use]').click();
      await untilTrue('loadout 2 on', async () => {
        const s = await state(a);
        return JSON.stringify(s.bar) === JSON.stringify(two.bar) && s.worn === two.worn;
      });
      await shot(a, 'on-2');
      return 'both ways';
    });

    await c.step('A reload keeps both loadouts', async ({ shot }) => {
      // The room saves on leaving; give the save a moment before coming back.
      await a.page.goto('about:blank');
      await sleep(4000);
      await a.enterGame();
      await a.skipCutscene(1500);
      await a.page.keyboard.press('c');
      await slot(a, 0).waitFor({ timeout: 8000 });
      await untilTrue('both loadouts', async () => (await state(a)).saved.every(Boolean));
      await slot(a, 0).locator('[data-act=loadout-use]').click();
      await untilTrue('loadout 1 after the reload', async () => {
        const s = await state(a);
        return JSON.stringify(s.bar) === JSON.stringify(one.bar) && s.worn === one.worn;
      });
      await shot(a, 'after-reload');
      return 'saved, and switching still works';
    });
  },
};
