// Does the own hero stutter (docs/specs/mmo.md §9.3, docs/performance.md "The own hero")? A level 30 hero runs back and
// forth, turns all the time on its mount, and mashes Space standing and running, first on the local link and then with
// the debug kit's slow link (`__debug.net('lag')`, 20 and 100 ms more round trip, a quarter of it as jitter each way). In the
// page every frame reads where the hero is drawn. Per scene: the prediction's corrections, how far the drawn hero went
// against its run or its roll, and the largest such step in one frame. Results to `own-hero.json`.
//   OWN_MS=15000 (one scene)  OWN_LAGS=0,20,100  OWN_STRICT=0 (only measure: a build from before the fix)
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const MS = Number(process.env.OWN_MS ?? 15_000);
const LAGS = (process.env.OWN_LAGS ?? '0,20,100').split(',').map(Number);
const STRICT = process.env.OWN_STRICT !== '0';
const PRESS_MS = 150;
const START = { x: 90, z: 60 };
const LEG_MS = 1500;

/** In the page: the drawn hero each frame, along the way it means to go (`dir`, world x and z; null: not read). */
function startProbe(running) {
  const g = /** @type {any} */ (globalThis);
  const s = (g.__own = {
    running,
    dir: null,
    since: 0,
    back: 0,
    worst: 0,
    path: 0,
    frames: 0,
    run: 0,
    uneven: 0,
    on: true,
    at: 0,
    last: null,
  });
  const frame = (now) => {
    if (!s.on) return;
    g.requestAnimationFrame(frame);
    const p = g.__debug.probe();
    if (s.last) {
      const dx = p.x - s.last[0];
      const dz = p.z - s.last[1];
      s.path += Math.hypot(dx, dz);
      s.frames++;
      // Not just after a turn: the hero still comes round there.
      if (s.dir && now - s.since > 350) {
        // A step a third longer or shorter than the frame's share of the run is a stutter.
        if (s.running) {
          const want = (p.moveSpeed * (now - s.at)) / 1000;
          s.run++;
          if (Math.abs(Math.hypot(dx, dz) - want) > want / 3) s.uneven++;
        }
        const along = dx * s.dir[0] + dz * s.dir[1];
        if (along < -0.01) {
          s.back -= along;
          s.worst = Math.max(s.worst, -along);
        }
      }
    }
    s.last = [p.x, p.z];
    s.at = now;
  };
  g.requestAnimationFrame(frame);
}

export default {
  title: 'The own hero runs and rolls without rubber-banding, on the local link and on a slow one.',
  async run(c) {
    const out = { ms: MS, rows: [] };
    let p;
    /** Screen right in world x and z (`evade` in mmo-zone.ts). */
    let right;

    await c.step('A level 30 hero with a mount on open ground', async ({ shot }) => {
      p = await c.newPlayer({ name: 'Run', preset: 'lvl30-geared' });
      await c.debug.op(p.id, 'god', { on: true });
      await c.debug.op(p.id, 'giveItem', { base: 'paper_steed', rarity: 2, equip: true });
      await c.debug.op(p.id, 'teleport', START);
      await c.sleep(2500);
      const { yaw } = await p.probe();
      right = [Math.cos(yaw), -Math.sin(yaw)];
      await shot(p, 'start');
    });

    const keys = () => p.page.keyboard;
    const aim = (dir) =>
      p.page.evaluate((d) => {
        const s = /** @type {any} */ (globalThis).__own;
        s.dir = d;
        s.since = globalThis.performance.now();
      }, dir);
    /** Right and left, a leg each, until `end`. */
    const legs = async (end) => {
      for (let i = 0; Date.now() < end; i++) {
        const key = i % 2 ? 'KeyA' : 'KeyD';
        await keys().down(key);
        await aim(i % 2 ? [-right[0], -right[1]] : right);
        await c.sleep(Math.min(LEG_MS, Math.max(end - Date.now(), 0)));
        await aim(null);
        await keys().up(key);
      }
    };
    /** Eight ways round, a new one every 200 ms. */
    const circle = async (end) => {
      const round = ['KeyW', 'KeyD', 'KeyS', 'KeyA'];
      let i = 0;
      await keys().down(round[0]);
      while (Date.now() < end) {
        await keys().down(round[(i + 1) % 4]);
        await c.sleep(200);
        await keys().up(round[i % 4]);
        await c.sleep(200);
        i++;
      }
      await keys().up(round[i % 4]);
    };
    const mash = async (end) => {
      while (Date.now() < end) {
        await keys().press('Space');
        await c.sleep(PRESS_MS);
      }
    };
    const SCENES = [
      ['running back and forth', (end) => legs(end)],
      ['running in a circle', (end) => circle(end)],
      // Facing right since the last leg: the rolls go that way.
      ['standing, mashing Space', (end) => mash(end), true],
      ['running, mashing Space', (end) => Promise.all([legs(end), mash(end)])],
    ];

    for (const lag of LAGS) {
      for (const [scene, play, stand] of SCENES) {
        await c.step(`${scene}, ${lag ? `${lag} ms slower` : 'the local link'}`, async () => {
          await p.dbg((d, ms) => d.net('lag', ms), lag);
          await c.debug.op(p.id, 'clearCooldowns', {});
          // Each scene from the same open ground: the last one may have ended by a wall.
          await c.debug.op(p.id, 'teleport', START);
          if (stand) {
            await keys().down('KeyD');
            await c.sleep(400);
            await keys().up('KeyD');
          }
          // The input lead settles on the new link.
          await c.sleep(6000);
          const a = await p.probe();
          await p.page.evaluate(startProbe, scene === 'running back and forth');
          await aim(stand ? right : null);
          const t0 = Date.now();
          await play(t0 + MS);
          const secs = (Date.now() - t0) / 1000;
          await aim(null);
          await c.sleep(600);
          const b = await p.probe();
          const s = await p.page.evaluate(() => {
            const own = /** @type {any} */ (globalThis).__own;
            own.on = false;
            return {
              back: own.back,
              worst: own.worst,
              path: own.path,
              frames: own.frames,
              uneven: own.run ? own.uneven / own.run : null,
            };
          });
          const per = (v) => Math.round((v * 100) / secs) / 10;
          const row = {
            lag,
            scene,
            rttMs: Math.round(b.rttMs),
            leadMs: Math.round(b.leadMs),
            speed: Math.round(b.moveSpeed * 10) / 10,
            corrections: per(b.corrections - a.corrections),
            back: per(s.back),
            worst: Math.round(s.worst * 100) / 100,
            unevenPct: s.uneven === null ? null : Math.round(s.uneven * 1000) / 10,
            path: Math.round(s.path),
            fps: Math.round(s.frames / secs),
          };
          out.rows.push(row);
          writeFileSync(join(c.report.dir, 'own-hero.json'), JSON.stringify(out, null, 2));
          if (STRICT) {
            c.assert(row.corrections <= 5, `${row.corrections} corrections in 10 s`);
            c.assert(row.back <= 2, `${row.back} units backwards in 10 s`);
          }
          return (
            `round trip ${row.rttMs} ms, lead ${row.leadMs} ms; per 10 s: ${row.corrections} corrections, ` +
            `${row.back} units backwards (largest ${row.worst} in a frame); ${row.path} units at a speed of ${row.speed}, ${row.fps} frames/s` +
            (row.unevenPct === null ? '' : `, ${row.unevenPct} % of them an uneven step`)
          );
        });
      }
    }
    await p.dbg((d) => d.net('lag', 0));
  },
};
