// The site's illustrations (apps/web/src/site, `/`, `/story/`, `/classes/`, `/guide/`): scenes with the HUD hidden,
// one geared hero per class close up, and the HUD and panels the guide shows. Each picture is a WebP straight from
// Chrome (`Page.captureScreenshot`, clip and scale), written to apps/web/public/site/ with its size in shots.json.
// Rerun it after a change to the look: `pnpm e2e site-shots`, then commit the pictures. `SITE_SHOTS=classes` (or
// `scenes`, `hud`, comma separated) takes only those groups and keeps the other entries of shots.json.
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { ROOT, sleep } from '../lib/stack.mjs';

const OUT = join(ROOT, 'apps/web/public/site');
const SCREEN = { width: 1600, height: 900 };
const CLASSES = ['warden', 'emberwright', 'strider', 'tamer', 'glossator', 'cyborg'];
/** Wide scenes: `[file, zx, zz, area?]`, a hero standing in the zone centre (or the area) with the HUD hidden. */
const SCENES = [
  ['scene-hearthmere', 0, 0, 'hearthmere_square'],
  ['scene-atelier', 0, 0, 'atelier'],
  ['scene-cellar', 0, 0, 'cellar_steps'],
  ['scene-larkmeadow', 0, -1, 'ghost_road'],
  ['scene-shallows', 0, 1],
  ['scene-winter', 2, -2],
  ['scene-overdraw', -2, 2],
  ['scene-ashfall', -2, 0],
  ['scene-margin', 1, -3],
  ['scene-amber', 0, 2],
  ['scene-redfield', 1, 3],
  ['scene-studies', -3, 0],
];

const GROUPS = (process.env.SITE_SHOTS || 'scenes,hud,classes').split(',');
const SHOTS_FILE = join(OUT, 'shots.json');
const shots = existsSync(SHOTS_FILE) ? JSON.parse(readFileSync(SHOTS_FILE, 'utf8')) : {};

/** A WebP of `clip` (page pixels) at `scale`, into OUT; records its size. */
async function webp(p, name, { clip, scale = 1, quality = 50 } = {}) {
  const box = clip ?? { x: 0, y: 0, width: SCREEN.width, height: SCREEN.height };
  const cdp = await p.context.newCDPSession(p.page);
  const { data } = await cdp.send('Page.captureScreenshot', {
    format: 'webp',
    quality,
    clip: { ...box, scale },
  });
  await cdp.detach();
  const file = `${name}.webp`;
  writeFileSync(join(OUT, file), Buffer.from(data, 'base64'));
  shots[file] = { w: Math.round(box.width * scale), h: Math.round(box.height * scale) };
  return `${file} ${Math.round(statSync(join(OUT, file)).size / 1024)} KB`;
}

/** A 1200 px frame and a 720 px copy for phones. */
const wide = async (p, name) =>
  [await webp(p, name, { scale: 0.75 }), await webp(p, `${name}-sm`, { scale: 0.45 })].join(', ');

/** Camera angles: `[pitch, distance]` (`__debug.camera`). The game's own is `[0.8, 15.5]`, looking down. */
const VIEW = { land: [0.42, 24], fight: [0.55, 15], hero: [0.5, 8], hud: [0.8, 15.5] };

/**
 * The world at midday with no HUD, plates or minimap, seen from `view`. A zone change loads a new page, so it runs
 * after each one.
 */
async function scenery(p, view = VIEW.land) {
  await p.page.evaluate(() => {
    if (globalThis.document.getElementById('site-shots')) return;
    const style = globalThis.document.createElement('style');
    style.id = 'site-shots';
    style.textContent = '#app,#plates,#floaters,#toast-top{visibility:hidden!important}';
    globalThis.document.head.append(style);
  });
  await p.dbg((d, [pitch, distance]) => {
    d.pinHour(13);
    d.minimap(false);
    d.camera(pitch, distance);
  }, view);
  await sleep(900);
}

/** The HUD back, for the guide's pictures. */
async function showHud(p) {
  await p.page.evaluate(() => globalThis.document.getElementById('site-shots')?.remove());
  await p.dbg((d, [pitch, distance]) => {
    d.pinHour(13);
    d.minimap(true);
    d.camera(pitch, distance);
  }, VIEW.hud);
}

async function toZone(c, p, zx, zz, area) {
  const key = `ow:${zx}:${zz}`;
  if ((await p.snap()).zone.key !== key) {
    await c.debug.op(p.id, 'zone', { zx, zz });
    await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 45_000);
  }
  if (area) await c.debug.op(p.id, 'teleportArea', { area });
  // God mode belongs to the room: a new zone needs it again.
  await c.debug.op(p.id, 'god', { on: true });
  await sleep(2500);
}

/** The hero takes a step toward the camera (yaw pi/4), so the picture shows its face. */
async function faceCamera(p) {
  await p.dbg((d) => {
    const s = d.snapshot();
    d.moveTo(s.probe.x + 1.2, s.probe.z + 1.2);
  });
  await sleep(1500);
}

export default {
  title: "The site's pictures: scenes, a geared hero of every class, the HUD and the panels.",
  async run(c) {
    mkdirSync(OUT, { recursive: true });
    let a;
    await c.step('A level 60 Glossator at world tier 3 walks the world (HUD hidden)', async () => {
      a = await c.newPlayer({ name: 'Shots', cls: 'glossator', preset: 'lvl60-tier3', screen: SCREEN });
      await c.debug.op(a.id, 'god', { on: true });
      await a.dbg((d) => d.pinScale(1, 'high'));
      const out = [];
      if (!GROUPS.includes('scenes')) return 'scenes skipped (SITE_SHOTS)';
      for (const [name, zx, zz, area] of SCENES) {
        try {
          await toZone(c, a, zx, zz, area);
        } catch (e) {
          out.push(`${name} skipped (${e.message})`);
          continue;
        }
        await scenery(a);
        out.push(await wide(a, name));
      }
      return out.join('; ');
    });

    await c.step('A crowd in the hearthmere market, and a fight in the larkmeadow basin', async () => {
      if (!GROUPS.includes('scenes')) return 'skipped (SITE_SHOTS)';
      await toZone(c, a, 0, 0, 'hearthmere_market');
      await scenery(a);
      await a.dbg((d) => d.crowd(24, true));
      await sleep(2500);
      const market = await wide(a, 'scene-market');
      await a.dbg((d) => d.crowd(0));
      await toZone(c, a, 0, -1, 'spill_basin');
      await scenery(a, VIEW.fight);
      await c.debug.op(a.id, 'spawn', { monster: 'inkblot', rank: 1, level: 60, count: 4 });
      await sleep(1500);
      await c.debug.op(a.id, 'clearCooldowns', {});
      await a.target('nearest');
      for (let i = 0; i < 4; i++) {
        await a.cast(i);
        await sleep(180);
      }
      await sleep(250);
      const fight = await wide(a, 'scene-fight');
      return `${market}; ${fight}`;
    });

    await c.step('The HUD and the panels of the guide', async () => {
      if (!GROUPS.includes('hud')) return 'skipped (SITE_SHOTS)';
      const out = [];
      await showHud(a);
      const clip = { x: 0, y: 0, width: SCREEN.width, height: SCREEN.height };
      const panel = async (name, file) => {
        await a.openPanel(name);
        await sleep(900);
        out.push(await webp(a, file, { clip, scale: 0.6 }));
        await a.openPanel(false);
        await sleep(300);
      };
      await c.debug.op(a.id, 'spawn', { monster: 'inkblot', rank: 0, level: 60, count: 3 });
      await sleep(1200);
      await c.debug.op(a.id, 'clearCooldowns', {});
      await a.target('nearest');
      await a.cast(0);
      await a.cast(1);
      await sleep(400);
      out.push(await webp(a, 'hud-fight', { clip, scale: 0.6 }));
      for (const [name, file] of [
        ['journal', 'panel-journal'],
        ['skills', 'panel-skills'],
        ['bag', 'panel-bag'],
        ['character', 'panel-character'],
        ['pk', 'panel-pk'],
        ['map', 'panel-map'],
        ['tier', 'panel-tier'],
      ]) {
        await panel(name, file);
      }
      await toZone(c, a, 0, 0, 'hearthmere_market');
      await showHud(a);
      await panel('market', 'panel-market');
      await panel('rift', 'panel-rift');
      return out.join('; ');
    });

    for (const cls of GROUPS.includes('classes') ? CLASSES : []) {
      await c.step(`${cls}: a geared level 60 hero close up (HUD hidden)`, async () => {
        if (cls === 'cyborg') await c.debug.unlock(a.account.email, cls);
        const p = await c.newHero(a, { name: cls, cls });
        p.screen = SCREEN;
        await p.page.setViewportSize(SCREEN);
        await c.applyPreset(p, 'lvl60-tier3');
        await c.debug.op(p.id, 'god', { on: true });
        await p.dbg((d) => d.pinScale(1, 'high'));
        // The open grass of the basin: the practice yard's tree hides a hero standing under it.
        await toZone(c, p, 0, -1, 'spill_basin');
        await faceCamera(p);
        await scenery(p, VIEW.hero);
        // The hero stands a little below the middle of the screen at this angle.
        const w = 420;
        const h = 500;
        const clip = { x: (SCREEN.width - w) / 2, y: SCREEN.height * 0.56 - h / 2, width: w, height: h };
        const big = await webp(p, `class-${cls}`, { clip, quality: 60 });
        await p.close();
        return big;
      });
    }

    const sorted = Object.fromEntries(Object.entries(shots).sort(([x], [y]) => x.localeCompare(y)));
    writeFileSync(SHOTS_FILE, `${JSON.stringify(sorted, null, 2)}\n`);
  },
};
