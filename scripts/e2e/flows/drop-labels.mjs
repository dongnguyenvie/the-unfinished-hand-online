// Drop labels (issue 238, issue 303), pictures and rules: a pack of tonics, gold and a material on the ground out of
// reach share one counted label each; inside the server's magnet they have none; gear keeps a label each. A label
// shows by itself for SHOW_FOR seconds after the drop, then fades; it is back while the Alt key is held, while the
// mouse is on a drop, with the Labels row of the touch menu, and always with the "Always on" setting. A desktop page
// (1280x720) and a phone held upright (390x844), in Vietnamese unless E2E_LOCALE says English. `E2E_BEFORE=1`
// takes the same pictures without the rules' assertions: the before shots, on main's `drop-labels.ts`.
import { SHOW_FOR } from '../../../apps/web/src/features/mmo/drop-visibility.ts';
import { sleep } from '../lib/stack.mjs';

const PHONE = { width: 844, height: 390, touch: true };
const PORTRAIT = { width: 390, height: 844, touch: true };
/** The drops' centre, this many metres before the hero (+x). */
const DIST = 9;
const PITCH = 0.62;
const RULES = process.env.E2E_BEFORE !== '1';
const CAM = 22;
/** The label's fade and a margin, after SHOW_FOR. */
const FADE_MS = 1200;
/** Long enough for a new drop's label to be built and shown. */
const SHOWN_MS = 1500;

/** Into the Larkmeadow field at noon, safe from harm. */
async function toField(c, p) {
  await c.debug.op(p.id, 'zone', { zx: 0, zz: -1 });
  await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
  await c.debug.op(p.id, 'teleportArea', { area: 'ghost_road' });
  await c.debug.op(p.id, 'god', { on: true });
  await p.dbg((d) => d.pinHour(12));
  await sleep(2500);
}

/** The words of the labels on the page: shown ones with their opacity, hidden ones as `null`. */
const labelWords = (p) =>
  p.page.evaluate(() =>
    [...globalThis.document.querySelectorAll('.np.loot')].map((el) =>
      el.style.visibility === 'hidden' ? null : [el.textContent, Number(el.style.opacity || 1)],
    ),
  );

const labels = async (p) => (await labelWords(p)).filter((w) => w && w[1] > 0).map((w) => w[0]);

const LABEL = /^(Thuốc|Tonic)( ×6)?$|^(90 gold|90 vàng)$| ×3$/;

/** Sets a loot setting through the real chips of the Settings panel. */
async function setLabels(p, mode) {
  await p.openPanel('settings');
  await sleep(400);
  await p.page.evaluate(
    (id) => globalThis.document.querySelector(`[data-testid="${id}"]`)?.click(),
    `loot-labels-${mode}`,
  );
  await sleep(300);
  await p.openPanel(false);
  await sleep(500);
}

/**
 * Opens the touch menu, taps its Labels row (on, or off again when `on` is false) and resumes the game. The HUD's
 * menu button is under the open menu's scrim, so Resume closes it.
 */
async function touchLabels(c, p, { shot, on = true } = {}) {
  await p.page.locator('#menu button[data-menu="menu"]').tap();
  const row = p.page.locator('[data-testid=touch-labels]');
  await row.waitFor({ state: 'visible', timeout: 5000 });
  await sleep(300);
  if (shot) await shot(p, 'touch-menu-labels');
  await row.tap();
  await sleep(300);
  if (RULES)
    c.assert(
      (await row.getAttribute('aria-pressed')) === String(on),
      `the Labels row of the touch menu is not ${on ? 'on' : 'off'} after a tap`,
    );
  await p.page.locator('.overlay.menu button.btn.primary').first().tap();
  await sleep(300);
}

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
  let dropped;
  await c.step(`${tag}: a pack of tonics, gold and a material out of reach, labelled at once`, async ({ shot }) => {
    await c.debug.op(p.id, 'dropLoot', { kind: 'tonic', count: 6, distance: DIST });
    await c.debug.op(p.id, 'dropLoot', { kind: 'gold', amount: 30, count: 3, distance: DIST });
    await c.debug.op(p.id, 'dropLoot', { kind: 'tonic_minor', amount: 1, count: 3, distance: DIST });
    await c.debug.op(p.id, 'giveItem', { base: 'sword', ilvl: 30, rarity: 2, ground: true });
    await c.debug.op(p.id, 'giveItem', { base: 'axe', ilvl: 30, rarity: 3, ground: true });
    dropped = Date.now();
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
  if (p.screen?.touch) {
    await phoneLabels(c, p, tag, () => dropped);
  } else {
    await desktopLabels(c, p, tag, () => dropped);
  }
  await c.step(
    `${tag}: inside the magnet (4 m) the auto-picked kinds have no label, labels asked for`,
    async ({ shot }) => {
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
        c.assert(
          stood + 1.5 <= 4,
          `the nearest standing is ${stood} m from the drops' centre: the test proves nothing`,
        );
      await sleep(1500);
      // A gear item beside the hero, where they stand in the pack: gear is never drawn in, so its label is the proof
      // that labels are on while the auto-picked kinds have none.
      await c.debug.op(p.id, 'giveItem', { base: 'mace', ilvl: 30, rarity: 1, ground: true });
      await sleep(SHOWN_MS);
      await showAll(c, p);
      await sleep(600);
      const words = await labels(p);
      if (RULES)
        c.assert(
          words.every((w) => !/×6|90/.test(w)),
          `still labelled in the magnet: ${words.join(', ')}`,
        );
      if (RULES) c.assert(words.length >= 1, `no label at all with labels asked for: ${words.join(', ')}`);
      await shot(p, `${tag}-magnet`);
      await hideAll(c, p);
      await c.debug.op(p.id, 'teleport', { x: p.dropX, z: p.dropZ });
      await p.dbg((d, a) => d.camera(a.pitch, a.dist, a.yaw), { pitch: PITCH, dist: CAM, yaw });
      return words.join(' | ') || 'no label';
    },
  );
}

/** Asks for every label: the Alt key on a desktop, the touch menu's row on a phone. */
async function showAll(c, p) {
  if (p.screen?.touch) await touchLabels(c, p);
  else await p.page.keyboard.down('Alt');
}

async function hideAll(c, p) {
  if (p.screen?.touch) await touchLabels(c, p, { on: false });
  else await p.page.keyboard.up('Alt');
}

/** The desktop rules: hidden after SHOW_FOR, back while Alt is held or the mouse is on a drop, the settings. */
async function desktopLabels(c, p, tag, droppedAt) {
  await c.step(`${tag}: ${SHOW_FOR} s after the drop the labels fade out`, async ({ shot }) => {
    await sleep(Math.max(0, droppedAt() + SHOW_FOR * 1000 + FADE_MS - Date.now()));
    const words = await labels(p);
    if (RULES) c.assert(words.length === 0, `labels still shown ${SHOW_FOR} s after the drop: ${words.join(', ')}`);
    await shot(p, `${tag}-hidden`);
    return 'no label';
  });
  await c.step(`${tag}: while Alt is held every label is back, and gone again on release`, async ({ shot }) => {
    await p.page.keyboard.down('Alt');
    await sleep(SHOWN_MS);
    let words = await labels(p);
    if (RULES)
      c.assert(
        words.some((w) => LABEL.test(w)),
        `no label while Alt is held: ${words.join(', ')}`,
      );
    if (RULES) c.assert(words.length >= 5, `gear has no label while Alt is held: ${words.join(', ')}`);
    await shot(p, `${tag}-alt`);
    await p.page.keyboard.up('Alt');
    await sleep(FADE_MS);
    words = await labels(p);
    if (RULES) c.assert(words.length === 0, `labels stay after Alt was released: ${words.join(', ')}`);
    return `${words.length} labels after release`;
  });
  await c.step(`${tag}: the mouse on a drop shows that drop's group`, async ({ shot }) => {
    const at = await p.dbg((d, a) => d.screenAt(a.x, a.z), { x: p.dropX + DIST, z: p.dropZ });
    let hit = false;
    // The pack is scattered around its centre: try the centre and a few points round it.
    for (const [dx, dy] of [
      [0, 0],
      [0, -14],
      [-14, 0],
      [14, 0],
      [0, 14],
      [0, -28],
      [-28, -14],
      [28, -14],
    ]) {
      await p.page.mouse.move(at.sx + dx, at.sy + dy);
      await sleep(500);
      if ((await labels(p)).some((w) => LABEL.test(w))) {
        hit = true;
        break;
      }
    }
    if (RULES) c.assert(hit, 'no label while the mouse is on the pack');
    await shot(p, `${tag}-hover`);
    await p.page.mouse.move(5, 5);
    await sleep(FADE_MS);
    const words = await labels(p);
    if (RULES) c.assert(words.length === 0, `labels stay after the mouse left the drops: ${words.join(', ')}`);
    return hit ? 'hovered' : 'no hit';
  });
  await c.step(`${tag}: Settings > Drop labels > Always on keeps them on`, async ({ shot }) => {
    await setLabels(p, 'always');
    await sleep(SHOWN_MS);
    let words = await labels(p);
    if (RULES) c.assert(words.length >= 5, `Always on shows no labels: ${words.join(', ')}`);
    await sleep(2000);
    words = await labels(p);
    if (RULES) c.assert(words.length >= 5, `Always on loses its labels: ${words.join(', ')}`);
    await shot(p, `${tag}-always`);
    return `${words.length} labels`;
  });
  await c.step(
    `${tag}: Settings > Drop labels > Only when held: a new drop shows no label until Alt`,
    async ({ shot }) => {
      await setLabels(p, 'hold');
      await sleep(FADE_MS);
      let words = await labels(p);
      if (RULES) c.assert(words.length === 0, `labels shown in Only when held: ${words.join(', ')}`);
      await c.debug.op(p.id, 'dropLoot', { kind: 'tonic', count: 2, distance: DIST });
      await sleep(SHOWN_MS);
      words = await labels(p);
      if (RULES) c.assert(words.length === 0, `a new drop is labelled in Only when held: ${words.join(', ')}`);
      await shot(p, `${tag}-hold`);
      await p.page.keyboard.down('Alt');
      await sleep(SHOWN_MS);
      words = await labels(p);
      if (RULES) c.assert(words.length >= 5, `no label while Alt is held in Only when held: ${words.join(', ')}`);
      await p.page.keyboard.up('Alt');
      await sleep(FADE_MS);
      await setLabels(p, 'auto');
      return `${words.length} labels while held`;
    },
  );
  await c.step(
    `${tag}: a rare or better item of the hero's own with a minute left shows its label, blinking, after they hid`,
    async ({ shot }) => {
      // The tonics the last step dropped are past SHOW_FOR too: none of the drops has a label.
      await sleep(SHOW_FOR * 1000 + FADE_MS);
      let words = await labels(p);
      if (RULES) c.assert(words.length === 0, `labels shown before the drops expire: ${words.join(', ')}`);
      await c.debug.op(p.id, 'ageDrops', {});
      await sleep(SHOWN_MS);
      const fading = await p.page.evaluate(() =>
        [...globalThis.document.querySelectorAll('.np.loot.fading')]
          .filter((el) => el.style.visibility !== 'hidden' && Number(el.style.opacity || 1) > 0)
          .map((el) => el.textContent),
      );
      words = await labels(p);
      // The sword (rare) and the axe (legendary): the magic mace, tonics, gold and the material stay hidden.
      if (RULES)
        c.assert(fading.length === 2, `expected the rare and the legendary item blinking: ${fading.join(', ')}`);
      if (RULES) c.assert(words.length === fading.length, `a label that is not expiring shows: ${words.join(', ')}`);
      await shot(p, `${tag}-expiring`);
      return fading.join(' | ');
    },
  );
}

/** The phone rules: hidden after SHOW_FOR, back while the touch menu's Labels row is on. */
async function phoneLabels(c, p, tag, droppedAt) {
  await c.step(`${tag}: ${SHOW_FOR} s after the drop the labels fade out`, async ({ shot }) => {
    await sleep(Math.max(0, droppedAt() + SHOW_FOR * 1000 + FADE_MS - Date.now()));
    const words = await labels(p);
    if (RULES) c.assert(words.length === 0, `labels still shown ${SHOW_FOR} s after the drop: ${words.join(', ')}`);
    await shot(p, `${tag}-hidden`);
    return 'no label';
  });
  await c.step(`${tag}: the touch menu's Labels row shows every label; off again hides them`, async ({ shot }) => {
    await touchLabels(c, p, { shot });
    await sleep(SHOWN_MS);
    let words = await labels(p);
    if (RULES) c.assert(words.length >= 5, `no label with the Labels row on: ${words.join(', ')}`);
    await shot(p, `${tag}-touch-labels`);
    await touchLabels(c, p, { on: false });
    await sleep(FADE_MS);
    words = await labels(p);
    if (RULES) c.assert(words.length === 0, `labels stay with the Labels row off: ${words.join(', ')}`);
    return 'off again';
  });
}

export default {
  title:
    'Drop labels: counted labels for a pack, none inside the magnet, shown after the drop then hidden, back on demand (Alt, hover, the touch row, the settings); desktop and phone upright.',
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
      b = await c.newPlayer({ name: 'Ray', preset: 'lvl30-geared', screen: PHONE, query: '&touch=1' });
      await b.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
      // Held upright: the "turn your phone" hint, and its Play upright (the menu under it is needed below).
      const play = b.page.locator('[data-testid=rotate-play-upright]');
      await play.waitFor({ state: 'visible', timeout: 15_000 });
      await play.tap();
      await b.page.locator('[data-testid=rotate-hint]').waitFor({ state: 'detached', timeout: 5000 });
      const ok = b.page.locator('[data-act=hint-ok]');
      if (await ok.count()) await ok.first().tap();
      await sleep(1200);
      await toField(c, b);
      const at = await b.probe();
      [b.dropX, b.dropZ] = [at.x, at.z];
      return `zone ${(await b.snap()).zone.key}`;
    });
    await scene(c, b, 'phone');
  },
};
