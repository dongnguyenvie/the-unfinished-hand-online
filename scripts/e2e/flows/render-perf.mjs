// Client render performance (docs/performance.md "Pencil renderer"): three scenes on a 1440 x 900 page at device
// pixel ratio 2 (a MacBook screen), each measured twice with `__debug.gfx()`: at a pinned render scale of 1.0 (the
// GPU ms per pass compare like for like) and with adapt() running (the scale it reaches). The scenes:
//   field   a quiet field in larkmeadow, nobody near;
//   market  the hearthmere market with 40 extra figures walking (avatars of every class, tamer pets);
//   market-geared  the same crowd with the avatars in the hero's worn gear (the gear mesh pass);
//   boss    the spill basin with the inkwell boss and elites, a level 30 hero casting every skill without cooldowns
//           (a Glossator, then a Tamer with its companion).
// The numbers go to `perf.json` in the run folder; `pnpm e2e render-perf --out <dir>` keeps a before and an after.
// Env: PERF_GRAPHICS (auto|high|medium|low, default auto), PERF_MS (ms per measurement, default 6000).
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const SCREEN = { width: 1440, height: 900, dpr: 2 };
const MS = Number(process.env.PERF_MS ?? 6000);
const GRAPHICS = process.env.PERF_GRAPHICS ?? 'auto';

const round = (v, d = 2) => Math.round(v * 10 ** d) / 10 ** d;

function line(name, r) {
  const g = r.gpu;
  const pass = ['world', 'ink', 'entities', 'gear', 'fx', 'final', 'minimap']
    .filter((k) => g[k])
    .map((k) => `${k} ${round(g[k])}`)
    .join(', ');
  return (
    `${name}: gpu ${round(g.total)} ms (${pass}); cpu ${round(r.cpuMs.mean)} ms (p95 ${round(r.cpuMs.p95)}); ` +
    `frame ${round(r.frameMs.mean)} ms (p95 ${round(r.frameMs.p95)}); scale ${round(r.scale)} ${r.quality}; ` +
    `${round(r.figures, 0)} figures, ${round(r.particles, 0)} particles; adapt reads ${round(r.adaptGpu)} ms`
  );
}

export default {
  title: 'Render performance in a quiet field, a crowded market and a boss fight: GPU ms per pass, CPU ms, scale.',
  async run(c) {
    const out = { graphics: GRAPHICS, screen: SCREEN, ms: MS, ua: '', scenes: {} };

    /**
     * One entry in `out.scenes`: GPU ms per pass at a pinned scale of 1.0 (high quality), the same without the
     * minimap, then adapt() from its start (0.8) for 10 s: the frame time and the scale it reached (no pass timed,
     * so the fences do not slow it), and the passes at that scale.
     */
    const measure = async (p, scene, keepBusy) => {
      const busy = { on: true };
      const loop = keepBusy
        ? (async () => {
            while (busy.on) await keepBusy().catch(() => {});
          })()
        : null;
      try {
        await p.dbg((d) => d.pinScale(1, 'high'));
        await c.sleep(1500);
        const pinned = await p.dbg((d, ms) => d.gfx(ms), MS);
        await p.dbg((d) => d.minimap(false));
        const noMap = await p.dbg((d, ms) => d.gfx(ms), Math.min(MS, 3000));
        await p.dbg((d) => d.minimap(true));
        await p.dbg((d) => d.pinScale(0.8, 'high'));
        await p.dbg((d) => d.pinScale(0));
        await c.sleep(10_000);
        const auto = await p.dbg((d, ms) => d.gfx(ms, 'cpu'), MS);
        await p.dbg((d, s) => d.pinScale(s), auto.scale);
        const autoPasses = await p.dbg((d, ms) => d.gfx(ms), Math.min(MS, 3000));
        await p.dbg((d) => d.pinScale(0));
        out.scenes[scene] = {
          pinned,
          noMap,
          auto,
          autoPasses,
          minimapMs: round(pinned.gpu.final - noMap.gpu.final, 3),
        };
        return [
          line('scale 1.0', pinned),
          line('auto', auto),
          line('auto passes', autoPasses),
          `minimap ≈ ${out.scenes[scene].minimapMs} ms`,
        ].join('\n');
      } finally {
        busy.on = false;
        await loop;
      }
    };

    let a;
    await c.step('A level 30 Glossator in a quiet larkmeadow field', async ({ shot }) => {
      a = await c.newPlayer({ name: 'Perf', cls: 'glossator', preset: 'lvl30-geared', screen: SCREEN });
      out.ua = await a.page.evaluate(() => navigator.userAgent);
      if (GRAPHICS !== 'auto') await a.dbg((d, g) => d.graphics?.(g), GRAPHICS);
      await c.debug.op(a.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 });
      await a.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(a.id, 'god', { on: true });
      await c.sleep(3000);
      const detail = await measure(a, 'field');
      await a.dbg((d) => d.pinScale(1, 'high'));
      await c.sleep(800);
      await shot(a, 'field');
      await a.dbg((d) => d.pinScale(0));
      return detail;
    });

    await c.step('The hearthmere market with 40 extra figures (avatars and tamer pets)', async ({ shot }) => {
      await c.debug.op(a.id, 'zone', { zx: 0, zz: 0, x: 0, z: 0 });
      await a.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(a.id, 'teleportArea', { area: 'hearthmere_market' });
      await c.sleep(2500);
      const n = await a.dbg((d) => d.crowd(40));
      c.assert(n === 40, `crowd(40) drew ${n}`);
      await c.sleep(1500);
      const detail = await measure(a, 'market');
      await a.dbg((d) => d.pinScale(1, 'high'));
      await c.sleep(800);
      await shot(a, 'market');
      await a.dbg((d) => d.pinScale(0));
      return detail;
    });

    await c.step("The same market crowd, every avatar in the hero's worn gear", async ({ shot }) => {
      const n = await a.dbg((d) => d.crowd(40, true));
      c.assert(n === 40, `crowd(40, geared) drew ${n}`);
      await c.sleep(1500);
      const detail = await measure(a, 'market-geared');
      await a.dbg((d) => d.pinScale(1, 'high'));
      await c.sleep(800);
      await shot(a, 'market-geared');
      await a.dbg((d) => d.pinScale(0));
      await a.dbg((d) => d.crowd(0));
      return detail;
    });

    const fight = async (p) => {
      await c.debug.op(p.id, 'clearCooldowns', {});
      await p.target('nearest');
      for (let i = 0; i < 4; i++) await p.cast(i);
      await c.sleep(250);
    };

    const boss = async (p, scene, shot) => {
      await c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 });
      await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(p.id, 'god', { on: true });
      await c.debug.op(p.id, 'teleportArea', { area: 'spill_basin' });
      await c.sleep(1500);
      await c.debug.op(p.id, 'spawn', { monster: 'inkwell', rank: 2, level: 32 });
      await c.debug.op(p.id, 'spawn', { monster: 'inkblot', rank: 1, level: 30, count: 4 });
      await c.debug.op(p.id, 'spawn', { monster: 'wisp', rank: 0, level: 30, count: 4 });
      await c.sleep(1500);
      for (let i = 0; i < 6; i++) await fight(p);
      const detail = await measure(p, scene, () => fight(p));
      await p.dbg((d) => d.pinScale(1, 'high'));
      for (let i = 0; i < 3; i++) await fight(p);
      await shot(p, scene);
      await p.dbg((d) => d.pinScale(0));
      return detail;
    };

    await c.step('Boss fight at the spill basin: the Glossator casts every skill', async ({ shot }) => {
      const detail = await boss(a, 'boss', shot);
      await a.close();
      return detail;
    });

    await c.step('Boss fight at the spill basin: a Tamer with its companion', async ({ shot }) => {
      const t = await c.newPlayer({ name: 'Tame', cls: 'tamer', preset: 'lvl30-geared', screen: SCREEN });
      if (GRAPHICS !== 'auto') await t.dbg((d, g) => d.graphics?.(g), GRAPHICS);
      return boss(t, 'boss-tamer', shot);
    });

    writeFileSync(join(c.report.dir, 'perf.json'), `${JSON.stringify(out, null, 2)}\n`);
  },
};
