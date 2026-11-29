// Loadouts: two saved sets of skill bar and worn gear, saved and switched by clicks on the character sheet, kept
// across a reload. Meditation stays hidden on a server that does not allow it (the default).
import { sleep } from '../lib/stack.mjs';
import { stores, untilTrue } from '../lib/page.mjs';

const state = (p) =>
  stores(p, (s) => ({
    bar: s.economy.bar.value.filter((id) => id >= 0),
    // The item base of each worn slot, -1 empty.
    worn: s.economy.worn.value.map((i) => (i ? i.base : -1)),
    bag: s.economy.bag.value.filter(Boolean).length,
    saved: s.economy.loadouts.value.map((l) => l.saved),
  }));
const same = (x, y) => JSON.stringify(x) === JSON.stringify(y);
const holds = async (p, want) => {
  const s = await state(p);
  return same(s.bar, want.bar) && same(s.worn, want.worn);
};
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

    await c.step('Change the bar and the weapon, then save that as loadout 2', async ({ shot }) => {
      const page = a.page;
      await page.keyboard.press('c');
      await c.debug.op(a.id, 'giveItem', { base: 'axe', ilvl: 1, rarity: 0 });
      await untilTrue('the axe in the bag', async () => (await state(a)).bag > one.bag);
      await page.keyboard.press('k');
      // The first learned skill (Strike) into the third bar slot.
      await page.locator('.skilltree .node.k-skill.has').first().click();
      await page.locator('[data-testid=node-detail] [data-act=bar][data-slot="2"]').click();
      await sleep(800);
      await page.keyboard.press('k');
      await page.keyboard.press('i');
      await page.locator('.mmo-panel .mmo-cell[title*="Axe"]').first().click();
      await page.locator('.mmo-panel [data-act=equip]').click();
      await untilTrue('the axe in hand', async () => !same((await state(a)).worn, one.worn));
      await page.keyboard.press('i');
      await page.keyboard.press('c');
      await slot(a, 1).locator('[data-act=loadout-save]').click();
      await untilTrue('loadout 2', async () => (await state(a)).saved[1]);
      two = await state(a);
      c.assert(!same(two.bar, one.bar), `the bar did not change: ${two.bar}`);
      await slot(a, 1).scrollIntoViewIfNeeded();
      await shot(a, 'saved-2');
      return `bar ${one.bar} → ${two.bar}, worn bases ${one.worn.filter((x) => x >= 0)} → ${two.worn.filter((x) => x >= 0)}`;
    });

    await c.step('Switch to 1 and back to 2: bar and gear follow', async ({ shot }) => {
      await slot(a, 0).locator('[data-act=loadout-use]').click();
      await untilTrue('loadout 1 on', () => holds(a, one));
      await shot(a, 'on-1');
      await slot(a, 1).locator('[data-act=loadout-use]').click();
      await untilTrue('loadout 2 on', () => holds(a, two));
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
      await untilTrue('loadout 1 after the reload', () => holds(a, one));
      await shot(a, 'after-reload');
      return 'saved, and switching still works';
    });
  },
};
