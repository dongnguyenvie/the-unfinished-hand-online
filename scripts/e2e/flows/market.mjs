// The market end to end with two accounts: A lists an item at the clerk, B buys it, the item reaches B by mail, the
// sale reaches A by mail, both claim. Everything goes through the real client (the clerk panel's own store
// methods) and the real REST and wire paths; the debug kit only gives A the item and B the gold.
import { sleep } from '../lib/stack.mjs';

const PRICE = 120;

/** Runs `fn(economy, arg)` in the page against the Economy store. */
const eco = (p, fn, arg) =>
  p.dbg((d, a) => new Function('e', 'arg', `return (${a.src})(e, arg)`)(d.stores().economy, a.arg), {
    src: fn.toString(),
    arg,
  });

async function untilTrue(what, fn, { timeoutMs = 20_000, everyMs = 500 } = {}) {
  const t0 = Date.now();
  let last;
  while (Date.now() - t0 < timeoutMs) {
    last = await fn();
    if (last) return last;
    await sleep(everyMs);
  }
  throw new Error(`timed out after ${timeoutMs} ms waiting for ${what}`);
}

export default {
  title: 'Two accounts trade through the market clerk: list, buy, mail both ways, claim.',
  async run(c) {
    let a;
    let b;
    await c.step('Two accounts, two heroes, both in hearthmere', async ({ shot }) => {
      [a, b] = await Promise.all([c.newPlayer({ name: 'Aria' }), c.newPlayer({ name: 'Bryn', locale: 'vi' })]);
      await shot(a, 'seller');
      await shot(b, 'buyer');
      return `A ${a.character.name} (en), B ${b.character.name} (vi)`;
    });

    await c.step('Debug kit: A gets an axe, B gets 1000 gold', async () => {
      await c.debug.op(a.id, 'giveItem', { base: 'axe', ilvl: 5, rarity: 2 });
      await c.debug.op(b.id, 'setGold', { gold: 1000 });
      await a.waitFor('s.economy && s.economy.bag >= 1', 10_000);
      await b.waitFor('s.hud.gold >= 1000', 10_000);
      return 'A bag has the axe; B gold 1000';
    });

    await c.step('A walks to the market clerk, opens the market, lists the axe at 120 gold', async ({ shot }) => {
      const clerk = (await a.probe()).npcs.find((n) => n.key === 'rowan');
      c.assert(clerk, 'the market clerk (rowan) is not in view');
      await a.walkTo(clerk.x, clerk.z, { within: 2 });
      await a.talk('rowan');
      await a.waitFor("s.panels.includes('market')", 5_000);
      const bag = await eco(a, (e) => e.bag.value.findIndex(Boolean));
      c.assert(bag >= 0, 'no item in the bag');
      await eco(
        a,
        (e, n) => {
          e.price.value = String(n.price);
          e.list(n.bag);
        },
        { bag, price: PRICE },
      );
      await shot(a, 'listing');
      return `bag slot ${bag}`;
    });

    await c.step('B sees the listing in the market (REST), at 120 gold', async ({ shot }) => {
      const clerk = (await b.probe()).npcs.find((n) => n.key === 'rowan');
      await b.walkTo(clerk.x, clerk.z, { within: 2 });
      await b.talk('rowan');
      await b.waitFor("s.panels.includes('market')", 5_000);
      const listing = await untilTrue(
        'the listing to reach the market',
        async () => {
          await eco(b, (e) => e.loadMarket());
          return eco(b, (e) => e.listings.value.find((l) => l.price === 120 && l.item.base === 'axe') ?? null);
        },
        { timeoutMs: 60_000, everyMs: 2_000 },
      );
      await shot(b, 'browse');
      return `listing ${listing.id.slice(0, 8)} at ${listing.price} gold`;
    });

    await c.step('B buys it; B gold falls by 120', async ({ shot }) => {
      const before = (await b.snap()).hud.gold;
      await eco(b, (e) => e.buy(e.listings.value.find((l) => l.price === 120 && l.item.base === 'axe')));
      await b.waitFor(`s.hud.gold <= ${before - PRICE}`, 15_000);
      await shot(b, 'bought');
      return `gold ${before} to ${(await b.snap()).hud.gold}`;
    });

    await c.step('The axe arrives for B by mail; B claims it into the bag', async ({ shot }) => {
      const mail = await untilTrue(
        'B mail with the axe',
        async () => {
          await eco(b, (e) => e.loadMail());
          return eco(b, (e) => e.mail.value.find((m) => m.items.length > 0) ?? null);
        },
        { timeoutMs: 60_000, everyMs: 2_000 },
      );
      const bagBefore = (await b.snap()).economy.bag;
      await eco(b, (e, id) => e.claim(e.mail.value.find((m) => m.id === id)), mail.id);
      await b.waitFor(`s.economy.bag > ${bagBefore}`, 15_000);
      await shot(b, 'claimed');
      return `mail ${mail.kind}, bag ${bagBefore} to ${(await b.snap()).economy.bag}`;
    });

    await c.step('The sale reaches A by mail (120 minus the fee); A claims the gold', async ({ shot }) => {
      const goldBefore = (await a.snap()).hud.gold;
      const mail = await untilTrue(
        'A sale mail',
        async () => {
          await eco(a, (e) => e.loadMail());
          return eco(a, (e) => e.mail.value.find((m) => m.gold > 0) ?? null);
        },
        { timeoutMs: 60_000, everyMs: 2_000 },
      );
      await eco(a, (e, id) => e.claim(e.mail.value.find((m) => m.id === id)), mail.id);
      await a.waitFor(`s.hud.gold > ${goldBefore}`, 15_000);
      await shot(a, 'paid');
      const goldAfter = (await a.snap()).hud.gold;
      c.assert(goldAfter - goldBefore > 0 && goldAfter - goldBefore <= PRICE, `gold ${goldBefore} to ${goldAfter}`);
      return `sale mail ${mail.gold} gold; gold ${goldBefore} to ${goldAfter}`;
    });
  },
};
