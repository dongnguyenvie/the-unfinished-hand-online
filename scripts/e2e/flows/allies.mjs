// The cellar companions (m2.07 and m2.08): Linnet and Dunstan stand with the hero, follow, and fight. The hero casts
// nothing until the allies have killed blots by themselves, so the quest counter moving is their work.
import { sleep } from '../lib/stack.mjs';
import { Story } from '../lib/story.mjs';
import { untilTrue } from '../lib/page.mjs';

const ALLIES = ['linnet_ally', 'dunstan'];
const QUEST = 'm2_07_into_the_cellar';

const allies = async (p) => {
  const q = await p.probe();
  return q.npcs
    .filter((n) => ALLIES.includes(n.key))
    .map((n) => ({ key: n.key, slot: n.slot, d: Math.hypot(n.x - q.x, n.z - q.z) }));
};
/** The kill counter of the cellar quest (its second objective). */
const kills = async (p) => (await p.snap()).quests.active.find((q) => q.key === QUEST)?.counters?.[1] ?? 0;

export default {
  title: 'Linnet and Dunstan follow the hero into the cellar and fight beside them.',
  async run(c) {
    let a;
    let story;

    await c.step('The cellar is unlocked and Grisaille sends the hero down', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria' });
      await c.debug.op(a.id, 'setLevel', { level: 12 });
      await c.debug.op(a.id, 'god', { on: true });
      for (const quest of ['m2_06_gall_night_watch', 'm2_06_plumb_tracing', 'm2_06_whiting_bench']) {
        await c.debug.op(a.id, 'setQuest', { quest, state: 'done' });
      }
      await a.waitFor('s.hud.level === 12', 15_000);
      story = new Story(c, a, [QUEST, 'm2_08_heart_of_the_cellar']);
      await a.waitFor(`s.quests.open.includes('${QUEST}')`, 15_000);
      await story.talk('grisaille', QUEST);
      await a.waitFor(`s.quests.active.some((q) => q.key === '${QUEST}')`, 10_000);
      const both = await untilTrue('both companions', async () => {
        const list = await allies(a);
        return list.length === 2 && list.every((x) => x.d < 8) ? list : null;
      });
      await sleep(800);
      await shot(a, 'companions');
      return both.map((x) => `${x.key} ${x.d.toFixed(1)} away`).join(', ');
    });

    await c.step('At the red stair they fight; the hero casts nothing', async ({ shot }) => {
      const before = await kills(a);
      await story.approach({ x: -254, z: -228 }, 3);
      let shown = false;
      const after = await untilTrue(
        'three blots down to the companions alone',
        async () => {
          if (!shown && (await a.probe()).mobs.some((m) => m.kind === 'monster' && !m.dead)) {
            await shot(a, 'fighting');
            shown = true;
          }
          const n = await kills(a);
          return n >= before + 3 ? n : null;
        },
        { timeoutMs: 90_000 },
      );
      return `kill counter ${before} to ${after} with no cast by the hero`;
    });

    await c.step('They follow to the mural', async ({ shot }) => {
      await story.approach({ x: -262, z: -242 }, 3);
      const list = await untilTrue('both companions at the mural', async () => {
        const l = await allies(a);
        return l.length === 2 && l.every((x) => x.d < 8) ? l : null;
      });
      await shot(a, 'mural');
      return list.map((x) => `${x.key} ${x.d.toFixed(1)} away`).join(', ');
    });

    await c.step('Into the Cellar to its end: the mural, then down to the door', async ({ shot }) => {
      const detail = await story.play(QUEST);
      c.assert(story.cues.includes('mural'), `cutscenes seen: ${story.cues.join(', ')}`);
      await shot(a, 'done');
      return detail;
    });

    await c.step('The Heart of the Cellar, with them; then they are gone', async ({ shot }) => {
      await a.waitFor("s.quests.active.some((q) => q.key === 'm2_08_heart_of_the_cellar')", 15_000);
      await story.approach({ x: -280, z: -274 }, 8);
      const beside = await untilTrue('the companions at the heart', async () => {
        const l = await allies(a);
        return l.length === 2 ? l : null;
      });
      await sleep(1500);
      await shot(a, 'boss');
      const detail = await story.play('m2_08_heart_of_the_cellar');
      c.assert(story.cues.includes('heart_settles'), `cutscenes seen: ${story.cues.join(', ')}`);
      await untilTrue('the companions to leave', async () => (await allies(a)).length === 0);
      await shot(a, 'alone');
      return `${beside.length} companions at the boss; ${detail}`;
    });
    for (const gap of story.gaps) c.gap('Objective finished by the kit', gap);
  },
};
