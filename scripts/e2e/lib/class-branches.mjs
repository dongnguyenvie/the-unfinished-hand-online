// A class's three branches, played (docs/content/class-branches.md): the choice at level 15, each branch chosen by
// clicks with its six slots filled and its skills used on monsters, the change at the sage (free, then paid), an
// ultimate at level 30, two skills borrowed from a second branch and a third refused, a reload, and the debug kit's
// level 60 heroes. The class's own names are the `spec` a flow gives (flows/warden-branches.mjs, tamer-branches.mjs).
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { audio, clear, spawn } from './audio.mjs';
import { stores, untilTrue } from './page.mjs';
import { ROOT, sleep } from './stack.mjs';

const T = (id) => `[data-testid=${id}]`;
const PHONE = { width: 844, height: 390, touch: true, dpr: 2 };

/** The row of a branch in `content/branches.json`: what the client's `main` and `second` hold. */
const row = (key) =>
  JSON.parse(readFileSync(join(ROOT, 'content/branches.json'), 'utf8')).findIndex((b) => b.id === key);

const state = (p) =>
  stores(p, (s) => ({ bar: [...s.economy.bar.value], ...s.economy.branches.value, gold: s.economy.gold.value }));
const titles = async (p) => (await p.snap()).hud.slots.slice(0, 6).map((s) => s.title);
const points = async (p) => Number(await p.page.locator(T('skill-points')).getAttribute('data-left'));

/**
 * `spec`: `hero` (name), `cls`, `branches` (three, in the order they are chosen: `key`, `name`, `basic`, `learn` and
 * `place` for the bar, `cast` by content key and bar title, `look` a node to picture), `needs` (a bar title: the titles
 * used before it), `late` (level 30, the last branch chosen), `back` (a change that costs gold, `branch` an index),
 * `borrow` (from `from`, an index: `learn`, two to `take`, a `third` refused, `cast`), `presets` ([preset, branch
 * index]) and, optionally, `phone` ([preset, label, bar slots]).
 */
export function classBranches(spec) {
  return {
    title: spec.title,
    async run(c) {
      let a;
      let field;
      const refusals = new Set();
      const [first, ...rest] = spec.branches;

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
      /** `name` on bar slot `slot`; `onBar` is what that slot then reads. */
      const toBar = async (name, slot) => {
        await tab('tree');
        await pick(name);
        await a.page.locator(`${T('node-detail')} [data-act=bar][data-slot="${slot}"]`).click();
      };
      const place = async (rows) => {
        for (const [name, slot, onBar = name] of rows) {
          await toBar(name, slot);
          await untilTrue(`${onBar} on the bar`, async () => (await titles(a))[slot] === onBar);
        }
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
            text = await a.page.locator(`${T('branch-confirm')} p`).innerText();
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
      const slotOf = async (name) => {
        const bar = await titles(a);
        const slot = bar.indexOf(name);
        c.assert(slot >= 0, `${name} is not on the bar: ${bar}`);
        return slot;
      };
      /** Uses each skill of `cast` on monsters until the game draws it; the foes are elites, so that they live for it. */
      const fight = async (cast, shot, level) => {
        const done = [];
        for (const [key, name] of Object.entries(cast)) {
          const at = await a.probe();
          const near = at.mobs.filter((m) => m.key === 'bristlehog' && Math.hypot(m.x - at.x, m.z - at.z) < 8);
          if (near.length < 2) await spawn(c, a, { monster: 'bristlehog', level, rank: 1, count: 3 });
          await c.debug.op(a.id, 'clearCooldowns');
          await clear(a);
          const slot = await slotOf(name);
          const before = [];
          for (const other of spec.needs?.[name] ?? []) before.push(await slotOf(other));
          let n = 0;
          await untilTrue(
            `${name} (${key}) to be used`,
            async () => {
              await a.target('bristlehog').catch(() => {});
              // Two basic blows for each try, for the resource it costs; what it needs first, now and then.
              const turn = n++ % 3;
              if (turn === 1 && before.length) await a.cast(before[Math.floor(n / 3) % before.length]);
              else await a.cast(turn === 2 ? slot : 0);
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
        await place(b.place ?? []);
        const bar = await untilTrue('six slots filled', async () => {
          const s = await state(a);
          return s.bar.every((id) => id >= 0) ? titles(a) : null;
        });
        c.assert(bar[0] === b.basic, `the attack slot holds ${bar[0]}`);
        return bar.join(', ');
      };
      const used = async (b, shot, level) => {
        await toField();
        const before = b.before ? await b.before({ c, a, openTree, tab, closePanels, shot }) : '';
        const done = await fight(b.cast, shot, level);
        return before ? `${before} · ${done}` : done;
      };

      await c.step('Level 14: the branches can be read, not chosen', async ({ shot }) => {
        a = await c.newPlayer({ name: spec.hero, cls: spec.cls });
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
        await pick(first.look);
        await shot(a, `${first.key}-node`);
        await closePanels();
        return `${text} · ${bar}`;
      });

      await c.step(`${first.name}: the skills on the bar, used`, async ({ shot }) => used(first, shot, 15));

      for (const b of rest) {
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
        await c.step(`${b.name}: the skills on the bar, used`, async ({ shot }) => used(b, shot, 15));
      }

      await c.step(spec.late.title, async ({ shot }) => {
        await c.debug.op(a.id, 'setLevel', { level: 30 });
        await a.waitFor('s.hud.level === 30', 15_000);
        await openTree();
        for (const [name, ranks] of spec.late.learn) await learn(name, ranks);
        await place(spec.late.place);
        await closePanels();
        await toField();
        return fight(spec.late.cast, shot, 30);
      });

      await c.step(spec.back.title, async ({ shot }) => {
        await c.debug.op(a.id, 'setGold', { gold: 1000 });
        await openAtSage();
        const text = await choose(spec.branches[spec.back.branch].name, 'main');
        const { gold } = await state(a);
        c.assert(gold < 1000, 'the change was free');
        for (const [name, ranks] of spec.back.learn) await learn(name, ranks);
        await place(spec.back.place ?? []);
        await closePanels();
        await toField();
        const done = await fight(spec.back.cast, shot, 30);
        return `${text} · ${1000 - gold} gold · ${done}${refusals.size ? ` · asked again after: ${[...refusals]}` : ''}`;
      });

      const lender = spec.branches[spec.borrow.from];
      await c.step(`Two skills borrowed from ${lender.name}; a third is refused`, async ({ shot }) => {
        await openTree();
        const text = await choose(lender.name, 'second');
        for (const [name, ranks] of spec.borrow.learn) await learn(name, ranks);
        const lent = [...spec.borrow.take, spec.borrow.third];
        /** A slot past the attack that holds none of the lent skills nor one the flow keeps. */
        const spare = async () => {
          const bar = await titles(a);
          const empty = bar.findIndex((t, i) => i > 0 && !t);
          if (empty > 0) return empty;
          return bar.findIndex((t, i) => i > 0 && !lent.includes(t) && !(spec.borrow.keep ?? []).includes(t));
        };
        for (const name of spec.borrow.take) {
          if (!(await titles(a)).includes(name)) await place([[name, await spare()]]);
        }
        const before = (await state(a)).bar;
        await toBar(spec.borrow.third, await spare());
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
        await fight(spec.borrow.cast, shot, 30);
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
        for (const [preset, index] of spec.presets) {
          const branch = spec.branches[index];
          await c.applyPreset(a, preset);
          await untilTrue(`${preset}`, async () => {
            const s = await state(a);
            return s.main === row(branch.key) && s.bar.every((id) => id >= 0);
          });
          const bar = await titles(a);
          c.assert(bar[0] === branch.basic, `${preset}: ${bar}`);
          await openTree();
          await tab('tree');
          c.assert((await points(a)) === 0, `${preset}: ${await points(a)} points left`);
          await shot(a, preset);
          await closePanels();
          out.push(`${preset}: ${bar.join(', ')}`);
        }
        return out.join(' · ');
      });

      if (!spec.phone) return;
      await c.step('On a phone held sideways, in Vietnamese: each level 60 hero at work', async ({ shot }) => {
        const p = await c.newPlayer({
          name: `${spec.hero}Ph`,
          cls: spec.cls,
          locale: 'vi',
          screen: PHONE,
          query: '&touch=1',
        });
        const out = [];
        for (const [preset, label, slots] of spec.phone) {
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
          out.push(preset);
        }
        return out.join(', ');
      });
    },
  };
}
