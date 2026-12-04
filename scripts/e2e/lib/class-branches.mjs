// A class's three branches, played (docs/content/class-branches.md): the choice at level 15, each branch chosen by
// clicks with its six slots filled and every skill of it used on monsters, the change at the sage (free, then paid), two
// skills borrowed from a second branch and a third refused, a reload, and the debug kit's level 60 heroes. The class is
// a parameter: flows/<class>-branches.mjs gives its rows.
import { readFileSync } from 'node:fs';

import { audio, clear, spawn } from './audio.mjs';
import { stores, untilTrue } from './page.mjs';
import { sleep } from './stack.mjs';

const T = (id) => `[data-testid=${id}]`;
const PHONE = { width: 844, height: 390, touch: true, dpr: 2 };
/** The branches' keys by row, as the web holds a choice. */
const ROWS = JSON.parse(readFileSync(new URL('../../../content/branches.json', import.meta.url))).map((r) => r.id);

const state = (p) =>
  stores(p, (s) => ({ bar: [...s.economy.bar.value], ...s.economy.branches.value, gold: s.economy.gold.value }));
const titles = async (p) => (await p.snap()).hud.slots.slice(0, 6).map((s) => s.title);
const points = async (p) => Number(await p.page.locator(T('skill-points')).getAttribute('data-left'));

/**
 * The flow of one class.
 *
 * - `branches`: its three, in the order of content/branches.json. Each: `name`, `basic`, `learn` (the points a level 15
 *   hero puts in, in an order the tree's gates allow), `bar` (the six names to seat; left out when learning fills the bar
 *   as wanted) or `place` (`[name, slot]` for the ones that need seating), `cast` (content keys, by name on the bar) and,
 *   optionally, `before` (a step of the class's own, run before its skills are used; it returns what it did). `runs`: its
 *   resource comes from the hero's legs, so a lap is run before each skill.
 * - `prep`: for a skill key that needs another cast first (a dash to a mark), that skill's name on the bar.
 * - `showcase`: a skill of the first branch whose tree card is shot.
 * - `ultimate`: at level 30 on the third branch: `learn`, `name`, `key` (put on `slot`, 1 without one).
 * - `repick`: at level 30 back to the second branch for gold: `learn`, `name`, `key` (put on `slot`).
 * - `borrow`: from the first branch, `take` (`[name, key, slot]`, two of them) and the `third` that is refused.
 * - `presets`: the debug kit's level 60 heroes, `[preset, branch index]`.
 * - `phone` (optional): each of those on an 844x390 touch screen in Vietnamese, `[preset, label, bar slots used]`.
 */
export function classBranches({ cls, title, branches, prep = {}, showcase, ultimate, repick, borrow, presets, phone }) {
  const [first, second, third] = branches;
  return {
    title,
    async run(c) {
      let a;
      let field;
      const refusals = new Set();

      const card = (name) => a.page.locator(T('branch-card')).filter({ has: a.page.locator(`h3:has-text("${name}")`) });
      const tab = async (name) => {
        await a.page.locator(`${T('panel-skills')} [data-tab=${name}]`).click();
        await sleep(250);
      };
      const openTree = async () => {
        if ((await a.page.locator(T('panel-skills')).count()) === 0) await a.page.keyboard.press('k');
        await a.page.locator(T('panel-skills')).waitFor({ timeout: 8000 });
      };
      const closePanels = async () => {
        await a.openPanel(false);
        await a.page.locator(T('panel-skills')).waitFor({ state: 'detached', timeout: 5000 });
      };
      const node = (name) => a.page.locator(`${T('panel-skills')} .node.k-skill[data-key="${name}"]`);
      const pick = async (name) => {
        await node(name).scrollIntoViewIfNeeded();
        if ((await node(name).getAttribute('aria-pressed')) !== 'true') await node(name).click();
        await a.page.locator(`${T('node-detail')} h3:has-text("${name}")`).waitFor({ timeout: 4000 });
      };
      const learn = async (name, ranks) => {
        await tab('tree');
        await pick(name);
        for (let i = 0; i < ranks; i++) {
          const before = await points(a);
          await a.page.locator(`${T('node-detail')} [data-act=learn]`).click();
          await untilTrue(`a point in ${name}`, async () => (await points(a)) === before - 1, { everyMs: 100 });
        }
      };
      const toBar = async (name, slot) => {
        await tab('tree');
        await pick(name);
        await a.page.locator(`${T('node-detail')} [data-act=bar][data-slot="${slot}"]`).click();
      };
      /** A choice on its card, asked again while the last fight still counts (burning foes far away keep it going). */
      const choose = async (name, act) => {
        await tab('branch');
        let text = '';
        const taken = async () => ((await card(name).getAttribute('class')) ?? '').includes(act);
        await untilTrue(
          `${name} as ${act}`,
          async () => {
            if (await taken()) return true;
            await card(name).locator(`[data-act=${act}]`).click();
            text = await a.page
              .locator(`${T('branch-confirm')} p`)
              .first()
              .innerText();
            await a.page.locator(T('branch-yes')).click();
            await sleep(1200);
            if (await taken()) return true;
            const { toast } = (await a.snap()).hud;
            if (toast) refusals.add(`${toast.title} ${toast.sub ?? ''}`.trim());
            return false;
          },
          { timeoutMs: 60_000, everyMs: 2000 },
        );
        return text;
      };
      /** The tree at the sage: out of a fight, beside Alder. */
      const openAtSage = async () => {
        if (field) await c.debug.op(a.id, 'teleport', { x: 0, z: 0 });
        const alder = await untilTrue('Alder in view', async () =>
          (await a.probe()).npcs.find((n) => n.key === 'alder'),
        );
        await c.debug.op(a.id, 'teleport', { x: Math.round(alder.x + 1), z: Math.round(alder.z + 1) });
        await sleep(6000); // Out of combat.
        await a.talk('alder');
        await a.page.locator(T('panel-sage')).waitFor({ timeout: 8000 });
        await a.page.locator(T('sage-open-tree')).click();
        await a.page.locator(T('panel-skills')).waitFor({ timeout: 8000 });
      };
      const toField = async () => {
        field = true;
        await c.debug.ops(a.id, [{ op: 'teleport', x: 90, z: 60 }, { op: 'god', on: true }, { op: 'clearCooldowns' }]);
        await sleep(1500);
      };
      /** A branch fed by its legs runs a lap before a skill that costs. */
      const lap = async () => {
        const at = await a.probe();
        for (const dx of [9, -9, 9, 0]) {
          await a.moveTo(at.x + dx, at.z);
          await sleep(1600);
        }
      };
      /** Uses each skill of `cast` on monsters until the game draws it; the foes are elites, so that they live for it. */
      const fight = async (cast, shot, level, runs = false) => {
        const done = [];
        for (const [key, name] of Object.entries(cast)) {
          if (runs) await lap();
          const at = await a.probe();
          const near = at.mobs.filter((m) => m.key === 'bristlehog' && Math.hypot(m.x - at.x, m.z - at.z) < 8);
          if (near.length < 2) await spawn(c, a, { monster: 'bristlehog', level, rank: 1, count: 3 });
          await c.debug.op(a.id, 'clearCooldowns');
          await clear(a);
          const slot = (await titles(a)).indexOf(name);
          c.assert(slot >= 0, `${name} is not on the bar: ${await titles(a)}`);
          let n = 0;
          await untilTrue(
            `${name} (${key}) to be used`,
            async () => {
              await a.target('bristlehog').catch(() => {});
              if (prep[key]) {
                await a.cast((await titles(a)).indexOf(prep[key]));
                await sleep(900);
                await c.debug.op(a.id, 'clearCooldowns');
              }
              // Two basic blows for each try, for the resource it costs or builds.
              await a.cast(n++ % 3 === 2 ? slot : 0);
              return (await audio(a)).counts[`skill:${key}`] > 0;
            },
            { timeoutMs: 40_000, everyMs: 450 },
          );
          await sleep(250);
          await shot(a, key);
          done.push(key);
        }
        return done.join(', ');
      };
      const fill = async (b) => {
        for (const [name, ranks] of b.learn) await learn(name, ranks);
        for (let slot = 1; slot < (b.bar?.length ?? 0); slot++) {
          await toBar(b.bar[slot], slot);
          await untilTrue(`${b.bar[slot]} on the bar`, async () => (await titles(a))[slot] === b.bar[slot]);
        }
        for (const [name, slot] of b.place ?? []) {
          await toBar(name, slot);
          await untilTrue(`${name} on the bar`, async () => (await titles(a))[slot] === name);
        }
        const bar = await untilTrue('six slots filled', async () => {
          const s = await state(a);
          return s.bar.every((id) => id >= 0) ? titles(a) : null;
        });
        c.assert(bar[0] === b.basic, `the attack slot holds ${bar[0]}`);
        return bar.join(', ');
      };

      await c.step('Level 14: the branches can be read, not chosen', async ({ shot }) => {
        a = await c.newPlayer({ name: 'Aria', cls });
        await c.debug.op(a.id, 'setLevel', { level: 14 });
        await a.waitFor('s.hud.level === 14', 15_000);
        await openTree();
        await tab('branch');
        c.assert((await a.page.locator(T('branch-card')).count()) === 3, 'not three branches');
        c.assert((await a.page.locator(`${T('branch-card')} [data-act=main]`).count()) === 0, 'a choice at level 14');
        await shot(a, 'branches-14');
        await closePanels();
        return 'three cards, no choice';
      });

      await c.step(`Level 15 by experience: ${first.name} is chosen, free and away from the sage`, async ({ shot }) => {
        await untilTrue(
          'level 15',
          async () => {
            await c.debug.op(a.id, 'addXp', { xp: 400 });
            await sleep(150);
            return (await a.snap()).hud.level === 15;
          },
          { timeoutMs: 60_000, everyMs: 100 },
        );
        await openTree();
        await tab('branch');
        await shot(a, 'branches-15');
        const text = await choose(first.name, 'main');
        const bar = await fill(first);
        await shot(a, `${first.key}-tree`);
        await pick(showcase);
        await shot(a, `${first.key}-card`);
        await closePanels();
        return `${text} · ${bar}`;
      });

      /** The branch's own step, then its skills on monsters. */
      const play = async (b, shot) => {
        await toField();
        const own = b.before ? `${await b.before({ c, a, openTree, tab, closePanels, shot })} · ` : '';
        return own + (await fight(b.cast, shot, 15, b.runs));
      };

      await c.step(`${first.name}: every skill on the bar, used`, async ({ shot }) => play(first, shot));

      for (const b of [second, third]) {
        await c.step(`${b.name}: chosen at the sage, free below level 20, six slots filled`, async ({ shot }) => {
          await openAtSage();
          const { gold } = await state(a);
          const text = await choose(b.name, 'main');
          const bar = await fill(b);
          c.assert((await state(a)).gold === gold, 'the change cost gold');
          await shot(a, `${b.key}-tree`);
          await closePanels();
          return `${text} · ${bar}`;
        });
        await c.step(`${b.name}: every skill on the bar, used`, async ({ shot }) => play(b, shot));
      }

      await c.step(`Level 30: ${ultimate.name}, the ultimate of ${third.name}`, async ({ shot }) => {
        await c.debug.op(a.id, 'setLevel', { level: 30 });
        await a.waitFor('s.hud.level === 30', 15_000);
        await openTree();
        for (const [name, ranks] of ultimate.learn) await learn(name, ranks);
        const seat = ultimate.slot ?? 1;
        await toBar(ultimate.name, seat);
        await untilTrue(`${ultimate.name} on the bar`, async () => (await titles(a))[seat] === ultimate.name);
        await closePanels();
        return fight({ [ultimate.key]: ultimate.name }, shot, 30, third.runs);
      });

      await c.step(`Back to ${second.name} at the sage, now at a price; ${repick.name}`, async ({ shot }) => {
        await c.debug.op(a.id, 'setGold', { gold: 1000 });
        await openAtSage();
        const text = await choose(second.name, 'main');
        const { gold } = await state(a);
        c.assert(gold < 1000, 'the change was free');
        for (const [name, ranks] of repick.learn) await learn(name, ranks);
        if (repick.slot !== undefined) {
          await toBar(repick.name, repick.slot);
          await untilTrue(`${repick.name} on the bar`, async () => (await titles(a))[repick.slot] === repick.name);
        }
        await closePanels();
        await toField();
        const used = await fight({ [repick.key]: repick.name }, shot, 30, second.runs);
        return `${text} · ${1000 - gold} gold · ${used}${refusals.size ? ` · asked again after: ${[...refusals]}` : ''}`;
      });

      await c.step(`Two skills borrowed from ${first.name}; a third is refused`, async ({ shot }) => {
        await openTree();
        const text = await choose(first.name, 'second');
        for (const [name] of borrow.take) await learn(name, 1);
        await learn(borrow.third, 1);
        for (const [name, , slot] of borrow.take) {
          await toBar(name, slot);
          await untilTrue(`${name} on the bar`, async () => (await titles(a))[slot] === name);
        }
        const before = (await state(a)).bar;
        await toBar(borrow.third, borrow.thirdSlot);
        const toast = await untilTrue(
          'the refusal',
          async () => {
            const { toast: now } = (await a.snap()).hud;
            return now?.title.includes('second branch') ? now : null;
          },
          { everyMs: 100 },
        );
        await shot(a, 'third-refused');
        await sleep(1000);
        const after = (await state(a)).bar;
        c.assert(JSON.stringify(after) === JSON.stringify(before), `a third borrowed skill got on the bar: ${after}`);
        await closePanels();
        await fight(Object.fromEntries(borrow.take.map(([name, key]) => [key, name])), shot, 30, second.runs);
        return `${text} · refused: ${toast.title} ${toast.sub ?? ''} · ${(await titles(a)).join(', ')}`;
      });

      await c.step('A reload keeps the branches, the points and the bar', async ({ shot }) => {
        const was = await state(a);
        const bar = await titles(a);
        // The room saves on leaving; give the save a moment before coming back.
        await a.page.goto('about:blank');
        await sleep(4000);
        await a.enterGame();
        await a.waitFor('s.hud.level === 30', 30_000);
        const now = await untilTrue('the sheet', async () => {
          const s = await state(a);
          return s.main >= 0 ? s : null;
        });
        c.assert(now.main === was.main && now.second === was.second, `branches ${JSON.stringify([was, now])}`);
        c.assert(JSON.stringify(await titles(a)) === JSON.stringify(bar), `the bar: ${await titles(a)}`);
        await openTree();
        await shot(a, 'after-reload');
        await closePanels();
        return bar.join(', ');
      });

      await c.step('The debug presets: a level 60 hero of each branch', async ({ shot }) => {
        const out = [];
        for (const [preset, main] of presets) {
          await c.applyPreset(a, preset);
          await untilTrue(`${preset}`, async () => {
            const s = await state(a);
            return s.main === ROWS.indexOf(branches[main].key) && s.bar.every((id) => id >= 0);
          });
          const bar = await titles(a);
          c.assert(bar[0] === branches[main].basic, `${preset}: ${bar}`);
          await openTree();
          await tab('tree');
          c.assert((await points(a)) === 0, `${preset}: ${await points(a)} points left`);
          await shot(a, preset);
          await closePanels();
          out.push(`${preset}: ${bar.join(', ')}`);
        }
        return out.join(' · ');
      });

      if (!phone) return;
      await c.step('On a phone held sideways, in Vietnamese: each level 60 hero at work', async ({ shot }) => {
        const p = await c.newPlayer({ name: 'Phone', cls, locale: 'vi', screen: PHONE, query: '&touch=1' });
        for (const [preset, label, slots] of phone) {
          await c.applyPreset(p, preset);
          await c.debug.ops(p.id, [
            { op: 'teleport', x: 90, z: 60 },
            { op: 'god', on: true },
            { op: 'clearCooldowns' },
          ]);
          await sleep(1500);
          await spawn(c, p, { monster: 'bristlehog', level: 60, rank: 1, count: 3 });
          for (const slot of slots) {
            await p.target('bristlehog').catch(() => {});
            await p.cast(0);
            await sleep(700);
            await p.cast(slot);
            await sleep(450);
            await shot(p, `phone-${label}-${slot}`);
            await sleep(600);
          }
        }
        return phone.map(([preset]) => preset).join(', ');
      });
    },
  };
}
