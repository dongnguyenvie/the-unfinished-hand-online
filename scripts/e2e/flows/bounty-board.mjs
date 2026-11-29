// The warden's board: its offers at Bram, one taken, hunted and paid, and the same board in Vietnamese. Reading,
// taking and handing in are clicks on the dialogue window; the debug kit gives the level, brings the quarry and
// carries the hero to the hunting ground.
import { sleep } from '../lib/stack.mjs';
import { Story } from '../lib/story.mjs';
import { untilTrue } from '../lib/page.mjs';

const quests = async (p) => (await p.snap()).quests;

/** Walks to Bram and opens his dialogue with E. */
async function openBram(story, p) {
  const bram = () => p.probe().then((q) => q.npcs.find((n) => n.key === 'bram'));
  await story.approach((await bram()) ?? story.npcSpot('bram'), 3);
  await story.approach(await bram(), 3);
  await p.page.keyboard.press('e');
  await p.page.locator('[data-testid=panel-dialogue]').waitFor({ timeout: 8000 });
}

export default {
  title: 'The warden’s board offers bounties; one is taken, hunted and paid.',
  async run(c) {
    let a;
    let story;
    let offer;

    await c.step('A level 10 warden asks Bram for the board and reads its offers', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria' });
      await c.debug.op(a.id, 'setLevel', { level: 10 });
      await c.debug.op(a.id, 'god', { on: true });
      await a.waitFor('s.hud.level === 10', 15_000);
      story = new Story(c, a, []);
      await openBram(story, a);
      await a.page.locator('[data-act=board]').click({ timeout: 8000 });
      await a.page.locator('[data-testid=bounty-board] [data-act=take]').first().waitFor({ timeout: 8000 });
      const { offers } = await quests(a);
      c.assert(offers.length >= 2, `offers: ${JSON.stringify(offers)}`);
      offer = offers.find((o) => o.key === 'bounty_cull');
      c.assert(offer, `no cull offer: ${offers.map((o) => o.key).join(', ')}`);
      await shot(a, 'board');
      return offers.map((o) => `${o.key} ×${o.need} (${o.xp} xp, ${o.gold} gold)`).join('; ');
    });

    await c.step('Take the cull: the journal names the quarry and the count', async ({ shot }) => {
      await a.page.locator('[data-testid=bounty-board] [data-quest=bounty_cull] [data-act=take]').click();
      await a.waitFor("s.quests.active.some((q) => q.key === 'bounty_cull')", 10_000);
      await a.page.keyboard.press('Escape');
      await a.page.keyboard.press('j');
      const row = a.page.locator('[data-testid=panel-journal] [data-quest=bounty_cull]');
      await row.waitFor({ timeout: 5000 });
      const text = await row.innerText();
      c.assert(text.includes(`/${offer.need})`), `journal: ${text}`);
      await shot(a, 'journal');
      await a.page.keyboard.press('j');
      return text.replace(/\s+/g, ' ').slice(0, 200);
    });

    await c.step('Hunt the quarry until the bounty is ready', async ({ shot }) => {
      const b = (await quests(a)).bounties.find((x) => x.key === 'bounty_cull');
      c.assert(b?.monster, `no quarry in ${JSON.stringify(b)}`);
      await story.outside(b.monster);
      await untilTrue(
        `${b.need} ${b.monster} killed`,
        async () => {
          const q = (await quests(a)).active.find((x) => x.key === 'bounty_cull');
          if (q?.ready) return true;
          await story.fight((m) => (m.key || m.name) === b.monster, b.monster);
          return false;
        },
        { timeoutMs: 180_000 },
      );
      await shot(a, 'hunted');
      return `${b.need} × ${b.monster}`;
    });

    await c.step('Talking to Bram hands it in: the board’s pay arrives and it posts again', async ({ shot }) => {
      // Gold drops of the hunt are in already: only the hand-in adds from here.
      await story.approach(story.npcSpot('bram'), 3);
      const gold0 = Number((await a.snap()).hud.gold);
      await openBram(story, a);
      await a.waitFor("!s.quests.active.some((q) => q.key === 'bounty_cull')", 10_000);
      const toast = a.page.locator('#toast.show');
      await toast.waitFor({ timeout: 5000 });
      const words = await toast.innerText();
      c.assert(words.includes(`${offer.xp} xp`) && words.includes(`${offer.gold} gold`), `toast: ${words}`);
      await shot(a, 'paid');
      await untilTrue('the gold', async () => Number((await a.snap()).hud.gold) >= gold0 + offer.gold, {
        timeoutMs: 8000,
      });
      await a.page.locator('[data-act=board]').click({ timeout: 8000 });
      await sleep(1500);
      const { offers } = await quests(a);
      c.assert(offers.length >= 1, 'the board is empty after the hand-in');
      await shot(a, 'posted-again');
      return `${words.replace(/\s+/g, ' ')}; gold ${gold0} to ${(await a.snap()).hud.gold}; now offered: ${offers.map((o) => o.key).join(', ')}`;
    });

    await c.step('The same board in Vietnamese', async ({ shot }) => {
      const b = await c.newPlayer({ name: 'Bich', locale: 'vi' });
      const other = new Story(c, b, []);
      await openBram(other, b);
      await b.page.locator('[data-act=board]').click({ timeout: 8000 });
      const board = b.page.locator('[data-testid=bounty-board]');
      await board.locator('[data-act=take]').first().waitFor({ timeout: 8000 });
      const text = await board.innerText();
      c.assert(text.includes('Bảng Treo Thưởng') && /Săn|Thu thập/.test(text), `board: ${text}`);
      await shot(b, 'board-vi');
      return text.replace(/\s+/g, ' ').slice(0, 160);
    });
  },
};
