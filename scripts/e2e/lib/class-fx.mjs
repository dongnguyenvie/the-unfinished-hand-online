// A class's branch mechanics as a player sees them, in pictures: the stage such a flow plays on. flows/<class>-fx.mjs
// gives the class and its steps. A step gets frames of what it did as JPEG files of the report and names them.
//
//   pnpm e2e <class>-fx --out .local/<class>-fx
//   E2E_PHONE=1 pnpm e2e <class>-fx --out .local/<class>-fx-phone      844x390 with touch
//
// E2E_MESHFIGS=0|1: the figures raymarched or as meshes (`?meshfigs=`). E2E_GRAPHICS=low|high. E2E_ONLY picks steps.
// E2E_FIELDS=x:z,... the open grounds, E2E_FOE the monster spawned.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { spawn } from './audio.mjs';
import { ROOT, sleep } from './stack.mjs';

export const PHONE = process.env.E2E_PHONE === '1';
export const SCREEN = PHONE ? { width: 844, height: 390, touch: true, dpr: 2 } : { width: 1280, height: 720 };
/** Open ground, a field apart for each step: the last step's monsters stay behind. */
export const GROUND = { x: -36, z: -64 };
/** The zone event of a placed mark (mmo.md §15.14). */
export const PLACED = 50;

const MESH = process.env.E2E_MESHFIGS;
const FOE = process.env.E2E_FOE ?? 'sproutling';
const FIELDS = (process.env.E2E_FIELDS ?? '-100:-64,-36:-130,-100:-130,60:-120,120:-60,-160:-60,-150:-130,-36:-160')
  .split(',')
  .map((f) => f.split(':').map(Number));
const content = (file) => JSON.parse(readFileSync(join(ROOT, 'content', file), 'utf8'));
const SKILLS = content('skills.json');

/** What the steps of a class's flow work with. `p` is the hero in god mode the first step made. */
function stage(c, cls) {
  const own = SKILLS.filter((s) => s.class === cls);
  const at = { ...GROUND };
  /** The next clean field. */
  let field = 0;
  const k = {
    c,
    /** @type {any} */
    p: null,
    at,
    row: (key) => SKILLS.findIndex((s) => s.id === key),
    params: (key) => SKILLS.find((s) => s.id === key)?.params ?? {},
    /** Node of a skill in its class's tree: four a skill, in the order of the rows (`class_tree`); then the passives. */
    node: (key) => own.findIndex((s) => s.id === key) * 4,
    /** A finished level 60 hero of `name` (the debug kit's builds), without gear. */
    async build(name, who = k.p) {
      await c.debug.op(who.id, 'build', { build: name });
      await sleep(900);
    },
    async bar(slot, key, who = k.p) {
      await who.dbg((d, [s, id]) => d.stores().economy.setBar(s, id), [slot, k.row(key)]);
      await sleep(220);
    },
    /** Whether a hero that targets walks up and attacks, as after a click. A class that fights from afar turns it off. */
    pursue: true,
    /** Casts of slot `slot` until the resource is at `least`; the own hero's go at the nearest monster. */
    async fill(least, who = k.p, slot = 0) {
      for (let i = 0; i < 16 && (await who.snap()).hud.mana < least; i++) {
        if (who === k.p) {
          // The last one may have fallen.
          const here = await who.probe();
          const far = (e) => (e.x - here.x) ** 2 + (e.z - here.z) ** 2;
          const near = here.mobs.filter((e) => e.kind === 'monster' && far(e) < 64).sort((a, b) => far(a) - far(b))[0];
          if (near) await who.target(near.slot, k.pursue);
        }
        await who.cast(slot);
        await sleep(620);
      }
      await c.debug.op(who.id, 'clearCooldowns');
    },
    ready: (who = k.p) => c.debug.op(who.id, 'clearCooldowns'),
    cast: (slot) => k.p.cast(slot),
    async home() {
      await c.debug.op(k.p.id, 'teleport', at);
      await sleep(500);
      const here = await k.p.probe();
      [at.x, at.z] = [Math.round(here.x), Math.round(here.z)];
    },
    /** To `x`, `z`. */
    async go(x, z) {
      [at.x, at.z] = [x, z];
      await k.home();
      await sleep(600);
    },
    async next() {
      await k.go(...FIELDS[field++ % FIELDS.length]);
    },
    mob: (dx, dz, fields = {}) =>
      spawn(c, k.p, { monster: FOE, rank: 1, level: 60, x: at.x + dx, z: at.z + dz, ...fields }),
    /** Frames of `act` at `times` (ms after it began), as files of the report. */
    async film(name, times, act, who = k.p) {
      const frames = [];
      const cdp = await who.context.newCDPSession(who.page);
      cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
        cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {});
        frames.push({ t: metadata.timestamp * 1000, data });
      });
      await cdp.send('Page.startScreencast', { format: 'jpeg', quality: 90, maxWidth: 1280, maxHeight: 720 });
      const t0 = Date.now();
      await act();
      await sleep(Math.max(0, Math.max(...times) + 150 - (Date.now() - t0)));
      await cdp.send('Page.stopScreencast').catch(() => {});
      await cdp.detach().catch(() => {});
      const files = [];
      for (const ms of times) {
        if (frames.length === 0) break;
        const f = frames.reduce((a, b) => (Math.abs(b.t - t0 - ms) < Math.abs(a.t - t0 - ms) ? b : a));
        const { file, path } = c.report.nextShot(`${name}-${ms}`);
        writeFileSync(path, Buffer.from(f.data, 'base64'));
        files.push(file);
      }
      return files.join(', ');
    },
    /** A level 60 hero of the class at noon, East to the right, so what is cast that way is not under the hotbar. */
    async hero(name) {
      const h = await c.newPlayer({
        name,
        cls,
        screen: SCREEN,
        query: `${MESH === undefined ? '' : `&meshfigs=${MESH}`}${PHONE ? '&touch=1' : ''}`,
      });
      // No gear: the foes outlast the pictures.
      await c.debug.op(h.id, 'setLevel', { level: 60 });
      await h.waitFor('s.hud.level === 60', 15_000);
      await c.debug.op(h.id, 'heal');
      // The first-steps plate covers the fight on a phone.
      const plate = h.page.getByRole('button', { name: /Got it|Đã hiểu/ }).first();
      await plate.click({ timeout: 2000 }).catch(() => {});
      await h.dbg(
        (d, far) => {
          d.pinHour(12);
          d.camera(0.75, far, 0.12);
        },
        PHONE ? 11 : 12,
      );
      if (process.env.E2E_GRAPHICS) await h.dbg((d, g) => d.graphics(g), process.env.E2E_GRAPHICS);
      return h;
    },
  };
  return k;
}

/**
 * The flow of one class. `needs`: content keys without which there is nothing to draw; `build`: the preset the first
 * hero takes; `steps(kit)`: the class's own steps.
 */
export function classFx({ cls, name, title, needs, build, steps }) {
  return {
    title,
    async run(c) {
      const k = stage(c, cls);
      if (needs.some((key) => k.row(key) < 0)) {
        c.gap('The branch skills are not in content', 'nothing to draw');
        return;
      }
      await c.step(`A level 60 ${name} in god mode on open ground`, async () => {
        k.p = await k.hero('Aria');
        await c.debug.op(k.p.id, 'god', { on: true });
        await k.build(build);
        await k.next();
        return `${SCREEN.width}x${SCREEN.height}, meshfigs ${MESH ?? 'default'}`;
      });
      await steps(k);
    },
  };
}
