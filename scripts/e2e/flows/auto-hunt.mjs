// Auto hunt (docs/specs/client.md §9.9), in Vietnamese: Z turns it on in a field, the badge's Settings button opens
// its rows (near range, walk back after a death, stop on a full bag), it kills two monsters spawned beside the hero and
// picks up an item the hero owns, a hidden tab is told about on return, a death sends the hero back to the spot from
// the waystone where the hunt goes on, and a full bag stops it by itself. Everything goes through the real page: the Z
// key, the badge and the Settings chips; the debug kit only spawns, drops and fills the bag.
import { stores, untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';

const FIELD = 'ghost_road';

const hunt = async (p) => (await p.probe()).hunt;
const bagFree = (p) => stores(p, (s) => s.economy.bag.value.filter((it) => !it).length);
const toast = async (p) => (await p.page.locator('#toast').innerText()).replace(/\s+/g, ' ');

/** Spawns `n` weak monsters a few metres from the hero; their slots. */
async function spawnNear(c, p, n, opts = {}) {
  const at = await p.probe();
  const before = new Set(at.mobs.map((m) => m.slot));
  await c.debug.op(p.id, 'spawn', {
    monster: opts.monster ?? 'bristlehog',
    rank: opts.rank ?? 0,
    level: opts.level ?? 1,
    count: n,
    x: Math.round(at.x) + 3,
    z: Math.round(at.z),
  });
  return untilTrue(`${n} monsters spawned`, async () => {
    const fresh = (await p.probe()).mobs.filter((m) => m.kind === 'monster' && !before.has(m.slot));
    return fresh.length >= n ? fresh.map((m) => m.slot) : null;
  });
}

export default {
  title: 'Auto hunt: Z, two kills, one item picked up, a hidden tab, back after a death, and a stop on a full bag.',
  async run(c) {
    let p;
    let spot;

    await c.step('A hero in a field', async () => {
      p = await c.newPlayer({ name: 'Hunter', preset: 'lvl30-geared', locale: 'vi' });
      await c.debug.op(p.id, 'zone', { zx: 0, zz: -1 });
      await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(p.id, 'teleportArea', { area: FIELD });
      await c.debug.op(p.id, 'god', { on: true });
      await p.dbg((d) => d.pinHour(12));
      await sleep(800);
      return 'in the field';
    });

    await c.step('Z turns the hunt on; the badge shows', async ({ shot }) => {
      spot = await p.probe();
      await p.page.keyboard.press('KeyZ');
      await p.page.locator('[data-testid=auto-hunt]').waitFor({ timeout: 5000 });
      await untilTrue('the hunt to run', async () => (await hunt(p)).live);
      await shot(p, 'on');
      return toast(p);
    });

    await c.step('The badge’s Settings opens the hunt rows; three are changed', async ({ shot }) => {
      await p.page.locator('[data-act=hunt-settings]').click();
      await p.page.locator('[data-testid=hunt-settings]').waitFor({ timeout: 5000 });
      for (const id of ['hunt-range-near', 'hunt-after-death-return', 'hunt-bag-full-true']) {
        await p.page.locator(`[data-testid=${id}]`).click();
        c.assert((await p.page.locator(`[data-testid=${id}]`).getAttribute('aria-pressed')) === 'true', `${id} not on`);
      }
      await shot(p, 'settings');
      await p.page.keyboard.press('Escape');
      await sleep(400);
      const h = await hunt(p);
      c.assert(h.on, 'the hunt stopped while the settings were open');
      return 'near, go back, stop on a full bag';
    });

    await c.step('It kills two monsters spawned beside the hero by itself', async ({ shot }) => {
      await spawnNear(c, p, 2);
      const h = await untilTrue(
        'two kills',
        async () => {
          const s = await hunt(p);
          c.assert(s.on, 'the hunt stopped');
          return s.kills >= 2 ? s : null;
        },
        { timeoutMs: 60_000, everyMs: 500 },
      );
      await shot(p, 'two-kills');
      const words = await p.page.locator('[data-testid=auto-hunt-stats]').innerText();
      return `${h.kills} kills, ${h.xp} EXP; badge: ${words}`;
    });

    await c.step('It picks up an item of the hero’s on the ground', async ({ shot }) => {
      const free = await bagFree(p);
      const had = (await hunt(p)).items;
      await c.debug.op(p.id, 'giveItem', { base: 'sword', ilvl: 30, rarity: 2, ground: true });
      await untilTrue('the item to be picked up', async () => (await hunt(p)).items > had, {
        timeoutMs: 30_000,
        everyMs: 400,
      });
      c.assert((await bagFree(p)) === free - 1, 'the bag did not take it');
      await shot(p, 'picked');
      return `${(await hunt(p)).items} items`;
    });

    await c.step('A tab hidden for a while is told about on return', async ({ shot }) => {
      const flip = (hidden) =>
        p.page.evaluate((h) => {
          const doc = globalThis.document;
          Object.defineProperty(doc, 'hidden', { configurable: true, get: () => h });
          doc.dispatchEvent(new globalThis.Event('visibilitychange'));
        }, hidden);
      await flip(true);
      await sleep(3500);
      await flip(false);
      const words = await untilTrue('the paused line', async () => {
        const w = await toast(p);
        return w.includes('rời tab') ? w : null;
      });
      await shot(p, 'away');
      c.assert((await hunt(p)).on, 'the hunt stopped');
      return words;
    });

    await c.step(
      'A death sends the hero back to the spot from the waystone, and the hunt goes on',
      async ({ shot }) => {
        await c.debug.op(p.id, 'god', { on: false });
        await spawnNear(c, p, 3, { rank: 1, level: 60 });
        await untilTrue('the hero to fall', async () => (await p.probe()).dead, { timeoutMs: 60_000, everyMs: 300 });
        c.assert((await hunt(p)).back === 1, 'the hunt did not wait to go back');
        await shot(p, 'fell');
        // Before the next blow: the walk back and the hunt after it run with the hero unhurt.
        await untilTrue('the hero to rise', async () => !(await p.probe()).dead, { timeoutMs: 15_000 });
        await c.debug.op(p.id, 'god', { on: true });
        await untilTrue('the walk back', async () => (await hunt(p)).back === 2, { timeoutMs: 10_000 });
        await shot(p, 'walking-back');
        const h = await untilTrue(
          'the hunt to go on at the spot',
          async () => {
            const s = await hunt(p);
            return s.on && s.live && s.back === 0 ? s : null;
          },
          { timeoutMs: 120_000, everyMs: 500 },
        );
        const me = await p.probe();
        const off = Math.hypot(me.x - spot.x, me.z - spot.z);
        c.assert(off < 8, `back ${off.toFixed(1)} m from the spot`);
        await shot(p, 'back');
        return `deaths ${h.deaths}, ${off.toFixed(1)} m from the spot`;
      },
    );

    await c.step('A full bag stops it by itself', async ({ shot }) => {
      const free = await bagFree(p);
      for (let i = 0; i < free; i++) await c.debug.op(p.id, 'giveItem', { base: 'axe', ilvl: 10, rarity: 2 });
      await untilTrue('the bag to fill', async () => (await bagFree(p)) === 0);
      await c.debug.op(p.id, 'giveItem', { base: 'sword', ilvl: 30, rarity: 2, ground: true });
      await untilTrue('the hunt to stop', async () => !(await hunt(p)).on, { timeoutMs: 30_000, everyMs: 300 });
      const words = await toast(p);
      c.assert(words.includes('túi đầy'), `toast reads "${words}"`);
      c.assert((await p.page.locator('[data-testid=auto-hunt]').count()) === 0, 'the badge stayed');
      await shot(p, 'stopped');
      return words;
    });
  },
};
