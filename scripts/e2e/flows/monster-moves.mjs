// Monster moves frame by frame, for pictures of a special's wind-up, middle and end: a god-mode hero on open ground, one
// monster at a time, and a screencast of each take with what the page knew at each frame.
//
//   pnpm e2e monster-moves --out .local/moves
//
// E2E_MOVES: `monster[:rank][:take+take]`, comma-separated (default: the Bristlehog, then its elite). Takes: `hit` (the
// hero stands still, 7 m off), `miss` (it steps out of the lane), `near` (it stands in reach, 1.8 m off), `dodge` (near,
// then it walks out), `still` (5 m off from a monster that has noticed nobody), `end` (near, and the hero kills it). E2E_PHONE=1: 844x390 with touch. E2E_HUD=1 keeps the HUD, which is hidden otherwise.
// A take is a folder of JPEG frames and `<take>.jpg`, a strip of them over the move (needs ffmpeg), each frame cut
// around the fight. `frames.json` has the times and the monster's state.
import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { spawn } from '../lib/audio.mjs';
import { sleep } from '../lib/stack.mjs';

const PHONE = process.env.E2E_PHONE === '1';
const SCREEN = PHONE ? { width: 844, height: 390, touch: true } : { width: 1280, height: 720 };
const MOVES = (process.env.E2E_MOVES ?? 'bristlehog:0:hit+miss+near+dodge,bristlehog:1:miss+near')
  .split(',')
  .map((s) => {
    const [monster, rank = '0', takes = 'miss'] = s.split(':');
    return { monster, rank: Number(rank), takes: takes.split('+') };
  });
const HUD = process.env.E2E_HUD === '1';
const AT = { x: -36, z: -64 };
const SPECIAL = 3;
const DEATH = 5;
const CROP = PHONE ? [640, 360] : [960, 540];

/** In the page: logs the monster nearest the hero at every frame until `__moves.stop()`. */
const LOG = () => {
  const log = [];
  let on = true;
  const tick = () => {
    if (!on) return;
    const s = globalThis.__debug.probe();
    const m = s.mobs
      .filter((e) => e.kind === 'monster')
      .sort((a, b) => Math.hypot(a.x - s.x, a.z - s.z) - Math.hypot(b.x - s.x, b.z - s.z))[0];
    log.push({
      t: performance.timeOrigin + performance.now(),
      hero: [s.x, s.z],
      at: m ? [m.x, m.z] : null,
      action: m?.action ?? 0,
      actionT: m?.actionT ?? 0,
      sx: m?.sx ?? 0,
      sy: m?.sy ?? 0,
    });
    globalThis.requestAnimationFrame(tick);
  };
  globalThis.requestAnimationFrame(tick);
  globalThis.__moves = {
    stop: () => {
      on = false;
      return log;
    },
  };
};

export default {
  title: "Monster moves frame by frame: each special's wind-up, middle and end.",
  async run(c) {
    const root = c.report.dir;
    let p;
    await c.step('A level 60 hero in god mode on open ground at noon', async () => {
      p = await c.newPlayer({ name: 'Aria', preset: 'lvl60-tier3', screen: SCREEN });
      await c.debug.op(p.id, 'god', { on: true });
      await p.dbg((d) => d.pinHour(12));
      if (!HUD) {
        await p.page.addStyleTag({ content: '#app,#plates,#floaters,#toast-top{visibility:hidden!important}' });
        await p.dbg((d) => d.minimap(false));
      }
      return `${SCREEN.width}x${SCREEN.height}`;
    });

    /** Records until the move and its end are over, and returns the frames with their times. */
    const record = async (dir, act) => {
      rmSync(dir, { recursive: true, force: true });
      mkdirSync(dir, { recursive: true });
      const frames = [];
      const cdp = await p.context.newCDPSession(p.page);
      cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
        cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {});
        frames.push({ t: metadata.timestamp * 1000, data });
      });
      await p.page.evaluate(LOG);
      await cdp.send('Page.startScreencast', { format: 'jpeg', quality: 88, maxWidth: 1280, maxHeight: 720 });
      try {
        await act();
      } finally {
        await cdp.send('Page.stopScreencast').catch(() => {});
      }
      const log = await p.page.evaluate(() => globalThis.__moves.stop());
      await cdp.detach().catch(() => {});
      return { frames, log };
    };

    for (const { monster, rank, takes } of MOVES) {
      for (const take of takes) {
        const name = `${monster}${rank ? `-r${rank}` : ''}-${take}`;
        await c.step(`${monster}, rank ${rank}: ${take}`, async ({ shot }) => {
          const near = take === 'near' || take === 'dodge' || take === 'end';
          const off = near ? 1.8 : take === 'still' ? 5 : 7;
          await c.debug.op(p.id, 'teleport', AT);
          await sleep(1200);
          await p.dbg((d, a) => d.camera(0.62, a, 0), near ? 9 : 14);
          const mob = await spawn(c, p, { monster, rank, level: 6, x: AT.x + off, z: AT.z });
          const now = async () => (await p.probe()).mobs.find((m) => m.slot === mob.slot);
          const kill = async (i) => {
            await c.debug.op(p.id, 'clearCooldowns');
            await p.target(mob.slot);
            await p.cast(i % 2);
          };
          const { frames, log } = await record(join(root, name), async () => {
            if (take === 'still') return sleep(3800);
            if (take === 'end') {
              for (let i = 0; i < 40 && (await now()); i++) {
                await kill(i);
                await sleep(200);
              }
              return sleep(1800);
            }
            // The monster walks up between its moves: the hero is put back at the distance the move needs.
            const until = Date.now() + 45_000;
            let m = await now();
            while (m && m.action < SPECIAL) {
              if (Date.now() > until) throw new Error(`${monster} never began a special`);
              const at = await p.probe();
              const d = Math.hypot(m.x - at.x, m.z - at.z);
              if (!near && d < 4.5) {
                await c.debug.op(p.id, 'teleport', { x: Math.round(m.x - off), z: Math.round(m.z) });
                await sleep(500);
              }
              await sleep(30);
              m = await now();
            }
            if (!m) throw new Error(`${monster} is gone`);
            const at = await p.probe();
            if (take === 'miss') {
              await sleep(250);
              await p.moveTo(at.x, at.z + 3.5);
            } else if (take === 'dodge') {
              await sleep(120);
              await p.moveTo(at.x - 4.5, at.z + 0.5);
            }
            await sleep(3800);
          });
          await shot(p, name);
          // The first frame of the move that was filmed: the last time a special began.
          const i0 =
            take === 'still' ? 0 : log.findIndex((s) => (take === 'end' ? s.action === DEATH : s.action >= SPECIAL));
          if (i0 < 0) throw new Error(`${monster}: the move was not seen`);
          const t0 = log[i0].t;
          const kept = frames.filter((f) => f.t >= t0 - 250 && f.t <= t0 + 3600);
          kept.forEach((f, i) => {
            f.file = `${String(i).padStart(4, '0')}.jpg`;
            writeFileSync(join(root, name, f.file), Buffer.from(f.data, 'base64'));
          });
          const state = (t) => log.reduce((b, s) => (Math.abs(s.t - t) < Math.abs(b.t - t) ? s : b), log[i0]);
          const rows = kept.map((f) => ({ file: f.file, ms: Math.round(f.t - t0), ...state(f.t), t: undefined }));
          writeFileSync(join(root, name, 'frames.json'), JSON.stringify(rows, null, 1));
          strip(root, name, rows);
          // Out of the way of the next take.
          for (let i = 0; i < 40 && (await now()); i++) {
            await kill(i);
            await sleep(400);
          }
          const speed = log
            .slice(i0)
            .reduce((v, s, i, a) => {
              const b = a[i - 6];
              if (!b?.at || !s.at) return v;
              return Math.max(v, Math.hypot(s.at[0] - b.at[0], s.at[1] - b.at[1]) / ((s.t - b.t) / 1000));
            }, 0)
            .toFixed(1);
          return `${kept.length} frames, top speed ${speed} m/s`;
        });
      }
    }
  },
};

/** Sixteen frames over the move, cut around the middle of the fight, with the milliseconds since it began in order. */
function strip(root, name, rows) {
  const want = PICKS.map((ms) => rows.reduce((b, r) => (Math.abs(r.ms - ms) < Math.abs(b.ms - ms) ? r : b), rows[0]));
  const list = join(root, name, 'strip.txt');
  writeFileSync(list, want.map((r) => `file '${r.file}'\nduration 1`).join('\n'));
  const xs = want.filter((r) => r.sx > 0).map((r) => r.sx);
  const ys = want.filter((r) => r.sx > 0).map((r) => r.sy);
  const mid = (v, or) => (v.length ? (Math.min(...v) + Math.max(...v)) / 2 : or);
  const [w, h] = CROP;
  const x = Math.round(Math.max(0, Math.min(SCREEN.width - w, mid(xs, SCREEN.width / 2) - w / 2)));
  const y = Math.round(Math.max(0, Math.min(SCREEN.height - h, mid(ys, SCREEN.height / 2) - h / 2)));
  const vf = `scale=${SCREEN.width}:${SCREEN.height},crop=${w}:${h}:${x}:${y},scale=480:-1,tile=4x4:padding=4`;
  const args = ['-y', '-loglevel', 'error', '-f', 'concat', '-i', list, '-vf', vf, '-frames:v', '1', '-q:v', '3'];
  try {
    execFileSync('ffmpeg', [...args, join(root, `${name}.jpg`)]);
  } catch (e) {
    console.log(`no strip (${e.message.split('\n')[0]})`);
  }
}
const PICKS = [-60, 120, 350, 600, 760, 850, 950, 1050, 1150, 1300, 1450, 1600, 1800, 2100, 2600, 3200];
