// The Warden's branch mechanics as a player sees them (docs/content/skill-effects.md §4.9, issue #403): Debt written,
// growing, lapsing and collected; Debt on the hero; fire lines of the hero's own, a stranger's and an enemy's, crossed and
// taken up; Keep the Door, its free time and its shove; the waves; and sixty lines in view. Frames of each as JPEG, and the
// step's report names them.
//
//   pnpm e2e warden-fx --out .local/warden-fx
//   E2E_PHONE=1 pnpm e2e warden-fx --out .local/warden-fx-phone      844x390 with touch
//
// E2E_MESHFIGS=0|1: the figures raymarched or as meshes (`?meshfigs=`). E2E_GRAPHICS=low|high. E2E_ONLY picks steps.
// It needs the branch skills in content (`debt_cut`, `keep_door`, ...).
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { spawn } from '../lib/audio.mjs';
import { seeOther, stores } from '../lib/page.mjs';
import { ROOT, sleep } from '../lib/stack.mjs';

const PHONE = process.env.E2E_PHONE === '1';
const SCREEN = PHONE ? { width: 844, height: 390, touch: true, dpr: 2 } : { width: 1280, height: 720 };
const MESH = process.env.E2E_MESHFIGS;
/** Open ground, a field apart for each step: the last step's monsters stay behind. */
const GROUND = { x: -36, z: -64 };
const AT = { ...GROUND };
const PLACED = 50;
const FOE = process.env.E2E_FOE ?? 'sproutling';

const SKILLS = JSON.parse(readFileSync(join(ROOT, 'content/skills.json'), 'utf8'));
const row = (key) => SKILLS.findIndex((s) => s.id === key);
const params = (key) => SKILLS[row(key)]?.params ?? {};
/** Node of a skill in its class's tree: four a skill, in the order of the rows (`class_tree`). */
const node = (key) => SKILLS.filter((s) => s.class === 'warden').findIndex((s) => s.id === key) * 4;

export default {
  title: "The Warden's branch mechanics: Debt, fire lines, Keep the Door and the waves, in pictures.",
  async run(c) {
    if (row('debt_cut') < 0) {
      c.gap('The branch skills are not in content', 'nothing to draw');
      return;
    }
    let p;
    /** A Ledger who borrows Pyre Line from the Oath. */
    const ledgerWithFire = async (who) => {
      await who.dbg((d) => d.stores().economy.chooseBranches({ main: 1, second: 2 }));
      await sleep(600);
      for (const k of ['debt_cut', 'debt_cut', 'debt_cut', 'debt_cut', 'reaping', 'whirl', 'call_in', 'pyreline']) {
        await who.dbg((d, n) => d.stores().economy.learnSkill(n), node(k));
        await sleep(200);
      }
    };
    /** A finished level 60 Warden of `name` (the debug kit's builds), without gear. */
    const build = async (name, who = p) => {
      await c.debug.op(who.id, 'build', { build: name });
      await sleep(900);
    };
    const bar = async (slot, key, who = p) => {
      await who.dbg((d, [s, id]) => d.stores().economy.setBar(s, id), [slot, row(key)]);
      await sleep(220);
    };
    /** Room on the bar for what comes: builders of slot 0 on the target until the Resolve is there. */
    const fill = async (least, who = p) => {
      for (let i = 0; i < 16 && (await who.snap()).hud.mana < least; i++) {
        if (who === p) {
          // The last one may have fallen.
          const at = await p.probe();
          const far = (e) => (e.x - at.x) ** 2 + (e.z - at.z) ** 2;
          const near = at.mobs.filter((e) => e.kind === 'monster' && far(e) < 64).sort((a, b) => far(a) - far(b))[0];
          if (near) await p.target(near.slot);
        }
        await who.cast(0);
        await sleep(620);
      }
      await c.debug.op(who.id, 'clearCooldowns');
    };
    const ready = () => c.debug.op(p.id, 'clearCooldowns');
    const home = async () => {
      await c.debug.op(p.id, 'teleport', AT);
      await sleep(500);
      const at = await p.probe();
      [AT.x, AT.z] = [Math.round(at.x), Math.round(at.z)];
    };
    /** The next clean field. */
    let field = 0;
    const FIELDS = (process.env.E2E_FIELDS ?? '-100:-64,-36:-130,-100:-130,60:-120,120:-60,-160:-60,-150:-130,-36:-160')
      .split(',')
      .map((f) => f.split(':').map(Number));
    const next = async () => {
      [AT.x, AT.z] = FIELDS[field++ % FIELDS.length];
      await home();
      await sleep(600);
    };
    /**
     * The build `name` with a full bar, on clean ground. The Wall fills it: the key passives of the other two take what
     * their builders give.
     */
    const charged = async (name) => {
      [AT.x, AT.z] = [60, -160];
      await home();
      await sleep(600);
      await mob(1.6, 0, { rank: 2 });
      await build('warden-wall');
      await fill(95);
      await build(name);
      await next();
    };
    /** Frames of `act` at `times` (ms after it began), as files of the report. */
    const film = async (name, times, act, who = p) => {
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
    };
    const cast = (slot) => p.cast(slot);
    const hero = async (name) => {
      const h = await c.newPlayer({
        name,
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
          // East is to the right, so what is cast that way is not under the hotbar.
          d.camera(0.75, far, 0.12);
        },
        PHONE ? 11 : 12,
      );
      if (process.env.E2E_GRAPHICS) await h.dbg((d, g) => d.graphics(g), process.env.E2E_GRAPHICS);
      return h;
    };
    const mob = (dx, dz, fields = {}) =>
      spawn(c, p, { monster: FOE, rank: 1, level: 60, x: AT.x + dx, z: AT.z + dz, ...fields });

    await c.step('A level 60 Warden in god mode on open ground', async () => {
      p = await hero('Aria');
      await c.debug.op(p.id, 'god', { on: true });
      await build('warden-ledger');
      await next();
      return `${SCREEN.width}x${SCREEN.height}, meshfigs ${MESH ?? 'default'}`;
    });

    await c.step('Debt: written, at five, at ten, about to lapse', async () => {
      await bar(0, 'debt_cut');
      const m = await mob(2, 0);
      await p.target(m.slot);
      const out = [];
      for (const n of [3, 5, 10]) {
        await p.dbg((d, [slot, k]) => d.tally([[slot, k, false]]), [m.slot, n]);
        out.push(await film(`debt-${n}`, [300], () => sleep(50)));
      }
      await p.dbg((d, slot) => d.tally([[slot, 7, true]]), m.slot);
      out.push(await film('debt-fading', [200, 420], () => sleep(50)));
      await p.dbg((d) => d.tally(null));
      out.push(await film('debt-cut', [120, 300, 450, 700], () => cast(0)));
      return out.join(', ');
    });

    await c.step('Debt: six debtors, then a wide collection', async () => {
      await charged('warden-ledger');
      await bar(1, 'whirl');
      await bar(2, 'reaping');
      for (let i = 0; i < 5; i++) await mob(1.6 * Math.cos(i * 1.25), 1.6 * Math.sin(i * 1.25));
      for (let i = 0; i < 4; i++) {
        await ready();
        await cast(0);
        await sleep(450);
      }
      await cast(1);
      await sleep(1500);
      // A second tap ends it: it would eat what the strokes give.
      await cast(1);
      await sleep(400);
      for (let i = 0; i < 2; i++) {
        await ready();
        await cast(0);
        await sleep(450);
      }
      await ready();
      const a = await film('debtors', [200], () => sleep(50));
      const b = await film('reaping', [250, 400, 550, 750], () => cast(2));
      return `${a}, ${b}`;
    });

    await c.step('Debt: Call It In comes back, Page-Ripper', async () => {
      await next();
      await bar(1, 'call_in');
      await bar(2, 'page_ripper');
      const m = await mob(4, 0, { rank: 2 });
      await p.target(m.slot);
      for (let i = 0; i < 7; i++) {
        await ready();
        await cast(0);
        await sleep(620);
      }
      await ready();
      const a = await film('call-in', [80, 200, 350, 600, 900], () => cast(1));
      for (let i = 0; i < 3; i++) {
        await cast(0);
        await sleep(620);
      }
      const b = await film('page-ripper', [250, 450, 650, 950], () => cast(2));
      return `${a}, ${b}`;
    });

    await c.step('Debt on the hero', async () => {
      const m = (await p.probe()).mobs.find((e) => e.kind === 'monster');
      const slot = m?.slot ?? 1;
      await p.dbg(
        (d, s) =>
          d.tally(
            [],
            [
              [s, 4, false],
              [1, 10, false],
              [2, 6, true],
            ],
          ),
        slot,
      );
      const out = await film('debt-on-me', [400], () => sleep(50));
      await p.dbg((d) => d.tally(null));
      return out;
    });

    await c.step('Fire lines: drawn, crossed, dragged over, burning down', async () => {
      await charged('warden-cinder');
      await bar(0, 'cinderstroke');
      await bar(1, 'pyreline');
      await bar(2, 'hauling');
      const m = await mob(6, 0.5);
      await p.target(m.slot);
      const a = await film('line', [200, 450, 700, 1500], () => cast(1));
      await ready();
      const b = await film('haul', [300, 500, 650, 850], () => cast(2));
      await ready();
      await cast(1);
      await sleep(500);
      await ready();
      await cast(1);
      const d = await film('three-lines', [600], () => sleep(50));
      const e = await film('burning-down', [6200, 6900, 7300], () => sleep(50));
      return [a, b, d, e].join(', ');
    });

    await c.step('Take Up the Fire, and large waves; the brand and small ones', async () => {
      await charged('warden-cinder');
      await bar(2, 'take_fire');
      const m = await mob(7, 0, { rank: 2 });
      await p.target(m.slot);
      await ready();
      await cast(1);
      await sleep(600);
      await ready();
      await cast(1);
      await sleep(600);
      const a = await film('take-up', [80, 200, 350, 700], () => cast(2));
      await p.target(m.slot);
      await sleep(300);
      const b = await film('wave-large', [200, 300, 400, 550, 800], () => cast(0));
      await bar(2, 'brand');
      await cast(2);
      await sleep(700);
      await cast(0);
      await sleep(700);
      await cast(0);
      await sleep(700);
      const d = await film('wave-small', [200, 300, 400, 550], () => cast(0));
      return [a, b, d].join(', ');
    });

    await c.step('Keep the Door: the free time, held, and its shove', async () => {
      await next();
      await build('warden-wall');
      await bar(1, 'keep_door');
      await c.debug.op(p.id, 'god', { on: false });
      const foes = [];
      for (let i = 0; i < 4; i++) foes.push(await mob(2.2, i - 1.5, { level: 40 }));
      await p.target(foes[1].slot);
      await fill(60);
      const a = await film('door', [120, 500, 1100, 1900, 2450, 2600, 2750, 2950], () => cast(1));
      await c.debug.op(p.id, 'god', { on: true });
      return a;
    });

    await c.step('Keep the Door: a telegraphed blow caught in the free time', async () => {
      await next();
      await build('warden-wall');
      await bar(1, 'keep_door');
      await c.debug.op(p.id, 'god', { on: false });
      const foe = await mob(1.8, 0, { monster: 'cragling', rank: 2, level: 30 });
      await p.target(foe.slot);
      await ready();
      const files = [];
      // Once with room on the bar, which shows what a catch gives back; then once on a full one, for the picture.
      for (let tries = 0; tries < 9; tries++) {
        const full = files.length > 0;
        await c.debug.op(p.id, 'heal');
        await ready();
        // A special has begun (`Meta` action 3): the cragling's slam lands 1.1 s on.
        const until = Date.now() + 15_000;
        while (Date.now() < until) {
          const m = (await p.probe()).mobs.find((e) => e.slot === foe.slot);
          if (m && m.action >= 3) break;
          // What a catch gives back shows only on a bar that is not full.
          if (!full && (await p.snap()).hud.mana > 65) {
            // Holding the door is what spends it here.
            await ready();
            await cast(1);
            await sleep(2700);
            await ready();
          }
          await sleep(25);
        }
        await sleep(250);
        const before = (await p.snap()).hud.mana;
        const shots = await film(full ? 'door-caught-full' : `door-caught-${tries}`, [200, 400, 600, 800, 1000], () =>
          cast(1),
        );
        const after = (await p.snap()).hud.mana;
        if (full) {
          files.push(`${shots} (Resolve ${before} → ${after})`);
          break;
        }
        if (after > before + 8) files.push(`${shots} (Resolve ${before} → ${after})`);
        // The brace has run out: a second tap would end it.
        await sleep(2200);
      }
      await c.debug.op(p.id, 'god', { on: true });
      c.assert(files.length > 0, 'no blow was caught in nine tries');
      return files.join(', ');
    });

    await c.step('Two players in a duel: Debt and a fire line as the other one sees them', async ({ shot }) => {
      const q = await hero('Bryn');
      await ledgerWithFire(q);
      await bar(0, 'debt_cut', q);
      await c.debug.op(p.id, 'god', { on: false });
      await c.debug.op(p.id, 'teleport', { x: GROUND.x, z: GROUND.z });
      await c.debug.op(q.id, 'teleport', { x: GROUND.x + 2, z: GROUND.z });
      await sleep(1200);
      const them = await seeOther(p, q.character.name);
      await p.send({ kind: 'pvp', op: 1, a: them.slot });
      await q.waitFor('s.social.duelOffer', 15_000);
      await stores(q, (d) => d.social.answerDuel(true));
      await Promise.all([p, q].map((h) => h.waitFor('s.social.pk.duelPhase === 3', 20_000)));
      const me = await seeOther(q, p.character.name);
      await q.target(me.slot);
      await c.debug.op(q.id, 'clearCooldowns');
      for (let i = 0; i < 4; i++) {
        await q.cast(0);
        await sleep(650);
        await c.debug.op(p.id, 'heal');
      }
      await shot(q, 'writer');
      const a = await film('victim', [100], () => sleep(50));
      await bar(1, 'pyreline', q);
      await c.debug.op(q.id, 'clearCooldowns');
      await fill(45, q);
      const b = await film('enemy-line', [500, 900], () => q.cast(1));
      await q.close();
      return `${a}, ${b}`;
    });

    await c.step("Whose fire it is: the hero's, a stranger's, an enemy's; then sixty lines", async () => {
      await next();
      await p.dbg((d) => d.crowd(20));
      const skill = row('pyreline');
      const width = Math.round((params('pyreline').lineWidth ?? 0.5) * 10);
      const value = (no) => (((params('pyreline').lineDur ?? 8) * 20) | (no << 16) | (1 << 18) | (width << 21)) >>> 0;
      const line = (actor, no, x, z, a, b) => ({ kind: PLACED, actor, other: skill, x, z, a, b, value: value(no) });
      const own = await p.dbg((d) => d.probe().ownId ?? 0);
      const at = await p.probe();
      // An enemy is somebody whose blow the hero just took.
      const blow = { kind: 1, actor: 90, other: own, x: at.x, z: at.z, a: 1, value: 1 };
      const three = [
        blow,
        line(own, 0, at.x - 3.5, at.z - 1.8, at.x + 3, at.z - 1.8),
        line(91, 0, at.x - 3.5, at.z + 0.9, at.x + 3, at.z + 0.9),
        line(90, 0, at.x - 3.5, at.z + 2.8, at.x + 3, at.z + 2.8),
      ];
      const a = await film('whose', [500, 900], () => p.dbg((d, l) => d.zoneEvents(l), three));
      const many = [blow];
      for (let i = 0; i < 60; i++) {
        const t = i * 2.4;
        const r = 3 + (i % 6) * 2.4;
        const [x, z] = [at.x + Math.cos(t) * r, at.z + Math.sin(t) * r];
        const who = i < 3 ? own : 90 + (i >> 2);
        many.push(line(who, i < 3 ? i : i & 3, x, z, x + Math.cos(t * 1.7) * 6, z + Math.sin(t * 1.7) * 6));
      }
      const b = await film('sixty', [500, 1200], () => p.dbg((d, l) => d.zoneEvents(l), many));
      await p.dbg((d) => d.crowd(0));
      return `${a}, ${b}`;
    });

    await c.step('Avalanche, and the icons of the skill panel', async ({ shot }) => {
      const q = await hero('Corin');
      await build('warden-cinder', q);
      await bar(0, 'avalanche', q);
      await c.debug.op(q.id, 'teleport', { x: -100, z: -64 });
      await sleep(1200);
      await c.debug.op(q.id, 'clearCooldowns');
      await c.debug.op(q.id, 'heal');
      const a = await film('avalanche', [300, 600, 900, 1300, 1700], () => q.cast(0), q);
      await q.openPanel('skills');
      await sleep(600);
      await shot(q, 'skill-panel');
      await q.page.locator('[data-testid=panel-skills] [data-tab=branch]').click();
      await sleep(400);
      await shot(q, 'branches');
      await q.close();
      return a;
    });
  },
};
