// The site's intro video (apps/web/public/site/intro-vi.*): a Vietnamese tour of the game recorded from the real UI.
// A visitor signs in with an e-mail code and makes a hero, then plays: a quest, a walk, the map, a fight, the camera
// controls with the real mouse, a party and chat with a second account, the market and a dungeon boss. Each part is
// a clip of screencast frames and the game's own sound (lib/recorder.mjs); lib/intro-cut.mjs cuts them to the
// script (lib/intro-script.mjs) with the Vietnamese captions burned in, no voice, and the encodes. The kit only sets
// the stage (presets, spawns, travel, god mode, the clock); every move on screen is a real click, key or mouse drag.
//
//   pnpm e2e intro-video --reuse-build      record and cut (about 6 minutes); the raw material is kept in
//                                           .local/intro-video-source (gitignored); `--no-keep-source` skips it
//   node scripts/e2e/lib/intro-cut.mjs      cut again from the last recording
//   node scripts/e2e/lib/intro-cut.mjs --from .local/intro-video-source    cut again from the kept source
import { cut, CLIPS_DIR } from '../lib/intro-cut.mjs';
import { ON_SCREEN as T } from '../lib/intro-script.mjs';
import { stores, untilTrue } from '../lib/page.mjs';
import {
  audioTapScript,
  bigTitleHtml,
  cardHtml,
  clearOverlay,
  cursorHtml,
  fadeOverlay,
  hintHtml,
  labelHtml,
  moveCursor,
  overlay,
  Recorder,
  rightDrag,
  wheel,
} from '../lib/recorder.mjs';
import { sleep } from '../lib/stack.mjs';

const SCREEN = { width: 1280, height: 720 };
const CENTER = { x: 640, y: 400 };

/** Runs `fn(economy, arg)` in the page against the Economy store. */
const eco = (p, fn, arg) =>
  p.dbg((d, a) => new Function('e', 'arg', `return (${a.src})(e, arg)`)(d.stores().economy, a.arg), {
    src: fn.toString(),
    arg,
  });

/** Hides the HUD (cards over the world) or brings it back. */
const hud = (p, on) =>
  p.page.evaluate((on) => {
    const doc = globalThis.document;
    if (on) doc.getElementById('intro-hide-hud')?.remove();
    else if (!doc.getElementById('intro-hide-hud')) {
      const s = doc.createElement('style');
      s.id = 'intro-hide-hud';
      s.textContent = '#app,#plates,#floaters,#toast-top{visibility:hidden!important}';
      doc.head.append(s);
    }
  }, on);

/** The camera's goal (`__debug.camera`): it eases there. */
const camera = (p, pitch, distance, yaw) => p.dbg((d, a) => d.camera(a[0], a[1], a[2]), [pitch, distance, yaw]);

/** Turns the camera slowly around the hero (in the page, every frame) until `stopOrbit`. */
const orbit = (p, pitch, distance, yaw0, perSec) =>
  p.page.evaluate(
    ({ pitch, distance, yaw0, perSec }) => {
      const t0 = performance.now();
      globalThis.__introOrbit = true;
      const step = () => {
        if (!globalThis.__introOrbit) return;
        globalThis.__debug.camera(pitch, distance, yaw0 + ((performance.now() - t0) / 1000) * perSec);
        globalThis.requestAnimationFrame(step);
      };
      step();
    },
    { pitch, distance, yaw0, perSec },
  );
const stopOrbit = (p) => p.page.evaluate(() => (globalThis.__introOrbit = false));

/** Glides the drawn cursor and the real mouse to (x, y). */
async function glide(p, from, to, ms = 600) {
  const steps = Math.max(6, Math.round(ms / 30));
  for (let i = 1; i <= steps; i++) {
    const k = 0.5 - 0.5 * Math.cos((Math.PI * i) / steps);
    const x = from.x + (to.x - from.x) * k;
    const y = from.y + (to.y - from.y) * k;
    await p.page.mouse.move(x, y);
    await moveCursor(p, x, y);
    await sleep(ms / steps);
  }
  return to;
}

/** Presses key `k` (the hotbar 1 to 4, M, E): what a player presses. */
const press = async (p, k, holdMs = 60) => {
  await p.page.keyboard.down(k);
  await sleep(holdMs);
  await p.page.keyboard.up(k);
};

/** A zone change loads a new page: wait for it, god mode again, and a click so the sound starts. */
async function toZone(c, p, op, args, until) {
  await c.debug.op(p.id, op, args);
  await p.waitFor(`${until} && s.probe && s.probe.tick > 0`, 60_000);
  await c.debug.op(p.id, 'god', { on: true });
  await sleep(2500);
  await p.page.mouse.click(CENTER.x, CENTER.y + 40);
  await sleep(800);
}

/** Monsters that are new since `known`, polled until `n` show up. */
async function newMobs(p, known, n = 1) {
  return untilTrue(
    'the spawned monsters in view',
    async () => {
      const mobs = (await p.probe()).mobs.filter((m) => m.kind === 'monster' && !known.has(`${m.slot}:${m.gen}`));
      return mobs.length >= n ? mobs : null;
    },
    { timeoutMs: 15_000, everyMs: 250 },
  );
}

const mobKeys = async (p) => new Set((await p.probe()).mobs.map((m) => `${m.slot}:${m.gen}`));

/** Skill keys 1 to 4 for `ms`, the kit clearing the cooldowns so the fight keeps going. */
async function fight(c, p, ms) {
  const t0 = Date.now();
  let k = 0;
  while (Date.now() - t0 < ms) {
    if (k % 4 === 0) await c.debug.op(p.id, 'clearCooldowns', {});
    const s = await p.probe();
    if (!s.target) await p.target('nearest');
    await press(p, String((k % 4) + 1));
    k++;
    await sleep(650);
  }
  return k;
}

/**
 * Skill tree (K): learns skills with the hero's points and puts them on the empty keys 3 and 4, by clicks, as a
 * player does. Returns how many keys it filled.
 */
async function fillBar(p) {
  const { page } = p;
  await press(p, 'k');
  await sleep(900);
  const filled = new Set();
  for (let i = 0; i < 40 && filled.size < 2; i++) {
    const can = page.locator('.skilltree .node.can');
    const n = await can.count();
    if (n === 0) break;
    await can.nth(i % n).click();
    await sleep(300);
    const learn = page.locator('[data-testid=node-detail] [data-act=learn]');
    if ((await learn.count()) && (await learn.isEnabled())) {
      await learn.click();
      await sleep(500);
    }
    const bars = page.locator('[data-testid=node-detail] [data-act=bar]');
    if ((await bars.count()) < 4 || (await page.locator('[data-testid=node-detail] .slotpick.on').count())) continue;
    for (const slot of [2, 3]) {
      if (filled.has(slot)) continue;
      await bars.nth(slot).click();
      filled.add(slot);
      await sleep(400);
      break;
    }
  }
  await press(p, 'k');
  await sleep(500);
  return filled.size;
}

export default {
  title: 'The intro video: a Vietnamese tour of the game, recorded from the real UI and cut with captions.',
  async run(c) {
    const rec = new Recorder(CLIPS_DIR);
    const email = `e2e-${c.suffix}-intro@example.test`;
    let a;
    let b;

    await c.step('A visitor (Vietnamese, 1280x720) signs in with an e-mail code and makes an Emberwright', async () => {
      a = await c.newVisitor({ name: 'intro', locale: 'vi', screen: SCREEN, init: [audioTapScript] });
      const { page } = a;
      await page.getByTestId('auth-card').waitFor({ timeout: 60_000 });
      // A first gesture starts the game's sound.
      await page.mouse.click(4, 4);
      await sleep(2500);
      await rec.start(a, 'signin');
      await overlay(a, labelHtml(T.labels.signin));
      rec.mark('signin');
      await sleep(600);
      await page.getByTestId('auth-use-code').click();
      await sleep(400);
      await page.getByTestId('auth-code').locator('input').first().pressSequentially(email, { delay: 28 });
      await page.getByTestId('auth-code').locator('button[type=submit]').click();
      await page.getByTestId('auth-verify').waitFor({ timeout: 15_000 });
      const { code } = await c.debug.otp(email);
      await sleep(400);
      await page.getByTestId('auth-verify').locator('input').first().pressSequentially(code, { delay: 90 });
      await page.getByTestId('auth-verify').locator('button[type=submit]').click();
      await page.locator('.mmo-realm-card:not([disabled])').first().waitFor({ timeout: 30_000 });
      await sleep(700);
      await page.locator('.mmo-realm-card:not([disabled])').first().click();
      const cards = page.locator('.class-card');
      await cards.first().waitFor({ timeout: 15_000 });
      await sleep(500);
      // A look at the classes: each open one is picked in turn, then the Emberwright.
      const n = await cards.count();
      for (let i = 0; i < n; i++) {
        if (await cards.nth(i).isDisabled()) continue;
        await cards.nth(i).click();
        await sleep(450);
      }
      await cards.nth(1).click();
      await sleep(500);
      await page.locator('.name-field input').pressSequentially(`Lam${c.suffix}`.slice(0, 12), { delay: 60 });
      await sleep(400);
      await page.locator('button[type=submit].primary').click();
      await page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
        timeout: 60_000,
      });
      await sleep(1200);
      rec.mark('entered');
      await sleep(400);
      const clip = await rec.stop();
      await a.skipCutscene(10_000);
      const [row] = (await c.debug.characters(email)).characters;
      a.character = { id: row.id, name: row.name };
      a.account = { email, storage: () => ({}) };
      await c.debug.op(a.id, 'god', { on: true });
      await overlay(a, '');
      return `${n} class cards; ${clip.frames.length} frames, sound ${clip.audio ? 'yes' : 'no'}; hero ${row.name}`;
    });

    await c.step('The title and end cards over hearthmere at midday (HUD hidden, the camera turning)', async () => {
      await a.dbg((d) => d.pinHour(13));
      await hud(a, false);
      await a.dbg((d) => d.minimap(false));
      await orbit(a, 0.5, 19, Math.PI / 4, 0.07);
      await sleep(1500);
      await rec.start(a, 'title');
      await overlay(a, cardHtml({ kicker: T.kicker, title: T.title, sub: T.sub }));
      rec.mark('title');
      await sleep(8000);
      await rec.stop();
      await stopOrbit(a);
      await orbit(a, 0.42, 22, Math.PI * 1.25, -0.06);
      await clearOverlay(a);
      await sleep(1500);
      await rec.start(a, 'end');
      await overlay(a, cardHtml({ title: T.title, sub: T.free, big: T.playNow, path: T.playPath }));
      rec.mark('end');
      await sleep(7500);
      await rec.stop();
      await stopOrbit(a);
      await clearOverlay(a);
      await hud(a, true);
      await a.dbg((d) => d.minimap(true));
      await camera(a, 0.8, 15.5, Math.PI / 4);
      await sleep(1200);
      return 'title and end recorded';
    });

    await c.step('Quest: walk to Bram, read his lines, accept, the tracker shows the next step', async () => {
      // The zone can still be coming back from a reload here (after the cutscene): wait for it to run.
      await a.page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
        timeout: 60_000,
      });
      const bram = (await a.probe()).npcs.find((n) => n.key === 'bram');
      c.assert(bram, 'Bram is not in view');
      // Close by first, so the walk on camera is short.
      const me = await a.probe();
      const len = Math.hypot(me.x - bram.x, me.z - bram.z);
      if (len > 9) {
        await c.debug.op(a.id, 'teleport', {
          x: Math.round(bram.x + ((me.x - bram.x) / len) * 8),
          z: Math.round(bram.z + ((me.z - bram.z) / len) * 8),
        });
        await sleep(1500);
      }
      await rec.start(a, 'quest');
      await overlay(a, labelHtml(T.labels.quest));
      rec.mark('quest');
      await sleep(500);
      await a.walkTo(bram.x, bram.z, { within: 2.8 });
      await press(a, 'e');
      await sleep(1200);
      const page = a.page;
      let accepted = false;
      for (let i = 0; i < 16 && !accepted; i++) {
        if (await page.locator('[data-testid=quest-offer]').count()) {
          await sleep(1400);
          await page.locator('[data-testid=quest-offer] [data-act=accept]').first().click();
          accepted = true;
          break;
        }
        const choice = page.locator('[data-testid=panel-dialogue] [data-act=choice]');
        if ((await choice.count()) === 0) {
          await sleep(500);
          continue;
        }
        await sleep(1100);
        await choice
          .first()
          .click({ timeout: 4000 })
          .catch(() => {});
        await sleep(300);
      }
      await sleep(800);
      const bye = page.locator('[data-act=goodbye]');
      if (await bye.count())
        await bye
          .first()
          .click()
          .catch(() => {});
      await sleep(1200);
      rec.mark('accepted');
      await sleep(2500);
      await rec.stop();
      const tracker = await page
        .locator('[data-testid=quest-tracker]')
        .innerText()
        .catch(() => '');
      return `accepted ${accepted}; tracker: ${tracker.replace(/\s+/g, ' ').slice(0, 120)}`;
    });

    await c.step('Walk: clicks on the ground, then W and D held, at midday', async () => {
      await camera(a, 0.62, 17);
      await sleep(1200);
      await rec.start(a, 'walk');
      await overlay(a, labelHtml(T.labels.walk) + cursorHtml(CENTER.x, CENTER.y));
      rec.mark('walk');
      let at = { ...CENTER };
      for (const to of [
        { x: 900, y: 330 },
        { x: 420, y: 300 },
      ]) {
        at = await glide(a, at, to, 700);
        await a.page.mouse.click(to.x, to.y);
        await sleep(1700);
      }
      await a.page.evaluate(() => {
        const el = globalThis.document.querySelector('#intro-layer .cursor');
        if (el) el.style.opacity = '0';
      });
      for (const k of ['w', 'd']) {
        await a.page.keyboard.down(k);
        await sleep(1500);
        await a.page.keyboard.up(k);
      }
      await sleep(600);
      await rec.stop();
      return 'two clicks and two held keys';
    });

    await c.step('Map: M opens the drawn map of the zone, M closes it', async () => {
      await rec.start(a, 'map');
      await overlay(a, labelHtml(T.labels.map));
      rec.mark('map');
      await sleep(400);
      await press(a, 'm');
      await sleep(5200);
      await press(a, 'm');
      await sleep(600);
      await rec.stop();
      return 'map shown';
    });

    await c.step('Combat: a level 30 geared hero (kit preset), monsters, the skills on keys 1 to 4', async () => {
      await c.applyPreset(a, 'lvl30-geared');
      await c.debug.op(a.id, 'god', { on: true });
      await sleep(1500);
      const keys = await fillBar(a);
      // Out of the plaza to open ground.
      const p0 = await a.probe();
      await a.walkTo(p0.x + 8, p0.z + 8, { within: 2.5, timeoutMs: 20_000 }).catch(() => {});
      await camera(a, 0.58, 13, Math.PI / 4);
      const known = await mobKeys(a);
      await c.debug.op(a.id, 'spawn', { monster: 'bristlehog', level: 30, count: 3 });
      await c.debug.op(a.id, 'spawn', { monster: 'cragling', rank: 1, level: 30, count: 1 });
      await newMobs(a, known, 2);
      await sleep(600);
      await rec.start(a, 'combat');
      await overlay(a, labelHtml(T.labels.combat));
      rec.mark('combat');
      await sleep(400);
      await a.target('nearest');
      await sleep(500);
      const casts = await fight(c, a, 9500);
      await sleep(500);
      await rec.stop();
      return `${keys} skills put on keys 3 and 4 in the skill tree; ${casts} skill presses`;
    });

    await c.step('Camera: right drag turns it, the wheel zooms, a drag up or down tilts it (real mouse)', async () => {
      await sleep(2500);
      await camera(a, 0.8, 15.5, Math.PI / 4);
      await sleep(1500);
      await rec.start(a, 'camera');
      await overlay(a, bigTitleHtml(T.cameraTitle));
      rec.mark('camera');
      await sleep(2600);
      await fadeOverlay(a, 500);

      await overlay(a, hintHtml('right', T.rightDrag, T.rotate) + cursorHtml(CENTER.x, CENTER.y));
      rec.mark('rotate');
      await sleep(500);
      await rightDrag(a, CENTER.x - 160, CENTER.y, 380, 0, 1900);
      await sleep(400);
      await rightDrag(a, CENTER.x + 220, CENTER.y, -380, 0, 1900);
      await sleep(700);

      await overlay(a, hintHtml('wheel', T.wheel, T.zoom) + cursorHtml(CENTER.x, CENTER.y));
      rec.mark('zoom');
      await sleep(400);
      await wheel(a, CENTER.x, CENTER.y, -5, 230);
      await sleep(500);
      await wheel(a, CENTER.x, CENTER.y, 8, 230);
      await sleep(400);
      await wheel(a, CENTER.x, CENTER.y, -3, 230);
      await sleep(600);

      await overlay(a, hintHtml('right', T.rightDrag, T.tilt) + cursorHtml(CENTER.x, CENTER.y));
      rec.mark('tilt');
      await sleep(500);
      await rightDrag(a, CENTER.x, CENTER.y - 120, 0, 150, 1600);
      await sleep(700);
      await rightDrag(a, CENTER.x, CENTER.y + 60, 0, -260, 2000);
      await sleep(800);
      await rightDrag(a, CENTER.x, CENTER.y - 120, 0, 110, 1200);
      await sleep(700);
      await rec.stop();
      await clearOverlay(a);
      return 'rotate, zoom, tilt';
    });

    await c.step('Party and chat: a friend joins, a party of two, say bubbles over both heroes', async () => {
      b = await c.newPlayer({ name: 'Bao', cls: 'tamer', locale: 'vi', preset: 'lvl30-geared' });
      const yaw = Math.PI / 4;
      await camera(a, 0.62, 11, yaw);
      // Screen right and screen down on the ground (D walks along (cos yaw, -sin yaw), S along (sin yaw, cos yaw)).
      const right = { x: Math.cos(yaw), z: -Math.sin(yaw) };
      const down = { x: Math.sin(yaw), z: Math.cos(yaw) };
      // Whole metres: the kit's teleport takes integers and drops anything else.
      const at = (p, r, d) => ({
        x: Math.round(p.x + right.x * r + down.x * d),
        z: Math.round(p.z + right.z * r + down.z * d),
      });
      // The friend arrives on the open square of Hearthmere: the hero goes there (a spot inside a house is refused).
      await c.debug.op(a.id, 'teleport', at(await b.probe(), 2.4, 0));
      await sleep(1500);
      const near = async () => {
        const me = await a.probe();
        const friend = me.mobs.find((m) => m.kind === 'player' && m.name.includes('Bao'));
        const onScreen = friend && friend.sx > 120 && friend.sx < 1160 && friend.sy > 120 && friend.sy < 600;
        return onScreen && Math.hypot(friend.x - me.x, friend.z - me.z) < 4 ? friend : null;
      };
      // Beside the hero on the screen's left, or another free spot around them.
      const spots = [
        [-2.2, 0],
        [2.2, 0],
        [-1.6, 1.4],
        [1.6, 1.4],
        [0, 2],
      ];
      let tries = 0;
      await untilTrue(
        'B to stand next to A',
        async () => {
          if (await near()) return true;
          const [r, d] = spots[tries++ % spots.length];
          await c.debug.op(b.id, 'teleport', at(await a.probe(), r, d));
          await sleep(900);
          return near();
        },
        { timeoutMs: 30_000, everyMs: 600 },
      );
      await sleep(1500);
      await rec.start(a, 'party');
      await overlay(a, labelHtml(T.labels.party));
      rec.mark('party');
      await sleep(500);
      await stores(a, (s, name) => s.social.inviteToParty(name), b.character.name);
      await untilTrue(
        'the invite to reach B',
        async () => {
          await stores(b, (s) => s.social.refresh());
          return stores(b, (s) => s.social.overview.value?.invites?.[0] ?? null);
        },
        { timeoutMs: 20_000, everyMs: 600 },
      );
      await stores(b, (s) => s.social.accept(s.social.overview.value.invites[0]));
      await stores(a, (s) => s.social.refresh());
      await sleep(1200);
      await press(a, 'Enter');
      await sleep(300);
      await a.page.keyboard.type(T.chat[0], { delay: 65 });
      await sleep(300);
      await press(a, 'Enter');
      // The chat box keeps the focus after a line: the game's keys need it back.
      await a.page.evaluate(() => globalThis.document.activeElement?.blur());
      await sleep(1400);
      await stores(b, (s) => s.social.typing(true));
      await sleep(1200);
      await stores(
        b,
        (s, line) => {
          s.social.openTab('say');
          s.social.draft.value = line;
          return s.social.say();
        },
        T.chat[1],
      );
      await sleep(3000);
      await rec.stop();
      const members = await stores(a, (s) => s.social.overview.value?.party?.members.length ?? 0);
      const friend = await near();
      return `party of ${members}, friend ${friend ? 'beside the hero' : 'not beside the hero'}`;
    });

    await c.step('Market: the friend lists gear at the clerk; the hero walks over and opens the market', async () => {
      await c.debug.op(b.id, 'teleportArea', { area: 'hearthmere_market' });
      await sleep(2000);
      const clerkB = (await b.probe()).npcs.find((n) => n.key === 'rowan');
      c.assert(clerkB, 'the market clerk is not in view of B');
      await b.walkTo(clerkB.x, clerkB.z, { within: 2 });
      for (const [base, rarity] of [
        ['greatsword', 3],
        ['staff', 2],
        ['hood', 2],
        ['shortbow', 3],
        ['amulet', 2],
      ]) {
        await c.debug.op(b.id, 'giveItem', { base, ilvl: 30, rarity });
        await sleep(400);
      }
      await b.talk('rowan');
      await b.waitFor("s.panels.includes('market')", 8_000);
      for (const price of [840, 260, 180, 620, 450]) {
        await eco(
          b,
          (e, n) => {
            const slot = e.bag.value.findIndex(Boolean);
            if (slot < 0) return false;
            e.price.value = String(n);
            return e.list(slot);
          },
          price,
        );
        await sleep(700);
      }
      await c.debug.op(a.id, 'teleportArea', { area: 'hearthmere_market' });
      await sleep(2000);
      const clerk = (await a.probe()).npcs.find((n) => n.key === 'rowan');
      c.assert(clerk, 'the market clerk is not in view of A');
      await camera(a, 0.7, 13, Math.PI / 4);
      await sleep(800);
      await rec.start(a, 'market');
      await overlay(a, labelHtml(T.labels.market));
      rec.mark('market');
      await a.walkTo(clerk.x, clerk.z, { within: 2.2 });
      await press(a, 'e');
      await sleep(900);
      if (!(await a.snap()).panels.includes('market')) await a.talk('rowan');
      await a.waitFor("s.panels.includes('market')", 8_000);
      await eco(a, (e) => e.loadMarket());
      await sleep(4500);
      await rec.stop();
      const listed = await eco(a, (e) => e.listings.value.length);
      await a.openPanel(false);
      return `${listed} listings on show`;
    });

    await c.step('World boss: larkmeadow, the spill basin, the Inkwell rises, a fight', async () => {
      await b?.close();
      await toZone(c, a, 'zone', { zx: 0, zz: -1 }, "s.zone.key === 'ow:0:-1'");
      await c.debug.op(a.id, 'teleportArea', { area: 'spill_basin' });
      await sleep(2000);
      await camera(a, 0.55, 19, Math.PI / 4);
      const known = await mobKeys(a);
      await c.debug.op(a.id, 'spawn', { monster: 'inkwell', rank: 2, level: 32, count: 1 });
      await c.debug.op(a.id, 'spawn', { monster: 'inkblot', level: 30, count: 2 });
      const mobs = await newMobs(a, known, 1);
      await sleep(1200);
      await rec.start(a, 'boss');
      await overlay(a, labelHtml(T.labels.boss));
      rec.mark('boss');
      await sleep(400);
      const boss = mobs.find((m) => m.archetype === 'inkwell') ?? mobs[0];
      await a.target(boss.slot);
      const casts = await fight(c, a, 9000);
      await rec.stop();
      return `${casts} skill presses at ${boss.name || boss.archetype} (${boss.archetype})`;
    });

    await c.step(
      'Cut: the clips to the script, burned captions, mp4 + webm, poster, stills and the raw source',
      async () => {
        const out = await cut({
          clips: rec.manifest(),
          report: c.report.dir,
          keepSource: !process.argv.includes('--no-keep-source'),
        });
        return out.summary;
      },
    );
  },
};
