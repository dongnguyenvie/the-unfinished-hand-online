// What the game's GL objects and the browser's processes weigh on a phone's screen (390x844 at 3, touch), from the load
// through sign-up, the hero's creation card and the entry to a minute in the first zone (docs/performance.md "Phone
// memory"). An init script counts every program, texture, renderbuffer and buffer as the page makes them; on macOS
// WebKit's GPU and page processes' footprints are sampled (`footprint`), their peaks too. Results to `memory.json`.
//   E2E_BROWSER=webkit pnpm e2e phone-memory   MEM_ZONE_MS=60000   MEM_QUERY='&meshfigs=0'
import { execFile } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { promisify } from 'node:util';

const exec = promisify(execFile);
const ZONE_MS = Number(process.env.MEM_ZONE_MS ?? 60_000);
const QUERY = process.env.MEM_QUERY ?? '';
const SCREEN = { width: 390, height: 844, dpr: 3, touch: true };
const PASSWORD = 'pencil-and-ink-42';

/** In the page: counts GL objects. Bytes are what the formats say, before the driver's own rounding. */
function countGl() {
  const G = globalThis.WebGL2RenderingContext?.prototype;
  if (!G) return;
  const s = (globalThis.__mem = { programs: 0, linked: 0, glsl: 0, lost: 0, log: [] });
  const objs = new Map();
  const bound = new Map();
  const bpp = (f) =>
    ({
      0x8814: 16,
      0x881a: 8,
      0x8c43: 4,
      0x8058: 4,
      0x822f: 4,
      0x822d: 2,
      0x8cac: 4,
      0x8cad: 8,
      0x81a6: 4,
      0x88f0: 4,
      0x81a5: 2,
      0x8230: 8,
      0x822e: 4,
      0x8229: 1,
      0x822b: 2,
      0x8c3a: 4,
      0x1908: 4,
      0x8059: 4,
    })[f] ?? 4;
  const t0 = performance.now();
  const note = (o, kind, bytes, what) => {
    if (!o) return;
    objs.set(o, { kind, bytes, what });
    if (bytes >= 1e6) s.log.push([Math.round(performance.now() - t0), kind, what, +(bytes / 1e6).toFixed(1)]);
  };
  const wrap = (name, f) => {
    const real = G[name];
    G[name] = function (...a) {
      const r = real.apply(this, a);
      f(this, a, r);
      return r;
    };
  };
  wrap('bindTexture', (_g, [t, o]) => bound.set(t, o));
  wrap('bindRenderbuffer', (_g, [t, o]) => bound.set(t, o));
  let vao = null;
  const vaoElements = new Map();
  wrap('bindVertexArray', (_g, [o]) => (vao = o));
  wrap('bindBuffer', (_g, [t, o]) => (t === 0x8893 ? vaoElements.set(vao, o) : bound.set(t, o)));
  const hex = (f) => '0x' + f.toString(16);
  wrap('texImage2D', (_g, a) => {
    if (a.length >= 9) note(bound.get(a[0]), 'texture', a[3] * a[4] * bpp(a[2]), `${a[3]}x${a[4]} ${hex(a[2])}`);
  });
  wrap('texStorage2D', (_g, [t, , f, w, h]) => note(bound.get(t), 'texture', w * h * bpp(f), `${w}x${h} ${hex(f)}`));
  wrap('renderbufferStorage', (_g, [t, f, w, h]) =>
    note(bound.get(t), 'renderbuffer', w * h * bpp(f), `${w}x${h} ${hex(f)}`),
  );
  wrap('bufferData', (_g, [t, d]) => {
    const bytes = typeof d === 'number' ? d : (d?.byteLength ?? 0);
    note(t === 0x8893 ? vaoElements.get(vao) : bound.get(t), 'buffer', bytes, 'buffer');
  });
  for (const n of ['deleteTexture', 'deleteRenderbuffer', 'deleteBuffer']) wrap(n, (_g, [o]) => objs.delete(o));
  wrap('shaderSource', (_g, [, src]) => (s.glsl += src.length));
  const linkT = (s.links = []);
  wrap('linkProgram', () => {
    s.programs++;
    linkT.push(Math.round(performance.now() - t0));
  });
  wrap('deleteProgram', (_g, [p]) => p && s.programs--);
  // Distinct programs drawn: each builds its pipeline on Metal then.
  const drawn = new Set();
  let cur = null;
  let calls = 0;
  wrap('useProgram', (_g, [p]) => (cur = p));
  for (const n of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced'])
    wrap(n, () => {
      calls++;
      drawn.add(cur);
    });
  globalThis.addEventListener('webglcontextlost', () => s.lost++, true);
  s.read = () => {
    const sum = { texture: 0, renderbuffer: 0, buffer: 0 };
    const n = { texture: 0, renderbuffer: 0, buffer: 0 };
    const big = [];
    for (const o of objs.values()) {
      sum[o.kind] += o.bytes;
      n[o.kind]++;
      if (o.bytes >= 1e6) big.push([+(o.bytes / 1e6).toFixed(1), o.kind, o.what]);
    }
    big.sort((a, b) => b[0] - a[0]);
    return { programs: s.programs, drawn: drawn.size, glsl: s.glsl, calls, lost: s.lost, bytes: sum, n, big };
  };
}

const pidsOf = async (pattern) => {
  const { stdout } = await exec('ps', ['-axo', 'pid=,command=']);
  return stdout
    .split('\n')
    .filter((l) => pattern.test(l))
    .map((l) => Number(l.trim().split(/\s+/)[0]));
};
const MB = { B: 1 / 1048576, KB: 1 / 1024, MB: 1, GB: 1024 };
/** A process' footprint and its peak, MB. */
async function footprint(pid) {
  try {
    const { stdout } = await exec('footprint', ['-p', String(pid)]);
    const get = (re) => {
      const m = re.exec(stdout);
      return m ? Math.round(Number(m[1]) * MB[m[2]]) : 0;
    };
    return { now: get(/phys_footprint: ([\d.]+) (\w+)/), peak: get(/phys_footprint_peak: ([\d.]+) (\w+)/), stdout };
  } catch {
    return null;
  }
}

export default {
  title: "The GPU's and the page's memory on a phone's screen: load, sign-up, hero creation, a minute in the zone.",
  web: 'build',
  async run(c) {
    const webkit = process.env.E2E_BROWSER === 'webkit';
    const GPU = webkit ? /WebKit\.GPU/ : /--type=gpu-process/;
    const PAGE = webkit ? /WebKit\.WebContent/ : /--type=renderer/;
    const rows = [];
    const series = [];
    const t0 = Date.now();
    // Not those of another browser on this machine: the ones that were there before this page.
    const before = new Set(await pidsOf(PAGE));
    const gpuBefore = new Set(await pidsOf(GPU));
    let p;
    const sample = async () => {
      if (process.platform !== 'darwin' || !webkit) return null;
      // Asked each time: WebKit starts another page process at the first navigation.
      const gpu = (await pidsOf(GPU)).filter((x) => !gpuBefore.has(x)).at(-1);
      const page = (await pidsOf(PAGE)).filter((x) => !before.has(x)).at(-1);
      if (!gpu && !page) return null;
      const pids = { gpu, page };
      const [g, w] = await Promise.all([footprint(pids.gpu), footprint(pids.page)]);
      const r = { t: Date.now() - t0, gpu: g?.now, gpuPeak: g?.peak, page: w?.now, pagePeak: w?.peak, raw: g?.stdout };
      series.push({ ...r, raw: undefined });
      return r;
    };
    let on = true;
    const loop = (async () => {
      while (on) {
        await sample();
        await c.sleep(250);
      }
    })();
    const mark = async (what) => {
      const m = await sample();
      const gl = await p.page.evaluate(() => globalThis.__mem.read());
      rows.push({ what, gl, ...m });
      const mb = (b) => (b / 1e6).toFixed(1);
      const line =
        `${gl.programs} programs (${gl.drawn} drawn, ${mb(gl.glsl)} MB GLSL), textures ${mb(gl.bytes.texture)}, ` +
        `renderbuffers ${mb(gl.bytes.renderbuffer)}, buffers ${mb(gl.bytes.buffer)} MB; GPU process ${m?.gpu} ` +
        `(peak ${m?.gpuPeak}), page ${m?.page} (peak ${m?.pagePeak}) MB; context lost ${gl.lost}`;
      console.log(`  ${what}: ${line}`);
      return line;
    };
    const tap = (loc) => loc.tap({ timeout: 60_000 });
    const fill = (form, label, v) => p.page.getByTestId(form).getByLabel(label, { exact: true }).fill(v);
    try {
      await c.step('The title, 5 s and 45 s after the sign-in card', async ({ shot }) => {
        if (QUERY) {
          const url = c.stack.pageUrl.bind(c.stack);
          c.stack.pageUrl = (x = '') => url(x + QUERY);
        }
        p = await c.newVisitor({ name: 'Mem', screen: SCREEN, init: [countGl] });
        await p.page.getByTestId('auth-card').waitFor({ timeout: 90_000 });
        await c.sleep(5000);
        await mark('title 5 s');
        await c.sleep(Number(process.env.MEM_TITLE_MS ?? 40_000));
        await shot(p, 'title');
        return mark('title 45 s');
      });
      await c.step('Sign-up and the hero creation card', async ({ shot }) => {
        await tap(p.page.getByTestId('auth-tab-create'));
        await fill('auth-create', 'Username', `mem${c.suffix}`);
        await fill('auth-create', 'Password', PASSWORD);
        await fill('auth-create', 'Repeat password', PASSWORD);
        await tap(p.page.getByTestId('auth-create').locator('button[type=submit]'));
        await tap(p.page.locator('.mmo-realm-card').first());
        await p.page.locator('.title-card.create').waitFor({ timeout: 15_000 });
        await p.page.locator('.name-field input').fill(`Mem${c.suffix}`);
        await c.sleep(4000);
        await shot(p, 'create');
        return mark('hero card');
      });
      await c.step(`The first zone, entry to ${ZONE_MS / 1000} s`, async ({ shot }) => {
        const t = Date.now();
        await tap(p.page.locator('.title-card.create button[type=submit]'));
        await p.page.waitForFunction(() => globalThis.__debug?.probe().tick > 0, null, { timeout: 90_000 });
        const entry = Date.now() - t;
        await p.skipCutscene(8000);
        await c.sleep(2000);
        await mark('zone entry');
        await shot(p, 'zone');
        for (let i = 1; i <= 4; i++) {
          await c.sleep(ZONE_MS / 4);
          await mark(`zone ${(ZONE_MS / 4000) * i} s`);
        }
        await shot(p, 'zone-end');
        return `in the zone after ${entry} ms`;
      });
    } finally {
      on = false;
      await loop;
      const log = await p?.page
        .evaluate(() => ({ log: globalThis.__mem.log, links: globalThis.__mem.links }))
        .catch(() => null);
      writeFileSync(join(c.report.dir, 'memory.json'), JSON.stringify({ rows, series, log }, null, 1));
    }
    await c.step('No context lost', async () => {
      c.assert(
        rows.every((r) => !r.gl.lost),
        'a WebGL context was lost',
      );
    });
  },
};
