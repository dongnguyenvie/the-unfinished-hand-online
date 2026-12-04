// The Collection panel (mmo.md §12.8): what a hero already reached is told in one toast after a login, a kill is counted,
// a reload gives and tells nothing twice, and the panel works upright on a Vietnamese phone.
/* global window, document, MutationObserver -- page functions */
import { sleep } from '../lib/stack.mjs';
import { untilTrue } from '../lib/page.mjs';
import { Story } from '../lib/story.mjs';

const PORTRAIT = { width: 390, height: 844, touch: true };
const panel = (p) => p.page.locator('[data-testid=panel-book]');
const gold = async (p) => Number((await p.snap()).hud.gold);

/** Every toast the page shows from now on, also after a reload. */
const watchToasts = () => {
  window.__toasts = [];
  new MutationObserver(() => {
    const el = document.querySelector('#toast.show');
    const line = el?.textContent ?? '';
    if (line && window.__toasts.at(-1) !== line) window.__toasts.push(line);
  }).observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
};
const toasts = (p, word) => p.page.evaluate((w) => window.__toasts.filter((x) => x.includes(w)), word);

async function openFromMenu(p) {
  await p.openPanel('menu');
  const row = p.page.locator('[data-testid=menu-book]');
  await (p.screen?.touch ? row.tap() : row.click({ timeout: 8000 }));
  await panel(p).waitFor({ timeout: 8000 });
}

async function reload(p) {
  // The room saves on leaving.
  await p.page.goto('about:blank');
  await sleep(4000);
  await p.enterGame();
  await sleep(6000);
}

export default {
  title: 'Achievements and the collection book: one toast after a login, a kill counted, nothing given twice.',
  async run(c) {
    let a;

    await c.step('A hero already at level 15 logs in: one toast for all it reached', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria', init: [watchToasts] });
      // Past the check that follows a join: the next login is the one that counts the level.
      await sleep(5000);
      await c.debug.op(a.id, 'setLevel', { level: 15 });
      await a.waitFor('s.hud.level === 15', 15_000);
      const before = await gold(a);
      await reload(a);
      await a.waitFor('s.hud.level === 15', 15_000);
      const seen = await toasts(a, 'Achievement:');
      c.assert(seen.length === 1, `toasts: ${JSON.stringify(seen)}`);
      const paid = await gold(a);
      c.assert(paid === before + 750, `gold ${before} to ${paid}`);
      await shot(a, 'login');
      return `${seen[0]}; gold ${before} to ${paid}`;
    });

    await c.step('The game menu opens the panel; a kill shows in the First Term page', async ({ shot }) => {
      await c.debug.op(a.id, 'god', { on: true });
      await openFromMenu(a);
      const done = panel(a).locator('[data-achievement][data-done=true]');
      c.assert((await done.count()) === 2, `${await done.count()} done`);
      await shot(a, 'achievements');
      await panel(a).locator('[data-filter=done]').click();
      c.assert((await panel(a).locator('[data-achievement]').count()) === 2, 'the filter shows the done ones');
      await panel(a).locator('[data-filter=all]').click();
      await panel(a).locator('[data-tab=collection]').click();
      await panel(a).locator('[data-page=first_term] .mmo-book-head').click();
      const entry = panel(a).locator('[data-entry=sproutling]');
      c.assert((await entry.getAttribute('data-step')) === '0', 'not met yet');
      await a.page.keyboard.press('Escape');
      const story = new Story(c, a, []);
      await story.outside('sproutling');
      await story.fight((m) => (m.key || m.name) === 'sproutling', 'sproutling');
      await openFromMenu(a);
      await untilTrue('the kill in the book', async () => (await entry.getAttribute('data-step')) === '1', {
        timeoutMs: 8000,
      });
      await shot(a, 'collection');
      return (await entry.innerText()).replace(/\s+/g, ' ');
    });

    await c.step('A reload keeps the book and gives nothing twice', async () => {
      const before = await gold(a);
      await reload(a);
      const seen = await toasts(a, 'Achievement:');
      c.assert(seen.length === 0, `told again: ${JSON.stringify(seen)}`);
      // Coins of the fight may still come in; the smallest reward is 250.
      c.assert((await gold(a)) < before + 250, `gold ${before} to ${await gold(a)}`);
      await openFromMenu(a);
      c.assert((await panel(a).locator('[data-achievement][data-done=true]').count()) === 2, 'still two done');
      await panel(a).locator('[data-tab=collection]').click();
      await panel(a).locator('[data-page=first_term] .mmo-book-head').click();
      const step = await panel(a).locator('[data-entry=sproutling]').getAttribute('data-step');
      c.assert(step === '1', `sproutling step ${step}`);
      return `gold ${before}, two done, the sproutling met`;
    });

    await c.step('On an upright Vietnamese phone the panel fits and its buttons take a finger', async ({ shot }) => {
      const b = await c.newPlayer({ name: 'Bich', locale: 'vi', screen: PORTRAIT, query: '&touch=1' });
      await openFromMenu(b);
      await shot(b, 'phone-achievements');
      const tabs = panel(b).locator('[data-tab=collection]');
      await tabs.tap();
      await panel(b).locator('[data-page=uniques] .mmo-book-head').tap();
      await sleep(300);
      await shot(b, 'phone-uniques');
      const box = await panel(b).evaluate((el) => {
        const body = el.querySelector('.body');
        const heads = [...el.querySelectorAll('.mmo-book-head, .mmo-book-filter .btn')];
        return {
          over: body.scrollWidth - body.clientWidth,
          right: el.getBoundingClientRect().right,
          low: Math.min(...heads.map((h) => h.getBoundingClientRect().height)),
        };
      });
      c.assert(box.over <= 0 && box.right <= 390 && box.low >= 36, JSON.stringify(box));
      await b.page.locator('[data-testid=panel-book] [data-act=close]').tap();
      await panel(b).waitFor({ state: 'detached', timeout: 5000 });
      return `${JSON.stringify(box)}; closed, the panel is out of the page`;
    });
  },
};
