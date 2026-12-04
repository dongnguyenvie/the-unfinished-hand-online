// One short video for a class, for the game's Facebook group (#403): an opening with the class's name and hook, a part
// for each of its three branches (title card, then a real fight under captions that follow the skills on screen) and an
// end card. This flow records the parts from the game in headless Chrome (its picture and its own sound, at the speed
// played), then lib/class-video/cut.mjs makes `<class>.mp4` and its contact sheet `<class>.jpg` in
// `.local/class-videos` of the main checkout, where the words are read from too. What is played is each class's own
// scenes, lib/class-video/scenes/<class>.mjs. Needs ffmpeg. docs/debug-kit.md "Class videos".
//
//   pnpm e2e class-video --class warden
//   node scripts/e2e/lib/class-video/cut.mjs warden      cut again from the clips of the last recording
import { mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { clipsDir, cut } from '../lib/class-video/cut.mjs';
import { launchVideoBrowser, PICTURE, sceneKit, videoHero } from '../lib/class-video/kit.mjs';
import { branchRows } from '../lib/class-video/words.mjs';
import { Recorder } from '../lib/recorder.mjs';
import { sleep } from '../lib/stack.mjs';

const SCENES = join(import.meta.dirname, '../lib/class-video/scenes');
const classes = () => readdirSync(SCENES).map((f) => f.replace(/\.mjs$/, ''));

/** The icons the skill panel draws for the class's branches, as SVG, by the branch's row in content. */
async function branchIcons(p) {
  await p.openPanel('skills');
  await p.page.locator('[data-testid=panel-skills] [data-tab=branch]').click();
  await p.page.locator('[data-testid=branch-card] .ico svg').first().waitFor();
  const icons = await p.page.evaluate(() =>
    Object.fromEntries(
      [...globalThis.document.querySelectorAll('[data-testid=branch-card]')].map((card) => [
        card.dataset.branch,
        card.querySelector('.ico')?.innerHTML ?? '',
      ]),
    ),
  );
  await p.openPanel(false);
  return icons;
}

export default {
  title: "A class's video: its three branches shown and explained in real play (--class <id>)",
  web: 'build',
  async run(c) {
    const named = `--class names the class of the video, one of: ${classes().join(', ')}`;
    // `pnpm e2e all` names no class.
    if (!c.cls) return c.gap('no class named', named);
    c.assert(classes().includes(c.cls), named);
    const { default: show } = await import(`../lib/class-video/scenes/${c.cls}.mjs`);
    const dir = clipsDir(show.cls);
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dir, { recursive: true });
    const manifest = { cls: show.cls, parts: [] };
    const browser = await launchVideoBrowser();
    let k;
    try {
      let icons;
      const record = (id, part, extra = {}) =>
        c.step(`record: ${id}`, async () => {
          await part.setup?.(k);
          icons ??= await branchIcons(k.p);
          if (part.field) await k.field(...part.field, show.zone);
          // After the travel: another zone forgets the pinned hour and graphics.
          await k.bare(false);
          await k.dress();
          await sleep(1200);
          const { clip, heals } = await part.play(k);
          c.assert(clip.audio, `${id} was recorded without sound`);
          const { t0, t1, frames, audio, marks, scene } = clip;
          const row = branchRows().findIndex((b) => b.id === id);
          const look = row < 0 ? {} : { branch: true, icon: icons[row] };
          c.assert(row < 0 || look.icon, `the skill panel drew no icon for ${id}`);
          manifest.parts.push({ id, ...look, ...extra, clip: { t0, t1, frames, audio, marks, scene } });
          const long = marks.out - marks.in;
          const fps = frames.length / ((t1 - t0) / 1000);
          return `${long.toFixed(1)} s at ${fps.toFixed(0)} frames a second; healed ${heals} times`;
        });

      await c.step('the hero', async () => {
        const p = await videoHero(c, browser, { cls: show.cls, name: show.hero });
        const rec = new Recorder(join(dir, 'raw'), {
          maxWidth: PICTURE.width,
          maxHeight: PICTURE.height,
          quality: 92,
        });
        k = sceneKit(c, p, rec, { cls: show.cls });
        return show.hero;
      });
      // The opening and the end card first: the end keeps the gear of the opening, so the hero looks the same in both.
      await record('opening', show.opening);
      await record('end', show.end);
      for (const [id, part] of Object.entries(show.branches)) await record(id, part, { color: part.color });

      await c.step('the cut', async () => {
        writeFileSync(join(dir, 'manifest.json'), JSON.stringify(manifest));
        const made = await cut(show.cls, { manifest });
        for (const w of made.warnings) c.gap('the cut', w);
        c.report.note(`Captions: ${made.plan.captions.map((x) => `${x.at} s (${x.seconds} s) ${x.text}`).join(' | ')}`);
        c.report.note(`Raw clips are in ${dir}; delete them when the cut is good.`);
        return `${made.summary}; ${made.mp4}, ${made.sheet}`;
      });
    } finally {
      await k?.disband();
      await browser.close().catch(() => {});
    }
  },
};
