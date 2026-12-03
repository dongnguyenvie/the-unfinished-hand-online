// The creature crowd bench (issue 338, P3 drawing): a mixed crowd of 1, 10 or 40 creatures, pets and bosses in
// Hearthmere's plaza, drawn raymarched (the default, sprite cache on or off) and as baked part meshes, timed in one
// page. Debug only (`pnpm` tool: apps/web/tools/creature-bench.mjs, headed Chrome; needs VITE_DEBUG_TOOLS=1).
//   ?phase=link&path=ray|mesh   one path's programs for the whole mix, from the first request to linked, and the first
//                               frame that draws them (a fresh profile each run: cold; again: warm)
//   ?phase=ab&n=1,10,40&rounds=8   the three variants in turn, in one page: 120 whole frames back to back timed to a
//                               sync (the GPU busy, its clock up), then 60 with the GPU timers (the entity pass's ms)
/* eslint-disable @typescript-eslint/no-explicit-any -- the renderer is untyped JavaScript */
export {};

const params = new URLSearchParams(location.search);
const phase = params.get('phase') ?? 'ab';
const path = params.get('path') ?? 'mesh';
const sizes = (params.get('n') ?? '1,10,40').split(',').map(Number);
const rounds = Number(params.get('rounds') ?? 8);
/** `?lod=0|1`: the meshes' level 0 (1.5 mm) or level 1 (6 mm) always; default by on-screen size (under 300 px across: level 1). */
const lodParam = params.get('lod');
const lod = lodParam === null ? undefined : (Number(lodParam) as 0 | 1);
/**
 * `?salt=<n>` changes the value of PI in every shader source (`#define PI 3.14159265` becomes `3.14` plus n / 10000), so
 * the first run with a new n compiles every program cold (below Chrome too: the system's shader cache is keyed by the
 * translated source, and a comment would not change that; n must differ by 1 or more) and a second run with the same
 * n warm.
 */
const salt = params.get('salt');
/** The bytes of every shader source made, by stage (the link phase reports their sums). */
const sizes_ = { vs: 0, fs: 0, programs: 0 };
{
  const proto = WebGL2RenderingContext.prototype;
  const shaderSource = proto.shaderSource;
  proto.shaderSource = function (this: WebGL2RenderingContext, sh: WebGLShader, text: string): void {
    const t = salt
      ? text.replace('#define PI 3.14159265', `#define PI ${(3.14 + Number(salt) / 10000).toFixed(4)}`)
      : text;
    if (/\bgl_Position\b/.test(t)) sizes_.vs += t.length;
    else if (/layout\(location = 0\) out vec4 oColor/.test(t)) {
      sizes_.fs += t.length;
      sizes_.programs++;
    }
    shaderSource.call(this, sh, t);
  };
}
const graphics = (params.get('graphics') ?? 'high') as 'high' | 'medium' | 'low';

declare global {
  interface Window {
    __bench?: unknown;
  }
}

/** The mix, in the order it is dealt: critters, pets, monsters and a boss (rank 2) of every look the pass draws. */
const MIX: { id: string; rank: number }[] = [
  { id: 'sproutling', rank: 0 },
  { id: 'blotmastiff', rank: 0 },
  { id: 'mantlet', rank: 0 },
  { id: 'bristlehog', rank: 0 },
  { id: 'quillfinch', rank: 0 },
  { id: 'cragling', rank: 0 },
  { id: 'scrawlhorn', rank: 1 },
  { id: 'puffcap', rank: 0 },
  { id: 'hatchbeetle', rank: 0 },
  { id: 'shellsnap', rank: 0 },
  { id: 'gall', rank: 0 },
  { id: 'colossus', rank: 2 },
  { id: 'wisp', rank: 0 },
  { id: 'smudgemoth', rank: 0 },
  { id: 'wickmoth', rank: 0 },
  { id: 'old_hog', rank: 0 },
];

const now = (): number => performance.now();
const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));
const median = (v: number[]): number => [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)] ?? 0;

async function main(): Promise<unknown> {
  // The same particles and choices each run.
  let seed = 12345;
  Math.random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  const mod: any = await import('@repo/renderer-three/pencil');
  const { loadProps } = await import('../features/mmo/world-props');
  const { PencilView, makeEntity, TUNICS, HAIRS, pencilOf } = mod;
  const canvas = document.getElementById('view') as HTMLCanvasElement;
  const view = new PencilView(canvas, { graphics, props: loadProps });
  const gl = view.renderer.gl as WebGL2RenderingContext;
  view.resize(canvas.clientWidth, canvas.clientHeight, 1);
  const r = view.renderer;
  const pixel = new Uint8Array(4);
  const sync = (): void => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
  };
  // The first frame's programs (world, sky, post) linked and drawn once before anything is timed.
  while (!view.ready()) await nextFrame();

  const crowd = (n: number): any[] => {
    const list: any[] = [];
    const hero = makeEntity('player', 'humanoid');
    hero.grow = 0;
    hero.x = 3.5 + 3 * 1.6;
    hero.z = 6.5 + 1.6;
    hero.y = view.world.surface(hero.x, hero.z);
    list.push(hero);
    for (let i = 0; i < n; i++) {
      const m = MIX[i % MIX.length] as { id: string; rank: number };
      const e = makeEntity('monster', m.id);
      e.colors = [
        pencilOf(TUNICS[i % TUNICS.length]),
        pencilOf(TUNICS[(i + 3) % TUNICS.length]),
        pencilOf(HAIRS[i % HAIRS.length]),
      ];
      e.seed = ((i * 0.6180339) % 1) + 0.01;
      e.rank = m.rank;
      e.scale = m.rank === 2 ? 1.55 : m.rank === 1 ? 1.28 : 1;
      // A grid in front of the camera, 1.6 m apart, 8 across.
      e.x = 3.5 + (i % 8) * 1.6;
      e.z = 6.5 + Math.floor(i / 8) * 1.6;
      e.y = view.world.surface(e.x, e.z);
      e.move = i % 2;
      e.walk = i * 0.7;
      e.yaw = (i % 8) * 0.8;
      list.push(e);
    }
    return list;
  };
  const scene = (n: number): any => {
    const entities = crowd(n);
    const player = entities[0];
    view.fill(player.x, player.z);
    view.snap(player.x, player.y, player.z);
    return { entities, player, target: null, hour: 12, time: 0, hurt: 0, fade: 1, paused: false };
  };
  const ids = [...new Set(MIX.map((m) => m.id))];
  const { useMeshFigures } = await import('../features/debug/mesh-figures');

  if (phase === 'link') {
    const before = { ...sizes_ };
    const s = scene(40);
    const t0 = now();
    if (path === 'mesh') await useMeshFigures(view, ids, { lod });
    const made = now();
    const meshes = (view as any).frame.meshFigures;
    // The raymarched figures' programs are asked for by their first draw (EntityPass.ready); the mesh programs by `use`.
    let frames = 0;
    for (;;) {
      s.time += 1 / 60;
      view.render(s, 1 / 60);
      frames++;
      await nextFrame();
      if (path === 'mesh' ? meshes.ready() : ids.every((id) => r.entityPass.ready(id))) break;
      if (frames > 3000) throw new Error('programs did not link');
    }
    const linked = now();
    // The first frame that draws them: pipelines built at the first draw (ANGLE Metal, D3D11).
    const d0 = now();
    s.time += 1 / 60;
    view.render(s, 1 / 60);
    sync();
    const firstDraw = now() - d0;
    s.time += 1 / 60;
    const d1 = now();
    view.render(s, 1 / 60);
    sync();
    const secondDraw = now() - d1;
    const info = gl.getExtension('WEBGL_debug_renderer_info');
    return {
      phase,
      path,
      renderer: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
      programs: ids.length,
      requestMs: made - t0,
      linkedMs: linked - t0,
      firstDrawMs: firstDraw,
      secondDrawMs: secondDraw,
      meshed: meshes ? meshes.count : 0,
      // What this path's programs came to: the vertex and fragment sources (bytes) and how many fragment shaders.
      shaderBytes: {
        vs: sizes_.vs - before.vs,
        fs: sizes_.fs - before.fs,
        programs: sizes_.programs - before.programs,
      },
      figuresDrawn: view.figuresDrawn,
    };
  }

  // The A/B: raymarched (sprite cache on, the default), raymarched with it off, and meshes.
  await useMeshFigures(view, ids, { lod });
  const meshes = (view as any).frame.meshFigures;
  while (!meshes.ready()) await nextFrame();
  const warmUp = async (s: any): Promise<void> => {
    for (let i = 0; i < 60; i++) {
      s.time += 1 / 60;
      view.render(s, 1 / 60);
      await nextFrame();
    }
  };
  type Variant = 'ray' | 'ray-nosprite' | 'mesh';
  const VARIANTS: Variant[] = ['ray', 'mesh', 'ray-nosprite'];
  const out: Record<string, Record<Variant, { frame: number[]; entities: number[] }> & { meshed: number }> = {};
  for (const n of sizes) {
    const s = scene(n);
    const side = (): { frame: number[]; entities: number[] } => ({ frame: [], entities: [] });
    const res = { ray: side(), 'ray-nosprite': side(), mesh: side(), meshed: 0 };
    out[String(n)] = res;
    // Every raymarched program linked for this crowd.
    view.useMeshFigures(null);
    while (!ids.every((id) => r.entityPass.ready(id))) {
      s.time += 1 / 60;
      view.render(s, 1 / 60);
      await nextFrame();
    }
    for (let k = 0; k < rounds; k++) {
      const order = k % 2 ? [...VARIANTS].reverse() : VARIANTS;
      for (const v of order) {
        view.useMeshFigures(v === 'mesh' ? meshes : null);
        view.sprites.enabled = v !== 'ray-nosprite';
        await warmUp(s);
        (view as any).renderer.held.drop();
        sync();
        const a0 = now();
        for (let i = 0; i < 120; i++) {
          s.time += 1 / 60;
          (view as any).renderer.held.drop();
          view.render(s, 1 / 60);
        }
        sync();
        res[v].frame.push(+((now() - a0) / 120).toFixed(3));
        view.profile(true, 'fence');
        for (let i = 0; i < 60; i++) {
          s.time += 1 / 60;
          (view as any).renderer.held.drop();
          view.render(s, 1 / 60);
          await nextFrame();
        }
        res[v].entities.push(+(view.readProfile() as any).gpu.entities.toFixed(3));
        view.profile(false);
        if (v === 'mesh') res.meshed = meshes.count;
      }
    }
    view.sprites.enabled = true;
  }
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const summary: Record<string, unknown> = {};
  for (const [n, v] of Object.entries(out))
    summary[n] = {
      meshed: v.meshed,
      ...Object.fromEntries(
        VARIANTS.map((k) => [
          k,
          { frameMs: median(v[k].frame), entityMs: median(v[k].entities), frame: v[k].frame, entities: v[k].entities },
        ]),
      ),
    };
  return {
    phase,
    renderer: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
    graphics,
    rounds,
    summary,
  };
}

main().then(
  (r) => {
    window.__bench = r;
    document.title = 'done';
  },
  (e) => {
    window.__bench = { error: String(e?.stack ?? e) };
    document.title = 'done';
  },
);
