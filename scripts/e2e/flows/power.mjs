// What the client costs the machine, screen by screen (docs/performance.md "Heat"): the sign-in card, the hero list
// with its live preview, standing still in town, walking, the map, the Esc menu and the bag open, a fight, and
// the tab hidden. For each, over `POWER_MS` (default 12 s): frames drawn and rAF callbacks a second (lib/power.mjs
// PROBE), the GPU's busy share, watts and clock, the CPU % and energy impact of this run's Chrome processes (macOS `ioreg`, `top`),
// and the Graphics scale Auto settled on. 1440 x 900 at device pixel ratio 2 (a MacBook screen), a level 30 Tamer
// with its companion. `E2E_CHROME_ARGS='--disable-gpu-vsync --disable-frame-rate-limit'` takes the browser's own
// 60 Hz cap away (a faster display); `POWER_FPS` sets the Frame rate setting (30, 60, 0 for unlimited) and
// `POWER_GRAPHICS` the Graphics setting (auto, high, medium, low), both once the hero is in the game.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { Account } from '../lib/api.mjs';
import { Player } from '../lib/browser.mjs';
import { HostSampler, PROBE, r1, rates, readProbe } from '../lib/power.mjs';

const SCREEN = { width: 1440, height: 900, dpr: 2 };
const MS = Number(process.env.POWER_MS ?? 12_000);
const FPS = process.env.POWER_FPS;
const GRAPHICS = process.env.POWER_GRAPHICS;

export default {
  title: 'What each screen costs: frames drawn, GPU busy, Chrome CPU and energy impact, idle to fighting.',
  async run(c) {
    const host = new HostSampler().start();
    const out = {
      screen: SCREEN,
      ms: MS,
      args: process.env.E2E_CHROME_ARGS ?? '',
      fps: FPS ?? '',
      graphics: GRAPHICS ?? '',
      scenes: {},
    };
    const rows = [];

    const measure = async (p, scene, busy) => {
      await c.sleep(3000);
      const a = await readProbe(p.page);
      const run = { on: !!busy };
      const loop = busy
        ? (async () => {
            while (run.on) await busy().catch(() => {});
          })()
        : null;
      const h = await host.window(MS);
      run.on = false;
      await loop;
      const b = await readProbe(p.page);
      const view = await p.page
        .evaluate(async () => {
          const g = await globalThis.__debug?.gfx?.(300, 'cpu');
          return g ? { scale: g.scale, dpr: g.dpr, graphics: g.graphics, held: g.held?.share ?? null } : null;
        })
        .catch(() => null);
      const vis = await p.page.evaluate(() => globalThis.document.visibilityState);
      const r = { ...rates(a, b), host: h, view, visibility: vis, audio: b.audio, live: b.live };
      out.scenes[scene] = r;
      const line =
        `${scene}: ${r1(r.fps)} frames/s (rAF ${r1(r.raf)}/s), GPU ${r1(h.gpuUtil)} %` +
        `${h.gpuW == null ? '' : ` ${r1(h.gpuW)} W`}${h.gpuMHz == null ? '' : ` ${Math.round(h.gpuMHz)} MHz`}` +
        `, Chrome CPU ${r1(h.cpu)} % ` +
        `(gpu ${r1(h.cpuBy.gpu)}, renderer ${r1(h.cpuBy.renderer)}, browser ${r1(h.cpuBy.browser)}), energy ${r1(h.power)}` +
        `${view ? `, scale ${r1(view.scale * 100) / 100} ratio ${view.dpr}` : ''}` +
        `${view?.held == null ? '' : `, held ${Math.round(view.held * 100)} %`}, ${vis}, audio ${b.audio.join('/') || '-'}`;
      rows.push(line);
      return line;
    };

    // A signed-out visitor on the sign-in card (the title's world turning behind it).
    await c.step('The sign-in card', async ({ shot }) => {
      const v = await c.newVisitor({ name: 'Visitor', screen: SCREEN, init: [PROBE] });
      await v.page.locator('input[type=email], .mmo-signin, form').first().waitFor({ timeout: 30_000 });
      const line = await measure(v, 'signin');
      await shot(v, 'signin');
      await v.close();
      return line;
    });

    // A signed-in account on the hero list: the hero preview stands in the title's world.
    let p;
    await c.step('The hero list with the live hero preview', async ({ shot }) => {
      const email = `e2e-${c.suffix}-power@example.test`;
      const account = await new Account(c.stack.apiBase, email, 'en').signIn(c.debug);
      const character = await account.createCharacter({ name: `Power${c.suffix}`.slice(0, 16), cls: 'tamer' });
      p = new Player({
        browser: c.browser,
        stack: c.stack,
        account,
        character,
        report: c.report,
        name: 'Power',
        locale: 'en',
        screen: SCREEN,
        init: [PROBE],
      });
      await p.open();
      c.players.push(p);
      await p.page.goto(c.stack.pageUrl(), { waitUntil: 'domcontentloaded' });
      await p.page.locator('.mmo-realm-card:not([disabled])').first().click({ timeout: 60_000 });
      await p.page.locator('.hero-play', { hasText: character.name }).first().waitFor({ timeout: 60_000 });
      const line = await measure(p, 'heroes');
      await shot(p, 'heroes');
      await p.page.locator('.hero-play', { hasText: character.name }).first().click();
      await p.page.waitForFunction(() => globalThis.__debug && globalThis.__debug.probe().tick > 0, null, {
        timeout: 60_000,
      });
      await p.skipCutscene(8000);
      await c.applyPreset(p, 'lvl30-geared');
      if (FPS !== undefined) await p.dbg((d, f) => d.frameRate?.(Number(f)), FPS);
      if (GRAPHICS) await p.dbg((d, g) => d.graphics(g), GRAPHICS);
      return line;
    });

    await c.step('Standing still in hearthmere', async ({ shot }) => {
      await c.debug.op(p.id, 'zone', { zx: 0, zz: 0, x: 0, z: 0 });
      await p.waitFor("s.zone.key === 'ow:0:0' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(p.id, 'teleportArea', { area: 'hearthmere_market' });
      // Auto settles first (it steps every 0.7 s).
      await c.sleep(12_000);
      const line = await measure(p, 'town-idle');
      await shot(p, 'town-idle');
      return line;
    });

    await c.step('Walking about the town', async () => {
      const me = await p.probe();
      let k = 0;
      return measure(p, 'town-walk', async () => {
        k++;
        await p.moveTo(me.x + (k % 2 ? 8 : -8), me.z + (k % 4 < 2 ? 5 : -5));
        await c.sleep(1500);
      });
    });

    for (const [panel, scene] of [
      ['map', 'map-open'],
      ['menu', 'menu-open'],
      ['bag', 'bag-open'],
    ]) {
      await c.step(`The ${panel} open over the town`, async ({ shot }) => {
        c.assert(await p.dbg((d, n) => d.openPanel(n), panel), `openPanel(${panel})`);
        const line = await measure(p, scene);
        await shot(p, scene);
        await p.dbg((d) => d.openPanel(false));
        return line;
      });
    }

    await c.step('A fight in the spill basin', async ({ shot }) => {
      await c.debug.op(p.id, 'zone', { zx: 0, zz: -1, x: 0, z: 0 });
      await p.waitFor("s.zone.key === 'ow:0:-1' && s.probe && s.probe.tick > 0", 45_000);
      await c.debug.op(p.id, 'god', { on: true });
      await c.debug.op(p.id, 'teleportArea', { area: 'spill_basin' });
      await c.sleep(1500);
      await c.debug.op(p.id, 'spawn', { monster: 'inkblot', rank: 1, level: 30, count: 4 });
      await c.debug.op(p.id, 'spawn', { monster: 'wisp', rank: 0, level: 30, count: 4 });
      const fight = async () => {
        await c.debug.op(p.id, 'clearCooldowns', {});
        await p.target('nearest');
        for (let i = 0; i < 4; i++) await p.cast(i);
        await c.sleep(300);
      };
      await c.sleep(8000);
      const line = await measure(p, 'fight', fight);
      await shot(p, 'fight');
      return line;
    });

    // Headless Chrome never hides a page (another tab in front leaves it `visible`, rAF running), so the kit's
    // `hide` stands in: `visibilitychange` fires and `document.hidden` reads true, as when the player switches tabs.
    // What the game itself still runs then is measured; a real browser also stops rAF. Last: the
    // paused tick loop sends no ping, so the server drops the socket after 10 s.
    await c.step('The tab hidden behind another tab', async () => {
      await p.dbg((d) => d.hide(true));
      const line = await measure(p, 'hidden');
      await p.dbg((d) => d.hide(false));
      return line;
    });

    host.stop();
    writeFileSync(join(c.report.dir, 'power.json'), `${JSON.stringify(out, null, 2)}\n`);
    c.report.note(rows.join('\n'));
  },
};
