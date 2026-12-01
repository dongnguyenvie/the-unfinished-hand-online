// The Sage's panel: a click on Alder opens it (not the character sheet), with the three resets, a confirm before a
// reset, the way into the skill tree and back, and, away from a sage, "Show the way" on the map.
import { sleep } from '../lib/stack.mjs';
import { stores, untilTrue } from '../lib/page.mjs';

const T = (id) => `[data-testid=${id}]`;
const spent = (p) => stores(p, (s) => s.economy.attrs.value.reduce((a, b) => a + b, 0));

export default {
  title: "The Sage's panel: rows, confirm, reset, tree and back, and Show the way on the map.",
  async run(c) {
    let a;
    const openSage = async () => {
      const alder = (await a.probe()).npcs.find((n) => n.key === 'alder');
      c.assert(alder, 'Alder is not in view');
      await c.debug.op(a.id, 'teleport', { x: Math.round(alder.x + 1), z: Math.round(alder.z + 1) });
      await sleep(800);
      await a.talk('alder');
      await a.page.locator(T('panel-sage')).waitFor({ timeout: 8000 });
    };

    await c.step('A click on the Sage opens the Sage panel with three rows', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria', locale: 'vi' });
      await c.debug.op(a.id, 'setLevel', { level: 31 });
      await c.debug.op(a.id, 'setGold', { gold: 1000 });
      await a.waitFor('s.hud.level === 31', 15_000);
      await stores(a, (s) => s.economy.spendStat(0, 12));
      await untilTrue('12 attribute points', async () => (await spent(a)) === 12);
      await openSage();
      const price = await a.page.locator(T('sage-price')).innerText();
      c.assert(price.includes('96'), `price line: ${price}`);
      c.assert((await a.page.locator(T('sage-row-mastery')).getAttribute('data-back')) === '0', 'mastery is not 0');
      c.assert(await a.page.locator(T('sage-reset-mastery')).isDisabled(), 'mastery reset is on with no points');
      await shot(a, 'desktop');
      return price;
    });

    await c.step('The tree opens with the sage kept (no Show the way line), and back leads to the panel', async () => {
      await a.page.locator(T('sage-open-tree')).click();
      await a.page.locator('[data-testid=panel-skills] .node').first().waitFor({ timeout: 8000 });
      c.assert((await a.page.locator(T('sage-way')).count()) === 0, 'Show the way shows at a sage');
      await a.page.locator(T('skills-back-sage')).click();
      await a.page.locator(T('panel-sage')).waitFor({ timeout: 5000 });
      return 'tree and back';
    });

    await c.step('Reset attributes: confirm text, cancel, then confirm', async ({ shot }) => {
      await a.page.locator(T('sage-reset-stats')).click();
      const text = await a.page.locator(T('sage-confirm')).innerText();
      c.assert(text.includes('12') && text.includes('96'), `confirm text: ${text}`);
      await shot(a, 'confirm');
      await a.page.locator(T('sage-confirm-no')).click();
      c.assert((await a.page.locator(T('sage-confirm')).count()) === 0, 'cancel kept the confirm');
      c.assert((await spent(a)) === 12, 'cancel spent gold or points');
      await a.page.locator(T('sage-reset-stats')).click();
      await a.page.locator(T('sage-confirm-yes')).click();
      await untilTrue('attributes back to 0', async () => (await spent(a)) === 0);
      await sleep(500);
      await shot(a, 'reset-done');
      return `gold ${(await a.snap()).hud.gold}`;
    });

    await c.step('The same panel on a phone (390x844)', async ({ shot }) => {
      await a.page.setViewportSize({ width: 390, height: 844 });
      await sleep(800);
      const box = await a.page.locator(T('panel-sage')).boundingBox();
      c.assert(box && box.x >= 0 && box.x + box.width <= 390, `panel box ${JSON.stringify(box)}`);
      await shot(a, 'phone');
      await a.page.setViewportSize({ width: 1280, height: 720 });
      return `${Math.round(box.width)} px wide`;
    });

    await c.step('Away from the Sage: Show the way opens the map with a pin on Alder', async ({ shot }) => {
      await a.page.keyboard.press('Escape');
      await a.page.keyboard.press('k');
      await a.page.locator(T('sage-way')).waitFor({ timeout: 8000 });
      await a.page.locator(T('sage-way-go')).click();
      await a.page.locator('#zone-map').waitFor({ timeout: 5000 });
      await sleep(800);
      const pin = (await a.probe()).walk?.pin;
      c.assert(pin, 'no pin on the map');
      await shot(a, 'way-map');
      return `pin ${JSON.stringify(pin)}`;
    });

    await c.step('A zone with no sage: the way leads to the nearest zone that has one', async ({ shot }) => {
      await a.page.keyboard.press('Escape');
      await c.debug.op(a.id, 'zone', { zx: 0, zz: -1 });
      await a.waitFor("s.zone.key === 'ow:0:-1'", 30_000);
      await sleep(6000);
      await a.page.keyboard.press('c');
      await a.page.locator(T('sage-way')).waitFor({ timeout: 8000 });
      await a.page.locator(T('sage-way-go')).click();
      await a.page.locator('#zone-map').waitFor({ timeout: 5000 });
      await sleep(300);
      const walk = (await a.probe()).walk;
      await shot(a, 'way-other-zone');
      return `toast ${JSON.stringify((await a.snap()).hud.toast)}; walk ${JSON.stringify(walk)}`;
    });
  },
};
