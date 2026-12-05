// PC desktop HUD, camera, target picking, player menu and touch party frame checks for flows/mobile.mjs.
import { spawn } from '../../lib/audio.mjs';
import { hudOverlaps, settled, stores, untilTrue } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';
import {
  assertFit,
  bodyTouch,
  CAMERA_PITCH,
  closeTalk,
  compactHud,
  dist,
  FIELD,
  near,
  north,
  partySizes,
  PHONE,
  SE,
  sheetFit,
  SMALL,
  targetHp,
  TINY,
} from './common.mjs';

export async function runPc(c, a) {
  let b;
  await c.step('PC: the desktop HUD and panels are the mouse ones, with no touch settings', async ({ shot }) => {
    b = await c.newPlayer({ name: 'Bo', locale: 'vi' });
    await settled(b, { quiet: 15 });
    c.assert(!(await bodyTouch(b)), 'touch mode on a desktop');
    await shot(b, 'desktop-1280x720');
    for (const name of ['character', 'journal']) {
      await b.openPanel(name);
      await sleep(700);
      await shot(b, `desktop-${name}-1280x720`);
      await b.openPanel(false);
    }
    await b.openPanel('settings');
    await sleep(500);
    const touchRows = await b.page.locator('[data-testid=touch-settings]').count();
    const body = await b.page.evaluate(() => globalThis.document.body.className);
    await b.openPanel(false);
    c.assert(touchRows === 0, 'touch settings on a desktop');
    c.assert(!/hud-compact|no-frame/.test(body), `desktop body ${body}`);
    return 'no body.touch, no stick or Attack button, no touch settings; character and journal as before';
  });

  await c.step('PC: the camera view is Tự do by default, has its own rows and its own key', async ({ shot }) => {
    const p0 = await b.probe();
    c.assert(near(p0.pitch, 0.8) && Math.abs(p0.distance - 15.5) < 0.05, `desktop default ${p0.pitch} ${p0.distance}`);
    const fresh = await b.page.evaluate(() => [
      globalThis.localStorage.getItem('mmo.camera.v1'),
      globalThis.localStorage.getItem('mmo.touch.v1'),
    ]);
    c.assert(fresh[0] === null && fresh[1] === null, `desktop storage ${JSON.stringify(fresh)}`);
    await b.openPanel('settings');
    await sleep(400);
    const on = await b.page.evaluate(() =>
      [...globalThis.document.querySelectorAll('[data-testid^=camera-][aria-pressed=true]')].map(
        (e) => e.dataset.testid,
      ),
    );
    c.assert(on.join() === 'camera-view-free,camera-lock-off', `desktop rows ${on.join()}`);
    await b.page.locator('[data-testid=camera-view-top]').click();
    await b.page.locator('[data-testid=camera-lock-on]').click();
    await shot(b, 'settings-camera-desktop-1280x720');
    await b.openPanel(false);
    await sleep(1500);
    const top = await b.probe();
    c.assert(near(top.pitch, CAMERA_PITCH.top) && near(north(top.yaw), 0), `desktop Trên cao ${top.pitch} ${top.yaw}`);
    await shot(b, 'camera-top-locked-1280x720');
    // A right-drag does not turn it while locked.
    await b.page.mouse.move(900, 300);
    await b.page.mouse.down({ button: 'right' });
    await b.page.mouse.move(1100, 300, { steps: 8 });
    await b.page.mouse.up({ button: 'right' });
    await sleep(800);
    const still = await b.probe();
    c.assert(near(north(still.yaw), 0), `a right-drag turned the locked view: ${still.yaw}`);
    await b.openPanel('settings');
    await b.page.locator('[data-testid=camera-view-free]').click();
    await b.page.locator('[data-testid=camera-lock-off]').click();
    await b.openPanel(false);
    await sleep(1500);
    const back = await b.probe();
    c.assert(
      near(back.pitch, 0.8) && Math.abs(back.distance - 15.5) < 0.05,
      `desktop back ${back.pitch} ${back.distance}`,
    );
    const keys = await b.page.evaluate(() => [
      globalThis.localStorage.getItem('mmo.camera.v1'),
      globalThis.localStorage.getItem('mmo.touch.v1'),
    ]);
    c.assert(keys[0] !== null && keys[1] === null, `desktop storage after ${JSON.stringify(keys)}`);
    return (
      `Tự do by default: pitch ${p0.pitch.toFixed(2)}, ${p0.distance.toFixed(1)} m, unlocked, no key stored; ` +
      `Trên cao + Khóa xoay: pitch ${top.pitch.toFixed(2)}, ${top.distance.toFixed(1)} m, yaw 0, a right-drag held; ` +
      `back to Tự do ${back.pitch.toFixed(2)}, ${back.distance.toFixed(1)} m; mmo.camera.v1 = ${keys[0]}, no mmo.touch.v1`
    );
  });

  await c.step('PC: key 1 with no target hits the nearest monster, never the player beside', async ({ shot }) => {
    const at = { x: FIELD.x + 30, z: FIELD.z };
    // Sent again until Bo stands there: a single teleport has been seen not to land, leaving Bo in the town.
    await untilTrue(
      'Bo in the field',
      async () => {
        if (dist(await b.probe(), at) < 3) return true;
        await c.debug.op(b.id, 'teleport', at);
        await sleep(1000);
        return false;
      },
      { timeoutMs: 20_000, everyMs: 250 },
    );
    await c.debug.op(b.id, 'god', { on: true });
    await c.debug.op(a.id, 'teleport', { x: at.x + 1, z: at.z + 1 });
    for (let i = 0; i < 3; i++) await spawn(c, b, { monster: 'sproutling', level: 60 });
    await untilTrue('Aria beside Bo', async () => (await b.probe()).mobs.some((m) => m.kind === 'player'));
    const p0 = await b.probe();
    c.assert(p0.target < 0, 'a target before the key');
    const monsters = p0.mobs.filter((m) => m.kind === 'monster').sort((m, n) => dist(m, p0) - dist(n, p0));
    await b.page.mouse.move(640, 200);
    await b.page.keyboard.press('1');
    const t = await untilTrue('a target', async () => {
      const q = await b.probe();
      return q.target >= 0 ? q : null;
    });
    const picked = t.mobs.find((m) => m.slot === t.target);
    c.assert(picked?.kind === 'monster', `key 1 picked ${picked?.kind}`);
    const hp0 = (await targetHp(b)) ?? 1;
    const hp1 = await untilTrue(
      'the monster hurt',
      async () => {
        const hp = await targetHp(b);
        return hp !== null && hp < hp0 ? hp : null;
      },
      { timeoutMs: 15_000, everyMs: 100 },
    );
    await shot(b, 'key1');
    return `picked ${picked.key} slot ${picked.slot} (the nearest of ${monsters.length} was ${monsters[0]?.slot}), hp ${hp0} → ${hp1.toFixed(3)}, a player 1.4 away`;
  });

  await c.step('PC: Tab cycles the monsters on screen by distance, Shift+Tab goes back', async ({ shot }) => {
    // The order is by distance and the monsters wander, so a cycle whose order changed under it is tried again.
    let seen = [];
    for (let attempt = 1; attempt <= 3; attempt++) {
      seen = [(await b.probe()).target];
      for (const key of ['Tab', 'Tab', 'Shift+Tab']) {
        const before = seen[seen.length - 1];
        await b.page.keyboard.press(key);
        const t = await untilTrue(
          `${key} moves the target`,
          async () => {
            const q = await b.probe();
            return q.target >= 0 && q.target !== before ? q : null;
          },
          { timeoutMs: 4000, everyMs: 100 },
        );
        const m = t.mobs.find((x) => x.slot === t.target);
        c.assert(m?.kind === 'monster', `${key} picked ${m?.kind}`);
        seen.push(t.target);
      }
      if (seen[3] === seen[1]) break;
    }
    c.assert(seen[3] === seen[1], `Shift+Tab went to ${seen[3]}, not back to ${seen[1]} (3 tries)`);
    await shot(b, 'tab');
    return `targets ${seen.join(' → ')}`;
  });

  await c.step(
    'Phone: the player menu is a full sheet at 844x390 and 667x290, every button shown, the HUD under it',
    async ({ shot }) => {
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await a.openPanel(false);
      const pb = await b.probe();
      await c.debug.op(a.id, 'teleport', { x: Math.round(pb.x) + 2, z: Math.round(pb.z) });
      await sleep(1500);
      await closeTalk(a);
      const bo = await untilTrue('Bo in view', async () =>
        (await a.probe()).mobs.find((m) => m.kind === 'player' && m.name.includes(b.character.name)),
      );
      await a.target(bo.slot);
      await a.page.locator('[data-testid=target-menu]').tap();
      const sheet = a.page.locator('#player-card.mmo-player-sheet');
      await sheet.waitFor({ timeout: 5000 });
      const rows = [];
      for (const screen of [PHONE, TINY]) {
        await a.page.setViewportSize({ width: screen.width, height: screen.height });
        await settled(a);
        const at = `player menu ${screen.width}x${screen.height}`;
        const fit = await sheetFit(a);
        assertFit(c, fit, at);
        // Every button whole inside the sheet's body, none scrolled away or cut.
        const cut = await sheet.evaluate((el) => {
          const body = el.querySelector('.body').getBoundingClientRect();
          return [...el.querySelectorAll('.body button')]
            .map((b) => [b.dataset.act, b.getBoundingClientRect()])
            .filter(([, r]) => r.top < body.top || r.bottom > body.bottom || r.left < body.left || r.right > body.right)
            .map(([act]) => act);
        });
        c.assert(cut.length === 0, `${at}: buttons cut: ${cut.join(', ')}`);
        const n = await sheet.locator('.body button').count();
        rows.push(`${screen.width}x${screen.height}: ${n} buttons in ${fit.rect.join(',')}`);
        await shot(a, `player-sheet-${screen.width}x${screen.height}`);
      }
      // Its ✕ closes it and keeps the target.
      await sheet.locator('header button').tap();
      await sheet.waitFor({ state: 'detached', timeout: 5000 });
      c.assert((await a.probe()).target === bo.slot, 'closing the player menu dropped the target');
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      return rows.join('; ');
    },
  );

  await c.step(
    "Phone: the target frame's ✕ drops the target (a mouse has no ✕; Esc and a click are as before)",
    async ({ shot }) => {
      await sleep(600);
      const clear = a.page.locator('[data-testid=target-clear]');
      await clear.waitFor({ state: 'visible', timeout: 5000 });
      const hits = await hudOverlaps(a);
      c.assert(hits.length === 0, `the target frame with its ✕ overlaps: ${hits.join('; ')}`);
      await shot(a, 'target-with-clear');
      // A player's frame: ⋯ and ✕ side by side, the same square, inside the frame and clear of the name and the bar.
      for (const screen of [PHONE, SE, SMALL]) {
        const at = `${screen.width}x${screen.height}`;
        await a.page.setViewportSize({ width: screen.width, height: screen.height });
        await settled(a);
        const bad = await a.page.evaluate(() => {
          const box = (s) => globalThis.document.querySelector(s).getBoundingClientRect();
          const frame = box('#target');
          const menu = box('#target .target-menu');
          const x = box('#target .target-clear');
          const text = [box('#target .who > span:first-child'), box('#target .who > .dim'), box('#target .bar')];
          const out = [];
          if (Math.round(menu.width) !== 44 || Math.round(menu.height) !== 44) out.push('⋯ is not 44 px square');
          if (Math.round(x.width) !== 44 || Math.round(x.height) !== 44) out.push('✕ is not 44 px square');
          if (menu.right > x.left || Math.abs(menu.top - x.top) > 0.5) out.push('⋯ and ✕ not side by side');
          if (text.some((t) => t.right > menu.left)) out.push('the name or the bar runs under ⋯');
          if (menu.left < frame.left || x.right > frame.right || x.top < frame.top || x.bottom > frame.bottom)
            out.push('a button leaves the frame');
          return out;
        });
        c.assert(bad.length === 0, `${at}: ${bad.join('; ')}`);
        const over = (await hudOverlaps(a)).filter((h) => h.includes('target'));
        c.assert(over.length === 0, `${at}: ${over.join('; ')}`);
        await shot(a, `target-player-${at}`);
      }
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await settled(a);
      await clear.tap();
      await untilTrue('no target', async () => (await a.probe()).target < 0, { timeoutMs: 5000, everyMs: 100 });
      await a.page.locator('#target').waitFor({ state: 'detached', timeout: 5000 });
      await shot(a, 'target-dropped');
      // Bo, on a PC, targets Aria (the other player nearest it, brought beside it again): the frame shows its ⋯
      // and no ✕. Bo stands among the level-60 sproutlings of the key-1 step: Aria (level 3) is made unkillable
      // first, or one of them can kill it and send it back to the town before Bo's frame shows (seen in runs).
      await c.debug.op(a.id, 'god', { on: true });
      const pb = await b.probe();
      const aria = await untilTrue(
        'Aria in view',
        async () => {
          const q = await b.probe();
          const near = q.mobs.filter((m) => m.kind === 'player' && m.slot !== q.ownId && dist(m, q) < 6);
          if (near.length) return near.sort((m, n) => dist(m, q) - dist(n, q))[0];
          // Sent again until Aria stands there: a single teleport has been seen not to land.
          await c.debug.op(a.id, 'teleport', { x: Math.round(pb.x) + 2, z: Math.round(pb.z) });
          await sleep(1000);
          return null;
        },
        { timeoutMs: 20_000, everyMs: 250 },
      );
      await b.target(aria.slot);
      await b.page.locator('[data-testid=target-menu]').waitFor({ state: 'visible', timeout: 5000 });
      c.assert(!(await b.page.locator('[data-testid=target-clear]').isVisible()), 'the PC target frame shows a ✕');
      await c.debug.op(a.id, 'god', { on: false });
      return 'the ✕ shows on the phone only; a tap on it leaves no target and no frame';
    },
  );

  await c.step(
    'Phone: the party frame fits its box at 844x390, 667x290 and 932x430, alone and with three, compact and full HUD',
    async ({ shot }) => {
      const dee = await c.newPlayer({ name: 'Dee', locale: 'vi' });
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      // Aria invites Bo and Dee: a party of one until they accept.
      for (const p of [b, dee]) {
        c.assert(await stores(a, (s, n) => s.social.inviteToParty(n), p.character.name), `invite ${p.character.name}`);
      }
      await stores(a, (s) => s.social.refresh());
      await a.page.locator('#party.folded').waitFor({ timeout: 10_000 });
      await a.page.locator('[data-testid=party-head]').tap();
      await a.page.locator('#party [data-testid=party-alone]').waitFor({ timeout: 5000 });
      const out = [`alone: ${await partySizes(c, a, shot, 'party-one')}`];
      for (const p of [b, dee]) {
        const invite = await untilTrue(
          `the invite to reach ${p.character.name}`,
          async () => {
            await stores(p, (s) => s.social.refresh());
            return stores(p, (s) => s.social.overview.value?.invites?.find((i) => i.kind === 'party') ?? null);
          },
          { timeoutMs: 30_000, everyMs: 1_500 },
        );
        c.assert(await stores(p, (s, i) => s.social.accept(i), invite), `${p.character.name} could not accept`);
      }
      // Dee beside Aria, so both rows have their HP bar.
      const pa = await a.probe();
      await c.debug.op(dee.id, 'teleport', { x: Math.round(pa.x) - 2, z: Math.round(pa.z) + 1 });
      await untilTrue(
        'a party of three on the phone',
        async () => {
          await stores(a, (s) => s.social.refresh());
          return (await a.page.locator('#party .mmo-member').count()) === 2;
        },
        { timeoutMs: 20_000, everyMs: 1_000 },
      );
      await sleep(1500);
      out.push(`three: ${await partySizes(c, a, shot, 'party-three')}`);
      await compactHud(a, false);
      out.push(`three, full HUD: ${await partySizes(c, a, shot, 'party-three-full')}`);
      await compactHud(a, true);
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      // The header folds it back to the pill; the ⋯ sheet keeps Invite, Leave and the Party & Guild panel.
      await a.page.locator('[data-testid=party-head]').tap();
      await a.page.locator('#party.folded').waitFor({ timeout: 3000 });
      await shot(a, 'party-three-folded-844x390');
      await a.page.locator('[data-testid=party-head]').tap();
      await a.page.locator('[data-testid=party-self]').tap();
      const sheet = a.page.locator('#party-member-sheet');
      await sheet.waitFor({ timeout: 3000 });
      const acts = await sheet.locator('[data-act]').evaluateAll((l) => l.map((e) => e.dataset.act).join(','));
      c.assert(acts === 'panel,invite,leave', `the ⋯ sheet: ${acts}`);
      await shot(a, 'party-self-sheet-844x390');
      await sheet.locator('[data-act=leave]').tap();
      await a.page.locator('#party').waitFor({ state: 'detached', timeout: 10_000 });
      return `${out.join('; ')}; folds on the header, the ⋯ sheet has ${acts}`;
    },
  );
}
