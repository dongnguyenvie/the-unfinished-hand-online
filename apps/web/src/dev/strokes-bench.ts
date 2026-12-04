// The pencil strokes against the ones before them (docs/performance.md "The new strokes against the old"): two views in one
// page, the same figures, models, camera and size, one made with `classicStrokes` and one without, drawn in turn. Debug
// only: `pnpm strokes:bench` (tools/strokes-bench.mjs) serves strokes-bench.html with VITE_DEBUG_TOOLS=1 and asks
//   __strokes.time(scene, rounds)   ms of the pass that draws the strokes, back to back, and of whole frames, A B B A a round
//   __strokes.shot(style, spec)     a still picture of a scene
//   ?graphics=low|high  ?marched=1 (no figure is a mesh: what iPhones and iPads draw)  ?phone=1
//   ?cold=old|new                   one view only: its programs made, linked and drawn the first time
/* eslint-disable @typescript-eslint/no-explicit-any -- the vendored renderer is untyped JavaScript */
import { content } from '@repo/contract';
import { CLASS_LOOKS, HAIRS, makeEntity, pencilOf, PencilView, TUNICS } from '@repo/renderer-three/pencil';

import { figureFiles } from '../features/mmo/mesh-figures';
import { loadProps } from '../features/mmo/world-props';
import { VARIANTS } from './strokes-variants';

if (import.meta.env.VITE_DEBUG_TOOLS !== '1') throw new Error('the strokes bench needs VITE_DEBUG_TOOLS=1');

const params = new URLSearchParams(location.search);
const graphics = (params.get('graphics') ?? 'high') as 'high' | 'medium' | 'low';
const marched = params.get('marched') === '1';
const phone = params.get('phone') === '1';

type Style = 'old' | 'new';
const variants = params.get('variants') === '1';

/** The views' shaders, changed by canvas. */
const patches = new WeakMap<object, (source: string) => string>();
if (variants) {
  const set = WebGL2RenderingContext.prototype.shaderSource;
  WebGL2RenderingContext.prototype.shaderSource = function (shader, text) {
    set.call(this, shader, patches.get(this.canvas)?.(text) ?? text);
  };
}

/** Common monsters, pets and drops with a baked model. */
const MESHED = [
  'bristlehog',
  'sproutling',
  'puffcap',
  'hatchbeetle',
  'shellsnap',
  'mantlet',
  'quillfinch',
  'smudgemoth',
  'blotmastiff',
  'gall',
  'plumb_knight',
  'charcoal_hound',
  'blot_ogre',
  'lock_box',
  'sketch_wyvern',
  'wisp',
];
/** Those that are always raymarched (RAYMARCHED_ONLY). */
const MARCHED = [
  'cragling',
  'rubworm',
  'blot_thief',
  'inkwell',
  'thread_widow',
  'amber_matron',
  'draftsword',
  'gilt_kite',
];
const SWORN = [
  ['sword', 'shield', 'umber_casque', 'needle_mail', 'kiln_gauntlets', 'weir_greaves', 'boots'],
  ['staff', null, 'hood', 'robe', 'gloves', 'breeches', 'tide_sandals'],
  ['shortbow', 'quiver', 'fisher_cap', 'jerkin', 'gloves', 'breeches', 'boots'],
  ['greatsword', null, 'umber_casque', 'bark_plate', 'kiln_gauntlets', 'weir_greaves', 'boots'],
];

interface Scene {
  at: readonly [number, number];
  /** Camera, the game's own play camera by default. */
  yaw?: number;
  pitch?: number;
  distance?: number;
  /** The world's strokes are timed (the final pass); else the figures' (the entity pass). */
  world?: boolean;
  /** A crowd of these, `count` of them, `apart` metres; 'humanoid' is a townsman, 'geared' one in worn gear. */
  who?: readonly string[];
  count?: number;
  apart?: number;
  scale?: number;
  rank?: number;
}

const TOWN = [3.5, 6.5] as const;
const FIELD = [-30.5, 60.5] as const;

const SCENES: Record<string, Scene> = {
  townsfolk: { at: TOWN, who: ['humanoid'], count: 32, apart: 1.5 },
  geared: { at: TOWN, who: ['geared'], count: 32, apart: 1.5 },
  monsters: { at: FIELD, who: MESHED, count: 32, apart: 1.7 },
  marched: { at: FIELD, who: MARCHED, count: 32, apart: 1.9 },
  boss: { at: FIELD, who: ['colossus'], count: 1, scale: 1.9, rank: 2, distance: 7.5, pitch: 0.45 },
  'boss-marched': { at: FIELD, who: ['rasp_mother'], count: 1, scale: 1.9, rank: 2, distance: 7.5, pitch: 0.45 },
  one: { at: FIELD, who: ['humanoid'], count: 1 },
  'world-town': { at: TOWN, world: true },
  'world-field': { at: FIELD, world: true },
  'world-forest': { at: [-180, 172], world: true },
};

const now = (): number => performance.now();
const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));
const pen = pencilOf as unknown as (c: unknown) => [number, number, number];

function seedRandom(): void {
  let seed = 12345;
  Math.random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
}

class Side {
  readonly view: any;
  readonly gl: WebGL2RenderingContext;
  private readonly pixel = new Uint8Array(4);
  private readonly pixelF = new Float32Array(4);
  private copy: WebGLBuffer | null = null;
  private readonly outfits: number[] = [];

  constructor(style: string) {
    const canvas = document.createElement('canvas');
    canvas.style.position = 'absolute';
    canvas.style.inset = '0';
    document.body.append(canvas);
    const variant = VARIANTS[style];
    if (variant?.patch) patches.set(canvas, variant.patch);
    this.view = new PencilView(canvas, {
      graphics,
      props: loadProps,
      classicStrokes: variant?.classic ?? style === 'old',
      ...(marched ? { sparing: true } : { meshFigures: { all: true, files: figureFiles() } }),
    });
    const r = this.view.renderer;
    this.gl = r.gl;
    if (variant) {
      const frame = r.frameFn;
      // Graphics Low's noise.
      r.frameFn = (p: any): void => {
        frame(p);
        if (r.noise) p.tex('uStrokeNoise', r.noise);
      };
    }
    this.size(innerWidth, innerHeight);
  }

  size(w: number, h: number, dpr = devicePixelRatio): void {
    const c = this.gl.canvas as HTMLCanvasElement;
    c.style.width = `${w}px`;
    c.style.height = `${h}px`;
    this.view.resize(w, h, dpr);
    if (phone) this.view.renderer.pinScale(0.55, graphics, graphics === 'low' ? 1 : 2);
  }

  async ready(): Promise<void> {
    while (!this.view.ready()) await nextFrame();
  }

  /** Waits for the draws into `target` (the canvas): a read of another one does not wait for them on ANGLE Metal. */
  sync(target: { fbo: WebGLFramebuffer } | null = null): void {
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, target ? target.fbo : null);
    if (target) gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.FLOAT, this.pixelF);
    else gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, this.pixel);
  }

  private outfit(i: number): number {
    const k = i % SWORN.length;
    return (this.outfits[k] ??= this.view.gear.outfit(
      k + 1,
      SWORN[k]!.map((key) =>
        key ? (content.ITEM_BASE as Readonly<Record<string, number>>)[key]! | (2 << 10) | (1 << 13) : 0xffff,
      ),
      0,
    ));
  }

  /** The scene's figures, the first of them an unseen hero the camera follows; linked, loaded and drawn. */
  async stage(s: Scene, hour = 12): Promise<any> {
    seedRandom();
    const view = this.view;
    const eye: any = makeEntity('player', 'humanoid');
    eye.grow = 0;
    const list: any[] = [eye];
    const at = (e: any, x: number, z: number): void => {
      e.x = s.at[0] + x;
      e.z = s.at[1] + z;
      e.y = view.world.surface(e.x, e.z);
    };
    at(eye, 0, 0);
    const across = Math.ceil(Math.sqrt((s.count ?? 0) * 1.6));
    const looks = Object.values(CLASS_LOOKS);
    for (let i = 0; i < (s.count ?? 0); i++) {
      const who = s.who![i % s.who!.length]!;
      const person = who === 'humanoid' || who === 'geared';
      const e: any = makeEntity(person ? (who === 'geared' ? 'player' : 'npc') : 'monster', person ? 'humanoid' : who);
      e.colors = [pen(TUNICS[i % TUNICS.length]), pen(TUNICS[(i + 3) % TUNICS.length]), pen(HAIRS[i % HAIRS.length])];
      e.seed = ((i * 0.6180339) % 1) + 0.01;
      e.grow = 1;
      if (person) {
        e.hairStyle = i % 8;
        e.cloak = i % 5;
        e.face = i % 6;
        e.extra = looks[i % looks.length]!.kit;
        if (who === 'geared') e.outfit = this.outfit(i);
      }
      e.rank = s.rank ?? 0;
      e.scale = s.scale ?? 1;
      e.yaw = s.count === 1 ? (s.yaw ?? Math.PI / 4) + 0.5 : i * 0.8;
      e.walk = i * 0.7;
      const row = Math.floor(i / across);
      // Rows square to the play camera's line of sight.
      const u = ((i % across) - (across - 1) / 2) * (s.apart ?? 0);
      const v = (row - (Math.ceil((s.count ?? 0) / across) - 1) / 2) * (s.apart ?? 0);
      at(e, (u - v) * Math.SQRT1_2, (-u - v) * Math.SQRT1_2);
      list.push(e);
    }
    const cam = view.camera;
    cam.yaw = cam.goal.yaw = s.yaw ?? Math.PI / 4;
    cam.pitch = cam.goal.pitch = s.pitch ?? 0.8;
    cam.distance = cam.goal.distance = s.distance ?? 15.5;
    view.fill(eye.x, eye.z);
    view.snap(eye.x, eye.y, eye.z);
    const scene = { entities: list, player: eye, target: null, hour, time: 10, hurt: 0, fade: 1, paused: false };
    const ids = [...new Set(list.slice(1).map((e) => e.archetype as string))];
    if (!marched) view.wantMeshFigures(ids);
    const r = view.renderer;
    for (let i = 0; ; i++) {
      this.step(scene);
      await nextFrame();
      if (!marched) view.warmMeshFigures();
      const left = ids.filter((id) => view.frame.meshFigures?.covers(id, 0, 0, 0) !== true && !r.entityPass.ready(id));
      if (i > 20 && view.meshFiguresSettled() && !left.length && view.groundPending === 0) break;
      if (i > 6000) throw new Error(`not drawn: ${left.join(', ')}`);
    }
    for (let i = 0; i < 20; i++) {
      this.step(scene);
      await nextFrame();
    }
    return scene;
  }

  step(scene: any, dt = 1 / 60): void {
    scene.time += dt;
    this.view.renderer.held.drop();
    this.view.render(scene, dt);
  }

  /** ms a go of the one pass that draws the scene's strokes: the figures, every one drawn, or the final pass. */
  pass(world: boolean, goes: number): number {
    const r = this.view.renderer;
    const f = this.view.frame;
    const t = r.targets;
    const gl = this.gl;
    // A pixel copied out after each go of the final pass ends its render pass: a tiled GPU leaves out what the next go covers.
    if (world && !this.copy) {
      this.copy = gl.createBuffer();
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, this.copy);
      gl.bufferData(gl.PIXEL_PACK_BUFFER, 4, gl.STREAM_READ);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
    }
    const go = world
      ? (): void => {
          r.post.runFinal(t, f, r.size.width, r.size.height, r.minimap, r.frameFn, r.low);
          gl.bindFramebuffer(gl.FRAMEBUFFER, null);
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, this.copy);
          gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, 0);
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
        }
      : (): void => r.entityPass.render(t.ent, f, f.batches, r.frameFn);
    const into = world ? null : t.ent;
    for (let i = 0; i < Math.max(4, goes >> 2); i++) go();
    this.sync(into);
    const a = now();
    for (let i = 0; i < goes; i++) go();
    this.sync(into);
    return (now() - a) / goes;
  }

  /** ms a whole frame, back to back, with the sprite cache as in play and every figure walking. */
  frame(scene: any, goes: number): number {
    const go = (): void => {
      for (const e of scene.entities) e.walk += 0.09;
      this.step(scene);
    };
    for (let i = 0; i < 12; i++) go();
    this.sync();
    const a = now();
    for (let i = 0; i < goes; i++) go();
    this.sync();
    return (now() - a) / goes;
  }
}

const gpuName = (gl: WebGL2RenderingContext): string => {
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  return String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
};

async function boot() {
  const sides: Record<string, Side> = {};
  for (const k of variants ? Object.keys(VARIANTS) : ['old', 'new']) await (sides[k] = new Side(k)).ready();
  const first = Object.values(sides)[0]!;
  const show = (s: string): void => {
    for (const [k, side] of Object.entries(sides))
      (side.gl.canvas as HTMLCanvasElement).style.zIndex = s === k ? '1' : '0';
  };
  return {
    names: Object.keys(sides),
    scenes: Object.keys(SCENES).filter((k) => k !== 'one'),
    info: () => ({
      gpu: gpuName(first.gl),
      graphics,
      marched,
      phone,
      canvas: [first.view.renderer.size.width, first.view.renderer.size.height],
      figures: [first.view.renderer.targets.ent.width, first.view.renderer.targets.ent.height],
      world: [first.view.renderer.targets.scene.width, first.view.renderer.targets.scene.height],
    }),
    /** ms of the figures' pass by every variant, `rounds` goes there and back. */
    async variants(name: string, rounds: number, ms: number) {
      const out: Record<string, number[]> = {};
      const scenes: Record<string, any> = {};
      for (const [k, side] of Object.entries(sides)) {
        scenes[k] = await side.stage(SCENES[name]!);
        side.view.sprites.enabled = false;
        side.step(scenes[k]);
        out[k] = [];
      }
      const goes = Math.min(1000, Math.max(8, Math.ceil(ms / first.pass(false, 16))));
      const order = Object.keys(sides);
      for (let i = 0; i < rounds; i++) {
        for (const k of order) {
          out[k]!.push(sides[k]!.pass(false, goes));
          await nextFrame();
        }
        order.reverse();
      }
      for (const side of Object.values(sides)) side.view.sprites.enabled = true;
      return out;
    },
    /** A B B A a round (B A A B the next): each side's samples, ms, of the strokes' pass alone and of whole frames. */
    async time(name: string, rounds: number, ms: number) {
      const s = SCENES[name]!;
      const pair = { old: sides['old']!, new: sides['new']! };
      const scene = { old: await pair.old.stage(s), new: await pair.new.stage(s) };
      const styles: Style[] = ['old', 'new'];
      for (const k of styles) {
        // Every figure drawn at every go, not its picture kept in the sprite cache.
        pair[k].view.sprites.enabled = false;
        pair[k].step(scene[k]);
      }
      const goes = Math.min(2000, Math.max(8, Math.ceil(ms / pair.old.pass(!!s.world, 16))));
      const out = { pass: { old: [], new: [] }, frame: { old: [], new: [] } } as Record<
        string,
        Record<Style, number[]>
      >;
      for (let i = 0; i < rounds; i++)
        for (const k of i % 2 ? (['new', 'old', 'old', 'new'] as const) : (['old', 'new', 'new', 'old'] as const)) {
          out['pass']![k].push(pair[k].pass(!!s.world, goes));
          await nextFrame();
        }
      for (const k of styles) pair[k].view.sprites.enabled = true;
      const frames = Math.min(600, Math.max(8, Math.ceil(ms / pair.old.frame(scene.old, 12))));
      for (let i = 0; i < rounds; i++)
        for (const k of i % 2 ? (['new', 'old', 'old', 'new'] as const) : (['old', 'new', 'new', 'old'] as const)) {
          out['frame']![k].push(pair[k].frame(scene[k], frames));
          await nextFrame();
        }
      return { name, goes, frames, ...out };
    },
    /** A still picture of a scene; `o` changes its camera, hour or crowd. `strip`: so many moments of a walk, side by side. */
    async shot(style: string, name: string, o: any = {}): Promise<string[]> {
      show(style);
      const side = sides[style]!;
      const w = o.w ?? 960;
      const h = o.h ?? 600;
      side.size(w, h, o.dpr ?? 1);
      const scene = await side.stage({ ...SCENES[name]!, ...o }, o.hour);
      side.view.sprites.enabled = o.cells !== false;
      scene.time = 10;
      if (o.pose) for (const e of scene.entities) Object.assign(e, o.pose);
      const shots: string[] = [];
      for (let i = 0; i < (o.strip ?? 1); i++) {
        for (let k = 0; k < (i ? (o.every ?? 4) : 16); k++) {
          if (o.pose?.move) for (const e of scene.entities) e.walk += 0.09;
          if (o.turn) for (const e of scene.entities) e.yaw += o.turn / 60;
          side.step(scene, o.still ? 0 : 1 / 60);
          if (k % 8 === 0) await nextFrame();
        }
        side.step(scene, 0);
        const canvas = side.gl.canvas as HTMLCanvasElement;
        if (o.cut) {
          // `cut` css px square round the middle of the figure.
          const out = document.createElement('canvas');
          const d = (out.width = out.height = o.cut * (o.dpr ?? 1));
          const e = scene.entities[1];
          const q = { x: 0.5, y: 0.5, w: 0 };
          side.view.project(e.x, e.y + 0.8 * e.scale, e.z, q);
          out.getContext('2d')!.drawImage(canvas, d / 2 - q.x * canvas.width, d / 2 - q.y * canvas.height);
          shots.push(out.toDataURL('image/png'));
        } else shots.push(canvas.toDataURL('image/png'));
      }
      side.size(innerWidth, innerHeight);
      return shots;
    },
  };
}

/** One view alone: ms to the first frame, then to a zone's figures linked and drawn, and how many programs there are. */
async function cold(style: Style) {
  const t0 = now();
  const side = new Side(style);
  await side.ready();
  const ready = now() - t0;
  side.view.render(
    {
      entities: [],
      player: makeEntity('player', 'humanoid'),
      target: null,
      hour: 12,
      time: 0,
      hurt: 0,
      fade: 1,
      paused: true,
    },
    1 / 60,
  );
  side.sync();
  const first = now() - t0;
  await side.stage(SCENES['townsfolk']!);
  await side.stage(marched ? SCENES['marched']! : SCENES['monsters']!);
  side.sync();
  const list = (side.gl as any).programList as { name: string; linked: boolean }[];
  return {
    style,
    gpu: gpuName(side.gl),
    readyMs: Math.round(ready),
    firstFrameMs: Math.round(first),
    zoneMs: Math.round(now() - t0),
    programs: list.length,
    linked: list.filter((p) => p.linked).length,
    names: list.map((p) => p.name),
  };
}

declare global {
  interface Window {
    __strokes?: unknown;
    __strokesError?: string;
  }
}

const only = params.get('cold') as Style | null;
(only ? cold(only) : boot()).then(
  (api) => {
    window.__strokes = api;
    document.title = 'ready';
  },
  (error) => {
    window.__strokesError = String(error?.stack ?? error);
    document.title = 'failed';
  },
);
