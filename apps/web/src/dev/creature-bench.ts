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
const ALL: { id: string; rank: number }[] = [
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
  { id: 'last_frame', rank: 2 },
  { id: 'wisp', rank: 0 },
  { id: 'smudgemoth', rank: 0 },
  { id: 'wickmoth', rank: 0 },
  { id: 'old_hog', rank: 0 },
];
/** Drawn only as meshes: not in the mix, whose raymarched half would draw their stand-in. `?only=` names them. */
const DRAWN: { id: string; rank: number }[] = [
  { id: 'plumb_knight', rank: 0 },
  { id: 'charcoal_hound', rank: 0 },
  { id: 'lock_box', rank: 0 },
  { id: 'blot_ogre', rank: 0 },
  { id: 'sketch_wyvern', rank: 0 },
  { id: 'charcoal_manticore', rank: 0 },
  { id: 'ink_drake', rank: 0 },
  { id: 'crosshatch_fiend', rank: 1 },
  { id: 'tatter_cloak', rank: 1 },
  { id: 'colossus', rank: 2 },
];
/** `?only=<archetype>&scale=<n>` (cost): nothing but that creature, no hero, at its scale in the game. */
const only = params.get('only');
const onlyScale = Number(params.get('scale') ?? 1);
const MIX = only ? [...ALL, ...DRAWN].filter((m) => m.id === only) : ALL;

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
  // The production switch's path (cost, cold, meshonly): every baked figure (or, `?all=0`, only the test figure drawn
  // only as meshes) loads through PencilViewOptions.meshFigures, as in play.
  const switched = phase === 'cost' || phase === 'cold' || phase === 'meshonly' || phase === 'look';
  let files: Record<string, () => Promise<ArrayBuffer>> = {};
  if (switched) {
    const { figureFiles } = await import('../features/mmo/mesh-figures');
    const { devMeshOnly } = await import('./mesh-only');
    files = { ...figureFiles(), ...devMeshOnly() };
  }
  const view = new PencilView(canvas, {
    graphics,
    props: loadProps,
    ...(switched ? { meshFigures: { all: phase !== 'meshonly' && params.get('all') !== '0', files } } : {}),
  });
  const gl = view.renderer.gl as WebGL2RenderingContext;
  // `?phone=1`: the page is 844 x 390 at a pixel ratio of 3 (the tool's viewport), the internal scale pinned at 0.55
  // and the figures' pixel ratio the Graphics setting's cap.
  const phone = params.get('phone') === '1';
  view.resize(canvas.clientWidth, canvas.clientHeight, phone ? devicePixelRatio : 1);
  const r = view.renderer;
  if (phone) r.pinScale(0.55, graphics, graphics === 'low' ? 1 : 2);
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
  if (phase === 'cost') return cost(view, ids, crowd, sync);
  if (phase === 'cold') return cold(view, ids, crowd, sync);
  if (phase === 'meshonly') return meshOnly(view, sync);
  if (phase === 'look') return look(view, ids);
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

/** Every n-th figure of the cost crowd is a hero (the humanoid), in a look of its own. */
const HERO_EVERY = 4;

/** A cost crowd: `n` figures, every fourth a hero, the others the mix; walking on the spot (`run`) or standing. */
function costCrowd(mod: any, view: any, n: number): any[] {
  const { makeEntity, TUNICS, HAIRS, pencilOf } = mod;
  const list: any[] = [];
  for (let i = 0; i < n; i++) {
    const hero = !only && i % HERO_EVERY === 0;
    const m = MIX[only ? 0 : (i - Math.floor(i / HERO_EVERY) - 1 + MIX.length) % MIX.length] as {
      id: string;
      rank: number;
    };
    const e = hero ? makeEntity('player', 'humanoid') : makeEntity('monster', m.id);
    e.colors = [
      pencilOf(TUNICS[i % TUNICS.length]),
      pencilOf(TUNICS[(i + 3) % TUNICS.length]),
      pencilOf(HAIRS[i % HAIRS.length]),
    ];
    e.seed = ((i * 0.6180339) % 1) + 0.01;
    if (hero) {
      // A figure under grow 0.01 is not drawn (pencil-view.ts): #383's crowd left its heroes out so.
      e.grow = 1;
      e.hairStyle = i % 8;
      e.cloak = i % 5;
      e.extra = i % 3;
    } else {
      e.rank = m.rank;
      e.scale = (m.rank === 2 ? 1.55 : m.rank === 1 ? 1.28 : 1) * onlyScale;
    }
    e.x = 3.5 + (i % 8) * 1.6;
    e.z = 6.5 + Math.floor(i / 8) * 1.6;
    e.y = view.world.surface(e.x, e.z);
    e.walk = i * 0.7;
    e.yaw = (i % 8) * 0.8;
    list.push(e);
  }
  return list;
}

/** The switch's set once every archetype `ids` names is on (loaded, linked and drawn once at a "loading screen"). */
async function switchOn(view: any, ids: string[], s: any): Promise<any> {
  view.wantMeshFigures(ids);
  for (let f = 0; !view.meshFiguresSettled(); f++) {
    s.time += 1 / 60;
    view.render(s, 1 / 60);
    await nextFrame();
    if (f > 3000) throw new Error('the figure meshes did not load');
  }
  view.warmMeshFigures();
  const states = view.meshFiguresInfo.states as Record<string, string>;
  const off = ids.filter((id) => states[id] !== 'on' && states[id] !== 'none');
  if (off.length) throw new Error(`not on: ${off.map((id) => `${id} ${states[id]}`).join(', ')}`);
  return view.frame.meshFigures;
}

/**
 * Raymarched against meshes through the production switch, the sprite cache on as in play: for each crowd size, the
 * figures walking (running on the spot) and standing, `rounds` rounds of each path in turn. A round: 120 whole frames
 * back to back timed to a sync (the GPU busy), 60 with fence timers (the entity pass's GPU ms, its figures' outline and
 * meshes with it) and 60 with the CPU's (the JS of `render`, ms a frame).
 */
async function cost(view: any, ids: string[], _crowd: unknown, sync: () => void): Promise<unknown> {
  const mod: any = await import('@repo/renderer-three/pencil');
  const r = view.renderer;
  const all = [...ids, 'humanoid'];
  const base = costCrowd(mod, view, 1);
  const scene = (entities: any[]): any => {
    const player = entities[0];
    view.fill(player.x, player.z);
    view.snap(player.x, player.y, player.z);
    return { entities, player, target: null, hour: 12, time: 0, hurt: 0, fade: 1, paused: false };
  };
  const set = await switchOn(view, all, scene(base));
  // `?budget=1`: a model over its budget is drawn at level 1 always, the stand-in for the lighter one to come.
  const standIns: string[] = [];
  if (params.get('budget') === '1')
    for (const p of set.passes) {
      const archetype = p.rig.archetype as string;
      const boss = MIX.some((m) => m.id === archetype && m.rank === 2);
      if (archetype === 'humanoid' || p.stats.triangles <= (boss ? 6000 : 3000)) continue;
      p.level1Across = Infinity;
      standIns.push(`${archetype} ${p.stats.triangles} -> ${p.stats.triangles1}`);
    }
  type Path = 'ray' | 'mesh';
  const use = (p: Path): void => {
    view.frame.meshFigures = p === 'mesh' ? set : null;
    for (const id of all) view.sprites.dropArchetype(id);
  };
  const step = (s: any, run: boolean): void => {
    s.time += 1 / 60;
    if (run) for (const e of s.entities) e.walk += (1 / 60) * 5.5;
    (view as any).renderer.held.drop();
    view.render(s, 1 / 60);
  };
  const motions = (params.get('motion') ?? 'run,stand').split(',');
  const out: Record<string, any> = {};
  for (const n of sizes)
    for (const motion of motions) {
      const run = motion === 'run';
      const s = scene(costCrowd(mod, view, n));
      for (const e of s.entities) e.move = run ? 2 : 0;
      // Every raymarched program of the crowd linked.
      use('ray');
      while (![...ids].every((id) => r.entityPass.ready(id)) || !r.entityPass.ready('humanoid')) {
        step(s, run);
        await nextFrame();
      }
      const res: Record<Path, { frame: number[]; entities: number[]; cpu: number[]; cells: string[] }> = {
        ray: { frame: [], entities: [], cpu: [], cells: [] },
        mesh: { frame: [], entities: [], cpu: [], cells: [] },
      };
      for (let k = 0; k < rounds; k++)
        for (const p of (k % 2 ? ['mesh', 'ray'] : ['ray', 'mesh']) as Path[]) {
          use(p);
          for (let i = 0; i < 60; i++) {
            step(s, run);
            await nextFrame();
          }
          sync();
          const a0 = now();
          for (let i = 0; i < 120; i++) step(s, run);
          sync();
          res[p].frame.push(+((now() - a0) / 120).toFixed(3));
          view.profile(true, 'fence');
          for (let i = 0; i < 60; i++) {
            step(s, run);
            await nextFrame();
          }
          const prof = view.readProfile() as any;
          res[p].entities.push(+prof.gpu.entities.toFixed(3));
          // The sprite cache a frame: figures marched (or inked) into a cell / composited from one / drawn live.
          const sp = prof.sprites;
          res[p].cells.push(`${sp.marched.toFixed(1)}/${sp.cached.toFixed(1)}/${sp.live.toFixed(1)}`);
          view.profile(true, 'cpu');
          for (let i = 0; i < 60; i++) {
            step(s, run);
            await nextFrame();
          }
          res[p].cpu.push(+(view.readProfile() as any).cpuMs.p50.toFixed(3));
          view.profile(false);
        }
      out[`${n} ${motion}`] = Object.fromEntries(
        (['ray', 'mesh'] as Path[]).map((p) => [
          p,
          {
            frameMs: median(res[p].frame),
            entityMs: median(res[p].entities),
            cpuMs: median(res[p].cpu),
            frame: res[p].frame,
            entities: res[p].entities,
            cpu: res[p].cpu,
            cells: res[p].cells,
          },
        ]),
      );
    }
  use('ray');
  const info = view.renderer.gl.getExtension('WEBGL_debug_renderer_info');
  const t = view.renderer.targets;
  return {
    phase,
    renderer: info ? view.renderer.gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '',
    graphics,
    phone: params.get('phone') === '1',
    size: {
      canvas: [r.size.width, r.size.height],
      inner: [t.scene.width, t.scene.height],
      ent: [t.ent.width, t.ent.height],
    },
    rounds,
    standIns,
    summary: out,
  };
}

/**
 * The cold start of one path for the whole mix and the hero (`?path=ray|mesh`; `?salt` makes it cold): from the first
 * ask to every program linked, the first draws, and the longest frame while it loads. The mesh path is the switch's,
 * as a zone's loading screen runs it (files, parse, upload, link, then a draw of each program off screen); a page with
 * the switch on compiles the raymarched programs too (a figure is drawn so until its meshes are ready).
 */
async function cold(view: any, ids: string[], _crowd: unknown, sync: () => void): Promise<unknown> {
  const mod: any = await import('@repo/renderer-three/pencil');
  const r = view.renderer;
  const all = [...ids, 'humanoid'];
  const crowd = costCrowd(mod, view, 40);
  const player = crowd[0];
  view.fill(player.x, player.z);
  view.snap(player.x, player.y, player.z);
  // An empty scene while it loads: no figure asks for a raymarched program.
  const empty = { entities: [], player, target: null, hour: 12, time: 0, hurt: 0, fade: 1, paused: false };
  for (let i = 0; i < 10; i++) {
    view.render(empty, 1 / 60);
    await nextFrame();
  }
  let longest = 0;
  let last = now();
  const t0 = now();
  if (path === 'mesh') view.wantMeshFigures(all);
  else view.wantFigures(all);
  let frames = 0;
  for (;;) {
    empty.time += 1 / 60;
    view.render(empty, 1 / 60);
    await nextFrame();
    const t = now();
    longest = Math.max(longest, t - last);
    last = t;
    frames++;
    if (path === 'mesh' ? view.meshFiguresSettled() : all.every((id) => r.entityPass.ready(id))) break;
    if (frames > 6000) throw new Error('programs did not link');
  }
  const linked = now();
  // The first draws: the switch's off screen (a loading screen's), the raymarched ones warmed as the loading screen does.
  const d0 = now();
  if (path === 'mesh') view.warmMeshFigures();
  else for (const id of all) r.entityPass.warm(id, r.targets.ent);
  sync();
  const warm = now() - d0;
  const s = { ...empty, entities: crowd };
  if (path === 'ray') view.frame.meshFigures = null;
  const f0 = now();
  view.render(s, 1 / 60);
  sync();
  const firstFrame = now() - f0;
  const info = view.renderer.gl.getExtension('WEBGL_debug_renderer_info');
  return {
    phase,
    path,
    renderer: info ? view.renderer.gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : '',
    linkedMs: +(linked - t0).toFixed(1),
    longestFrameMs: +longest.toFixed(1),
    warmMs: +warm.toFixed(1),
    firstFrameMs: +firstFrame.toFixed(1),
    states: view.meshFiguresInfo?.states,
    shaderBytes: { ...sizes_ },
  };
}

/**
 * The look of the hero, a hog, a blotmastiff and a boss raymarched (`ray`), and as meshes (`mesh`): at play distance over 8 frames of a run (`play-<path>-<f>`) and close
 * up, one figure at a time (`close-<id>-<path>`).
 */
async function look(view: any, ids: string[]): Promise<unknown> {
  const mod: any = await import('@repo/renderer-three/pencil');
  const cast = [
    { id: 'humanoid', rank: 0 },
    { id: 'bristlehog', rank: 0 },
    { id: 'blotmastiff', rank: 0 },
    { id: 'last_frame', rank: 2 },
  ];
  const entities = cast.map((c, i) => {
    const e = c.id === 'humanoid' ? mod.makeEntity('player', 'humanoid') : mod.makeEntity('monster', c.id);
    e.colors = [
      mod.pencilOf(mod.TUNICS[(i + 1) % mod.TUNICS.length]),
      mod.pencilOf(mod.TUNICS[(i + 4) % mod.TUNICS.length]),
      mod.pencilOf(mod.HAIRS[i % mod.HAIRS.length]),
    ];
    e.seed = ((i * 0.6180339) % 1) + 0.01;
    if (c.id === 'humanoid') {
      e.grow = 1;
      e.hairStyle = 2;
      e.cloak = 1;
      e.extra = 1;
    } else {
      e.rank = c.rank;
      e.scale = c.rank === 2 ? 1.55 : 1;
    }
    e.x = 3.5 + i * 1.7;
    e.z = 6.5;
    e.y = view.world.surface(e.x, e.z);
    e.yaw = 0.9;
    e.move = 2;
    return e;
  });
  const mid = entities[1];
  const s: any = { entities, player: mid, target: null, hour: 12, time: 0, hurt: 0, fade: 1, paused: false };
  view.fill(mid.x + 0.85, mid.z);
  view.snap(mid.x + 0.85, mid.y, mid.z);
  const set = await switchOn(view, [...ids, 'humanoid'], s);
  const gl = view.renderer.gl as WebGL2RenderingContext;
  const shots: Record<string, string> = {};
  const use = (p: string): void => {
    view.frame.meshFigures = p === 'ray' ? null : set;
    for (const c of cast) view.sprites.dropArchetype(c.id);
  };
  const render = (): void => {
    s.time += 1 / 60;
    for (const e of entities) e.walk += (1 / 60) * 5.5;
    view.render(s, 1 / 60);
  };
  const cam = view.camera;
  const play = cam.goal.distance;
  for (const p of ['ray', 'mesh']) {
    use(p);
    cam.goal.distance = play;
    s.player = mid;
    view.snap(mid.x + 0.85, mid.y, mid.z);
    for (const e of entities) e.walk = 0;
    s.time = 0;
    for (let i = 0; i < 30; i++) {
      render();
      await nextFrame();
    }
    // Drawn and read in one task: the canvas is cleared once the frame is shown.
    for (let f = 0; f < 8; f++) {
      render();
      shots[`play-${p}-${f}`] = (gl.canvas as HTMLCanvasElement).toDataURL('image/png');
      await nextFrame();
    }
    for (const e of entities) {
      cam.goal.distance = 3.2 * (e.scale ?? 1);
      s.player = e;
      view.snap(e.x, e.y - 0.4, e.z);
      for (let i = 0; i < 20; i++) {
        render();
        await nextFrame();
      }
      render();
      shots[`close-${e.archetype ?? e.kind}-${p}`] = (gl.canvas as HTMLCanvasElement).toDataURL('image/png');
    }
  }
  return { phase, shots };
}

/**
 * The figure drawn only as meshes (dev/mesh-only.ts) through the switch, off for the rest: its stand-in (a smudge and
 * its shadow) is drawn from the first frame, its meshes once loaded, out of view first. Returns its states and how
 * many px of the stand-in and of the meshes differ from the empty ground, for each step.
 */
async function meshOnly(view: any, sync: () => void): Promise<unknown> {
  const mod: any = await import('@repo/renderer-three/pencil');
  const { DEV_MESH_ONLY } = await import('./mesh-only');
  const e = mod.makeEntity('monster', DEV_MESH_ONLY);
  e.colors = [mod.pencilOf(mod.TUNICS[2]), mod.pencilOf(mod.TUNICS[5]), mod.pencilOf(mod.HAIRS[1])];
  e.x = 5;
  e.z = 7;
  e.y = view.world.surface(e.x, e.z);
  e.yaw = 0.6;
  const hero = mod.makeEntity('player', 'humanoid');
  hero.x = 3;
  hero.z = 5;
  hero.y = view.world.surface(hero.x, hero.z);
  view.fill(hero.x, hero.z);
  view.snap(hero.x, hero.y, hero.z);
  const s: any = {
    entities: [hero, e],
    player: hero,
    target: null,
    hour: 12,
    time: 0,
    hurt: 0,
    fade: 1,
    paused: false,
  };
  const gl = view.renderer.gl as WebGL2RenderingContext;
  // Drawn and read in one task: the canvas is cleared once the frame is shown.
  const grab = (): string => {
    s.time += 1 / 60;
    view.render(s, 1 / 60);
    return (gl.canvas as HTMLCanvasElement).toDataURL('image/png');
  };
  const shots: Record<string, string> = {};
  const states: string[] = [];
  const frame = async (): Promise<void> => {
    s.time += 1 / 60;
    view.render(s, 1 / 60);
    sync();
    await nextFrame();
  };
  // In view from the first frame: the stand-in, while the switch loads it (it is never turned on in view).
  for (let i = 0; i < 90; i++) {
    await frame();
    states.push(view.meshFiguresInfo?.states[DEV_MESH_ONLY] ?? '-');
  }
  shots.standIn = grab();
  // Out of view for a moment: it goes over.
  s.entities = [hero];
  for (let i = 0; i < 40; i++) await frame();
  s.entities = [hero, e];
  for (let i = 0; i < 30; i++) await frame();
  shots.idle = grab();
  const clipShots: [string, () => void][] = [
    ['walk', () => ((e.move = 1), (e.walk = 0.9))],
    ['attack', () => ((e.move = 0), (e.action = 1), (e.actionT = 0.5))],
    ['hurt', () => ((e.action = 7), (e.actionT = 0.5))],
    ['death', () => ((e.action = 5), (e.actionT = 1))],
  ];
  for (const [name, set] of clipShots) {
    set();
    for (let i = 0; i < 6; i++) await frame();
    shots[name] = grab();
  }
  return {
    phase,
    states: [...new Set(states)],
    final: view.meshFiguresInfo,
    meshed: view.frame.meshFigures?.count ?? 0,
    shots,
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
