// Drops are for everyone (mmo.md M9, the owner's change of 2026-12-04), with two heroes in Vietnamese: A throws an item
// out of the bag and B, who sees it with its label, takes it; A kills a boss and B, who did nothing, sees its items
// (never A's gold) and takes one. Both come back to the game (a page load, so a new lease from the database) and each
// item is B's alone. Everything goes through the real page: the bag's button and clicks on the drops.
import { seeOther, stores, untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const FIELD = 'ghost_road';

/** The bag as `{uid, slot}`; worn gear is not in it. */
const bag = (p) => stores(p, (s) => s.economy.bag.value.flatMap((it, slot) => (it ? [{ uid: it.uid, slot }] : [])));
const uids = async (p) => (await bag(p)).map((i) => i.uid);
const drops = async (p) => (await p.probe()).drops;
const same = (a, b) => Math.hypot(a.x - b.x, a.z - b.z) < 0.6;
const labels = (p) =>
  p.page.evaluate(() =>
    [...globalThis.document.querySelectorAll('.np.loot')]
      .filter((el) => el.style.visibility !== 'hidden' && el.style.opacity !== '0')
      .map((el) => el.textContent),
  );

/** `p` clicks the drops `p` sees until a new item is in the bag; its uid. */
async function take(p, want) {
  const had = new Set(await uids(p));
  for (let i = 0; i < 25; i++) {
    const me = await p.probe();
    const d = me.drops
      .filter((x) => !want || same(x, want))
      .sort((a, b) => Math.hypot(a.x - me.x, a.z - me.z) - Math.hypot(b.x - me.x, b.z - me.z))[0];
    if (d) {
      if (Math.hypot(d.x - me.x, d.z - me.z) > 1.6)
        await p.walkTo(d.x, d.z, { within: 1.4, timeoutMs: 8000 }).catch(() => {});
      const now = (await drops(p)).find((x) => x.slot === d.slot);
      if (now && now.sx > 0) await p.page.mouse.click(now.sx, now.sy);
    }
    await sleep(500);
    const got = (await uids(p)).find((u) => !had.has(u));
    if (got) return got;
  }
  throw new Error(`${p.name} took nothing`);
}

export default {
  title: 'Two heroes: B sees and takes what A throws out and what A’s kill drops; it is B’s after both come back.',
  async run(c) {
    let a;
    let b;
    let thrown;
    let looted;
    await c.step('Two heroes side by side in a field', async () => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria', preset: 'lvl30-geared', locale: 'vi' }),
        c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared', locale: 'vi' }),
      ]);
      for (const p of [a, b]) {
        await c.debug.op(p.id, 'zone', { zx: 0, zz: -1 });
        await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
        await c.debug.op(p.id, 'teleportArea', { area: FIELD });
        await c.debug.op(p.id, 'god', { on: true });
        await p.dbg((d) => d.pinHour(12));
      }
      await seeOther(a, b.character.name);
      return 'in view of each other';
    });

    await c.step('A throws a rare axe out with the bag’s button; it is saved as A’s before that', async ({ shot }) => {
      const had = new Set(await uids(a));
      await c.debug.op(a.id, 'giveItem', { base: 'axe', ilvl: 20, rarity: 2 });
      const it = await untilTrue('the axe in the bag', async () => (await bag(a)).find((i) => !had.has(i.uid)));
      thrown = it.uid;
      // A periodic save stores the row as A's: the hand-over has to move it.
      await sleep(33_000);
      await a.openPanel('bag');
      await stores(a, (s, slot) => void (s.economy.picked.value = slot), it.slot);
      const btn = a.page.locator('[data-act=discard]');
      await btn.waitFor({ timeout: 5000 });
      await shot(a, 'bag');
      const hint = await btn.getAttribute('title');
      await btn.click();
      await untilTrue('the axe to leave the bag', async () => !(await uids(a)).includes(thrown));
      await a.openPanel(false);
      return `uid ${thrown}; hint: ${hint}`;
    });

    await c.step('B sees it on the ground with its label; it does not fly back to A', async ({ shot }) => {
      const d = await untilTrue('the axe on B’s screen', async () => (await drops(b))[0]);
      const words = await untilTrue('its label on B’s screen', async () => {
        const l = await labels(b);
        return l.length ? l : null;
      });
      await shot(b, 'sees-thrown');
      await shot(a, 'sees-thrown');
      await sleep(2000);
      c.assert(!(await uids(a)).includes(thrown), 'the axe flew back to A');
      c.assert(
        (await drops(a)).some((x) => same(x, d)),
        'A does not see it',
      );
      return words.join(', ');
    });

    await c.step('B takes it; A no longer sees it', async ({ shot }) => {
      const got = await take(b);
      c.assert(got === thrown, `B got uid ${got}, A threw ${thrown}`);
      await untilTrue('the drop to leave A’s screen', async () => (await drops(a)).length === 0);
      await shot(b, 'took-thrown');
      return `uid ${got}`;
    });

    await c.step('A alone kills a boss; B sees its items, and none of the rest', async ({ shot }) => {
      const at = await a.probe();
      const before = new Set(at.mobs.map((m) => m.slot));
      await c.debug.op(a.id, 'spawn', {
        monster: 'bristlehog',
        rank: 2,
        level: 5,
        x: Math.round(at.x) + 3,
        z: Math.round(at.z),
      });
      const boss = await untilTrue('the boss', async () =>
        (await a.probe()).mobs.find((m) => m.kind === 'monster' && !before.has(m.slot)),
      );
      await untilTrue(
        'the boss to fall',
        async () => {
          await a.target(boss.slot);
          await a.cast(0);
          const m = (await a.probe()).mobs.find((x) => x.slot === boss.slot && x.gen === boss.gen);
          return !m || m.dead;
        },
        { timeoutMs: 60_000, everyMs: 350 },
      );
      await sleep(1500);
      const seen = await untilTrue('its items on B’s screen', async () => {
        const l = await drops(b);
        return l.length ? l : null;
      });
      const words = await labels(b);
      c.assert(!words.some((w) => / vàng$/.test(w)), `B sees A's gold: ${words.join(', ')}`);
      await shot(b, 'sees-boss-loot');
      await shot(a, 'sees-boss-loot');
      return `B sees ${seen.length} items: ${words.join(', ')}`;
    });

    await c.step('B takes one; A no longer sees that one', async ({ shot }) => {
      const me = await b.probe();
      const d = me.drops.sort((p, q) => Math.hypot(p.x - me.x, p.z - me.z) - Math.hypot(q.x - me.x, q.z - me.z))[0];
      const n = (await drops(a)).length;
      looted = await take(b, d);
      await untilTrue('A to see one drop less', async () => (await drops(a)).length < n);
      await shot(b, 'took-boss-loot');
      await shot(a, 'one-less');
      return `uid ${looted}`;
    });

    await c.step('Both come back from the database: both items are B’s, A has neither', async ({ shot }) => {
      await Promise.all([a.page.goto('about:blank'), b.page.goto('about:blank')]);
      await sleep(2000);
      for (const p of [a, b]) await p.enterGame();
      const mine = await untilTrue('B’s bag', async () => {
        const l = await uids(b);
        return l.length ? l : null;
      });
      const theirs = await uids(a);
      c.assert(mine.includes(thrown) && mine.includes(looted), `B has ${mine.join(', ')}`);
      c.assert(!theirs.includes(thrown) && !theirs.includes(looted), `A has ${theirs.join(', ')}`);
      await b.openPanel('bag');
      await sleep(600);
      await shot(b, 'bag-after');
      await a.openPanel('bag');
      await sleep(600);
      await shot(a, 'bag-after');
      return `B ${mine.length} items, A ${theirs.length}`;
    });
  },
};
