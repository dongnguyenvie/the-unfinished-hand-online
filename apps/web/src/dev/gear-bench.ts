// The worn-gear GPU bench (docs/performance.md, "Worn gear"). Not part of the game's build:
// `node apps/web/tools/gear-bench.mjs` serves gear-bench.html and drives it in headless Chrome.
//
// One page measures one build: `?build=after` is the working tree; any other name is a pencil renderer the tool
// extracted from an earlier commit into `.bench/<name>`. `?gear=1` dresses every player in seven pieces (a build
// without worn gear ignores it). The scene is fixed: Hearthmere's plaza at noon, N walking players, a still camera.

/* eslint-disable @typescript-eslint/no-explicit-any */
import { content } from '@repo/contract';

import { loadProps } from '../features/mmo/world-props';

const params = new URLSearchParams(location.search);
const build = params.get('build') ?? 'after';
const players = Number(params.get('players') ?? 40);
const geared = params.get('gear') === '1';
const frames = Number(params.get('frames') ?? 240);
const dpr = Number(params.get('dpr') ?? 1);

declare global {
  interface Window {
    __bench?: unknown;
  }
}

const now = (): number => performance.now();
const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));

/** Every fragment shader gets a line of its own for this run, so that no shader cache answers a compile. */
function defeatCaches(): void {
  const salt = (1e5 + Math.random() * 8e5).toFixed(3);
  const proto = WebGL2RenderingContext.prototype;
  const source = proto.shaderSource;
  proto.shaderSource = function (this: WebGL2RenderingContext, shader: WebGLShader, text: string): void {
    const fragment = this.getShaderParameter(shader, this.SHADER_TYPE) === this.FRAGMENT_SHADER;
    const salted = fragment
      ? text.replace(/void main\(\)\s*\{/, (m) => `${m}\n  if (gl_FragCoord.x < -${salt}) discard;`)
      : text;
    source.call(this, shader, salted);
  };
}

async function main(): Promise<unknown> {
  defeatCaches();
  // A computed path: Vite must not resolve the extracted sources unless this build asks for them.
  const path = build === 'after' ? '/src/dev/gear-bench-after.ts' : `/.bench/${build}/pencil/index.ts`;
  const mod: any = await import(/* @vite-ignore */ path);
  const { PencilView, makeEntity, CLASS_LOOKS, TUNICS, pencilOf, PENCIL_VIEWS: VIEWS } = mod;

  const canvas = document.getElementById('view') as HTMLCanvasElement;
  const view = new PencilView(canvas, { props: loadProps });
  const gl = view.renderer.gl as WebGL2RenderingContext;
  view.resize(canvas.clientWidth, canvas.clientHeight, dpr);
  // The renderer's own timer query would nest inside ours.
  view.renderer.gpuTimer = null;
  const pixel = new Uint8Array(4);
  const sync = (): void => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
  };

  // ---- Shader compile and link, one program at a time ---------------------------------------------------------------
  const compile: Record<string, number> = {};
  const timed = (name: string, make: () => unknown): void => {
    const t = now();
    try {
      make();
    } catch (e) {
      // A build without this program.
      if (String(e).includes('Unknown archetype')) return;
      throw e;
    }
    compile[name] = now() - t;
  };
  timed('humanoid', () => view.renderer.entityPass.program('humanoid'));
  // Items: a raymarched archetype in one build, the gear pass's mesh program in another.
  timed('gear_item', () => view.renderer.entityPass.program('gear_item'));
  if (typeof view.gear?.warm === 'function') timed('gear_pass', () => view.gear.warm());

  // ---- The scene ------------------------------------------------------------------------------------------------------
  const cx = 3.5;
  const cz = 6.5;
  view.fill(cx, cz);
  const cls = ['warden', 'emberwright', 'strider'];
  const columns = Math.ceil(Math.sqrt(players * 1.7));
  const rows = Math.ceil(players / columns);
  const entities: any[] = [];
  for (let i = 0; i < players; i++) {
    const e = makeEntity('player', 'humanoid');
    const look = CLASS_LOOKS[cls[i % 3] as string];
    e.extra = look.kit;
    e.gear = look.kit === 0 ? 1 : look.kit === 2 ? 2 : 4;
    e.colors = [pencilOf(TUNICS[i % TUNICS.length]), look.pencils[1], look.pencils[2]];
    e.x = cx + ((i % columns) - (columns - 1) / 2) * 1.7;
    e.z = cz + (Math.floor(i / columns) - (rows - 1) / 2) * 1.8;
    e.y = view.world.surface(e.x, e.z);
    e.yaw = ((i * 37) % 16) / 16 - 0.5;
    e.seed = ((i * 61) % 97) / 97;
    e.move = i % 2;
    entities.push(e);
  }
  const player = entities[Math.floor(rows / 2) * columns + Math.floor(columns / 2)] ?? entities[0];
  const [pitch, distance] = VIEWS.above;
  view.camera.goal.pitch = pitch;
  view.camera.goal.distance = distance;
  view.snap(player.x, player.y, player.z);

  if (geared && view.gear) {
    const base = content.ITEM_BASE as Readonly<Record<string, number>>;
    const unique = content.UNIQUE as Readonly<Record<string, number>>;
    // Weapon, offhand, helm, chest, gloves, legs, boots.
    const sets: Record<string, string[]> = {
      warden: ['galls_nib', 'sepia_gate', 'sepia_casque', 'bark_plate', 'sepia_grips', 'weir_greaves', 'boots'],
      emberwright: ['eel_lantern', 'focus', 'slate_hood', 'slate_robe', 'gloves', 'gill_kilt', 'tide_sandals'],
      strider: ['hog_recurve', 'graphite_case', 'graphite_brim', 'needle_mail', 'graphite_wraps', 'breeches', 'boots'],
    };
    for (let i = 0; i < players; i++) {
      const words = (sets[cls[i % 3] as string] as string[]).map((key) => {
        const u = unique[key];
        const tier = i % 5;
        return u !== undefined
          ? u | 0x200 | (tier << 10) | (4 << 13)
          : (base[key] as number) | (tier << 10) | ((i % 4) << 13);
      });
      entities[i].outfit = view.gear.outfit(i + 1, words);
    }
  }

  const scene = {
    entities,
    player,
    target: null,
    hour: 12,
    time: 0,
    hurt: 0,
    fade: 1,
    paused: false,
  };
  /** One frame; a step of 200 ms keeps the renderer's resolution adaptation out of the measurement. */
  const draw = (): void => {
    scene.time += 1 / 60;
    for (const e of entities) if (e.move) e.walk += 0.12;
    view.render(scene, 0.2);
  };

  // The first frame builds every pipeline the scene uses (Metal compiles at the first draw).
  let t = now();
  draw();
  sync();
  const firstFrame = now() - t;
  for (let i = 0; i < 90; i++) {
    draw();
    await nextFrame();
  }

  // ---- Frames ------------------------------------------------------------------------------------------------------
  // Timed in batches drawn back to back: syncing after every frame leaves the GPU idle in between, and its clock then
  // follows the load, so that a heavier frame can read as a faster one.
  const BATCH = 12;
  const ext = gl.getExtension('EXT_disjoint_timer_query_webgl2');
  const queries: WebGLQuery[] = [];
  const wall: number[] = [];
  const batch = (): void => {
    for (let k = 0; k < BATCH; k++) draw();
    sync();
  };
  for (let i = 0; i < 6; i++) batch();
  performance.mark('gear-bench-start');
  for (let i = 0; i < Math.ceil(frames / BATCH); i++) {
    const q = ext ? gl.createQuery() : null;
    t = now();
    if (q) gl.beginQuery(ext.TIME_ELAPSED_EXT, q);
    for (let k = 0; k < BATCH; k++) draw();
    if (q) gl.endQuery(ext.TIME_ELAPSED_EXT);
    sync();
    wall.push((now() - t) / BATCH);
    if (q) queries.push(q);
  }
  performance.mark('gear-bench-end');
  const gpu: number[] = [];
  for (let wait = 0; wait < 60 && gpu.length < queries.length; wait++) {
    await nextFrame();
    gpu.length = 0;
    if (!queries.every((q) => gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE))) continue;
    for (const q of queries) gpu.push((gl.getQueryParameter(q, gl.QUERY_RESULT) as number) / 1e6 / BATCH);
  }

  // How many players the camera actually shows (the grid of a large crowd is wider than the screen).
  const point = { x: 0, y: 0, w: 0 };
  const inView = entities.filter(
    (e) => view.project(e.x, e.y + 0.7, e.z, point) && point.x >= 0 && point.x <= 1 && point.y >= 0 && point.y <= 1,
  ).length;

  const quantile = (list: number[], p: number): number | null => {
    if (!list.length) return null;
    const sorted = [...list].sort((a, b) => a - b);
    return sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))] as number;
  };
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  return {
    build,
    geared: geared && !!view.gear,
    players,
    inView,
    dpr,
    canvas: [canvas.width, canvas.height],
    renderer: info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : 'unknown',
    compileMs: compile,
    firstFrameMs: firstFrame,
    gpuMs: { median: quantile(gpu, 0.5), p95: quantile(gpu, 0.95), samples: gpu.length },
    wallMs: { median: quantile(wall, 0.5), p95: quantile(wall, 0.95), samples: wall.length },
    glError: gl.getError(),
  };
}

main().then(
  (result) => {
    window.__bench = result;
    document.title = 'done';
  },
  (e) => {
    window.__bench = { error: String(e?.stack ?? e).slice(0, 3000) };
    document.title = 'done';
  },
);
