// The story objects of chapter 1: they stand where the quests use them, change as the hero's story goes (the memory,
// the mend, the end of Act I), and are drawn without a shader or console error. The debug kit carries the hero from
// place to place and sets quest states; the mend itself is played through the quest UI.
import { sleep } from '../lib/stack.mjs';
import { Story } from '../lib/story.mjs';
import { untilTrue } from '../lib/page.mjs';

const standing = async (p) => (await p.snap()).quests.props;

/** Stands the hero at area `area` and waits for `want` (an `area:shape` prefix) to be drawn. */
async function visit(c, p, area, want) {
  await c.debug.op(p.id, 'teleportArea', { area });
  await sleep(900);
  if (want) {
    await untilTrue(`${want} at ${area}`, async () => (await standing(p)).some((id) => id.startsWith(want)), {
      timeoutMs: 8000,
    });
  }
  // The world around a far point is built over a few frames.
  await sleep(900);
}

const FIRST_LOOK = [
  ['atelier_steps', 'atelier_steps:atelierDoor'],
  ['swept_step', 'swept_step:sweptDoorway'],
  ['stash_counter', 'stash_counter:stashCounter'],
  ['bram_board', 'bram_board:noticeBoard'],
  ['odette_counter', 'odette_counter:still'],
  ['commons_stone', 'commons_stone:standingStone'],
  ['ghost_fountain', 'ghost_fountain:ghostRing'],
  ['masters_door', 'masters_door:keyholeDoor'],
  ['cellar_seal', 'cellar_seal:seal'],
  ['plaza_ink_stain', 'plaza_ink_stain:inkStain'],
  ['cellar_door', 'cellar_door:cellarHatch'],
  ['cellar_red_stair', 'cellar_red_stair:redStair'],
  ['cellar_mural', 'cellar_mural:mural'],
  ['cellar_heart_door', 'cellar_heart_door:redDoor'],
  ['scriptorium', 'scriptorium:banner'],
  ['south_road_pen', 'south_road_pen:hogPen'],
];

/** What a new hero has not earned yet. */
const NOT_YET = [
  'torn_line',
  'torn_lines',
  'ghost_cross',
  'ghost_footprint',
  'cellar_heart:inkPool',
  ':bench',
  'wordScrap',
];

export default {
  title: 'The chapter 1 story objects stand where the quests use them and change with the hero’s story.',
  async run(c) {
    let a;

    await c.step('A new hero: every place of the chapter has its object', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria' });
      await c.debug.op(a.id, 'god', { on: true });
      for (const [area, want] of FIRST_LOOK) {
        await visit(c, a, area, want);
        await shot(a, area);
      }
      const ids = await standing(a);
      const early = NOT_YET.filter((s) => ids.some((id) => id.includes(s)));
      c.assert(early.length === 0, `already standing: ${early.join(', ')}`);
      return `${ids.length} objects: ${ids.map((id) => id.split(':')[1]).join(', ')}`;
    });

    await c.step(
      'The memory at the standing stone draws the town that was, for as long as it plays',
      async ({ shot }) => {
        await c.debug.op(a.id, 'setLevel', { level: 12 });
        await c.debug.op(a.id, 'setQuest', { quest: 'm1_07_linnets_critique', state: 'done' });
        await a.waitFor('s.hud.level === 12', 15_000);
        await visit(c, a, 'commons_stone');
        await a.waitFor("s.quests.active.some((q) => q.key === 'm1_08_the_stone')", 15_000);
        await a.page.keyboard.press('e');
        await a.page.locator('[data-testid=cutscene][data-cue=memory_lowmere]').waitFor({ timeout: 10_000 });
        await untilTrue('the chalk town', async () => (await standing(a)).some((id) => id.includes('chalkHouse')));
        await sleep(1500);
        await shot(a, 'memory');
        await a.skipCutscene();
        await untilTrue('the town gone', async () => !(await standing(a)).some((id) => id.includes('chalk')));
        return 'chalk houses, well and washing during the cutscene, gone after';
      },
    );

    await c.step('Odette’s words lie on the counter while they are being warmed', async ({ shot }) => {
      // Taking it still checks what it requires.
      await c.debug.op(a.id, 'setQuest', { quest: 'm2_04_what_the_inkbound_are', state: 'done' });
      await c.debug.op(a.id, 'setQuest', { quest: 'm2_05_heat_writing', state: 'active' });
      await visit(c, a, 'odette_counter', 'odette_counter:wordScrap');
      const n = (await standing(a)).filter((id) => id.includes('wordScrap')).length;
      c.assert(n === 9, `${n} scraps`);
      await shot(a, 'scraps');
      return '9 scraps';
    });

    await c.step(
      'The mend: three torn lines, and the one mended through the quest UI stays mended',
      async ({ shot }) => {
        for (const quest of ['m2_08_heart_of_the_cellar', 'm2_05_heat_writing', 'm2_06_whiting_bench']) {
          await c.debug.op(a.id, 'setQuest', { quest, state: 'done' });
        }
        const story = new Story(c, a, ['m2_09_the_mending']);
        await a.waitFor("s.quests.open.includes('m2_09_the_mending')", 15_000);
        await visit(c, a, 'torn_lines');
        await story.talk('grisaille', 'm2_09_the_mending');
        await untilTrue(
          'three torn lines',
          async () => (await standing(a)).filter((id) => id.endsWith('tornLine:0')).length === 3,
        );
        await visit(c, a, 'torn_line_beside');
        await shot(a, 'torn');
        await story.play('m2_09_the_mending');
        const mended = (await standing(a)).filter((id) => id.includes('tornLine') && !id.endsWith(':0'));
        c.assert(mended.length === 1, `mended: ${mended.join(', ') || 'none'}`);
        // Stand just south-east of the mended line, so it shows beside the hero and not under them.
        await visit(c, a, mended[0].split(':')[0]);
        const at = await a.probe();
        await story.teleport(at.x + 2, at.z + 2);
        await sleep(900);
        await shot(a, 'mended');
        await a.page.reload({ waitUntil: 'domcontentloaded' });
        await a.enterGame();
        await untilTrue('still mended after a reload', async () => (await standing(a)).includes(mended[0]));
        return mended[0];
      },
    );

    await c.step(
      'After Act I: the plaza lines stay, the stain is gone, the bench and the settled ink are there',
      async ({ shot }) => {
        await c.debug.op(a.id, 'setQuest', { quest: 'm2_10_ask_your_master', state: 'done' });
        await c.debug.op(a.id, 'setQuest', { quest: 'm1_10_the_cellar', state: 'done' });
        await c.debug.op(a.id, 'setQuest', { quest: 'm1_09_lines_in_the_plaza', state: 'done' });
        await visit(c, a, 'torn_lines', 'torn_lines:ghostLines');
        await shot(a, 'plaza-after');
        await visit(c, a, 'plaza_new_bench', 'plaza_new_bench:bench');
        await shot(a, 'bench');
        await visit(c, a, 'cellar_heart', 'cellar_heart:inkPool');
        await shot(a, 'ink-pool');
        await visit(c, a, 'cellar_door', 'cellar_door:wardInk');
        await shot(a, 'ward-ink');
        await visit(c, a, 'ghost_cross', 'ghost_cross:ghostCross');
        await shot(a, 'ghost-cross');
        const ids = await standing(a);
        c.assert(!ids.some((id) => id.includes('inkStain')), 'the stain was not wiped');
        return `${ids.length} objects stand`;
      },
    );

    await c.step('No shader or page error', async () => {
      c.assert(a.consoleErrors.length === 0, a.consoleErrors.slice(0, 3).join(' | '));
      return 'clean console';
    });
  },
};
