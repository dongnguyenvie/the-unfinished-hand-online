// Chapter 1 ("first_term") from a new account: arrive, click-to-move, the quest giver, a fight, then the chapter
// itself through the debug kit. The quest UI is another PR, so the dialogue step is a gap until it lands (the flow
// looks for `[data-dialogue-choice]` or `.dialogue-choice` and uses it when present).
import { sleep } from '../lib/stack.mjs';

const CH1_DONE_QUEST = 'm1_01_wet_ink';

export default {
  title: 'A new warden walks chapter 1: arrival, click-to-move, the quest giver, a fight, and the chapter preset.',
  async run(c) {
    let a;
    let open; // open ground from the click-to-move step: the fight happens there, not beside a house
    await c.step(
      'Sign in with the e-mail code (read from /debug/otp), create a warden, enter hearthmere',
      async ({ shot }) => {
        a = await c.newPlayer({ name: 'Aria' });
        const s = await a.snap();
        c.assert(s.zone.key === 'ow:0:0', `zone key ${s.zone.key}`);
        c.assert(s.hud.level === 1, `level ${s.hud.level}`);
        await shot(a, 'arrival');
        return `zone ${s.zone.key}, level ${s.hud.level}, at (${s.probe.x.toFixed(1)}, ${s.probe.z.toFixed(1)})`;
      },
    );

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

    const dialogue = await a.page.locator('[data-dialogue-choice], .dialogue-choice').count();
    if (dialogue === 0) {
      c.gap(
        'Dialogue choices',
        'no quest dialogue UI in this build (docs/playtest/README.md bug 1); `choose()` finds no `[data-dialogue-choice]`. The quest UI PR adds it.',
      );
    } else {
      await c.step('Pick the first dialogue choice', async ({ shot }) => {
        c.assert(await a.choose(0), 'choose(0) clicked nothing');
        await sleep(600);
        await shot(a, 'choice');
      });
    }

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

    await c.step('Preset ch1-done: level 10, every chapter 1 quest done', async ({ shot }) => {
      await c.applyPreset(a, 'ch1-done');
      const s = await a.snap();
      await shot(a, 'ch1-done');
      return `level ${s.hud.level}, gold ${s.hud.gold}`;
    });

    await c.step('The save lands: the database holds chapter 1 quests as done', async () => {
      const email = a.account.email;
      let quests = [];
      for (let i = 0; i < 40; i += 1) {
        const [row] = (await c.debug.characters(email)).characters;
        quests = row?.quests ?? [];
        if (quests.some((q) => q.quest === CH1_DONE_QUEST && q.state === 1) && row.level >= 10) {
          return `${quests.filter((q) => q.state === 1).length} quests done, level ${row.level}, after ${i * 2} s`;
        }
        await sleep(2000);
      }
      throw new Error(`no saved ${CH1_DONE_QUEST} done after 80 s; quests: ${JSON.stringify(quests)}`);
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
