// Direct trade between two heroes (P20) through the real UI: an ask out of reach refused with its line; the player
// menu's Trade, the ask declined and the wait cancelled; then asked again and accepted, an item and gold on the table,
// a lock undone by the other side's change, both locked and confirmed, and the item and gold moved; last, a table
// closed by its ✕ that leaves both bags as they were. A is Vietnamese (the default shown), B English. The debug kit
// only places the heroes and gives A the axes and both the gold.
import { seeOther, stores, untilTrue } from '../lib/page.mjs';

const GOLD_A = 100;
const GOLD_B = 500;

const panel = (p) => p.page.locator('[data-testid=panel-trade]');
const place = (c, p, x, z) => c.debug.op(p.id, 'teleport', { x: Math.round(x), z: Math.round(z) });

/** Where `name` is drawn on `p`'s screen, a little above the feet. */
async function at(p, name) {
  const m = await untilTrue(
    `${name} on ${p.name}'s screen`,
    async () => {
      const o = await seeOther(p, name);
      return o.sx > 0 ? o : null;
    },
    { timeoutMs: 15_000, everyMs: 300 },
  );
  return { x: m.sx, y: m.sy - 24 };
}

/** `p` opens the player menu on `name` with a right click and presses Trade. */
async function askByMenu(p, name) {
  const pt = await at(p, name);
  await p.page.mouse.move(pt.x, pt.y);
  await p.page.mouse.down({ button: 'right' });
  await p.page.mouse.up({ button: 'right' });
  const card = p.page.locator('#player-card');
  await card.waitFor({ timeout: 5_000 });
  await card.locator('[data-act=trade]').click();
}

/** Whether `p`'s chat log has a line holding `text`. */
const saw = (p, text) =>
  untilTrue(`"${text}" in ${p.name}'s chat`, () =>
    stores(p, (s, t) => s.social.chat.value.some((l) => l.text.includes(t)), text),
  );

/** The trade state of `p`'s client: both sides and the two tables' item counts. */
const state = (p) =>
  stores(p, (s) => ({
    partner: s.social.trade.partner.value?.name ?? null,
    asked: s.social.trade.asked.value?.name ?? null,
    ask: s.social.trade.ask.value?.name ?? null,
    mine: s.social.trade.mine.value,
    theirs: s.social.trade.theirs.value,
    onMine: s.economy.tradeMine.value.filter(Boolean).length,
    onTheirs: s.economy.tradeTheirs.value.filter(Boolean).length,
  }));

const bagCount = async (p) => (await p.snap()).economy.bag;
const gold = async (p) => (await p.snap()).economy.gold;

export default {
  title:
    'Two heroes trade through the player menu: an ask out of reach refused, an ask declined and withdrawn, then an axe for gold locked, confirmed and moved, and a table closed by its ✕.',
  async run(c) {
    let a;
    let b;
    let home;
    await c.step('Two heroes side by side in Hearthmere; A has two axes and 100 gold, B 500 gold', async () => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria', locale: 'vi' }),
        c.newPlayer({ name: 'Bryn', locale: 'en' }),
      ]);
      const pa = await a.probe();
      home = { x: pa.x, z: pa.z };
      await place(c, b, home.x + 2, home.z);
      for (let i = 0; i < 2; i++) await c.debug.op(a.id, 'giveItem', { base: 'axe', ilvl: 5, rarity: 2 });
      await c.debug.op(a.id, 'setGold', { gold: GOLD_A });
      await c.debug.op(b.id, 'setGold', { gold: GOLD_B });
      await a.waitFor(`s.economy && s.economy.bag >= 2 && s.economy.gold === ${GOLD_A}`, 10_000);
      await b.waitFor(`s.economy && s.economy.gold === ${GOLD_B}`, 10_000);
      await seeOther(a, b.character.name);
      await seeOther(b, a.character.name);
      return `A ${a.character.name} (vi), bag ${await bagCount(a)}; B ${b.character.name} (en)`;
    });

    await c.step('Out of reach: A asks B from 20 m and gets the "stand closer" line', async ({ shot }) => {
      await place(c, b, home.x + 20, home.z);
      const them = await untilTrue('B 20 m away on A', async () => {
        const m = (await a.probe()).mobs.find((x) => x.kind === 'player' && x.name.includes(b.character.name));
        return m && Math.hypot(m.x - home.x, m.z - home.z) > 10 ? m : null;
      });
      await stores(a, (s, [slot, name]) => s.social.trade.request(slot, name), [them.slot, b.character.name]);
      await saw(a, 'hãy đứng gần nhau hơn');
      const st = await state(a);
      c.assert(!st.asked && !st.partner, `A after the refusal: ${JSON.stringify(st)}`);
      c.assert((await state(b)).ask === null, 'B was asked from out of reach');
      await shot(a, 'refused-too-far');
      await place(c, b, home.x + 2, home.z);
      return 'refused with the tooFar line, nothing waits';
    });

    await c.step("A presses Trade in B's player menu; B declines; A withdraws the ask", async ({ shot }) => {
      await askByMenu(a, b.character.name);
      await a.page.locator('[data-testid=trade-waiting]').waitFor({ timeout: 5_000 });
      const ask = b.page.locator('[data-testid=trade-ask]');
      await ask.waitFor({ timeout: 10_000 });
      c.assert((await ask.innerText()).includes(a.character.name), `B's ask: ${await ask.innerText()}`);
      await shot(a, 'waiting');
      await shot(b, 'ask');
      await ask.locator('[data-act=no]').click();
      await ask.waitFor({ state: 'detached', timeout: 3_000 });
      // A decline tells the asker nothing: A still waits until they withdraw.
      c.assert(await a.page.locator('[data-testid=trade-waiting]').isVisible(), "A's wait closed on a decline");
      await a.page.locator('[data-testid=trade-waiting] [data-act=trade-withdraw]').click();
      await a.page.locator('[data-testid=trade-waiting]').waitFor({ state: 'detached', timeout: 3_000 });
      return 'asked, declined, withdrawn';
    });

    await c.step('A asks again; B accepts: both have the table open', async ({ shot }) => {
      await askByMenu(a, b.character.name);
      const ask = b.page.locator('[data-testid=trade-ask]');
      await ask.waitFor({ timeout: 10_000 });
      await ask.locator('[data-act=yes]').click();
      await panel(a).waitFor({ timeout: 10_000 });
      await panel(b).waitFor({ timeout: 10_000 });
      c.assert(!(await a.page.locator('[data-testid=trade-waiting]').isVisible()), 'A still shows the wait');
      const sa = await state(a);
      const sb = await state(b);
      c.assert(sa.partner === b.character.name && sb.partner === a.character.name, `${sa.partner} / ${sb.partner}`);
      await saw(a, `Đã mở giao dịch với ${b.character.name}`);
      await saw(b, `Trade with ${a.character.name} opened`);
      await shot(a, 'table-open');
      await shot(b, 'table-open');
      return `A trades with ${sa.partner}, B with ${sb.partner}`;
    });

    await c.step("A puts an axe on the table, B puts 200 gold: each sees the other's offer", async ({ shot }) => {
      // The bag grid is the panel's last grid; the first item cell is an axe.
      await panel(a).locator('.body > .mmo-grid button.mmo-cell:not(.dim)').first().click();
      await panel(b).locator('[data-side=theirs] button.mmo-cell').first().waitFor({ timeout: 10_000 });
      c.assert((await state(a)).onMine === 1, `A's own table: ${JSON.stringify(await state(a))}`);
      await panel(b).locator('[data-testid=trade-gold]').fill('200');
      await panel(b).locator('[data-act=trade-gold]').click();
      await untilTrue("B's gold on A's table", async () => (await state(a)).theirs.gold === 200);
      c.assert((await panel(a).locator('[data-testid=trade-their-gold]').innerText()).includes('200'), 'gold line');
      const sb = await state(b);
      c.assert(sb.onTheirs === 1 && sb.mine.gold === 200, `B: ${JSON.stringify(sb)}`);
      // B looks at the axe's lines.
      await panel(b).locator('[data-side=theirs] button.mmo-cell').first().click();
      await panel(b).locator('.mmo-detail').waitFor({ timeout: 3_000 });
      await shot(a, 'offers');
      await shot(b, 'offers');
      return 'A: one axe; B: 200 gold';
    });

    await c.step("A locks; B's gold change unlocks A; both lock, Confirm opens", async ({ shot }) => {
      const confirmA = panel(a).locator('[data-act=trade-confirm]');
      await panel(a).locator('[data-act=trade-lock]').click();
      await untilTrue('A locked on B', async () => (await state(b)).theirs.locked);
      c.assert(await confirmA.isDisabled(), 'Confirm opened with one side locked');
      c.assert(await panel(a).locator('[data-testid=trade-gold]').isDisabled(), "A's gold field is open while locked");
      await panel(b).locator('[data-testid=trade-gold]').fill('250');
      await panel(b).locator('[data-act=trade-gold]').click();
      await untilTrue('the change to unlock A', async () => {
        const s = await state(a);
        return !s.mine.locked && s.theirs.gold === 250;
      });
      await panel(a).locator('[data-act=trade-lock]').click();
      await panel(b).locator('[data-act=trade-lock]').click();
      await untilTrue('both locked on A', async () => {
        const s = await state(a);
        return s.mine.locked && s.theirs.locked;
      });
      await untilTrue('Confirm to open on A', async () => !(await confirmA.isDisabled()));
      await shot(a, 'both-locked');
      await shot(b, 'both-locked');
      return 'lock undone by the change, then both locked';
    });

    await c.step('Both confirm: the axe and 250 gold change hands', async ({ shot }) => {
      const bagA = await bagCount(a);
      const bagB = await bagCount(b);
      await panel(a).locator('[data-act=trade-confirm]').click();
      await untilTrue("A's confirm on B", async () => (await state(b)).theirs.confirmed);
      await shot(b, 'one-confirmed');
      await panel(b).locator('[data-act=trade-confirm]').click();
      await panel(a).waitFor({ state: 'detached', timeout: 10_000 });
      await panel(b).waitFor({ state: 'detached', timeout: 10_000 });
      await saw(a, `Giao dịch với ${b.character.name} hoàn tất`);
      await saw(b, `Trade with ${a.character.name} done`);
      await a.waitFor(`s.economy.gold === ${GOLD_A + 250} && s.economy.bag === ${bagA - 1}`, 10_000);
      await b.waitFor(`s.economy.gold === ${GOLD_B - 250} && s.economy.bag === ${bagB + 1}`, 10_000);
      await shot(a, 'done');
      await shot(b, 'done');
      return `A gold ${await gold(a)}, bag ${bagA} to ${await bagCount(a)}; B gold ${await gold(b)}, bag ${bagB} to ${await bagCount(b)}`;
    });

    await c.step('B opens a table with A and offers the axe; A closes it with ✕: nothing moves', async ({ shot }) => {
      const bagA = await bagCount(a);
      const bagB = await bagCount(b);
      await askByMenu(b, a.character.name);
      const ask = a.page.locator('[data-testid=trade-ask]');
      await ask.waitFor({ timeout: 10_000 });
      await ask.locator('[data-act=yes]').click();
      await panel(a).waitFor({ timeout: 10_000 });
      await panel(b).waitFor({ timeout: 10_000 });
      await panel(b).locator('.body > .mmo-grid button.mmo-cell:not(.dim)').first().click();
      await panel(a).locator('[data-side=theirs] button.mmo-cell').first().waitFor({ timeout: 10_000 });
      await panel(a).locator('[data-act=trade-close]').click();
      await panel(a).waitFor({ state: 'detached', timeout: 10_000 });
      await panel(b).waitFor({ state: 'detached', timeout: 10_000 });
      await saw(b, 'the trade was cancelled');
      await shot(b, 'cancelled');
      c.assert((await bagCount(a)) === bagA && (await bagCount(b)) === bagB, 'a bag changed on a cancel');
      const sa = await state(a);
      c.assert(!sa.partner && sa.onMine === 0 && sa.onTheirs === 0, `A after the cancel: ${JSON.stringify(sa)}`);
      return `closed; bags ${bagA} and ${bagB} as they were`;
    });
  },
};
