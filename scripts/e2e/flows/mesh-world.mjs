// The world as meshes (`?meshworld=1`, issue 338 P4) in the real game, in Chrome or WebKit (`E2E_BROWSER=webkit`):
//   - zone changes: what the page holds on the GPU (live WebGL objects, the bytes of its textures, renderbuffers and
//     buffers, counted by an init script that needs no CDP) after each change; it must not grow from lap to lap;
//   - Graphics Auto: entered at a zone change, then the hero runs and stands: the scale it settles on, when, and every
//     resize after that.
// The frame rate only shows a miss (a 60 Hz screen); tools/world-bench.mjs times the frames.
//   MW_MESH=0 the raymarched world, for a comparison    MW_LAPS=4    MW_SCREEN=390x797@3 (a phone, touch) or 1280x720
//   E2E_WEB=build pnpm e2e mesh-world --headed
//   E2E_WEB=build E2E_BROWSER=webkit pnpm e2e mesh-world   headless: macOS halves a headed WebKit window's frame rate
//                                                          after about 40 s, whatever it draws, and Auto follows it
/* global window, requestAnimationFrame, WebGL2RenderingContext */
const ROUTE = [
  [0, -1],
  [1, -1],
  [0, 0],
];
const MESH = process.env.MW_MESH !== '0';
const [SIZE, DPR] = (process.env.MW_SCREEN ?? '1280x720').split('@');
const [width, height] = SIZE.split('x').map(Number);
const SCREEN = { width, height, dpr: Number(DPR ?? 1), touch: !!DPR };

/** In the page before its scripts: the live GL objects and their bytes. */
function countGl() {
  const P = WebGL2RenderingContext.prototype;
  const live = /** @type {any} */ (window.__glLive = { gl: null, n: {}, bytes: new Map() });
  for (const k of ['Texture', 'Buffer', 'Framebuffer', 'Renderbuffer', 'VertexArray', 'Program']) {
    live.n[k] = 0;
    const make = P['create' + k];
    const drop = P['delete' + k];
    P['create' + k] = function () {
      live.gl = this;
      live.n[k]++;
      return make.call(this);
    };
    P['delete' + k] = function (o) {
      if (o) live.n[k]--;
      live.bytes.delete(o);
      return drop.call(this, o);
    };
  }
  const sizes = { 0x8814: 16, 0x8d70: 16, 0x881a: 8, 0x8230: 8, 0x822b: 2, 0x822f: 4, 0x8cac: 4, 0x81a6: 4, 0x8058: 4 };
  const tex = P.texImage2D;
  P.texImage2D = function (...a) {
    if (a.length >= 9 && a[1] === 0)
      live.bytes.set(this.getParameter(this.TEXTURE_BINDING_2D), a[3] * a[4] * (sizes[a[2]] ?? 4));
    return tex.apply(this, a);
  };
  const store = P.texStorage2D;
  P.texStorage2D = function (...a) {
    live.bytes.set(this.getParameter(this.TEXTURE_BINDING_2D), a[3] * a[4] * (sizes[a[2]] ?? 4));
    return store.apply(this, a);
  };
  const rb = P.renderbufferStorage;
  P.renderbufferStorage = function (...a) {
    live.bytes.set(this.getParameter(this.RENDERBUFFER_BINDING), a[2] * a[3] * 4);
    return rb.apply(this, a);
  };
  const buf = P.bufferData;
  P.bufferData = function (...a) {
    const o = this.getParameter(
      a[0] === this.ELEMENT_ARRAY_BUFFER ? this.ELEMENT_ARRAY_BUFFER_BINDING : this.ARRAY_BUFFER_BINDING,
    );
    live.bytes.set(o, typeof a[1] === 'number' ? a[1] : a[1].byteLength);
    return buf.apply(this, a);
  };
}

const held = (p) =>
  p.page.evaluate(() => {
    const l = /** @type {any} */ (window.__glLive);
    const bytes = [...l.bytes.values()].reduce((a, b) => a + b, 0);
    return { ...l.n, MB: +(bytes / 1048576).toFixed(2), error: l.gl.getError() };
  });

/** The page's frames a second over two seconds' worth of them. */
const frameRate = (p) =>
  p.page.evaluate(
    () =>
      new Promise((done) => {
        let n = 0;
        const t = performance.now();
        const f = () => {
          if (++n < 120) requestAnimationFrame(f);
          else done(Math.round((120_000 / (performance.now() - t)) * 10) / 10);
        };
        requestAnimationFrame(f);
      }),
  );

export default {
  title: 'The world as meshes: GPU objects over zone changes, and what Graphics Auto does.',
  async run(c) {
    const laps = Number(process.env.MW_LAPS ?? 4);
    const p = await c.newPlayer({
      name: 'Meshes',
      cls: 'glossator',
      preset: 'lvl30-geared',
      screen: SCREEN,
      init: [countGl],
      query: `&meshworld=${MESH ? 1 : 0}`,
    });
    const want = MESH ? 'on' : 'off';
    const go = async ([zx, zz]) => {
      const key = `ow:${zx}:${zz}`;
      await c.debug.op(p.id, 'zone', { zx, zz, x: 0, z: 0 });
      await p.waitFor(`s.zone.key === '${key}' && s.probe && s.probe.tick > 0`, 60_000);
      await c.sleep(3000);
      const state = await p.dbg((d) => d.meshWorld());
      if (state !== want) throw new Error(`the mesh world is ${state} in ${key}, not ${want}`);
    };
    await c.debug.op(p.id, 'god', { on: true });

    await c.step(`${laps} laps of ${ROUTE.length} zones: the GPU objects do not grow`, async () => {
      const rows = [];
      for (let i = 0; i < laps; i++) {
        for (const z of ROUTE) await go(z);
        rows.push(await held(p));
      }
      const [, first] = rows;
      const last = rows.at(-1);
      const text = rows.map((r, i) => `lap ${i + 1}: ${JSON.stringify(r)}`).join('; ');
      if (rows.some((r) => r.error)) throw new Error(`a GL error: ${text}`);
      for (const k of ['Texture', 'Framebuffer', 'Renderbuffer', 'VertexArray'])
        if (last[k] > first[k]) throw new Error(`${k} objects grew after the second lap: ${text}`);
      if (last.MB > first.MB * 1.05) throw new Error(`GPU memory grew after the second lap: ${text}`);
      return text;
    });

    await c.step('Frames a second at the default Graphics, standing and running', async () => {
      const g = await p.dbg((d) => d.gfx(500, 'cpu'));
      const still = await frameRate(p);
      const at = await p.probe();
      await p.moveTo(at.x + 25, at.z);
      const run = await frameRate(p);
      return `${g.graphics}, scale ${g.scale}, ratio ${g.dpr}: ${still} standing, ${run} running`;
    });

    await c.step('Graphics Auto: where it settles, and what it changes in play', async () => {
      await p.dbg((d) => d.hitches(true));
      await p.dbg((d) => d.graphics('auto'));
      const t0 = await p.page.evaluate(() => performance.now());
      await go(ROUTE[0]);
      // It settles on whole frames (within 8 s of them): the hero runs back and forth, stands, then runs again.
      const run = async (ms) => {
        const end = Date.now() + ms;
        const at = await p.probe();
        for (let side = 1; Date.now() < end; side = -side) {
          await p.moveTo(at.x + side * 12, at.z);
          await c.sleep(2200);
        }
      };
      await run(25_000);
      await c.sleep(8000);
      await run(15_000);
      const rate = await frameRate(p);
      const events = await p.dbg((d, from) => d.hitches().events.filter(([at]) => at >= from), t0);
      const view = await p.dbg(async (d) => {
        const g = await d.gfx(1000, 'cpu');
        return { scale: g.scale, quality: g.quality, dpr: g.dpr };
      });
      const notes = events.filter(([, e]) => /^auto|resized/.test(e));
      // A step down outside the settle window: frames were dropped in play (renderer.js adapt).
      const inPlay = notes.filter(([, e]) => e.includes('(held')).length;
      const list = notes.map(([at, e]) => `${((at - t0) / 1000).toFixed(1)} s ${e}`).join('; ');
      return `${inPlay} steps in play, after the settle; ${rate} frames a second; ${JSON.stringify(view)}; ${list || 'nothing'}`;
    });

    await c.step('A picture', async ({ shot }) => {
      await p.page.evaluate(() => new Promise((r) => requestAnimationFrame(r)));
      await shot(p, 'world');
      return `${SIZE} at ${SCREEN.dpr}, ${c.browser.browserType().name()} ${c.browser.version()}`;
    });
  },
};
