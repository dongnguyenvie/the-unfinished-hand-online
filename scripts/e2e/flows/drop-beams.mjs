// Great drops and upgrade glow (issue 192), pictures only: a rare, a legendary and a unique sword dropped beside the
// hero (their beams and minimap marks) and the hero holding a +5 and a +7 sword, at Graphics Low and High, on a
// desktop page (1280x720) and a phone held upright (390x844, Chơi dọc); the bag with the glowing +7 sword.
import { sleep } from '../lib/stack.mjs';

const PHONE = { width: 844, height: 390, touch: true };
const PORTRAIT = { width: 390, height: 844, touch: true };

/** Into the Larkmeadow field at noon, safe from harm. */
async function toField(c, p) {
  await c.debug.op(p.id, 'zone', { zx: 0, zz: -1 });
  await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
  await c.debug.op(p.id, 'teleportArea', { area: 'ghost_road' });
  await c.debug.op(p.id, 'god', { on: true });
  await p.dbg((d) => d.pinHour(12));
  await sleep(2500);
}

const sword = (p, c, fields) => c.debug.op(p.id, 'giveItem', { base: 'sword', ilvl: 30, ...fields });

async function scenes(c, p, tag) {
  for (const g of ['low', 'high']) {
    await c.step(`${tag}, Graphics ${g}: rare, legendary and unique drops`, async ({ shot }) => {
      await p.dbg((d, mode) => d.graphics(mode), g);
      await c.debug.op(p.id, 'teleport', { x: p.dropX, z: p.dropZ });
      await p.dbg((d) => d.camera(0.62, 22, 0.4));
      await sleep(2500);
      await shot(p, `${tag}-${g}-drops`);
      return 'shot';
    });
    for (const upgrade of [5, 7]) {
      await c.step(`${tag}, Graphics ${g}: the hero holds a +${upgrade} sword`, async ({ shot }) => {
        await sword(p, c, { rarity: 3, upgrade, equip: true });
        // Away from the drops, so that no beam stands in front of the hero.
        const at = await p.probe();
        await c.debug.op(p.id, 'teleport', { x: at.x + 14, z: at.z + 10 });
        await sleep(1500);
        await p.dbg((d) => d.camera(0.35, 7, 2.6));
        await sleep(1200);
        await shot(p, `${tag}-${g}-weapon-plus${upgrade}`);
        return 'shot';
      });
    }
  }
}

export default {
  title: 'Drop beams and upgrade glow: drops and a +5/+7 sword at Graphics Low and High, desktop and phone upright.',
  async run(c) {
    let a;
    await c.step('A level 30 Warden on a desktop page, in a field at noon, three swords dropped', async () => {
      a = await c.newPlayer({ name: 'Beam', preset: 'lvl30-geared' });
      await toField(c, a);
      for (const rarity of [2, 3, 4]) await sword(a, c, { rarity, ground: true });
      const at = await a.probe();
      [a.dropX, a.dropZ] = [at.x, at.z];
      await sleep(1500);
      return `zone ${(await a.snap()).zone.key}`;
    });
    await scenes(c, a, 'desktop');

    await c.step('Desktop: the bag with the +7 sword worn and a +7 in the bag', async ({ shot }) => {
      await sword(a, c, { rarity: 3, upgrade: 7 });
      await sleep(800);
      await a.openPanel('bag');
      await sleep(900);
      await shot(a, 'desktop-bag');
      const glows = await a.page.evaluate(
        () => globalThis.document.querySelectorAll('.mmo-icon.glow-2, .mmo-icon.glow-1').length,
      );
      await a.openPanel(false);
      c.assert(glows > 0, 'no glowing icon in the bag');
      return `${glows} glowing icons`;
    });

    let b;
    await c.step('A phone held upright (390x844), the same field and drops', async () => {
      b = await c.newPlayer({ name: 'Ray', preset: 'lvl30-geared', screen: PHONE });
      await b.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
      // The rotate hint asks once whether to play upright; a page that has the upright HUD already skips it.
      const play = b.page.locator('[data-testid=rotate-play-upright]');
      if (
        await play.waitFor({ state: 'visible', timeout: 5000 }).then(
          () => true,
          () => false,
        )
      )
        await play.tap();
      const ok = b.page.locator('[data-act=hint-ok]');
      if (await ok.count()) await ok.first().tap();
      await toField(c, b);
      for (const rarity of [2, 3, 4]) await sword(b, c, { rarity, ground: true });
      const at = await b.probe();
      [b.dropX, b.dropZ] = [at.x, at.z];
      await sleep(1500);
      return `zone ${(await b.snap()).zone.key}`;
    });
    await scenes(c, b, 'phone');
  },
};
