// A class's branch mechanics as a player sees them, in pictures (docs/content/skill-effects.md §4.9 to §4.11): what every
// such flow shares. The class is a parameter: flows/<class>-fx.mjs gives its steps.
//
//   pnpm e2e <class>-fx --out .local/<class>-fx
//   E2E_PHONE=1 pnpm e2e <class>-fx --out .local/<class>-fx-phone      844x390 with touch
//
// E2E_MESHFIGS=0|1: the figures raymarched or as meshes (`?meshfigs=`). E2E_GRAPHICS=low|high. E2E_ONLY picks steps.
// E2E_FOE: the monster the steps use. E2E_FIELDS: `x:z,x:z`, the clean fields in turn.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { spawn } from './audio.mjs';
import { seeOther, stores } from './page.mjs';
import { ROOT, sleep } from './stack.mjs';

const PHONE = process.env.E2E_PHONE === '1';
const SCREEN = PHONE ? { width: 844, height: 390, touch: true, dpr: 2 } : { width: 1280, height: 720 };
const MESH = process.env.E2E_MESHFIGS;
const FOE = process.env.E2E_FOE ?? 'sproutling';
/** Open ground, a field apart for each step: the last step's monsters stay behind. */
const GROUND = { x: -36, z: -64 };
const FIELDS = (process.env.E2E_FIELDS ?? '-100:-64,-36:-130,-100:-130,60:-120,120:-60,-160:-60,-150:-130,-36:-160')
  .split(',')
  .map((f) => f.split(':').map(Number));
/** The zone event of a placed mark (`ZoneEventKind::Placed`). */
export const PLACED = 50;

const SKILLS = JSON.parse(readFileSync(join(ROOT, 'content/skills.json'), 'utf8'));

/** The content rows of the skills as a class's flow looks them up (flows/<class>-fx.mjs, lib/class-video/kit.mjs). */
export function skillRows(cls) {
  const row = (key) => SKILLS.findIndex((s) => s.id === key);
  return {
    row,
    params: (key) => SKILLS[row(key)]?.params ?? {},
    /** Node of a skill in the class's tree: four a skill, in the order of the rows (`class_tree`). */
    node: (key) => SKILLS.filter((s) => s.class === cls).findIndex((s) => s.id === key) * 4,
  };
}

/**
 * The flow of one class.
 *
 * - `cls`: its content key. `requires`: a skill key without which there is nothing to draw.
 * - `filler`: the build whose slot 0 fills the resource fastest, for `charged`; left out, the build itself.
 * - `steps(c, k)`: the flow's steps. `k` is the kit below; `k.start(build)` makes `k.p`, the hero in god mode.
 */
export function classFx({ cls, title, requires, filler, steps }) {
  const { row, params, node } = skillRows(cls);
  return {
    title,
    async run(c) {
      if (row(requires) < 0) {
        c.gap('The branch skills are not in content', 'nothing to draw');
        return;
      }
      const at = { ...GROUND };
      let field = 0;
      const k = {
        p: null,
        at,
        phone: PHONE,
        screen: SCREEN,
        ground: GROUND,
        row,
        params,
        node,
        /** A finished level 60 hero of the build `name` (the debug kit's), without gear. */
        async build(name, who = k.p) {
          await c.debug.op(who.id, 'build', { build: name });
          await sleep(900);
        },
        /** The skill `key` on bar slot `slot`. */
        async bar(slot, key, who = k.p) {
          await who.dbg((d, [s, id]) => d.stores().economy.setBar(s, id), [slot, row(key)]);
          await sleep(220);
        },
        /** Whether a hero that targets walks up and attacks, as after a click. A class that fights from afar turns it off. */
        pursue: true,
        /** Casts of slot `slot` at the nearest monster until the resource is at `least`. */
        async fill(least, who = k.p, slot = 0) {
          for (let i = 0; i < 16 && (await who.snap()).hud.mana < least; i++) {
            if (who === k.p) {
              // The last one may have fallen.
              const me = await who.probe();
              const far = (e) => (e.x - me.x) ** 2 + (e.z - me.z) ** 2;
              const near = me.mobs
                .filter((e) => e.kind === 'monster' && far(e) < 64)
                .sort((a, b) => far(a) - far(b))[0];
              if (near) await who.target(near.slot, k.pursue);
            }
            await who.cast(slot);
            await sleep(620);
          }
          await c.debug.op(who.id, 'clearCooldowns');
        },
        ready: (who = k.p) => c.debug.op(who.id, 'clearCooldowns'),
        /** `k.p` and `q` side by side on the start ground, in a duel with each other: the foe's row each of them sees. */
        async duel(q) {
          await c.debug.op(k.p.id, 'teleport', GROUND);
          await c.debug.op(q.id, 'teleport', { x: GROUND.x + 2, z: GROUND.z });
          await sleep(1200);
          const them = await seeOther(k.p, q.character.name);
          await k.p.send({ kind: 'pvp', op: 1, a: them.slot });
          await q.waitFor('s.social.duelOffer', 15_000);
          await stores(q, (d) => d.social.answerDuel(true));
          await Promise.all([k.p, q].map((h) => h.waitFor('s.social.pk.duelPhase === 3', 20_000)));
          [at.x, at.z] = [GROUND.x, GROUND.z];
          return { them, me: await seeOther(q, k.p.character.name) };
        },
        cast: (slot, who = k.p) => who.cast(slot),
        async home() {
          await c.debug.op(k.p.id, 'teleport', at);
          await sleep(500);
          const me = await k.p.probe();
          [at.x, at.z] = [Math.round(me.x), Math.round(me.z)];
        },
        /** To `x`, `z`. */
        async go(x, z) {
          [at.x, at.z] = [x, z];
          await k.home();
          await sleep(600);
        },
        /** The next clean field. */
        async next() {
          await k.go(...FIELDS[field++ % FIELDS.length]);
        },
        /** The build `name` with at least `least` of its resource, on clean ground. */
        async charged(name, least = 95) {
          [at.x, at.z] = [60, -160];
          await k.home();
          await sleep(600);
          await k.mob(1.6, 0, { rank: 2 });
          await k.build(filler ?? name);
          await k.fill(least);
          if (filler) await k.build(name);
          await k.next();
        },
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
        /** A level 60 player of the class, without gear (the foes outlast the pictures), noon, camera set. */
        async hero(name) {
          const h = await c.newPlayer({
            name,
            screen: SCREEN,
            query: `${MESH === undefined ? '' : `&meshfigs=${MESH}`}${PHONE ? '&touch=1' : ''}`,
            cls,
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
          return h;
        },
        /** A monster `(dx, dz)` from where the step stands. */
        mob: (dx, dz, fields = {}) =>
          spawn(c, k.p, { monster: FOE, rank: 1, level: 60, x: at.x + dx, z: at.z + dz, ...fields }),
        /** The first step: `k.p`, in god mode, of `build`, on the first field. */
        async start(build) {
          await c.step(`A level 60 ${cls} in god mode on open ground`, async () => {
            k.p = await k.hero('Aria');
            await c.debug.op(k.p.id, 'god', { on: true });
            await k.build(build);
            await k.next();
            return `${SCREEN.width}x${SCREEN.height}, meshfigs ${MESH ?? 'default'}`;
          });
        },
      };
      await steps(c, k);
    },
  };
}
