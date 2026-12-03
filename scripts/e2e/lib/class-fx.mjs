// A class's effects as a player sees them (docs/content/skill-effects.md), in pictures: what the flows of every class
// share. The class is a parameter; flows/<class>-fx.mjs gives its steps.
//
//   pnpm e2e <class>-fx --out .local/<class>-fx
//   E2E_PHONE=1 pnpm e2e <class>-fx --out .local/<class>-fx-phone      844x390 with touch
//
// E2E_MESHFIGS=0|1: the figures raymarched or as meshes (`?meshfigs=`). E2E_GRAPHICS=low|high. E2E_ONLY picks steps
// (the first step makes the hero: keep it in the pattern). E2E_FIELDS, E2E_FOE.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { spawn } from './audio.mjs';
import { seeOther, stores } from './page.mjs';
import { ROOT, sleep } from './stack.mjs';

const PHONE = process.env.E2E_PHONE === '1';
const SCREEN = PHONE ? { width: 844, height: 390, touch: true, dpr: 2 } : { width: 1280, height: 720 };
const MESH = process.env.E2E_MESHFIGS;
const FOE = process.env.E2E_FOE ?? 'sproutling';
/** Open ground the heroes start on. */
export const GROUND = { x: -36, z: -64 };

const SKILLS = JSON.parse(readFileSync(join(ROOT, 'content/skills.json'), 'utf8'));
export const row = (key) => SKILLS.findIndex((s) => s.id === key);
export const params = (key) => SKILLS[row(key)]?.params ?? {};
/** Node of a skill in its class's tree: four a skill, in the order of the rows (`class_tree`). */
export const node = (key) =>
  SKILLS.filter((s) => s.class === SKILLS[row(key)]?.class).findIndex((s) => s.id === key) * 4;

/** What a flow's steps work with. `p` is the main hero, the first one made. */
function kit(c, cls) {
  const AT = { ...GROUND };
  const FIELDS = (process.env.E2E_FIELDS ?? '-100:-64,-36:-130,-100:-130,60:-120,120:-60,-160:-60,-150:-130,-36:-160')
    .split(',')
    .map((f) => f.split(':').map(Number));
  let field = 0;
  const k = {
    PHONE,
    SCREEN,
    MESH,
    AT,
    p: null,
    /** A level 60 hero with no gear, so the foes outlast the pictures; the first one is `p`. */
    async hero(name) {
      const h = await c.newPlayer({
        name,
        cls,
        screen: SCREEN,
        query: `${MESH === undefined ? '' : `&meshfigs=${MESH}`}${PHONE ? '&touch=1' : ''}`,
      });
      await c.debug.op(h.id, 'setLevel', { level: 60 });
      await h.waitFor('s.hud.level === 60', 15_000);
      await c.debug.op(h.id, 'heal');
      // The first-steps plate covers the fight on a phone.
      const plate = h.page.getByRole('button', { name: /Got it|Đã hiểu/ }).first();
      await plate.click({ timeout: 2000 }).catch(() => {});
      await h.dbg(
        (d, far) => {
          d.pinHour(12);
          // East is to the right, so what is cast that way is not under the hotbar.
          d.camera(0.75, far, 0.12);
        },
        PHONE ? 11 : 12,
      );
      if (process.env.E2E_GRAPHICS) await h.dbg((d, g) => d.graphics(g), process.env.E2E_GRAPHICS);
      k.p ??= h;
      return h;
    },
    /** One of the debug kit's finished level 60 builds, without gear. */
    async build(name, who = k.p) {
      await c.debug.op(who.id, 'build', { build: name });
      await sleep(900);
    },
    async bar(slot, key, who = k.p) {
      await who.dbg((d, [s, id]) => d.stores().economy.setBar(s, id), [slot, row(key)]);
      await sleep(220);
    },
    ready: (who = k.p) => c.debug.op(who.id, 'clearCooldowns'),
    cast: (slot, who = k.p) => who.cast(slot),
    /** Back to the field's middle, wherever it is walkable. */
    async home(who = k.p) {
      await c.debug.op(who.id, 'teleport', AT);
      await sleep(500);
      const at = await who.probe();
      [AT.x, AT.z] = [Math.round(at.x), Math.round(at.z)];
    },
    async goTo(x, z) {
      [AT.x, AT.z] = [x, z];
      await k.home();
      await sleep(600);
    },
    /** The next clean field: the last step's monsters stay behind. */
    next() {
      const [x, z] = FIELDS[field++ % FIELDS.length];
      return k.goTo(x, z);
    },
    /** Room on the bar for what comes: casts of slot 0 on the nearest foe until the resource is there. */
    async fill(least, who = k.p) {
      for (let i = 0; i < 16 && (await who.snap()).hud.mana < least; i++) {
        if (who === k.p) {
          // The last one may have fallen.
          const at = await who.probe();
          const far = (e) => (e.x - at.x) ** 2 + (e.z - at.z) ** 2;
          const near = at.mobs.filter((e) => e.kind === 'monster' && far(e) < 64).sort((a, b) => far(a) - far(b))[0];
          if (near) await who.target(near.slot);
        }
        await who.cast(0);
        await sleep(620);
      }
      await k.ready(who);
    },
    /** A foe `dx`, `dz` from the field's middle, seen by `p`. */
    mob: (dx, dz, fields = {}) =>
      spawn(c, k.p, { monster: FOE, rank: 1, level: 60, x: AT.x + dx, z: AT.z + dz, ...fields }),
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
        const f = frames.reduce((a, b) => (Math.abs(b.t - t0 - ms) < Math.abs(a.t - t0 - ms) ? b : a), frames[0]);
        if (!f) continue;
        const { file, path } = c.report.nextShot(`${name}-${ms}`);
        writeFileSync(path, Buffer.from(f.data, 'base64'));
        files.push(file);
      }
      return files.join(', ');
    },
    /** `p` and `q` on the start ground, in a duel with each other. Both stay in god mode only if they were. */
    async duel(q) {
      const p = k.p;
      await c.debug.op(p.id, 'teleport', GROUND);
      await c.debug.op(q.id, 'teleport', { x: GROUND.x + 2, z: GROUND.z });
      await sleep(1200);
      const them = await seeOther(p, q.character.name);
      await p.send({ kind: 'pvp', op: 1, a: them.slot });
      await q.waitFor('s.social.duelOffer', 15_000);
      await stores(q, (d) => d.social.answerDuel(true));
      await Promise.all([p, q].map((h) => h.waitFor('s.social.pk.duelPhase === 3', 20_000)));
      [AT.x, AT.z] = [GROUND.x, GROUND.z];
      return { them, me: await seeOther(q, p.character.name) };
    },
  };
  return k;
}

/**
 * The flow of one class. `needs` is a skill key that only the class's branches have; `steps(c, k)` runs the steps with
 * the kit above.
 */
export function classFx({ cls, title, needs, steps }) {
  return {
    title,
    async run(c) {
      if (row(needs) < 0) {
        c.gap('The branch skills are not in content', 'nothing to draw');
        return;
      }
      await steps(c, kit(c, cls));
    },
  };
}
