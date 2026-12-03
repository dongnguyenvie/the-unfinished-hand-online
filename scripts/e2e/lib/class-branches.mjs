// A class's three branches, played (docs/content/class-branches.md): the choice at level 15, each branch chosen by
// clicks with its six slots filled and every skill of it used on monsters, the ultimate at level 30, the change at the
// sage (free, then paid), two skills borrowed from a second branch and a third refused, a reload, and the debug kit's
// level 60 builds. `flows/<class>-branches.mjs` says what the class plays.
import { audio, clear, spawn } from './audio.mjs';
import { stores, untilTrue } from './page.mjs';
import { sleep } from './stack.mjs';

const T = (id) => `[data-testid=${id}]`;

const state = (p) =>
  stores(p, (s) => ({ bar: [...s.economy.bar.value], ...s.economy.branches.value, gold: s.economy.gold.value }));
const titles = async (p) => (await p.snap()).hud.slots.slice(0, 6).map((s) => s.title);
const points = async (p) => Number(await p.page.locator(T('skill-points')).getAttribute('data-left'));

/**
 * The flow of a class. `plan`:
 * - `cls`, `name` (the player-facing class name);
 * - `branches`: by key, `{ name, basic, learn: [[skill name, ranks]], cast: { content key: skill name } }`, the first the
 *   one chosen away from the sage and the others in the order they are chosen there;
 * - `ultimate`: `{ branch, key, name, learn: [[name, ranks]] }`, the branch being the last chosen;
 * - `back`: `{ branch, key, name, learn }`, the paid change and that branch's ultimate;
 * - `borrow`: `{ branch, two: [[key, name], [key, name]], third: name }`, skills of a second branch;
 * - `presets`: `[[preset, branch key, main index]]`.
 */
export const classBranchesFlow = (plan) => ({
  title: `The ${plan.name}'s branches: chosen, played, changed, borrowed from and kept over a reload.`,
  async run(c) {
    const keys = Object.keys(plan.branches);
    const [first, ...others] = keys;
    const BRANCHES = plan.branches;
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
      const alder = await untilTrue('Alder in view', async () => (await a.probe()).npcs.find((n) => n.key === 'alder'));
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
    /** Uses each skill of `cast` on monsters until the game draws it; the foes are elites, so that they live for it. */
    const fight = async (cast, shot, level) => {
      const done = [];
      for (const [key, name] of Object.entries(cast)) {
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
            // Two basic blows for each try, for the Resolve it costs (and the Debt it collects).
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
      const bar = await untilTrue('six slots filled', async () => {
        const s = await state(a);
        return s.bar.every((id) => id >= 0) ? titles(a) : null;
      });
      c.assert(bar[0] === b.basic, `the attack slot holds ${bar[0]}`);
      return bar.join(', ');
    };

    await c.step('Level 14: the branches can be read, not chosen', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria', cls: plan.cls });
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

    const b0 = BRANCHES[first];
    await c.step(`Level 15 by experience: ${b0.name} is chosen, free and away from the sage`, async ({ shot }) => {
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
      const text = await choose(b0.name, 'main');
      const bar = await fill(b0);
      await shot(a, `${first}-tree`);
      await closePanels();
      return `${text} · ${bar}`;
    });

    await c.step(`${b0.name}: every skill on the bar, used`, async ({ shot }) => {
      await toField();
      return fight(b0.cast, shot, 15);
    });

    for (const key of others) {
      const b = BRANCHES[key];
      await c.step(`${b.name}: chosen at the sage, free below level 20, six slots filled`, async ({ shot }) => {
        await openAtSage();
        const { gold } = await state(a);
        const text = await choose(b.name, 'main');
        const bar = await fill(b);
        c.assert((await state(a)).gold === gold, 'the change cost gold');
        await shot(a, `${key}-tree`);
        await closePanels();
        return `${text} · ${bar}`;
      });
      await c.step(`${b.name}: every skill on the bar, used`, async ({ shot }) => {
        await toField();
        return fight(b.cast, shot, 15);
      });
    }

    const { ultimate, back, borrow } = plan;
    await c.step(`Level 30: ${ultimate.name}, the ultimate of ${BRANCHES[ultimate.branch].name}`, async ({ shot }) => {
      await c.debug.op(a.id, 'setLevel', { level: 30 });
      await a.waitFor('s.hud.level === 30', 15_000);
      await openTree();
      for (const [name, ranks] of ultimate.learn) await learn(name, ranks);
      await toBar(ultimate.name, 1);
      await untilTrue(`${ultimate.name} on the bar`, async () => (await titles(a))[1] === ultimate.name);
      await closePanels();
      return fight({ [ultimate.key]: ultimate.name }, shot, 30);
    });

    await c.step(
      `Back to ${BRANCHES[back.branch].name} at the sage, now at a price; ${back.name}`,
      async ({ shot }) => {
        await c.debug.op(a.id, 'setGold', { gold: 1000 });
        await openAtSage();
        const text = await choose(BRANCHES[back.branch].name, 'main');
        const { gold } = await state(a);
        c.assert(gold < 1000, 'the change was free');
        for (const [name, ranks] of back.learn) await learn(name, ranks);
        await closePanels();
        await toField();
        const used = await fight({ [back.key]: back.name }, shot, 30);
        return `${text} · ${1000 - gold} gold · ${used}${refusals.size ? ` · asked again after: ${[...refusals]}` : ''}`;
      },
    );

    await c.step(`Two skills borrowed from ${BRANCHES[borrow.branch].name}; a third is refused`, async ({ shot }) => {
      await openTree();
      const text = await choose(BRANCHES[borrow.branch].name, 'second');
      const [[keyA, nameA], [keyB, nameB]] = borrow.two;
      for (const name of [nameA, nameB, borrow.third]) await learn(name, 1);
      await toBar(nameA, 1);
      await untilTrue(`${nameA} on the bar`, async () => (await titles(a))[1] === nameA);
      await toBar(nameB, 3);
      await untilTrue(`${nameB} on the bar`, async () => (await titles(a))[3] === nameB);
      const before = (await state(a)).bar;
      await toBar(borrow.third, 4);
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
      await fight({ [keyA]: nameA, [keyB]: nameB }, shot, 30);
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

    await c.step(`The debug presets: a level 60 ${plan.name} of each branch`, async ({ shot }) => {
      const out = [];
      for (const [preset, branch, main] of plan.presets) {
        await c.applyPreset(a, preset);
        await untilTrue(`${preset}`, async () => {
          const s = await state(a);
          return s.main === main && s.bar.every((id) => id >= 0);
        });
        const bar = await titles(a);
        c.assert(bar[0] === BRANCHES[branch].basic, `${preset}: ${bar}`);
        await openTree();
        await tab('tree');
        c.assert((await points(a)) === 0, `${preset}: ${await points(a)} points left`);
        await shot(a, preset);
        await closePanels();
        out.push(`${preset}: ${bar.join(', ')}`);
      }
      return out.join(' · ');
    });
  },
});
