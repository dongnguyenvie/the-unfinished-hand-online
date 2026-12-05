// Chapter 1 ("first_term") from a new account: arrive, click-to-move, the quest giver and their dialogue, a fight,
// then every chapter quest to its end through the quest UI (lib/story.mjs).
import { untilTrue } from '../lib/page.mjs';
import { sleep } from '../lib/stack.mjs';
import { Story } from '../lib/story.mjs';

const CHAPTER = [
  'm1_01_wet_ink',
  'm1_02_swept_step',
  'm1_03_pells_page',
  'm1_04_first_line_warden',
  'm1_05_the_board',
  'm1_06_odettes_tonics',
  'm1_07_linnets_critique',
  'm1_08_the_stone',
  'm1_09_lines_in_the_plaza',
  'm1_10_the_cellar',
  'm2_01_blots',
  'm2_02_the_herald',
  'm2_03_through_the_keyhole',
  'm2_04_what_the_inkbound_are',
  'm2_05_heat_writing',
  'm2_06_gall_night_watch',
  'm2_06_plumb_tracing',
  'm2_06_whiting_bench',
  'm2_07_into_the_cellar',
  'm2_08_heart_of_the_cellar',
  'm2_09_the_mending',
  'm2_10_ask_your_master',
];

export default {
  title: 'A new warden plays the tutorial and chapter 1 to its end through the quest UI.',
  async run(c) {
    let a;
    let open; // open ground from the click-to-move step: the fight happens there, not beside a house
    await c.step(
      'Sign in with the e-mail code (read from /debug/otp), create a warden, enter hearthmere',
      async ({ shot }) => {
        a = await c.newPlayer({ name: 'Aria', cutscene: 'keep' });
        const s = await a.snap();
        c.assert(s.zone.key === 'ow:0:0', `zone key ${s.zone.key}`);
        c.assert(s.hud.level === 1, `level ${s.hud.level}`);
        await shot(a, 'arrival');
        return `zone ${s.zone.key}, level ${s.hud.level}, at (${s.probe.x.toFixed(1)}, ${s.probe.z.toFixed(1)})`;
      },
    );

    const story = new Story(c, a, CHAPTER);

    await c.step('The story opens on the Wet Ink cutscene', async () => {
      c.assert(await story.cutscene(10_000), 'no cutscene for a new hero');
      c.assert(story.cues[0] === 'wet_ink_intro', `first cue ${story.cues[0]}`);
      return 'wet_ink_intro, skipped with Escape';
    });

    await c.step('Click-to-move: moveTo a point 10 units away and arrive (playtest bug 9)', async ({ shot }) => {
      const p0 = await a.probe();
      const p1 = await a.walkTo(p0.x + 10, p0.z, { within: 1.5 });
      open = { x: p1.x, z: p1.z };
      await shot(a, 'moved');
      return `from (${p0.x.toFixed(1)}, ${p0.z.toFixed(1)}) to (${p1.x.toFixed(1)}, ${p1.z.toFixed(1)})`;
    });

    await c.step('Walk to Bram, the first person the story names, and talk to him', async ({ shot }) => {
      const npcs = (await a.probe()).npcs;
      const bram = npcs.find((n) => n.key === 'bram');
      c.assert(bram, `Bram is not in view; NPCs: ${npcs.map((n) => n.key).join(', ')}`);
      await a.walkTo(bram.x, bram.z, { within: 3 });
      const talked = await a.talk('bram');
      c.assert(talked, 'talk(bram) found nobody');
      await sleep(800);
      await shot(a, 'bram');
      return `Bram at (${bram.x.toFixed(0)}, ${bram.z.toFixed(0)}), role ${bram.role}`;
    });

    await c.step('Bram’s dialogue opens: pick the first choice, then close it', async ({ shot }) => {
      c.assert((await a.page.locator('[data-dialogue-choice]').count()) > 0, 'no dialogue choice on screen');
      c.assert(await a.choose(0), 'choose(0) clicked nothing');
      await sleep(600);
      await shot(a, 'choice');
      await a.page.keyboard.press('Escape');
    });

    await c.step('Fight: spawn a sproutling, target it, cast until it dies, xp goes up', async ({ shot }) => {
      await a.walkTo(open.x, open.z, { within: 2 });
      const p = await a.probe();
      const xp0 = (await a.snap()).hud.xp;
      const known = new Set((await a.probe()).mobs.map((m) => `${m.slot}:${m.gen}`));
      await c.debug.op(a.id, 'spawn', { monster: 'sproutling', count: 1, x: Math.round(p.x) + 3, z: Math.round(p.z) });
      let mob;
      for (let i = 0; i < 40 && !mob; i += 1) {
        mob = (await a.probe()).mobs.find((m) => m.kind === 'monster' && !known.has(`${m.slot}:${m.gen}`));
        if (!mob) await sleep(250);
      }
      c.assert(mob, 'the spawned sproutling never showed up');
      c.assert(await a.target(mob.slot), `could not target slot ${mob.slot}`);
      await shot(a, 'target');
      const t0 = Date.now();
      let gone = false;
      while (Date.now() - t0 < 30_000 && !gone) {
        await a.cast(0);
        await sleep(400);
        gone = !(await a.probe()).mobs.some((m) => m.kind === 'monster' && m.slot === mob.slot && m.gen === mob.gen);
      }
      if (!gone) {
        const q = await a.probe();
        const m = q.mobs.find((x) => x.slot === mob.slot);
        throw new Error(
          `the sproutling did not die in 30 s: hero (${q.x.toFixed(1)}, ${q.z.toFixed(1)}), mob ${m ? `(${m.x.toFixed(1)}, ${m.z.toFixed(1)})` : 'gone from view'}, was at (${mob.x.toFixed(1)}, ${mob.z.toFixed(1)}), target ${q.target}`,
        );
      }
      await sleep(500);
      const s = await a.snap();
      await shot(a, 'dead');
      c.assert(Number(s.hud.xp) > Number(xp0) || s.hud.level > 1, `xp did not rise (${xp0} to ${s.hud.xp})`);
      return `killed ${mob.name || 'a monster'} in ${((Date.now() - t0) / 1000).toFixed(1)} s; xp ${xp0} to ${s.hud.xp}`;
    });

    await c.step('A strong hero for the fights (kit: level 20, no deaths); the quests stay unplayed', async () => {
      await c.debug.op(a.id, 'setLevel', { level: 20 });
      await c.debug.op(a.id, 'god', { on: true });
      await a.waitFor('s.hud.level === 20', 15_000);
      return 'level 20, god mode';
    });

    for (const [i, quest] of CHAPTER.entries()) {
      await c.step(`Quest ${i + 1}/${CHAPTER.length} \`${quest}\` through the quest UI`, async ({ shot }) => {
        const detail = await story.play(quest);
        await shot(a, quest);
        return detail;
      });
    }
    for (const gap of story.gaps) c.gap('Objective finished by the kit', gap);
    c.report.note(
      `Time playing the objectives, by kind: ${Object.entries(story.spent)
        .sort((x, y) => y[1] - x[1])
        .map(([k, ms]) => `${k} ${(ms / 1000).toFixed(0)} s`)
        .join(', ')}.`,
    );

    await c.step('The chapter’s cutscenes played, and Linnet and Dunstan walked the cellar', async () => {
      const want = [
        'wet_ink_intro',
        'swept_step_reveal',
        'memory_lowmere',
        'hask_cuts_blot',
        'keyhole',
        'heat_writing_reveal',
        'mural',
        'heart_settles',
        'act1_world_change',
      ];
      const missing = want.filter((cue) => !story.cues.includes(cue));
      c.assert(missing.length === 0, `cutscenes never seen: ${missing.join(', ')} (saw ${story.cues.join(', ')})`);
      c.assert(
        story.cues.some((cue) => cue.startsWith('mend_')),
        'no mending cutscene',
      );
      c.assert(story.allies.has('linnet_ally') && story.allies.has('dunstan'), `companions: ${[...story.allies]}`);
      return `${story.cues.length} cutscenes: ${story.cues.join(', ')}; companions ${[...story.allies].join(', ')}`;
    });

    await c.step(
      'Journal, skill tree and character sheet: one button each, a point spent by clicks',
      async ({ shot }) => {
        const page = a.page;
        await page.keyboard.press('j');
        await page.locator('[data-testid=panel-journal] [data-tab=story]').click();
        await sleep(400);
        await shot(a, 'journal');
        await page.keyboard.press('j');
        await page.keyboard.press('k');
        await page.locator('[data-testid=panel-skills]').waitFor({ timeout: 8000 });
        await sleep(400);
        if ((await page.locator('[data-testid=branch-screen]').count()) > 0) {
          const first = page.locator('[data-testid=branch-card]').first();
          await untilTrue(
            'main branch chosen',
            async () => {
              if (((await first.getAttribute('class')) ?? '').includes('main')) return true;
              await first.locator('[data-act=main]').click();
              const yes = page.locator('[data-testid=branch-yes]');
              await yes.waitFor({ timeout: 4000 });
              if (await yes.isDisabled()) {
                await page.locator('[data-testid=branch-no]').click();
                return false;
              }
              await yes.click();
              for (let i = 0; i < 15; i += 1) {
                if (((await first.getAttribute('class')) ?? '').includes('main')) return true;
                await sleep(200);
              }
              return false;
            },
            { timeoutMs: 30_000, everyMs: 1000 },
          );
          await page.locator('[data-testid=panel-skills] [data-tab=tree]').click();
          await page.locator('.skilltree .node.can').first().waitFor({ timeout: 8000 });
          await sleep(400);
        }
        const left = () => page.locator('[data-testid=skill-points]').getAttribute('data-left');
        const before = Number(await left());
        await page.locator('.skilltree .node.can').first().click();
        const learn = page.locator('[data-testid=node-detail] [data-act=learn]');
        // A click on the node already selected learns it, as in the reference: else the card's button does.
        await sleep(600);
        if (Number(await left()) === before) await learn.click();
        await sleep(800);
        const after = Number(await left());
        c.assert(after === before - 1, `skill points ${before} to ${after}`);
        await shot(a, 'skills');
        await page.keyboard.press('k');
        await page.keyboard.press('c');
        await sleep(400);
        await page.locator('[data-testid=panel-character] [data-act=stat]').first().click();
        await sleep(600);
        await shot(a, 'character');
        await page.keyboard.press('c');
        return `skill points ${before} to ${after}; one stat point spent`;
      },
    );

    await c.step('The save lands: the database holds the whole chapter as done', async () => {
      const email = a.account.email;
      let done = [];
      for (let i = 0; i < 40; i += 1) {
        const [row] = (await c.debug.characters(email)).characters;
        done = (row?.quests ?? []).filter((q) => q.state === 1).map((q) => q.quest);
        const missing = CHAPTER.filter((q) => !done.includes(q));
        if (missing.length === 0) return `${CHAPTER.length} chapter quests saved as done, after ${i * 2} s`;
        await sleep(2000);
      }
      throw new Error(`not saved as done: ${CHAPTER.filter((q) => !done.includes(q)).join(', ')}`);
    });

    await c.step('Chapter 2 land: the debug zone op puts the hero in larkmeadow', async ({ shot }) => {
      await c.debug.op(a.id, 'zone', { zx: 0, zz: -1 });
      const s = await a.waitFor("s.zone.key === 'ow:0:-1'", 30_000);
      await sleep(1000);
      await shot(a, 'larkmeadow');
      return `zone ${s.zone.key}`;
    });
  },
};
