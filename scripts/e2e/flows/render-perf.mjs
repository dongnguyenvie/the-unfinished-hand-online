// Client render performance (docs/performance.md "Pencil renderer", "Held frames"): scenes on a 1440 x 900 page at
// device pixel ratio 2 (a MacBook screen), each measured with `__debug.gfx()`: at a pinned render scale of 1.0 (the
// GPU ms per pass compare like for like), the same untimed (what the machine pays for scale 1.0), and with adapt()
// running (the scale it reaches and the frame rate). Over both untimed windows, the host's numbers (lib/power.mjs
// `HostSampler`, macOS): the GPU's busy share, watts and clock, and this run's Chrome CPU % and energy impact. The
// scenes:
//   field   a quiet field in larkmeadow, nobody near;
//   town-idle  the hero standing still in the hearthmere market;
//   town-walk  the hero walking to and fro there (the camera follows);
//   market  the hearthmere market with 40 extra figures walking (avatars of every class, tamer pets);
//   market-geared  the same crowd with the avatars in the hero's worn gear (the gear mesh pass);
//   boss    the spill basin with the inkwell boss and elites, a level 30 hero casting every skill without cooldowns
//           (a Glossator, then a Tamer with its companion).
// Then, standing still in the market, each Graphics setting (auto, high, medium, low): the frame rate and the scale,
// a PNG at noon (`tier-<name>.png`, to set beside another run's) and `__debug.heldCheck()` where the build has it
// (held frames against whole ones).
// The numbers go to `perf.json` in the run folder; `pnpm e2e render-perf --out <dir>` keeps a before and an after.
// Env: PERF_GRAPHICS (auto|high|medium|low, default auto), PERF_MS (ms per measurement, default 6000), PERF_ONLY (a
// comma list of the scenes to measure, `tiers` for the Graphics settings; default all).
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { HostSampler } from '../lib/power.mjs';

const SCREEN = { width: 1440, height: 900, dpr: 2 };
const MS = Number(process.env.PERF_MS ?? 6000);
const GRAPHICS = process.env.PERF_GRAPHICS ?? 'auto';
const ONLY = process.env.PERF_ONLY ? process.env.PERF_ONLY.split(',') : null;
const want = (scene) => !ONLY || ONLY.includes(scene);

const round = (v, d = 2) => Math.round(v * 10 ** d) / 10 ** d;

function hostLine(name, r, h) {
  const n = (v, d = 1) => (v == null || !Number.isFinite(v) ? '-' : round(v, d));
  return (
    `${name}: ${n(1000 / r.frameMs.mean)} fps at scale ${round(r.scale)}; GPU busy ${n(h.gpuUtil)} %, ` +
    `${n(h.gpuW, 2)} W, ${n(h.gpuMHz, 0)} MHz; Chrome CPU ${n(h.cpu)} %, energy ${n(h.power)}` +
    `${r.held ? `; held ${round(r.held.share * 100, 0)} % of frames, ${round(r.held.tileShare * 100, 0)} % of tiles` : ''}`
  );
}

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
  title:
    'Render performance in a field, the town (still and walking), a crowded market and boss fights: GPU ms per ' +
    'pass, CPU ms, scale, frame rate, GPU busy, watts, Chrome CPU and energy; each Graphics setting with a PNG.',
  async run(c) {
    const out = { graphics: GRAPHICS, screen: SCREEN, ms: MS, ua: '', scenes: {}, tiers: {} };
    const host = new HostSampler().start();
    /** `gfx(ms, 'cpu')` (no pass timed) and the host's numbers over the same window. */
    const untimed = async (p) => {
      const t0 = Date.now();
      const r = await p.dbg((d, ms) => d.gfx(ms, 'cpu'), MS);
      return { ...r, host: host.summary(t0, Date.now()) };
    };

    /**
     * One entry in `out.scenes`: GPU ms per pass at a pinned scale of 1.0 (high quality), the same without the
     * minimap, the same untimed with the host's numbers, then adapt() from its start (0.8) for 10 s: the frame time
     * and the scale it reached (no pass timed, so the fences do not slow it) with the host's numbers, and the passes
     * at that scale.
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
        await c.sleep(1000);
        const pinnedHost = await untimed(p);
        await p.dbg((d) => d.pinScale(0.8, 'high'));
        await p.dbg((d) => d.pinScale(0));
        await c.sleep(10_000);
        const auto = await untimed(p);
        await p.dbg((d, s) => d.pinScale(s), auto.scale);
        const autoPasses = await p.dbg((d, ms) => d.gfx(ms), Math.min(MS, 3000));
        await p.dbg((d) => d.pinScale(0));
        out.scenes[scene] = {
          pinned,
          noMap,
          pinnedHost,
          auto,
          autoPasses,
          minimapMs: round(pinned.gpu.final - noMap.gpu.final, 3),
        };
        return [
          line('scale 1.0', pinned),
          hostLine('scale 1.0 untimed', pinnedHost, pinnedHost.host),
          line('auto', auto),
          hostLine('auto host', auto, auto.host),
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
      if (!want('field')) return 'not measured (PERF_ONLY)';
      const detail = await measure(a, 'field');
      await a.dbg((d) => d.pinScale(1, 'high'));
      await c.sleep(800);
      await shot(a, 'field');
      await a.dbg((d) => d.pinScale(0));
      return detail;
    });

    const toMarket = async (p) => {
      await c.debug.op(p.id, 'teleportArea', { area: 'hearthmere_market' });
      await c.sleep(2500);
    };

    await c.step('Standing still in the hearthmere market', async ({ shot }) => {
      await c.debug.op(a.id, 'zone', { zx: 0, zz: 0, x: 0, z: 0 });
      await a.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
      await toMarket(a);
      if (!want('town-idle')) return 'not measured (PERF_ONLY)';
      const detail = await measure(a, 'town-idle');
      await a.dbg((d) => d.pinScale(1, 'high'));
      await c.sleep(800);
      await shot(a, 'town-idle');
      await a.dbg((d) => d.pinScale(0));
      return detail;
    });

    await c.step('Walking to and fro in the hearthmere market', async () => {
      if (!want('town-walk')) return 'not measured (PERF_ONLY)';
      const me = await a.probe();
      let k = 0;
      return measure(a, 'town-walk', async () => {
        k++;
        await a.moveTo(me.x + (k % 2 ? 8 : -8), me.z + (k % 4 < 2 ? 5 : -5));
        await c.sleep(1500);
      });
    });

    for (const tier of want('tiers') ? ['auto', 'high', 'medium', 'low'] : []) {
      await c.step(
        `Graphics ${tier}, standing still in the market: frame rate, a PNG, held against whole`,
        async () => {
          await toMarket(a);
          // Noon: the world clock would light each run differently.
          await a.dbg((d) => d.pinHour(12));
          await a.dbg((d, g) => d.graphics?.(g), tier);
          // Auto starts again from its first scale and steps every 0.7 s.
          await c.sleep(tier === 'auto' ? 12_000 : 3000);
          const r = await untimed(a);
          await a.page.screenshot({ path: join(c.report.dir, `tier-${tier}.png`) });
          const check = await a.dbg((d) => d.heldCheck?.(30) ?? null);
          out.tiers[tier] = { ...r, check };
          return [
            hostLine(tier, r, r.host),
            check
              ? `held against whole over ${check.frames} frames: mean ${round(check.mean, 3)} of 255, ` +
                `${round(check.over8 * 100, 3)} % of pixels over 8, max ${check.max}`
              : 'no heldCheck in this build',
          ].join('\n');
        },
      );
    }
    await a.dbg((d) => d.pinHour(-1));
    await a.dbg((d, g) => d.graphics?.(g), GRAPHICS);

    await c.step('The hearthmere market with 40 extra figures (avatars and tamer pets)', async ({ shot }) => {
      if (!want('market')) return 'not measured (PERF_ONLY)';
      await toMarket(a);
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
      if (!want('market-geared')) {
        await a.dbg((d) => d.crowd(0));
        return 'not measured (PERF_ONLY)';
      }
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
      const detail = want('boss') ? await boss(a, 'boss', shot) : 'not measured (PERF_ONLY)';
      await a.close();
      return detail;
    });

    await c.step('Boss fight at the spill basin: a Tamer with its companion', async ({ shot }) => {
      if (!want('boss-tamer')) return 'not measured (PERF_ONLY)';
      const t = await c.newPlayer({ name: 'Tame', cls: 'tamer', preset: 'lvl30-geared', screen: SCREEN });
      if (GRAPHICS !== 'auto') await t.dbg((d, g) => d.graphics?.(g), GRAPHICS);
      return boss(t, 'boss-tamer', shot);
    });

    host.stop();
    writeFileSync(join(c.report.dir, 'perf.json'), `${JSON.stringify(out, null, 2)}\n`);
  },
};
