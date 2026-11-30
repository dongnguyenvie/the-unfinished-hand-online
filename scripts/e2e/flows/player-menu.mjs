// The player menu (issue 107): a left click on a player only targets them, a right click without a drag opens the menu,
// a right drag still turns the camera, the target frame has a "⋯" button, a finger held on a player opens the phone
// sheet and a finger on its ✕ closes it, and in a duel the left click on the opponent attacks. All with the real mouse
// and a real touch, in Vietnamese.
import { seeOther, untilTrue } from '../lib/page.mjs';

/** Hearthmere's duel ground (`content/areas.json` `hearthmere_duel_ground`). */
const GROUND = { x: -36, z: -64 };

const place = (c, p, x, z) => c.debug.op(p.id, 'teleport', { x: Math.round(x), z: Math.round(z) });

/** Where `them` is drawn on `p`'s screen, a little above the feet. */
async function at(p, name) {
  const m = await untilTrue(
    `${name} on ${p.name}'s screen`,
    async () => {
      const o = await seeOther(p, name);
      return o.sx > 0 ? o : null;
    },
    { timeoutMs: 15_000, everyMs: 300 },
  );
  return { x: m.sx, y: m.sy - 24 };
}

const card = (p) => p.page.locator('#player-card');

export default {
  title:
    'Left click targets a player and shows the hint, right click opens the menu, a right drag does not, the target frame button and a long press open it, and a click on a duel opponent attacks.',
  async run(c) {
    let a;
    let b;
    await c.step('Two heroes in Vietnamese in Hearthmere, B in view of A', async () => {
      [a, b] = await Promise.all([
        c.newPlayer({ name: 'Aria', preset: 'lvl30-geared', locale: 'vi' }),
        c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared', locale: 'vi' }),
      ]);
      await seeOther(a, b.character.name);
      await seeOther(b, a.character.name);
      await at(a, b.character.name);
      return 'both in view';
    });

    await c.step('A left click on B targets them: no menu, the hint and the frame button show', async ({ shot }) => {
      const p = await at(a, b.character.name);
      await a.page.mouse.click(p.x, p.y);
      await untilTrue('the target frame', async () => (await a.snap()).hud.target?.name.includes(b.character.name));
      c.assert((await card(a).count()) === 0, 'the player card opened on a left click');
      c.assert(await a.page.locator('#menu-hint').isVisible(), 'the hint did not show');
      c.assert(await a.page.locator('[data-testid=target-menu]').isVisible(), 'the target frame has no menu button');
      c.assert(
        (await a.page.locator('#menu-hint').innerText()).includes('chuột phải'),
        'the hint is not the Vietnamese mouse line',
      );
      await shot(a, 'targeted-no-menu');
      return 'target only';
    });

    await c.step('A right click (no drag) on B opens the menu', async ({ shot }) => {
      const p = await at(a, b.character.name);
      await a.page.mouse.move(p.x, p.y);
      await a.page.mouse.down({ button: 'right' });
      await a.page.mouse.up({ button: 'right' });
      await card(a).waitFor({ timeout: 5_000 });
      c.assert((await a.page.locator('#menu-hint').count()) === 0, 'the hint stayed over the menu');
      await shot(a, 'menu-after-right-click');
      await card(a).locator('button').first().click();
      c.assert((await card(a).count()) === 0, 'the card did not close');
      return 'menu open';
    });

    await c.step('A right drag over B turns the camera and opens nothing', async () => {
      const p = await at(a, b.character.name);
      await a.page.mouse.move(p.x, p.y);
      await a.page.mouse.down({ button: 'right' });
      for (let i = 1; i <= 8; i++) await a.page.mouse.move(p.x + i * 8, p.y);
      await a.page.mouse.up({ button: 'right' });
      await c.sleep(300);
      c.assert((await card(a).count()) === 0, 'a right drag opened the menu');
      return 'orbit only';
    });

    await c.step('The target frame button opens the menu', async ({ shot }) => {
      await a.page.locator('[data-testid=target-menu]').click();
      await card(a).waitFor({ timeout: 5_000 });
      await shot(a, 'target-frame-button');
      await card(a).locator('button').first().click();
      return 'menu open from the frame';
    });

    await c.step('A finger: a tap targets only, a long press opens the menu', async ({ shot }) => {
      const cdp = await a.context.newCDPSession(a.page);
      const touch = async (type, p) =>
        cdp.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x: p.x, y: p.y }] });
      let p = await at(a, b.character.name);
      await touch('touchStart', p);
      await touch('touchEnd', p);
      await c.sleep(900);
      c.assert((await card(a).count()) === 0, 'a tap opened the menu');
      p = await at(a, b.character.name);
      await touch('touchStart', p);
      await c.sleep(900);
      await touch('touchEnd', p);
      await card(a).waitFor({ timeout: 5_000 });
      // A finger turns touch mode on, so the menu is the phone sheet (#144), not the mouse card.
      c.assert(
        await card(a).evaluate((el) => el.classList.contains('mmo-player-sheet')),
        'the long press opened no sheet',
      );
      await shot(a, 'long-press');
      // Closed the way a phone does, with a finger on its ✕. A mouse click would turn touch mode off on its press and
      // swap the sheet for the mouse card under the pointer, so the click would miss and the menu stay open.
      const box = await card(a).locator('header button').boundingBox();
      const x = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
      await touch('touchStart', x);
      await touch('touchEnd', x);
      await untilTrue('the sheet closed', async () => (await card(a).count()) === 0, { timeoutMs: 5_000 });
      await cdp.detach();
      return 'tap targets, long press opens the sheet, its ✕ closes it';
    });

    await c.step('In a duel the left click on the opponent attacks, without a menu', async ({ shot }) => {
      c.assert((await card(a).count()) === 0, 'a menu from an earlier step was still open');
      await Promise.all([a, b].map((p) => c.debug.op(p.id, 'heal', {})));
      await place(c, a, GROUND.x - 1, GROUND.z);
      await place(c, b, GROUND.x + 1, GROUND.z);
      const them = await seeOther(a, b.character.name);
      await a.send({ kind: 'pvp', op: 1, a: them.slot });
      await b.waitFor('s.social.duelOffer', 15_000);
      await b.page.evaluate(() => globalThis.__debug.stores().social.answerDuel(true));
      await Promise.all([a, b].map((p) => p.waitFor('s.social.pk.duelPhase === 3', 20_000)));
      const before = (await b.snap()).hud.hp;
      let hp = before;
      for (let n = 0; n < 30 && hp >= before; n++) {
        const p = await at(a, b.character.name);
        await a.page.mouse.click(p.x, p.y);
        await c.sleep(600);
        hp = (await b.snap()).hud.hp;
      }
      c.assert(hp < before, `B was never hurt by clicks (${before} → ${hp})`);
      c.assert((await card(a).count()) === 0, 'the menu opened during the duel');
      await shot(a, 'duel-click');
      return `B ${Math.round(before)} → ${Math.round(hp)} by left clicks`;
    });
  },
};
