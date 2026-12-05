// Phone in-game touch checks: HUD sizes, touch settings, camera, stick, combat, map, panels, banners and death.
import { audio, clear, spawn } from '../../lib/audio.mjs';
import { hudOverlaps, settled, stores, untilTrue } from '../../lib/page.mjs';
import { sleep } from '../../lib/stack.mjs';
import { chatPreviewStep, chatSheetStep } from './chat.mjs';
import {
  assertFit,
  atSmith,
  BANNER_SIZES,
  bannerHits,
  BIG,
  BOARD,
  BOARD_QUEST,
  bodyTouch,
  CAMERA_PITCH,
  closeTalk,
  COMPACT_COVER,
  dist,
  dragView,
  FIELD,
  guide,
  guideLayout,
  hudCover,
  near,
  north,
  PANELS,
  PHONE,
  PORTRAIT,
  pushStick,
  sheetFit,
  SHORT,
  SIZES,
  SKILL2,
  SKILL2_COST,
  standAway,
  TABLET,
  talk,
  targetHp,
  TINY,
  touches,
} from './common.mjs';
import { mapLayout, mapPx, openMap } from './map.mjs';
import { titleStep } from './title.mjs';
import { bagSheetStep, uprightSheetsStep, uprightStep } from './upright.mjs';

export async function runPhone(c, phoneHero) {
  let a;
  await c.step(
    'The touch HUD in Vietnamese at 667x290, 690x300, 844x300, 844x390, 932x430, 1180x820, 874x286 and 667x375',
    async ({ shot }) => {
      const rows = [];
      a = await phoneHero();
      for (const screen of SIZES) {
        // One page, sized as each device (a touch context throughout).
        await a.page.setViewportSize({ width: screen.width, height: screen.height });
        await settled(a);
        c.assert(await bodyTouch(a), 'no body.touch');
        await shot(a, `hud-${screen.width}x${screen.height}`);
        const hits = await hudOverlaps(a);
        c.assert(hits.length === 0, `${screen.width}x${screen.height}: ${hits.join(', ')}`);
        const cover = await hudCover(a);
        if (screen === TINY) c.assert(cover <= COMPACT_COVER, `the compact HUD covers ${cover} % of 667x290`);
        rows.push(`${screen.width}x${screen.height} no overlap, HUD ${cover} %`);
      }
      return rows.join('; ');
    },
  );

  await c.step(
    'Touch settings: a compact HUD (on by default) and a hidden player frame, kept on this device only',
    async ({ shot }) => {
      const rows = [];
      const modes = [
        ['compact', true, false],
        ['compact, no frame', true, true],
        ['full', false, false],
        ['full, no frame', false, true],
      ];
      for (const [label, compact, hideFrame] of modes) {
        await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
        await a.openPanel('settings');
        await a.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
        await a.page.locator(`[data-testid=touch-compactHud-${compact ? 'on' : 'off'}]`).tap();
        await a.page.locator(`[data-testid=touch-hideFrame-${hideFrame ? 'on' : 'off'}]`).tap();
        if (label === 'compact') await shot(a, 'settings-touch-667x290');
        await a.openPanel(false);
        const covers = [];
        for (const screen of [TINY, PHONE]) {
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await settled(a);
          const hits = await hudOverlaps(a);
          c.assert(hits.length === 0, `${label} ${screen.width}x${screen.height}: ${hits.join(', ')}`);
          covers.push(`${screen.width}x${screen.height} ${await hudCover(a)} %`);
          await shot(a, `hud-${label.replace(/[ ,]+/g, '-')}-${screen.width}x${screen.height}`);
        }
        const body = await a.page.evaluate(() => globalThis.document.body.className);
        c.assert(body.includes('hud-compact') === compact, `${label}: body ${body}`);
        c.assert(body.includes('no-frame') === hideFrame, `${label}: body ${body}`);
        rows.push(`${label}: ${covers.join(', ')}`);
      }
      // Back to the defaults; the values live in this browser's storage under a touch-only key, nowhere else.
      await a.openPanel('settings');
      await a.page.locator('[data-testid=touch-compactHud-on]').tap();
      await a.page.locator('[data-testid=touch-hideFrame-off]').tap();
      await a.openPanel(false);
      const kept = await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.touch.v1'));
      c.assert(kept && JSON.parse(kept).compactHud === true, `mmo.touch.v1 = ${kept}`);
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await settled(a);
      return `${rows.join('; ')}; stored as mmo.touch.v1 = ${kept}`;
    },
  );

  await c.step(
    'Upright (a phone turned upright, no tap): the view fills the screen and the HUD floats over it with nothing overlapping at 390x844, 375x667 and 430x932, the first-steps card, the talk prompt, the sheets and the dialogue; held sideways the landscape HUD is unchanged',
    async ({ shot }) => uprightStep(c, shot),
  );

  await c.step(
    'Upright sheets (client.md §9.5 "Sheets"): every panel fits 390x844 and 375x667 with a one-row header; the skill tree has its title whole, the tabs and points on one row, the tree on top and the chosen skill under it with its buttons and bar slots on one line; held sideways its card stays beside the tree',
    async ({ shot }) => uprightSheetsStep(c, shot),
  );

  await c.step(
    'The bag on touch: a tap on an item shows Equip, the changes and both cards with no scroll, sideways and upright',
    async ({ shot }) => bagSheetStep(c, shot),
  );

  await c.step(
    'The title cards on a phone (held upright, no tap): Chọn nhân vật and Tạo nhân vật fit 390x844, 375x667, 360x740, 844x390 and 667x290 with Vào game and the create button in view, the title one line; at 1280x720 the create card is laid out as before',
    async ({ shot }) => titleStep(c, shot),
  );

  await c.step('The install guide opens again from the touch settings and from the menu', async ({ shot }) => {
    await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
    await a.openPanel('settings');
    const row = a.page.locator('[data-testid=touch-install-guide]');
    await row.scrollIntoViewIfNeeded();
    await shot(a, 'settings-install-row-844x390');
    await row.tap();
    await guide(a).waitFor({ state: 'visible', timeout: 5000 });
    await sleep(400);
    const g = await guideLayout(a);
    c.assert(g.inside && g.onTop && g.steps === 4, `from Settings: ${JSON.stringify(g)}`);
    await shot(a, 'install-guide-from-settings-844x390');
    await a.page.locator('.mmo-install header .x').tap();
    await guide(a).waitFor({ state: 'detached', timeout: 5000 });
    await a.openPanel(false);
    await a.openPanel('menu');
    const item = a.page.locator('[data-testid=menu-install]');
    await item.scrollIntoViewIfNeeded();
    await item.tap();
    await guide(a).waitFor({ state: 'visible', timeout: 5000 });
    await shot(a, 'install-guide-from-menu-844x390');
    await a.page.locator('.mmo-install header .x').tap();
    await guide(a).waitFor({ state: 'detached', timeout: 5000 });
    await a.openPanel(false);
    await sleep(400);
    return 'Settings → Thêm vào Màn hình chính → Xem hướng dẫn, and Menu → Thêm vào Màn hình chính, each open the guide';
  });

  await c.step(
    'Camera view: Mặc định, Trên cao and Tự do, with and without Khóa xoay, at 667x290 and 844x390; kept after a reload',
    async ({ shot }) => {
      const rows = [];
      // A fresh phone starts in Tự do, unlocked (camera-view.ts `PRESETS`, mmo-settings.ts `DEFAULT_TOUCH`): the
      // usual pitch and distance, and a drag turns it.
      const p0 = await a.probe();
      c.assert(
        near(p0.pitch, CAMERA_PITCH.free) && Math.abs(p0.distance - 15.5) < 0.05,
        `phone default pitch ${p0.pitch} distance ${p0.distance}`,
      );
      await shot(a, 'camera-fresh-phone-844x390');
      await dragView(a, 160);
      const p1 = await a.probe();
      const turned0 = Math.abs(north(p1.yaw - p0.yaw));
      c.assert(turned0 > 0.2, `a fresh phone's drag turned ${turned0}`);
      await dragView(a, -160);
      await a.openPanel('settings');
      const pressed = await a.page.evaluate(() =>
        [...globalThis.document.querySelectorAll('[data-testid^=touch-camera-][aria-pressed=true]')].map(
          (el) => el.dataset.testid,
        ),
      );
      c.assert(pressed.join() === 'touch-camera-view-free,touch-camera-lock-off', `fresh phone rows ${pressed.join()}`);
      await a.page.locator('[data-testid=touch-camera-view-free]').scrollIntoViewIfNeeded();
      await shot(a, 'settings-camera-fresh-phone-844x390');
      await a.openPanel(false);
      rows.push(
        `fresh phone: Tự do + Khóa xoay off, pitch ${p0.pitch.toFixed(2)}, ${p0.distance.toFixed(1)} m, ` +
          `a drag turned ${turned0.toFixed(2)} rad`,
      );
      for (const preset of ['default', 'top', 'free']) {
        for (const lock of [true, false]) {
          await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
          await a.openPanel('settings');
          await a.page.locator(`[data-testid=touch-camera-view-${preset}]`).tap();
          await a.page.locator(`[data-testid=touch-camera-lock-${lock ? 'on' : 'off'}]`).tap();
          await a.openPanel(false);
          await sleep(1500);
          const q = await a.probe();
          c.assert(near(q.pitch, CAMERA_PITCH[preset]), `${preset}: pitch ${q.pitch}`);
          if (lock) c.assert(near(north(q.yaw), 0), `${preset} locked: yaw ${q.yaw}`);
          // A one-finger drag across open ground: it turns the view only when unlocked.
          await dragView(a, 160);
          const d = await a.probe();
          const turned = Math.abs(north(d.yaw - q.yaw));
          c.assert(
            lock ? turned < 0.01 : turned > 0.2,
            `${preset} ${lock ? 'locked' : 'free'}: a drag turned ${turned}`,
          );
          // The shots show the view as the drag left it: turned (the minimap with it) unless locked.
          const tag = `${preset}-${lock ? 'locked' : 'turned'}`;
          for (const screen of [TINY, PHONE]) {
            await a.page.setViewportSize({ width: screen.width, height: screen.height });
            await settled(a);
            await shot(a, `camera-${tag}-${screen.width}x${screen.height}`);
          }
          // Back to north for the next view (a drag the other way).
          if (!lock) {
            await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
            await sleep(300);
            await dragView(a, -160);
          }
          rows.push(
            `${tag}: pitch ${q.pitch.toFixed(2)}, ${q.distance.toFixed(1)} m, drag turned ${turned.toFixed(2)} rad`,
          );
        }
      }
      // Tự do keeps its tilt and each preset its zoom: tilt and pinch, then a reload.
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await a.openPanel('settings');
      await a.page.locator('[data-testid=touch-camera-view-free]').tap();
      await a.page.locator('[data-testid=touch-camera-lock-on]').tap();
      await a.openPanel(false);
      await sleep(1200);
      await dragView(a, 0, -60);
      const cx = PHONE.width * 0.62;
      const cy = PHONE.height * 0.4;
      await touches(
        a,
        [
          [cx - 40, cy],
          [cx + 40, cy],
        ],
        (i) => [
          [cx - 40 - i * 12, cy],
          [cx + 40 + i * 12, cy],
        ],
      );
      await sleep(1600);
      const kept = await a.probe();
      c.assert(kept.pitch < CAMERA_PITCH.free - 0.1, `the tilt did not change: ${kept.pitch}`);
      c.assert(kept.distance < 15, `the pinch did not zoom in: ${kept.distance}`);
      const stored = await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.touch.v1'));
      await a.enterGame();
      await sleep(2500);
      const back = await a.probe();
      c.assert(
        Math.abs(back.pitch - kept.pitch) < 0.02 &&
          Math.abs(back.distance - kept.distance) < 0.1 &&
          near(north(back.yaw), 0),
        `after a reload: pitch ${back.pitch} (was ${kept.pitch}), ${back.distance} m (was ${kept.distance}), yaw ${back.yaw}`,
      );
      await shot(a, 'camera-free-kept-after-reload-844x390');
      // The phone wrote nothing under the desktop's key.
      const desk = await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.camera.v1'));
      c.assert(desk === null, `the phone wrote mmo.camera.v1 = ${desk}`);
      // Back to the phone's default (Tự do, unlocked) for the steps after this one. Tự do keeps the tilt and zoom
      // just left, so those are dropped from storage and the game reloaded: the later steps see a fresh phone's view.
      await a.page.setViewportSize({ width: TINY.width, height: TINY.height });
      await a.openPanel('settings');
      await a.page.locator('[data-testid=touch-camera-view-free]').tap();
      await a.page.locator('[data-testid=touch-camera-lock-off]').tap();
      await a.page.locator('[data-testid=touch-camera-view-free]').scrollIntoViewIfNeeded();
      await shot(a, 'settings-camera-667x290');
      await a.openPanel(false);
      const unlocked = JSON.parse(await a.page.evaluate(() => globalThis.localStorage.getItem('mmo.touch.v1')));
      c.assert(
        unlocked.camera.preset === 'free' && unlocked.camera.lockYaw === false,
        `back to Tự do: ${JSON.stringify(unlocked.camera)}`,
      );
      await a.page.evaluate(() => {
        const s = JSON.parse(globalThis.localStorage.getItem('mmo.touch.v1'));
        s.camera = { ...s.camera, zoom: { default: 0, top: 0, free: 0 }, tilt: 0 };
        globalThis.localStorage.setItem('mmo.touch.v1', JSON.stringify(s));
      });
      await a.enterGame();
      await sleep(2500);
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await settled(a);
      const free = await a.probe();
      c.assert(
        near(free.pitch, CAMERA_PITCH.free) && Math.abs(free.distance - 15.5) < 0.05,
        `back to Tự do: ${free.pitch} ${free.distance}`,
      );
      await dragView(a, 160);
      const freeTurned = Math.abs(north((await a.probe()).yaw - free.yaw));
      c.assert(freeTurned > 0.2, `back to Tự do: a drag turned ${freeTurned}`);
      await dragView(a, -160);
      rows.push(
        `Tự do tilted to ${kept.pitch.toFixed(2)} and pinched to ${kept.distance.toFixed(1)} m, the same after a reload ` +
          `(${back.pitch.toFixed(2)}, ${back.distance.toFixed(1)} m); stored as mmo.touch.v1 = ${stored}; no mmo.camera.v1; ` +
          `back to Tự do unlocked: pitch ${free.pitch.toFixed(2)}, ${free.distance.toFixed(1)} m, a drag turned ${freeTurned.toFixed(2)} rad`,
      );
      return rows.join('; ');
    },
  );

  await c.step('At 844x300 the menu holds Social, House, PK mode and Ladders; their bar is gone', async ({ shot }) => {
    await a.page.setViewportSize({ width: SHORT.width, height: SHORT.height });
    await settled(a);
    const bar = await a.page.evaluate(
      () =>
        [...globalThis.document.querySelectorAll('#social-button, #house-button, #pk-button, #mail-count')].filter(
          (el) => el.getBoundingClientRect().width > 0,
        ).length,
    );
    c.assert(bar === 0, `${bar} social buttons on the HUD`);
    await a.page.locator('#menu button[data-menu="menu"]').tap();
    await a.page.locator('[data-testid=touch-menu-rows]').waitFor({ state: 'visible', timeout: 5000 });
    await sleep(500);
    const fits = await a.page.evaluate(() => {
      const r = globalThis.document.querySelector('.overlay.menu').getBoundingClientRect();
      return r.top >= 0 && r.bottom <= globalThis.innerHeight;
    });
    c.assert(fits, 'the menu sheet runs off the screen');
    await shot(a, 'menu-844x300');
    await a.page.locator('#touch-social-button').tap();
    await a.page.locator('#online-button').waitFor({ state: 'visible', timeout: 5000 });
    await sleep(400);
    await shot(a, 'social-from-menu');
    // Closed with its ✕, as a finger does (a key would turn touch mode off).
    await a.page.locator('.mmo-panel header .btn').first().tap();
    await a.page.locator('.mmo-panel').waitFor({ state: 'detached', timeout: 5000 });
    await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
    await settled(a);
    return 'no social bar on the HUD; menu rows shown; Social opened from the menu';
  });

  await c.step('The stick walks the hero', async ({ shot }) => {
    const before = await a.probe();
    await pushStick(a, 60, 1600);
    await sleep(300);
    const after = await a.probe();
    const d = dist(before, after);
    await shot(a, 'stick');
    c.assert(d > 2, `the hero moved ${d.toFixed(1)}`);
    return `walked ${d.toFixed(1)} units`;
  });

  await c.step('Tap Bram from afar: the hero walks up and the talk opens', async ({ shot }) => {
    const spot = (await a.probe()).npcs.find((n) => n.key === 'bram') ?? { x: -4, z: -6 };
    const n = await standAway(c, a, spot, 10, async () => (await a.probe()).npcs.find((x) => x.key === 'bram'));
    const from = dist(await a.probe(), n);
    await a.page.touchscreen.tap(n.sx, n.sy);
    await untilTrue('the talk', async () => (await talk(a).count()) > 0, { timeoutMs: 15_000, everyMs: 250 });
    await sleep(600);
    await shot(a, 'bram-talk');
    await a.page
      .locator('[data-testid=panel-dialogue] .btn.small')
      .first()
      .tap()
      .catch(() => {});
    await untilTrue('the talk closed', async () => (await talk(a).count()) === 0, { timeoutMs: 5000 }).catch(async () =>
      a.page.keyboard.press('Escape'),
    );
    return `tapped from ${from.toFixed(1)}, talk opened, closed with the big button`;
  });

  await c.step('Tap the notice board from afar: the hero walks up and reads it (m1_05 take)', async ({ shot }) => {
    await c.debug.op(a.id, 'setLevel', { level: 3 });
    await c.debug.op(a.id, 'setQuest', { quest: 'm1_04_first_line_warden', state: 'done' });
    await c.debug.op(a.id, 'setQuest', { quest: BOARD_QUEST, state: 'active' });
    await a.waitFor(`s.quests.active.some((q) => q.key === '${BOARD_QUEST}' && q.stage === 0)`, 15_000);
    // The walk up steers straight at the board (no path finding): a stall or the fountain in the way stops it, so
    // a blocked walk tries the next spot round the board. A short screen may not draw the board from every spot 9
    // units off, so closer rings follow.
    const read = `s.quests.active.some((q) => q.key === '${BOARD_QUEST}' && q.stage >= 1)`;
    const at = () => a.dbg((d, b) => d.screenAt(b.x, b.z, 0), BOARD);
    let from = 0;
    let tries = 0;
    let done = false;
    for (const r of [9, 7, 6]) {
      let s = { i: -1 };
      while (!done && tries < 6) {
        s = await standAway(c, a, BOARD, r, at, s.i + 1).catch(() => null);
        if (!s) break;
        from = dist(await a.probe(), BOARD);
        if (tries === 0) await shot(a, 'board-before');
        tries++;
        await a.page.touchscreen.tap(s.sx, s.sy);
        done = await a
          .waitFor(read, 12_000)
          .then(() => true)
          .catch(() => false);
        if (!done) await closeTalk(a);
      }
      if (done) break;
    }
    c.assert(done, `the walk up never reached the board (${tries} spots tried)`);
    const near = dist(await a.probe(), BOARD);
    await sleep(600);
    await shot(a, 'board-read');
    // The walk up may end in the talk of whoever stands by the board.
    await closeTalk(a);
    return `tapped from ${from.toFixed(1)} (spot ${tries}), stage 'do' at ${near.toFixed(1)} from the board`;
  });

  await c.step('Attack with no target picks the nearest monster and fights it', async ({ shot }) => {
    // Out of a patrolling guard's reach, so no talk prompt (and no Talk/Use button) is up beside the fight.
    await c.debug.op(a.id, 'teleport', { x: FIELD.x + 30, z: FIELD.z });
    await sleep(1500);
    await c.debug.op(a.id, 'god', { on: true });
    await spawn(c, a, { monster: 'sproutling', level: 20 });
    await closeTalk(a);
    c.assert((await a.probe()).target < 0, 'a target before Attack');
    await a.page.locator('[data-testid=touch-attack]').tap();
    const t = await untilTrue('a target', async () => {
      const at = await a.probe();
      return at.target >= 0 ? at : null;
    });
    const picked = t.mobs.find((m) => m.slot === t.target);
    c.assert(picked?.kind === 'monster', `picked ${picked?.kind} ${picked?.name}`);
    const hp0 = (await targetHp(a)) ?? 1;
    const hp1 = await untilTrue(
      'the monster hurt',
      async () => {
        const hp = await targetHp(a);
        return hp !== null && hp < hp0 ? hp : null;
      },
      { timeoutMs: 15_000, everyMs: 100 },
    );
    await shot(a, 'attack');
    return `picked ${picked.key} (slot ${picked.slot}, ${dist(picked, t).toFixed(1)} away), hp ${hp0} → ${hp1.toFixed(3)}`;
  });

  await c.step('A tap on a skill slot casts it at the target', async ({ shot }) => {
    const slots = (await a.snap()).hud.slots;
    // Skill 2: the Attack button already swings skill 1.
    const i = 1;
    c.assert(!slots[i].locked, `skill ${i + 1} locked`);
    // The warden starts with no fury and fills it by striking: the tap comes once the bar holds the cost, as a
    // player sees it. The server drops a cast it cannot pay for.
    const ready = await a.waitFor(`s.hud.mana >= ${SKILL2_COST} && s.hud.target !== null`, 15_000);
    // What the auto-attack casts on its own, so the tapped skill is told apart from it.
    await clear(a);
    await sleep(1000);
    const swung = Object.keys((await audio(a)).counts).filter((n) => n.startsWith('skill:'));
    c.assert(!swung.includes(`skill:${SKILL2}`), `skill:${SKILL2} cast before the tap`);
    await clear(a);
    await a.page.locator(`#hotbar .slot.s${i}`).tap();
    // The cast is read from the hero's cast events the client got (every one starts its sound, `counts`), not
    // from the voices: the synth drops a voice while its clock lags (a busy machine's headless Chrome), and
    // the strike and the cleave share the `skill` sound.
    const cast = await untilTrue(
      `skill ${i + 1} cast`,
      async () => {
        const got = await audio(a);
        return got.counts[`skill:${SKILL2}`] > 0 ? got : null;
      },
      { timeoutMs: 8000, everyMs: 150 },
    ).catch(async (e) => {
      const [s, got] = [await a.snap(), await audio(a)];
      const list = (o) =>
        Object.keys(o)
          .filter((n) => n.startsWith('skill'))
          .join(', ') || 'none';
      throw new Error(
        `${e.message}; fury ${s.hud.mana}/${s.hud.maxMana} (was ${ready.hud.mana}), target ` +
          `${JSON.stringify(s.hud.target)}, audio ${got.status}, cast events: ${list(got.counts)}, heard: ${list(got.heard)}`,
        { cause: e },
      );
    });
    await shot(a, 'skill');
    const voiced = cast.heard[`skill:${SKILL2}`] > 0 ? 'heard' : 'not voiced';
    return (
      `${slots[i].title} (slot ${i + 1}) cast: skill:${SKILL2}, ${voiced}, fury ${ready.hud.mana} before the tap ` +
      `(cost ${SKILL2_COST}) (the auto-attack: ${swung.join(', ') || 'none'})`
    );
  });

  await c.step(
    'Touch skill layout: 5, 4 and 3 buttons without slot 0 (sideways and upright, no overlap), skill on big button casts, reload keeps it',
    async ({ shot }) => {
      const p30 = await c.newPlayer({
        name: 'Linh',
        locale: 'vi',
        preset: 'lvl30-geared',
        screen: PHONE,
        query: '&touch=1',
      });
      const minButtonSize = (p) =>
        p.page.evaluate(() => {
          const els = [...globalThis.document.querySelectorAll('#hotbar .slot')].filter((el) => {
            const s = globalThis.getComputedStyle(el);
            return s.display !== 'none' && s.visibility !== 'hidden';
          });
          return els.reduce((m, el) => {
            const r = el.getBoundingClientRect();
            return Math.min(m, r.width, r.height);
          }, Infinity);
        });
      const checkSizes = async (p, label) => {
        for (const v of [PHONE, TINY, PORTRAIT]) {
          await p.page.setViewportSize({ width: v.width, height: v.height });
          await settled(p);
          const hits = await hudOverlaps(p);
          c.assert(hits.length === 0, `${label} ${v.width}x${v.height}: ${hits.join('; ')}`);
          const minSz = await minButtonSize(p);
          c.assert(minSz >= 43.5, `${label} ${v.width}x${v.height}: smallest slot ${minSz.toFixed(1)} px`);
        }
      };
      // Slot 0 is never drawn on touch.
      c.assert(
        await p30.page.evaluate(() => {
          const el = globalThis.document.querySelector('#hotbar .slot.s0');
          return !el || globalThis.getComputedStyle(el).display === 'none';
        }),
        'slot 0 should never be shown on touch',
      );
      // Default 5 buttons (s1..s5) with real level-30 skills: shots sideways (844x390) and upright (390x844).
      await checkSizes(p30, '5-buttons');
      await p30.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await settled(p30);
      await shot(p30, 'touch-layout-5-sideways-844x390');
      await p30.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
      await settled(p30);
      await shot(p30, 'touch-layout-5-upright-390x844');

      // 4 buttons (s1..s4).
      await p30.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await p30.openPanel('settings');
      await p30.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
      await p30.page.locator('[data-testid=touch-skillButtons-4]').tap();
      await p30.openPanel(false);
      await checkSizes(p30, '4-buttons');

      // 3 buttons (s1..s3), sideways and upright.
      await p30.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await p30.openPanel('settings');
      await p30.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
      await p30.page.locator('[data-testid=touch-skillButtons-3]').tap();
      await p30.openPanel(false);
      await checkSizes(p30, '3-buttons');
      await p30.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await settled(p30);
      await shot(p30, 'touch-layout-3-sideways-844x390');
      await p30.page.setViewportSize({ width: PORTRAIT.width, height: PORTRAIT.height });
      await settled(p30);
      await shot(p30, 'touch-layout-3-upright-390x844');

      // 5 buttons with slot 1 on the big button (sideways shot).
      await p30.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      await p30.openPanel('settings');
      await p30.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
      await p30.page.locator('[data-testid=touch-skillButtons-5]').tap();
      await p30.page.locator('[data-testid=touch-bigButton-1]').tap();
      await p30.openPanel(false);
      await settled(p30);
      await shot(p30, 'touch-layout-big-skill-844x390');
      await p30.close();

      // Cast from the big button and verify reload persistence on `a`.
      await a.openPanel('settings');
      await a.page.locator('[data-testid=touch-settings]').waitFor({ timeout: 5000 });
      await a.page.locator('[data-testid=touch-skillButtons-3]').tap();
      await a.page.locator('[data-testid=touch-bigButton-1]').tap();
      await a.page.locator('[data-testid=touch-cluster-preview]').waitFor({ timeout: 5000 });
      await a.openPanel(false);
      await settled(a);

      c.assert((await a.page.locator('[data-testid=touch-big-skill]').count()) === 1, 'big skill button not shown');
      c.assert((await a.page.locator('[data-testid=touch-attack].slot.s1').count()) === 1, 'Attack did not move to s1');

      // A fight of this step's own: fury drains in half a minute, so an earlier step's fight has left none.
      await spawn(c, a, { monster: 'sproutling', level: 20 });
      await closeTalk(a);
      await a.page.locator('[data-testid=touch-attack]').tap();
      await a.waitFor(`s.hud.mana >= ${SKILL2_COST} && s.hud.target !== null`, 15_000);
      await clear(a);
      await a.page.locator('[data-testid=touch-big-skill]').tap();
      await untilTrue(
        'big button skill cast',
        async () => {
          const got = await audio(a);
          return got.counts[`skill:${SKILL2}`] > 0 ? got : null;
        },
        { timeoutMs: 8000, everyMs: 150 },
      );

      await a.enterGame();
      await sleep(1500);
      c.assert(
        (await a.page.locator('[data-testid=touch-big-skill]').count()) === 1,
        'big skill button lost after reload',
      );
      c.assert((await a.page.locator('body.skill-count-3').count()) === 1, 'skill-count-3 lost after reload');

      await a.openPanel('settings');
      await a.page.locator('[data-testid=touch-reset-defaults]').tap();
      await a.openPanel(false);
      await settled(a);
      c.assert(
        (await a.page.locator('body.skill-count-5').count()) === 1 &&
          (await a.page.locator('[data-testid=touch-attack].slot.act').count()) === 1,
        'reset to default failed',
      );
      return '5, 4 & 3 buttons (no slot 0) clear at 844x390, 667x290, 390x844; big-button skill cast; persisted after reload';
    },
  );

  await c.step('Quick taps on Attack and a skill, and a pinch on the HUD, never zoom the page', async ({ shot }) => {
    // iOS Safari ignores maximum-scale, so the page cancels WebKit's pinch events and the double tap's dblclick
    // (app/no-page-zoom.ts): checked with the events themselves, then with real touches in this browser.
    const cancelled = await a.page.evaluate(() =>
      ['gesturestart', 'gesturechange', 'dblclick'].filter((t) => {
        const e = new globalThis.Event(t, { bubbles: true, cancelable: true });
        globalThis.document.querySelector('#hotbar .slot').dispatchEvent(e);
        return e.defaultPrevented;
      }),
    );
    c.assert(cancelled.length === 3, `only ${cancelled.join(', ')} cancelled`);
    const cdp = await a.page.context().newCDPSession(a.page);
    const touch = (type, points) =>
      cdp.send('Input.dispatchTouchEvent', {
        type,
        touchPoints: points.map(([x, y], id) => ({ x, y, id })),
      });
    const centre = async (sel) => {
      const b = await a.page.locator(sel).boundingBox();
      return [Math.round(b.x + b.width / 2), Math.round(b.y + b.height / 2)];
    };
    for (const sel of ['[data-testid=touch-attack]', '#hotbar .slot.s1']) {
      const at = await centre(sel);
      for (let i = 0; i < 6; i++) {
        await touch('touchStart', [at]);
        await touch('touchEnd', []);
        await sleep(70);
      }
    }
    const [mx, my] = await centre('#menu');
    await touch('touchStart', [
      [mx - 20, my],
      [mx + 20, my],
    ]);
    for (let i = 1; i <= 8; i++) {
      await touch('touchMove', [
        [mx - 20 - i * 12, my],
        [mx + 20 + i * 12, my],
      ]);
      await sleep(30);
    }
    await touch('touchEnd', []);
    await cdp.detach();
    await sleep(600);
    const scale = await a.page.evaluate(() => globalThis.visualViewport.scale);
    await shot(a, 'no-zoom');
    c.assert(scale === 1, `the page zoomed to ${scale}`);
    return `6 quick taps on Attack and on skill 2, a pinch on the menu row: scale ${scale}; ${cancelled.join(', ')} cancelled`;
  });

  await c.step('The bag opens as a full-screen sheet; the chat folds', async ({ shot }) => {
    await c.debug.op(a.id, 'god', { on: false });
    await c.debug.op(a.id, 'teleportArea', { area: 'bram_board' });
    await sleep(1500);
    await a.page.locator('#menu button[data-menu="inventory"]').tap();
    await sleep(800);
    await shot(a, 'bag');
    const sheet = await a.page.evaluate(() => {
      const el = globalThis.document.querySelector('.panel, .mmo-panel');
      const r = el?.getBoundingClientRect();
      return r ? { w: Math.round(r.width), h: Math.round(r.height) } : null;
    });
    await a.page.locator('.panel .btn.small, .mmo-panel .btn.small').first().tap();
    await sleep(500);
    await a.page.locator('[data-testid=chat-toggle]').tap();
    await sleep(500);
    await shot(a, 'chat-open');
    await a.page.locator('[data-testid=chat-toggle]').tap();
    return `bag sheet ${sheet?.w}x${sheet?.h} of 844x390`;
  });

  await c.step(
    'The chat sheet at 844x390 and 667x290: lines left-aligned, the log filling the sheet, the tabs on one row',
    ({ shot }) => chatSheetStep(c, a, shot),
  );

  await c.step(
    'The chat preview: the last 3 lines stay on a plate with the sheet closed, fold to one, open the sheet on Tất cả',
    ({ shot }) => chatPreviewStep(c, a, shot),
  );

  await c.step('A tap on the tracker opens the quest sheet; Đi tới walks and closes it', async ({ shot }) => {
    const rows = [];
    for (const screen of [TINY, PHONE]) {
      const at = `${screen.width}x${screen.height}`;
      await a.page.setViewportSize({ width: screen.width, height: screen.height });
      await settled(a);
      const line = await a.page.locator('#tracker').evaluate((el) => ({
        clipped: el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1,
        text: el.textContent.trim(),
      }));
      c.assert(!line.clipped, `${at}: the tracker clips "${line.text}"`);
      await shot(a, `tracker-${at}`);
      await a.page.locator('[data-act=quest-sheet]').tap();
      await a.page.locator('[data-testid=quest-sheet]').waitFor({ timeout: 5000 });
      await sleep(500);
      const fit = await sheetFit(a);
      assertFit(c, fit, `quest sheet ${at}`);
      const go = await a.page.locator('[data-testid=quest-sheet] [data-act=sheet-walk]').count();
      c.assert(go > 0, `${at}: no Đi tới in the quest sheet`);
      await shot(a, `quest-sheet-${at}`);
      rows.push(`${at}: sheet ${fit.rect.join(',')}, ${go} × Đi tới`);
      if (screen === TINY) {
        await a.page.locator('[data-testid=quest-sheet] [data-act=close]').tap();
        await a.page.locator('[data-testid=quest-sheet]').waitFor({ state: 'detached', timeout: 5000 });
      }
    }
    await a.page.locator('[data-testid=quest-sheet] [data-act=sheet-walk]').first().tap();
    await a.page.locator('[data-testid=quest-sheet]').waitFor({ state: 'detached', timeout: 5000 });
    const walk = await untilTrue('the walk', async () => (await a.probe()).walk.mode, { timeoutMs: 5000 });
    await shot(a, 'quest-sheet-walk');
    await a.page.locator('[data-act=walk-cancel]').tap();
    return `${rows.join('; ')}; the tracker never clipped; Đi tới → walk ${walk}, sheet closed`;
  });

  await c.step(
    'Every panel and dialog is a full-screen sheet at 667x290: inside the screen, scrolling, no HUD over it',
    async ({ shot }) => {
      const rows = [];
      const check = async (name, open, shotSizes = [TINY, PHONE]) => {
        for (const screen of shotSizes) {
          await a.page.setViewportSize({ width: screen.width, height: screen.height });
          await settled(a);
          await open();
          await settled(a);
          const fit = await sheetFit(a);
          assertFit(c, fit, `${name} ${screen.width}x${screen.height}`);
          await shot(a, `sheet-${name}-${screen.width}x${screen.height}`);
          if (screen === TINY) rows.push(`${name} ${fit.rect.join(',')}${fit.close ? ` ✕${fit.close[1]}` : ''}`);
        }
      };
      const panel = (name, tab) => async () => {
        await a.openPanel(false);
        await sleep(150);
        await a.openPanel(name);
        if (tab) {
          if (tab === 'craft') await atSmith(a);
          await sleep(400);
          await a.page.locator(`[data-tab=${tab}]`).first().tap();
        }
      };
      for (const name of PANELS) {
        const more = ['character', 'journal', 'settings', 'bag'].includes(name) ? [BIG, TABLET] : [];
        await check(name, panel(name), [TINY, PHONE, ...more]);
      }
      await check('craft', panel('shop', 'craft'));
      await check('mail', panel('market', 'mail'));
      await a.openPanel(false);
      // Bram's talk and the warden's board inside it.
      await c.debug.op(a.id, 'teleportArea', { area: 'bram_board' });
      await sleep(1500);
      await check('dialogue', async () => {
        if ((await talk(a).count()) === 0) await a.talk('bram');
        await talk(a).waitFor({ timeout: 10_000 });
      });
      await check('board', async () => {
        if ((await a.page.locator('[data-testid=bounty-board]').count()) === 0) {
          await a.page.locator('[data-testid=panel-dialogue] [data-act=board]').tap();
        }
        await a.page.locator('[data-testid=bounty-board]').waitFor({ timeout: 10_000 });
      });
      await a.page.keyboard.press('Escape').catch(() => {});
      await a.openPanel(false);
      // The yes/no cards stay cards on their full-screen scrim, inside the safe area.
      await check('confirm', () =>
        stores(a, (s) => {
          s.social.confirm.value = { kind: 'duel', pick: { name: 'Bryn' } };
          return true;
        }),
      );
      await stores(a, (s) => {
        s.social.confirm.value = null;
        return true;
      });
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      return rows.join('; ');
    },
  );

  await c.step(
    'The map is a full-screen sheet at every size: nothing cut off or covered, small zoom buttons, labels apart',
    async ({ shot }) => {
      const rows = [];
      for (const screen of [SHORT, PHONE, BIG, TABLET]) {
        await a.page.setViewportSize({ width: screen.width, height: screen.height });
        await settled(a);
        await openMap(a);
        await shot(a, `map-${screen.width}x${screen.height}`);
        const m = await mapLayout(a);
        const at = `${screen.width}x${screen.height}`;
        c.assert(m.panelIn, `${at}: the map panel leaves the screen ${JSON.stringify(m.panel)}`);
        c.assert(!m.hitHint && !m.hitSide, `${at}: the map covers ${m.hitHint ? 'the hint' : 'the list'}`);
        c.assert(m.tools < 0.15, `${at}: the zoom buttons cover ${(m.tools * 100).toFixed(1)} % of the map`);
        c.assert(m.labelHits === 0, `${at}: ${m.labelHits} map labels overlap`);
        c.assert(m.sideScrolls, `${at}: the side list runs out of the panel instead of scrolling`);
        rows.push(
          `${at}: panel ${m.panel.join(',')}, map ${m.map[0]}x${m.map[1]}, buttons ${(m.tools * 100).toFixed(1)} %, ` +
            `${m.labels} labels`,
        );
        await a.page.locator('.map-panel header .btn:not(.map-share)').tap();
        await a.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
      }
      // At 844x300: a pinch on the map zooms it (never the page), a drag pans it, a tap on the ground drops the pin.
      await a.page.setViewportSize({ width: SHORT.width, height: SHORT.height });
      await settled(a);
      await openMap(a);
      const hero = await a.probe();
      const far = { x: hero.x + 40, z: hero.z };
      const span = async () => {
        const p = await mapPx(a, hero.x, hero.z);
        const q = await mapPx(a, far.x, far.z);
        return Math.hypot(q.x - p.x, q.y - p.y);
      };
      const box = await a.page.locator('[data-testid=map-canvas]').boundingBox();
      const cx = Math.round(box.x + box.width / 2);
      const cy = Math.round(box.y + box.height / 2);
      const s0 = await span();
      await touches(
        a,
        [
          [cx - 20, cy],
          [cx + 20, cy],
        ],
        (i) => [
          [cx - 20 - i * 10, cy],
          [cx + 20 + i * 10, cy],
        ],
      );
      const s1 = await span();
      const scale = await a.page.evaluate(() => globalThis.visualViewport.scale);
      c.assert(s1 > s0 * 1.3, `the pinch zoomed the map ${s0.toFixed(1)} → ${s1.toFixed(1)} px`);
      c.assert(scale === 1, `the pinch zoomed the page to ${scale}`);
      const h0 = await mapPx(a, hero.x, hero.z);
      await touches(a, [[cx, cy]], (i) => [[cx - i * 8, cy]]);
      const h1 = await mapPx(a, hero.x, hero.z);
      c.assert(h0.x - h1.x > 20, `the drag moved the map ${(h0.x - h1.x).toFixed(1)} px`);
      await shot(a, 'map-pinched');
      let pin = null;
      for (let i = 0; i < 12 && !pin; i++) {
        const ang = (i / 12) * Math.PI * 2;
        const p = await mapPx(a, hero.x + Math.cos(ang) * 12, hero.z + Math.sin(ang) * 12);
        if (p.x < 8 || p.y < 8 || p.x > box.width - 8 || p.y > box.height - 8) continue;
        await a.page.touchscreen.tap(box.x + p.x, box.y + p.y);
        pin = await a.page
          .locator('[data-testid=pin-choice]')
          .waitFor({ timeout: 2000 })
          .then(() => true)
          .catch(() => null);
      }
      c.assert(pin, 'no tap on the ground dropped the pin');
      const choice = await a.page.locator('[data-testid=pin-choice]').boundingBox();
      const inside =
        choice.x >= box.x &&
        choice.y >= box.y &&
        choice.x + choice.width <= box.x + box.width + 1 &&
        choice.y + choice.height <= box.y + box.height + 1;
      c.assert(inside, `the pin's choice leaves the map ${JSON.stringify(choice)}`);
      await shot(a, 'map-pin');
      await a.page.locator('[data-act=pin-remove]').tap();
      // "Walk there" on a quest row closes the map and walks.
      const go = a.page.locator('[data-act=map-walk]').first();
      c.assert((await go.count()) > 0, 'no quest row with Walk there');
      await go.tap();
      await a.page.locator('.map-panel').waitFor({ state: 'detached', timeout: 5000 });
      const walk = await untilTrue('the walk', async () => (await a.probe()).walk.mode, { timeoutMs: 5000 });
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      rows.push(
        `844x300: pinch ${s0.toFixed(0)} → ${s1.toFixed(0)} px (page scale ${scale}), drag ${(h0.x - h1.x).toFixed(0)} px, ` +
          `pin choice inside the map, Walk there → ${walk}`,
      );
      return rows.join('; ');
    },
  );

  await c.step(
    'Banners (the auto-walk, an invite, the guide) sit in the top-centre slot, clear of the controls and the tracker',
    async ({ shot }) => {
      const rows = [];
      // A walk to the first tracked quest, started again from the field or the town (whichever it is not near)
      // when the last one has arrived.
      let far = 0;
      const walking = async () => {
        if ((await a.page.locator('[data-testid=auto-walk]').count()) > 0) return;
        far += 1;
        if (far % 2) await c.debug.op(a.id, 'teleport', FIELD);
        else await c.debug.op(a.id, 'teleportArea', { area: 'bram_board' });
        await sleep(1500);
        await a.page.locator('[data-act=quest-sheet]').tap();
        await a.page.locator('[data-testid=quest-sheet] [data-act=sheet-walk]').first().tap();
        await a.page.locator('[data-testid=auto-walk]').waitFor({ timeout: 5000 });
      };
      for (const screen of BANNER_SIZES) {
        const at = `${screen.width}x${screen.height}`;
        await a.page.setViewportSize({ width: screen.width, height: screen.height });
        await settled(a);
        // A party invite from nobody, put back until it shows (the social overview's 30 s poll drops it), and the
        // walk going: measured once both are on the screen.
        const b = await untilTrue(
          'the walk and the invite banners',
          async () => {
            await walking();
            await stores(a, (s) => {
              const o = s.social.overview.value ?? {};
              const invites = [{ kind: 'party', fromName: 'Bryn', id: 'e2e', partyId: 'e2e' }];
              if (!o.invites?.length) s.social.overview.value = { ...o, invites };
              return true;
            });
            await sleep(700);
            const r = await bannerHits(a);
            const on = (n) => r.banners.some((x) => x.startsWith(n));
            return on('mmo-invite') && on('mmo-walk') ? r : null;
          },
          { timeoutMs: 30_000, everyMs: 100 },
        );
        for (const want of ['mmo-walk', 'mmo-invite'])
          c.assert(
            b.banners.some((n) => n.startsWith(want)),
            `${at}: no ${want} (${b.banners.join(', ')})`,
          );
        c.assert(b.hits.length === 0, `${at}: ${b.hits.join(', ')}`);
        c.assert(b.tall.length === 0, `${at}: banners on more than one line: ${b.tall.join(', ')}`);
        c.assert(b.cut.length === 0, `${at}: banners cut by the column: ${b.cut.join(', ')}`);
        await shot(a, `banners-${at}`);
        rows.push(`${at}: ${b.banners.join(' ')}`);
      }
      await stores(a, (s) => {
        const o = s.social.overview.value ?? {};
        s.social.overview.value = { ...o, invites: [] };
        return true;
      });
      await a.page.locator('[data-act=walk-cancel]').tap();
      await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
      return rows.join('; ');
    },
  );

  await c.step('Death: the respawn card fits a 667x290 screen and brings the hero back', async ({ shot }) => {
    await c.debug.ops(a.id, [
      { op: 'teleport', x: FIELD.x + 40, z: FIELD.z },
      { op: 'god', on: false },
      { op: 'heal' },
    ]);
    await sleep(1000);
    // Sproutlings wait to be hit; bristlehogs come for the hero.
    await c.debug.op(a.id, 'spawn', { monster: 'bristlehog', level: 30, count: 3 });
    await a.page.locator('.mmo-death').waitFor({ timeout: 60_000 });
    const rows = [];
    for (const screen of [TINY, PHONE]) {
      await a.page.setViewportSize({ width: screen.width, height: screen.height });
      await settled(a);
      const fit = await sheetFit(a);
      assertFit(c, fit, `respawn ${screen.width}x${screen.height}`);
      await shot(a, `respawn-${screen.width}x${screen.height}`);
      rows.push(`${screen.width}x${screen.height} card ${fit.rect.join(',')}`);
    }
    await a.page.locator('.mmo-death-card .btn').tap();
    await a.page.locator('.mmo-death').waitFor({ state: 'detached', timeout: 10_000 });
    await a.page.setViewportSize({ width: PHONE.width, height: PHONE.height });
    return `${rows.join('; ')}; respawned`;
  });
}
