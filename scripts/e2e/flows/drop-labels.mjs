// Drop labels (issue 238), pictures and rules: a pack of tonics, gold and a material on the ground out of reach
// share one counted label each; inside the server's magnet they have none; gear keeps a label each. A desktop page
// (1280x720) and a phone held upright (390x844), in Vietnamese unless E2E_LOCALE says English. `E2E_BEFORE=1`
// takes the same pictures without the rules' assertions: the before shots, on main's `drop-labels.ts`.
import { sleep } from '../lib/stack.mjs';

const PHONE = { width: 844, height: 390, touch: true };
const PORTRAIT = { width: 390, height: 844, touch: true };
/** The drops' centre, this many metres before the hero (+x). */
const DIST = 9;
const PITCH = 0.62;
const RULES = process.env.E2E_BEFORE !== '1';
const CAM = 22;

/** Into the Larkmeadow field at noon, safe from harm. */
async function toField(c, p) {
  await c.debug.op(p.id, 'zone', { zx: 0, zz: -1 });
  await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
  await c.debug.op(p.id, 'teleportArea', { area: 'ghost_road' });
  await c.debug.op(p.id, 'god', { on: true });
  await p.dbg((d) => d.pinHour(12));
  await sleep(2500);
}

const labels = (p) =>
  p.page.evaluate(() =>
    [...globalThis.document.querySelectorAll('.np.loot')]
      .filter((el) => el.style.visibility !== 'hidden')
      .map((el) => el.textContent),
  );

/**
 * Turns the picture camera to the eighth of a turn whose view has the drop point (`DIST` m before the hero)
 * nearest the centre of the page. Resolves with that yaw.
 */
async function turnToDrops(c, p) {
  const { width, height } = p.page.viewportSize();
  let best;
  for (let i = 0; i < 8; i++) {
    const yaw = (i * Math.PI) / 4;
    await p.dbg((d, a) => d.camera(a.pitch, a.dist, a.yaw), { pitch: PITCH, dist: CAM, yaw });
    await sleep(600);
    const s = await p.dbg((d, a) => d.screenAt(a.x, a.z), { x: p.dropX + DIST, z: p.dropZ });
    if (s.sx < 0) continue;
    const d2 = (s.sx - width / 2) ** 2 + (s.sy - height / 2) ** 2;
    if (!best || d2 < best.d2) best = { d2, yaw };
  }
  if (RULES) c.assert(best, 'no camera turn shows the drop point');
  await p.dbg((d, a) => d.camera(a.pitch, a.dist, a.yaw), { pitch: PITCH, dist: CAM, yaw: best.yaw });
  await sleep(900);
  return best.yaw;
}

async function scene(c, p, tag) {
  let yaw;
  await c.step(`${tag}: the camera on the drops' place`, async () => {
    await c.debug.op(p.id, 'teleport', { x: p.dropX, z: p.dropZ });
    await sleep(800);
    yaw = await turnToDrops(c, p);
    return `yaw ${yaw.toFixed(2)}`;
  });
  await c.step(`${tag}: a pack of tonics, gold and a material out of reach`, async ({ shot }) => {
    await c.debug.op(p.id, 'dropLoot', { kind: 'tonic', count: 6, distance: DIST });
    await c.debug.op(p.id, 'dropLoot', { kind: 'gold', amount: 30, count: 3, distance: DIST });
    await c.debug.op(p.id, 'dropLoot', { kind: 'tonic_minor', amount: 1, count: 3, distance: DIST });
    await c.debug.op(p.id, 'giveItem', { base: 'sword', ilvl: 30, rarity: 2, ground: true });
    await c.debug.op(p.id, 'giveItem', { base: 'axe', ilvl: 30, rarity: 3, ground: true });
    await sleep(2500);
    const words = await labels(p);
    if (RULES)
      c.assert(
        words.some((w) => /^(Thuốc|Tonic) ×6$/.test(w)),
        `no counted tonic label: ${words.join(', ')}`,
      );
    if (RULES)
      c.assert(
        words.some((w) => /^(90 gold|90 vàng)$/.test(w)),
        `no summed gold label: ${words.join(', ')}`,
      );
    if (RULES)
      c.assert(words.filter((w) => /×3$/.test(w)).length === 1, `no counted material label: ${words.join(', ')}`);
    if (RULES) c.assert(words.length >= 5, `gear lost its labels: ${words.join(', ')}`);
    await shot(p, `${tag}-pack`);
    return words.join(' | ');
  });
  await c.step(`${tag}: inside the magnet (4 m) the auto-picked kinds have no label`, async ({ shot }) => {
    // Toward the drops, as near as the ground allows; a teleport onto water is refused and the hero stays put.
    let stood;
    for (const d of [0, 0.5, 1, 1.5, 2, 2.5, 3]) {
      await c.debug.op(p.id, 'teleport', { x: p.dropX + DIST - d, z: p.dropZ });
      await sleep(700);
      const at = await p.probe();
      if (Math.abs(at.x - (p.dropX + DIST - d)) < 0.5) {
        stood = d;
        break;
      }
    }
    if (RULES) c.assert(stood !== undefined, 'no walkable standing toward the drops');
    if (RULES)
      c.assert(stood + 1.5 <= 4, `the nearest standing is ${stood} m from the drops' centre: the test proves nothing`);
    await sleep(1500);
    const words = await labels(p);
    if (RULES)
      c.assert(
        words.every((w) => !/×6|90/.test(w)),
        `still labelled in the magnet: ${words.join(', ')}`,
      );
    await shot(p, `${tag}-magnet`);
    await c.debug.op(p.id, 'teleport', { x: p.dropX, z: p.dropZ });
    await p.dbg((d, a) => d.camera(a.pitch, a.dist, a.yaw), { pitch: PITCH, dist: CAM, yaw });
    return words.join(' | ') || 'no label';
  });
}

export default {
  title: 'Drop labels: same-kind drops share a counted label, none inside the magnet, desktop and phone upright.',
  async run(c) {
    let a;
    await c.step('A level 30 Warden on a desktop page, in a field at noon', async () => {
      a = await c.newPlayer({ name: 'Labels', preset: 'lvl30-geared' });
      await toField(c, a);
      const at = await a.probe();
      [a.dropX, a.dropZ] = [at.x, at.z];
      return `zone ${(await a.snap()).zone.key}`;
    });
    await scene(c, a, 'desktop');

    let b;
    await c.step('A phone held upright (390x844), the same field', async () => {
      b = await c.newPlayer({ name: 'Ray', preset: 'lvl30-geared', screen: PHONE });
      await b.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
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
      const at = await b.probe();
      [b.dropX, b.dropZ] = [at.x, at.z];
      return `zone ${(await b.snap()).zone.key}`;
    });
    await scene(c, b, 'phone');
  },
};
