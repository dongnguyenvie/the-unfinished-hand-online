// The shader compile bench (docs/performance.md, "Windows (geekom)": issue 119). Not part of the game's build:
// `node apps/web/tools/shader-bench.mjs` serves shader-bench.html and drives it in a headed Chrome or Edge with a fresh
// profile (a cold shader cache).
//
// The page makes the pencil renderer as the game does, then every program the game uses, and times each one from its
// compile call to the moment its status is known: on ANGLE D3D11 that is where FXC runs. It records the time the main
// thread was blocked waiting (a status read before the driver is done), then draws a scene for `frames` frames and
// records the slowest of them (first-use hitches). `?dump=1` compiles without linking and keeps ANGLE's translated
// source of every shader (WEBGL_debug_shaders; Chrome needs --enable-privileged-webgl-extensions), which on D3D11 is
// the HLSL given to FXC.

/* eslint-disable @typescript-eslint/no-explicit-any */
export {};
const params = new URLSearchParams(location.search);
const dump = params.get('dump') === '1';
const frames = Number(params.get('frames') ?? 240);
const graphics = params.get('graphics') ?? 'high';
const split = params.get('split');
const entLoop = params.get('entloop') as 'all' | 'large' | 'none' | null;
const warmEach = params.get('warm') === '1';
/** Half the figures are creatures (issue 170: the creatures' march differs between the ENT_ONE_LOOP forms). */
const creatures = params.get('creatures') === '1';
const CREATURES = ['inkwell', 'wisp', 'drop', 'blotmastiff', 'sproutling', 'colossus'];
/** `?shot=1`: a still scene drawn 40 times at a fixed time, then its pixels (a before/after picture comparison). */
const still = params.get('shot') === '1';
/** Draws the props as baked meshes (issue 338, P4b). */
const meshProps = params.get('meshprops') === '1';
const hour = Number(params.get('hour') ?? 12);
/** `?mesh=1`: the terrain as meshes with a shadow map (PencilView.meshTerrain, issue 338 P4a). */
const mesh = params.get('mesh') === '1';
/**
 * `?ab=<rounds>` (with `mesh=1`): after the run, the frame time with the mesh terrain off and on in turn (off, on, on,
 * off per two rounds): 120 whole frames each from where the run ended, drawn back to back (the GPU busy, its clock up)
 * and timed to a sync, in one page, as the GPU's clock moves too much between two runs to compare them. Only the world
 * pass differs between the two. With `meshprops=1` too, both flags are turned off and on together (P4a with P4b: the
 * props as meshes, casting into the shadow map) against both off.
 */
const abRounds = Number(params.get('ab') ?? 0);
/** `?abwalk=1`: the A/B's frames walk (the static shadow layer is rebuilt as the focus moves), instead of standing. */
const abWalk = params.get('abwalk') === '1';
/** `?meshfigs=1` (issue 338 P1): the baked humanoid meshes draw the figures they cover (debug kit; needs VITE_DEBUG_TOOLS). */
const meshFigs = params.get('meshfigs') === '1';
/**
 * `?abfigs=<rounds>` (with `meshfigs=1`): after the run, the mesh figures off and on in turn (off, on, on, off per two
 * rounds), from where the run ended: 120 whole frames back to back timed to a sync (the GPU busy, its clock up), then 60
 * with the renderer's GPU timers (the entity pass's ms), in one page, as the GPU's clock moves too much between runs.
 */
const abFigs = Number(params.get('abfigs') ?? 0);
/** `?wardens=1`: every humanoid in the warden's kit (P1's one look), not warden, emberwright, strider. */
const wardens = params.get('wardens') === '1';
/**
 * `?crowd=<n>` (issue 338 P2): n humanoids in mixed looks instead of the 12 figures: every kit (the townsfolk's too),
 * hair style, cloak and face in turn, some with a helm or a shield, in a grid around the player.
 */
const crowd = Number(params.get('crowd') ?? 0);
/** `?meshlod=<px>` (issue 338 P2): the mesh figures' `level1Across` (a figure less than this across draws level 1; 0 never). */
const meshLod = params.get('meshlod');

declare global {
  interface Window {
    __bench?: unknown;
  }
}

const now = (): number => performance.now();
const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));

interface Record_ {
  label: string;
  fsBytes: number;
  start: number;
  done: number;
  blocked: number;
}

const records: Record_[] = [];
const byHandle = new Map<WebGLProgram, Record_>();
/** The first frame's draws, each timed to its completion (a 1-pixel read after it): ANGLE's draw-time compiles. */
const draws: { program: string; ms: number }[] = [];
let timeDraws = false;
const dumped = new Map<Record_, { vs: string; fs: string; glslFs: string }>();
let current = '';

function labelOf(fs: string): string {
  const steps = /#define MARCH_STEPS (\d+)/.exec(fs);
  if (steps && /#define PROP_MESH 1/.test(fs))
    return 'world-mesh:' + ({ 120: 'high', 100: 'medium', 84: 'low' }[Number(steps[1])] ?? steps[1]);
  if (/#define SHADOW_STEPS/.test(fs) && /uniform vec3 uLeafPal/.test(fs)) return 'props';
  if (steps) return 'world:' + ({ 120: 'high', 100: 'medium', 84: 'low' }[Number(steps[1])] ?? steps[1]);
  if (/#define PAPER_ONLY/.test(fs)) return 'final:paper';
  if (/out vec4 oEdge;/.test(fs)) return 'ink';
  if (/uniform sampler2D uPaper,/.test(fs)) return 'composite';
  if (/uniform sampler2D uLay, uGbuf/.test(fs)) return 'final';
  return current || `program ${records.length + 1}`;
}

/** Times every program through the WebGL calls the renderer makes (any version of gl.js). */
function instrument(): void {
  const proto = WebGL2RenderingContext.prototype as any;
  const sources = new WeakMap<WebGLShader, string>();
  const shaderStart = new WeakMap<WebGLShader, number>();
  const attached = new WeakMap<WebGLProgram, WebGLShader[]>();
  const rec = new WeakMap<WebGLProgram, Record_>();
  const { shaderSource, compileShader, attachShader, linkProgram, getProgramParameter, getShaderParameter } = proto;
  proto.shaderSource = function (this: WebGL2RenderingContext, sh: WebGLShader, text: string): void {
    sources.set(sh, text);
    shaderSource.call(this, sh, text);
  };
  proto.compileShader = function (this: WebGL2RenderingContext, sh: WebGLShader): void {
    shaderStart.set(sh, now());
    compileShader.call(this, sh);
  };
  proto.attachShader = function (this: WebGL2RenderingContext, p: WebGLProgram, sh: WebGLShader): void {
    const list = attached.get(p) ?? [];
    list.push(sh);
    attached.set(p, list);
    attachShader.call(this, p, sh);
  };
  proto.linkProgram = function (this: WebGL2RenderingContext, p: WebGLProgram): void {
    const shaders = attached.get(p) ?? [];
    const fsShader = shaders.find((s) => getShaderParameter.call(this, s, this.SHADER_TYPE) === this.FRAGMENT_SHADER);
    const vsShader = shaders.find((s) => s !== fsShader);
    const fs = (fsShader && sources.get(fsShader)) ?? '';
    const r: Record_ = {
      label: labelOf(fs),
      fsBytes: fs.length,
      start: Math.min(...shaders.map((s) => shaderStart.get(s) ?? now())),
      done: 0,
      blocked: 0,
    };
    records.push(r);
    rec.set(p, r);
    byHandle.set(p, r);
    if (dump) {
      const ext = this.getExtension('WEBGL_debug_shaders');
      const tr = (s: WebGLShader | undefined): string => (s && ext ? (ext.getTranslatedShaderSource(s) ?? '') : '');
      dumped.set(r, { vs: tr(vsShader), fs: tr(fsShader), glslFs: fs });
      r.done = now();
      return;
    }
    linkProgram.call(this, p);
  };
  proto.getProgramParameter = function (this: WebGL2RenderingContext, p: WebGLProgram, pname: number): unknown {
    const r = rec.get(p);
    if (dump && r) {
      if (pname === this.LINK_STATUS || pname === 0x91b1) return true;
      if (pname === this.ACTIVE_UNIFORMS) return 0;
    }
    const t = now();
    const v = getProgramParameter.call(this, p, pname);
    if (r && !r.done) {
      const took = now() - t;
      if (pname === this.LINK_STATUS) {
        r.blocked += took;
        r.done = now();
      } else if (pname === 0x91b1 /* COMPLETION_STATUS_KHR */) {
        r.blocked += took;
        if (v) r.done = now();
      }
    }
    return v;
  };
  let using: WebGLProgram | null = null;
  const useProgram = proto.useProgram;
  proto.useProgram = function (this: WebGL2RenderingContext, p: WebGLProgram | null): void {
    using = p;
    useProgram.call(this, p);
  };
  const px = new Uint8Array(16);
  for (const name of ['drawArrays', 'drawArraysInstanced', 'drawElements', 'drawElementsInstanced']) {
    const draw = proto[name];
    proto[name] = function (this: WebGL2RenderingContext, ...a: unknown[]): void {
      if (!timeDraws) return draw.apply(this, a);
      const t = now();
      draw.apply(this, a);
      const fb = this.getParameter(this.FRAMEBUFFER_BINDING);
      const rb = this.getParameter(this.READ_FRAMEBUFFER_BINDING);
      this.bindFramebuffer(this.READ_FRAMEBUFFER, fb);
      const ok = this.checkFramebufferStatus(this.READ_FRAMEBUFFER) === this.FRAMEBUFFER_COMPLETE;
      if (ok) {
        try {
          this.readPixels(0, 0, 1, 1, this.RGBA, this.UNSIGNED_BYTE, px);
        } catch {
          /* a float target: the read fails, the wait happened */
        }
      }
      this.getError();
      this.bindFramebuffer(this.READ_FRAMEBUFFER, rb);
      draws.push({ program: (using && byHandle.get(using)?.label) || '?', ms: +(now() - t).toFixed(1) });
    };
  }
  proto.getShaderParameter = function (this: WebGL2RenderingContext, sh: WebGLShader, pname: number): unknown {
    if (dump && pname === this.COMPILE_STATUS) return true;
    return getShaderParameter.call(this, sh, pname);
  };
}

async function main(): Promise<unknown> {
  instrument();
  if (still) {
    // The same particles and choices each run (ambient pollen, flickers): a seeded Math.random.
    let seed = 12345;
    Math.random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  }
  const t0 = now();
  const mod: any = await import('@repo/renderer-three/pencil');
  const { loadProps } = await import('../features/mmo/mesh-world');
  const { PencilView, makeEntity, CLASS_LOOKS, TUNICS, pencilOf } = mod;
  const canvas = document.getElementById('view') as HTMLCanvasElement;
  let lost = 0;
  canvas.addEventListener('webglcontextlost', () => (lost = now()));
  current = 'view';
  const view = new PencilView(canvas, {
    graphics,
    worldSplit: split === null ? undefined : split === '1',
    entLoop: entLoop ?? undefined,
  });
  if (mesh) await view.meshTerrain(true);
  const gl = view.renderer.gl as WebGL2RenderingContext;
  const made = now();
  view.resize(canvas.clientWidth, canvas.clientHeight, 1);
  const r = view.renderer;
  let meshFigsMs = 0;
  if (meshFigs) {
    current = 'mesh figures';
    const m0 = now();
    const { useMeshFigures } = await import('../features/debug/mesh-figures');
    await useMeshFigures(view, ['humanoid']);
    // The files fetched and read, each vertex's curvature fitted, the buffers made (not the program's link).
    meshFigsMs = now() - m0;
  }
  // Programs made by this tree's renderer carry their names.
  const named = (): void => {
    for (const p of (gl as any).programList ?? []) {
      const x = byHandle.get(p.handle);
      if (x) x.label = p.name;
    }
  };
  named();
  // Every program the game uses. This tree: what a first frame needs compiles at once, in the background, and the rest
  // once it is linked (renderer.ready). An older tree: as its loading (renderer.warm / gear.warm) made them, one by one.
  const { ARCHETYPES } = await import('../../../../packages/renderer-three/src/pencil/vendor/gfx/passes/entities.js');
  const ids = [...(ARCHETYPES as Map<string, unknown>).keys()];
  if (typeof r.ready !== 'function') {
    for (const id of ids) {
      current = 'entity:' + id;
      r.entityPass.program(id);
    }
    current = 'fx';
    r.fxPass.program();
    current = 'gear';
    if (view.gear?.warm) while (!view.gear.warm()) await nextFrame();
  }
  current = '';
  if (typeof r.ready === 'function') while (!r.ready()) await nextFrame();
  // With mesh props too, setMeshProps below waits for the mesh terrain's programs for them (not the prop march's).
  if (mesh && (!meshProps || still)) while (!view.meshTerrainInfo()?.linked) await nextFrame();
  const meshes = meshFigs ? (view as any).frame.meshFigures : null;
  if (meshes) while (!meshes.ready()) await nextFrame();
  if (meshes && meshLod !== null) for (const p of meshes.passes ?? [meshes]) p.level1Across = Number(meshLod);
  named();
  const warmed = now();
  if (dump) {
    const translated: Record<string, unknown> = {};
    for (const [r, t] of dumped) translated[r.label] = t;
    return { dump: true, translated, records, ids };
  }

  // A scene: Hearthmere's plaza at noon with a few figures, the camera walking.
  const entities: any[] = [];
  const cls = wardens ? ['warden'] : ['warden', 'emberwright', 'strider'];
  if (crowd > 0) {
    const cols = Math.ceil(Math.sqrt(crowd));
    for (let i = 0; i < crowd; i++) {
      const e = makeEntity(i % 4 === 3 ? 'npc' : 'player', 'humanoid');
      e.extra = i % 7;
      e.colors = [pencilOf(TUNICS[i % TUNICS.length]), pencilOf(TUNICS[(i + 3) % TUNICS.length]), [0.3, 0.25, 0.2]];
      e.hairStyle = (i * 3) % 8;
      e.cloak = (i * 2) % 5;
      e.face = i % 3;
      // A helm on every fifth, a shield (gear bit 1) or the second blade (2) on others.
      e.gear = (i % 5 === 4 ? 128 : 0) + (i % 3);
      e.x = 7 + ((i % cols) - (cols - 1) / 2) * 1.3;
      e.z = 9 + (Math.floor(i / cols) - (cols - 1) / 2) * 1.3;
      e.y = view.world.surface(e.x, e.z);
      e.yaw = i * 0.9;
      e.move = i % 2;
      entities.push(e);
    }
  }
  for (let i = 0; i < (crowd > 0 ? 0 : 12); i++) {
    const beast = creatures && i % 2 === 1 && i !== 5;
    const e = beast ? makeEntity('monster', CREATURES[(i >> 1) % CREATURES.length]) : makeEntity('player', 'humanoid');
    const look = CLASS_LOOKS[cls[i % cls.length] as string];
    if (!beast) {
      e.extra = look.kit;
      e.colors = [pencilOf(TUNICS[i % TUNICS.length]), look.pencils[1], look.pencils[2]];
    }
    e.x = 3.5 + (i % 4) * 1.7;
    e.z = 6.5 + Math.floor(i / 4) * 1.8;
    e.y = view.world.surface(e.x, e.z);
    e.move = i % 2;
    entities.push(e);
  }
  const player = entities[crowd > 0 ? Math.floor(crowd / 2) : 5];
  view.fill(player.x, player.z);
  view.snap(player.x, player.y, player.z);
  const scene = { entities, player, target: null, hour, time: 0, hurt: 0, fade: 1, paused: false };
  if (still) {
    if (meshProps) await view.setMeshProps(true, loadProps);
    scene.time = 10;
    const rgba = new Uint8Array(canvas.width * canvas.height * 4);
    for (let i = 0; i < 40; i++) {
      view.render(scene, 1 / 60);
      await nextFrame();
    }
    view.render(scene, 1 / 60);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, canvas.width, canvas.height, gl.RGBA, gl.UNSIGNED_BYTE, rgba);
    const c2 = document.createElement('canvas');
    c2.width = canvas.width;
    c2.height = canvas.height;
    const ctx = c2.getContext('2d') as CanvasRenderingContext2D;
    const img = ctx.createImageData(canvas.width, canvas.height);
    // Bottom-up rows from GL.
    for (let y = 0; y < canvas.height; y++)
      img.data.set(
        rgba.subarray((canvas.height - 1 - y) * canvas.width * 4, (canvas.height - y) * canvas.width * 4),
        y * canvas.width * 4,
      );
    ctx.putImageData(img, 0, 0);
    let raw = '';
    for (let i = 0; i < img.data.length; i += 0x8000) raw += String.fromCharCode(...img.data.subarray(i, i + 0x8000));
    return { shot: true, width: canvas.width, height: canvas.height, png: c2.toDataURL('image/png'), raw: btoa(raw) };
  }
  let meshPropsMs = 0;
  let propsPass: unknown = null;
  if (meshProps) {
    // The props files and the two programs (the world's, or the mesh terrain's, and the props'), linked, as a first frame
    // would need them.
    const m0 = now();
    await view.setMeshProps(true, loadProps);
    propsPass = (view as any).frame.meshProps;
    meshPropsMs = now() - m0;
    named();
  }
  const pixel = new Uint8Array(4);
  const sync = (): void => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
  };
  const frameMs: number[] = [];
  let t = now();
  timeDraws = true;
  view.render(scene, 1 / 60);
  sync();
  timeDraws = false;
  const firstFrame = now() - t;
  let laterAt = 0;
  let profile: unknown = null;
  const step = (walking: boolean, dx = 0.05): void => {
    scene.time += 1 / 60;
    if (walking) {
      player.x += dx;
      player.walk = (player.walk ?? 0) + 0.12;
      player.y = view.world.surface(player.x, player.z);
    }
    for (const e of entities) if (e.move) e.walk = (e.walk ?? 0) + 0.12;
  };
  for (let i = 0; i < frames; i++) {
    // The last 120 walking frames (whole frames): GPU time per pass, by the renderer's own timer queries (fence mode).
    if (typeof view.profile === 'function') {
      if (i === Math.floor(frames / 2) - 120) view.profile(true, 'fence');
      if (i === Math.floor(frames / 2)) {
        profile = view.readProfile();
        view.profile(false);
      }
    }
    if (!laterAt && (r.laterDone || typeof r.ready !== 'function')) laterAt = now() - t0;
    // Half the run walking (the camera moves: whole frames), half standing (held frames).
    step(i < frames / 2);
    t = now();
    view.render(scene, 1 / 60);
    sync();
    frameMs.push(now() - t);
    await nextFrame();
  }
  const ab: { base: number[]; mesh: number[] } | null = mesh && abRounds > 0 ? { base: [], mesh: [] } : null;
  // `abwalk`: every round walks the same 18 m from the same place (the static shadow layer rebuilds twice, at 8 m).
  const abX = player.x;
  for (let k = 0; ab && k < abRounds * 2; k++) {
    const on = k % 4 === 1 || k % 4 === 2;
    await view.meshTerrain(on);
    if (meshProps) (view as any).frame.meshProps = on ? propsPass : null;
    if (abWalk) {
      player.x = abX;
      player.y = view.world.surface(player.x, player.z);
    }
    for (let i = 0; i < 10; i++) {
      (view as any).renderer.held.drop();
      view.render(scene, 1 / 60);
      await nextFrame();
    }
    sync();
    const a0 = now();
    for (let i = 0; i < 120; i++) {
      step(abWalk, 0.15);
      (view as any).renderer.held.drop();
      view.render(scene, 1 / 60);
    }
    sync();
    (on ? ab.mesh : ab.base).push(+((now() - a0) / 120).toFixed(3));
    await nextFrame();
  }
  type Side = { frame: number[]; entities: number[] };
  const abf: { base: Side; mesh: Side } | null =
    meshes && abFigs > 0 ? { base: { frame: [], entities: [] }, mesh: { frame: [], entities: [] } } : null;
  for (let k = 0; abf && k < abFigs * 2; k++) {
    const on = k % 4 === 1 || k % 4 === 2;
    view.useMeshFigures(on ? meshes : null);
    for (let i = 0; i < 10; i++) {
      (view as any).renderer.held.drop();
      view.render(scene, 1 / 60);
      await nextFrame();
    }
    sync();
    const a0 = now();
    for (let i = 0; i < 120; i++) {
      step(false);
      (view as any).renderer.held.drop();
      view.render(scene, 1 / 60);
    }
    sync();
    const side = on ? abf.mesh : abf.base;
    side.frame.push(+((now() - a0) / 120).toFixed(3));
    view.profile(true, 'fence');
    for (let i = 0; i < 60; i++) {
      step(false);
      (view as any).renderer.held.drop();
      view.render(scene, 1 / 60);
      await nextFrame();
    }
    side.entities.push(+(view.readProfile() as any).gpu.entities.toFixed(3));
    view.profile(false);
  }
  if (meshes) view.useMeshFigures(meshes);
  // Each figure's warm-up (`--warm=1`): its first draw into the figure target, once it is linked, timed to a sync.
  const warms: { id: string; linkWaitMs: number; ms: number }[] = [];
  if (warmEach) {
    for (const id of ids) {
      const w0 = now();
      while (!r.entityPass.ready(id)) await nextFrame();
      const linkWaitMs = now() - w0;
      const w1 = now();
      if (!r.entityPass.warm(id, r.targets.ent)) continue;
      sync();
      warms.push({ id, linkWaitMs: +linkWaitMs.toFixed(1), ms: +(now() - w1).toFixed(1) });
      await nextFrame();
    }
  }
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  const sorted = [...frameMs].sort((a, b) => a - b);
  return {
    renderer: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
    parallel: !!gl.getExtension('KHR_parallel_shader_compile'),
    lost: lost ? lost - t0 : 0,
    contextLost: gl.isContextLost(),
    viewMs: made - t0,
    warmMs: warmed - t0,
    firstFrameAt: warmed - t0 + firstFrame,
    allProgramsAt: laterAt,
    firstFrameMs: firstFrame,
    frame: { p50: sorted[Math.floor(sorted.length / 2)], worst: sorted[sorted.length - 1] },
    firstDraws: draws,
    meshProps: meshProps ? { setupMs: +meshPropsMs.toFixed(0), stats: { ...view.meshPropStats } } : null,
    meshFigures: meshes
      ? {
          count: meshes.count,
          setupMs: +meshFigsMs.toFixed(0),
          stats: meshes.passes ? meshes.passes[0].stats : meshes.stats,
          outline: meshes.outlineStats ? { ...meshes.outlineStats } : null,
        }
      : null,
    warms,
    entLoop: r.entityPass.oneLoop,
    gpu: (profile as any)?.gpu ?? null,
    ab,
    abFigs: abf,
    slowFrames: frameMs.map((ms, i) => [i, ms]).filter(([, ms]) => (ms as number) > 50),
    records: (named(), records).map((x) => ({
      label: x.label,
      fsKB: +(x.fsBytes / 1024).toFixed(1),
      readyMs: +(x.done - x.start).toFixed(1),
      blockedMs: +x.blocked.toFixed(1),
      at: +(x.start - t0).toFixed(0),
    })),
  };
}

main().then(
  (result) => {
    window.__bench = result;
    document.title = 'done';
  },
  (error) => {
    window.__bench = { error: String(error?.stack ?? error), records };
    document.title = 'done';
  },
);
