// The online list and Follow (issue 115), in Vietnamese: the list shows the heroes online with our zone first and a
// hero in another zone with its name; "Go to" on a hero in this zone walks there by auto-walk and then follows them as
// they walk away; a movement key ends the follow; the player menu's Follow starts the same walk and Esc ends it; "Go to"
// on the hero in the next zone heads for the road gate towards it.
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';

import { seeOther, untilTrue } from '../lib/page.mjs';
import { ROOT } from '../lib/stack.mjs';

/** Hearthmere's duel ground (`content/areas.json` `hearthmere_duel_ground`): open ground. */
const GROUND = { x: -36, z: -64 };

/** The road gate on the `side` of `ow:<zx>:0` at z = 0, from the sim (as `transfer.mjs`). */
function gate(zx, side) {
  const r = spawnSync('cargo', ['run', '-q', '-p', 'rb_sim_world', '--example', 'zone_gates', '--', `${zx}`, '0'], {
    cwd: join(ROOT, 'apps/rust-api'),
    encoding: 'utf8',
  });
  if (r.status !== 0) throw new Error(`zone_gates failed: ${r.stderr}`);
  const found = JSON.parse(r.stdout).find((g) => g.side === side && g.z === 0);
  if (!found) throw new Error(`ow:${zx}:0 has no ${side} gate at z = 0`);
  return found;
}

const place = (c, p, x, z) => c.debug.op(p.id, 'teleport', { x: Math.round(x), z: Math.round(z) });
const walkOf = async (p) => (await p.probe()).walk;
const gap = async (a, b) => {
  const [pa, pb] = await Promise.all([a.probe(), b.probe()]);
  return Math.hypot(pa.x - pb.x, pa.z - pb.z);
};
const row = (p, name) => p.page.locator(`.mmo-online-row[data-name="${name}"]`);

export default {
  title:
    'The online list shows heroes in this zone first and one in the next zone; Go to walks to a hero and follows them; a key, Esc and the menu Follow work.',
  async run(c) {
    const east = gate(0, 'East');
    let a;
    let b;
    let k;

    await c.step('Three Vietnamese heroes: A and B in Hearthmere, K walks east into ow:1:0', async () => {
      [a, b, k] = await Promise.all([
        c.newPlayer({ name: 'Aria', preset: 'lvl30-geared', locale: 'vi' }),
        c.newPlayer({ name: 'Bryn', preset: 'lvl30-geared', locale: 'vi' }),
        c.newPlayer({ name: 'Kato', preset: 'lvl30-geared', locale: 'vi' }),
      ]);
      await place(c, k, east.x - 16, east.z);
      await untilTrue('K at the gate', async () => Math.abs((await k.probe()).x - (east.x - 16)) < 4);
      await k.moveTo(east.x + 2, east.z);
      await k.waitFor(`s.zone.key === 'ow:1:0' && s.probe && s.probe.tick > 0`, 45_000);
      await place(c, a, GROUND.x - 14, GROUND.z);
      await place(c, b, GROUND.x + 14, GROUND.z);
      await untilTrue('A and B placed', async () => (await gap(a, b)) > 20 && (await gap(a, b)) < 36);
      return `K in ow:1:0; A and B ${(await gap(a, b)).toFixed(1)} m apart in ow:0:0`;
    });

    await c.step(
      'The online list (the button by the chat tabs): B here first, K in the next zone',
      async ({ shot }) => {
        await a.page.locator('#online-chat-button').click();
        await a.page.locator('[data-testid=online-list]').waitFor({ timeout: 10_000 });
        const listed = await untilTrue(
          'B and K in the list',
          async () => {
            const names = await a.page.locator('.mmo-online-row').evaluateAll((rs) => rs.map((r) => r.dataset.name));
            return names.includes(b.character.name) && names.includes(k.character.name) ? names : null;
          },
          { timeoutMs: 20_000, everyMs: 1000 },
        );
        c.assert(listed.indexOf(b.character.name) < listed.indexOf(k.character.name), `order ${listed.join(', ')}`);
        c.assert((await row(a, b.character.name).getAttribute('data-same')) === '1', 'B is not marked as here');
        c.assert((await row(a, k.character.name).getAttribute('data-same')) === '0', 'K is marked as here');
        const kText = await row(a, k.character.name).innerText();
        const title = await a.page.locator('.mmo-panel h2').innerText();
        c.assert(title.includes('trực tuyến'), `the panel title is not Vietnamese: ${title}`);
        c.assert(
          (await row(a, b.character.name).locator('[data-act=goto]').innerText()).includes('Đi tới'),
          'no Vietnamese Go to',
        );
        await shot(a, 'online-list');
        return `rows ${listed.join(', ')}; K: ${kText.replace(/\s+/g, ' ')}`;
      },
    );

    await c.step('Go to on B: A walks there by auto-walk and stands beside B, following', async ({ shot }) => {
      await row(a, b.character.name).locator('[data-act=goto]').click();
      const going = await walkOf(a);
      c.assert(going.follow === 'going' || going.follow === 'following', `walk ${JSON.stringify(going)}`);
      await shot(a, 'going');
      await untilTrue('A following B', async () => (await walkOf(a)).follow === 'following', {
        timeoutMs: 40_000,
        everyMs: 300,
      });
      const d = await gap(a, b);
      c.assert(d < 4, `A stopped ${d.toFixed(1)} m from B`);
      c.assert(
        (await a.page.locator('[data-testid=auto-walk]').innerText()).includes('Đang theo sau'),
        'the badge does not say following',
      );
      await shot(a, 'following');
      return `beside B at ${d.toFixed(1)} m`;
    });

    await c.step('B walks away: A keeps up behind', async ({ shot }) => {
      const from = await b.probe();
      let worst = 0;
      const legs = [
        [from.x - 16, from.z + 8],
        [from.x - 24, from.z - 10],
      ];
      for (const [x, z] of legs) {
        const walking = b.walkTo(x, z, { within: 2, timeoutMs: 30_000 });
        let done = false;
        void walking.then(() => (done = true)).catch(() => (done = true));
        while (!done) {
          worst = Math.max(worst, await gap(a, b));
          await c.sleep(400);
        }
        await walking;
      }
      const near = await untilTrue(
        'A beside B again',
        async () => {
          const w = await walkOf(a);
          const d = await gap(a, b);
          return w.follow === 'following' && d < 4.5 ? d : null;
        },
        { timeoutMs: 20_000, everyMs: 300 },
      );
      c.assert(worst < 16, `A fell ${worst.toFixed(1)} m behind`);
      await shot(a, 'kept-up');
      return `largest gap while B walked ${worst.toFixed(1)} m; ${near.toFixed(1)} m after`;
    });

    await c.step('A presses W: the follow ends and A stays behind as B walks on', async () => {
      await a.page.keyboard.down('KeyW');
      await c.sleep(250);
      await a.page.keyboard.up('KeyW');
      const w = await walkOf(a);
      c.assert(w.mode === null && w.follow === '', `walk after W ${JSON.stringify(w)}`);
      const p = await b.probe();
      await b.walkTo(p.x + 14, p.z, { within: 2, timeoutMs: 30_000 });
      await c.sleep(1500);
      const d = await gap(a, b);
      c.assert(d > 8, `A still followed: ${d.toFixed(1)} m`);
      return `stopped; B walked on to ${d.toFixed(1)} m`;
    });

    await c.step('The player menu has Follow: A follows B again, and Esc ends it', async ({ shot }) => {
      const pa = await a.probe();
      let them = null;
      for (const [dx, dz] of [
        [4, -3],
        [-4, -3],
        [4, 3],
        [-4, 3],
      ]) {
        await b.walkTo(pa.x + dx, pa.z + dz, { within: 1.5, timeoutMs: 30_000 });
        await c.sleep(400);
        const o = await seeOther(a, b.character.name);
        if (o.sx > 240 && o.sx < 1040 && o.sy > 140 && o.sy < 560) {
          them = o;
          break;
        }
      }
      c.assert(them, "B never stood clear of the HUD on A's screen");
      await a.page.mouse.click(them.sx, them.sy - 24);
      await untilTrue('B targeted', async () => (await a.snap()).hud.target?.name.includes(b.character.name));
      await a.page.locator('[data-testid=target-menu]').click();
      const follow = a.page.locator('#player-card [data-act=follow]');
      await follow.waitFor({ timeout: 5_000 });
      c.assert((await follow.innerText()).includes('Theo sau'), 'no Vietnamese Follow in the menu');
      await shot(a, 'menu-follow');
      await follow.click();
      await untilTrue('A following B from the menu', async () => (await walkOf(a)).follow === 'following', {
        timeoutMs: 30_000,
        everyMs: 300,
      });
      await a.page.keyboard.press('Escape');
      const w = await walkOf(a);
      c.assert(w.mode === null, `Esc left the walk on ${JSON.stringify(w)}`);
      c.assert(!(await a.snap()).panels.includes('menu'), 'Esc also opened the menu');
      return 'menu Follow, then Esc';
    });

    await c.step('Go to on K in the next zone heads for the east gate', async ({ shot }) => {
      await a.page.locator('#online-chat-button').click();
      const go = row(a, k.character.name).locator('[data-act=goto]');
      await go.waitFor({ timeout: 10_000 });
      c.assert(await go.isEnabled(), 'Go to is disabled for a neighbour zone');
      await go.click();
      const w = await untilTrue('a gate leg', async () => {
        const s = await walkOf(a);
        return s.toGate && s.points > 0 ? s : null;
      });
      await shot(a, 'to-gate');
      await a.page.locator('[data-act=walk-cancel]').click();
      return `toward ${w.via} for ${w.label}`;
    });
  },
};
