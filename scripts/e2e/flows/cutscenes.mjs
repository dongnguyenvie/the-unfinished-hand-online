// Cutscenes: the opening one holds the hero still and passes by Space, by Next and by Escape; one runs on by itself
// with the camera on what it speaks of; and Skip, in Vietnamese.
import { sleep } from '../lib/stack.mjs';
import { Story } from '../lib/story.mjs';
import { untilTrue } from '../lib/page.mjs';

const overlay = (p) => p.page.locator('[data-testid=cutscene]');
const beat = async (p) => Number(await overlay(p).getAttribute('data-beat'));
const line = (p) => p.page.locator('[data-testid=cutscene-line]').innerText();

async function holdKey(p, key, ms) {
  const from = await p.probe();
  await p.page.keyboard.down(key);
  await sleep(ms);
  await p.page.keyboard.up(key);
  await sleep(300);
  const to = await p.probe();
  return Math.hypot(to.x - from.x, to.z - from.z);
}

export default {
  title: 'Cutscenes play their beats, hold the hero, and can be skipped.',
  async run(c) {
    let a;

    await c.step('A new hero opens on Wet Ink: the HUD steps aside and the hero stands', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Aria', cutscene: 'keep' });
      await overlay(a).waitFor({ timeout: 10_000 });
      c.assert((await overlay(a).getAttribute('data-cue')) === 'wet_ink_intro', 'not the opening cue');
      c.assert((await overlay(a).getAttribute('data-beats')) === '3', 'three beats');
      await shot(a, 'wet-ink-1');
      const first = await line(a);
      const moved = await holdKey(a, 'w', 600);
      c.assert(moved < 0.2, `the hero walked ${moved.toFixed(1)} during a cutscene`);
      c.assert((await a.page.locator('#tracker').isVisible()) === false, 'the tracker shows');
      return `beat 1: “${first}”`;
    });

    await c.step('Space and Next pass the beats; then the hero walks', async ({ shot }) => {
      const start = await beat(a);
      await a.page.keyboard.press(' ');
      await untilTrue('the next beat', async () => (await beat(a)) === start + 1, { everyMs: 100 });
      await a.page.locator('[data-act=cutscene-next]').click();
      await untilTrue('the beat after', async () => (await beat(a)) === start + 2, { everyMs: 100 });
      await sleep(600);
      await shot(a, 'wet-ink-bram');
      await a.page.keyboard.press(' ');
      await overlay(a).waitFor({ state: 'detached', timeout: 5000 });
      const moved = await holdKey(a, 'w', 700);
      c.assert(moved > 0.5, `the hero did not walk after the cutscene (${moved.toFixed(2)})`);
      return `walked ${moved.toFixed(1)} afterwards`;
    });

    await c.step(
      'The Swept Step reveal runs on by itself, the camera on the step; Escape ends it',
      async ({ shot }) => {
        const story = new Story(c, a, ['m1_02_swept_step']);
        await c.debug.op(a.id, 'setQuest', { quest: 'm1_01_wet_ink', state: 'done' });
        await a.waitFor("s.quests.open.includes('m1_02_swept_step')", 15_000);
        await story.talk('grisaille', 'm1_02_swept_step');
        await a.waitFor("s.quests.active.some((q) => q.key === 'm1_02_swept_step')", 10_000);
        // Into the area from its edge, so the step is beside the hero and not under them.
        await story.teleport(-52, -28);
        await a.walkTo(-52, -32, { within: 1 });
        await overlay(a).waitFor({ timeout: 10_000 });
        c.assert((await overlay(a).getAttribute('data-cue')) === 'swept_step_reveal', 'not the step’s cue');
        await sleep(1500);
        await shot(a, 'swept-step');
        const t0 = Date.now();
        await untilTrue('the second beat by itself', async () => (await beat(a)) === 1, { timeoutMs: 9000 });
        const waited = (Date.now() - t0) / 1000;
        await a.page.keyboard.press('Escape');
        await overlay(a).waitFor({ state: 'detached', timeout: 5000 });
        return `passed by itself ${waited.toFixed(1)} s after the screenshot, then Escape`;
      },
    );

    await c.step('In Vietnamese, ended by the Skip button', async ({ shot }) => {
      const b = await c.newPlayer({ name: 'Bich', locale: 'vi', cutscene: 'keep' });
      await overlay(b).waitFor({ timeout: 10_000 });
      const text = await line(b);
      c.assert(text.includes('chì'), `not Vietnamese: ${text}`);
      const skip = b.page.locator('[data-act=cutscene-skip]');
      c.assert((await skip.innerText()) === 'Bỏ qua', 'the button is not translated');
      await shot(b, 'wet-ink-vi');
      await skip.click();
      await overlay(b).waitFor({ state: 'detached', timeout: 5000 });
      return `“${text}”`;
    });
  },
};
