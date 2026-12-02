// The scene runner of the mesh compare harness (issue #338, P0a). Debug only: it needs `VITE_DEBUG_TOOLS=1` (the tool
// `tools/compare-mesh.mjs` sets it), so no production bundle holds it: nothing imports this module from the game.
//
// Fixed seeds, fixed cameras and a frozen clock: a case is built from its `CaseSpec`, drawn for a few frames so the
// camera, the ground and the held 12 Hz poses settle, and read back as RGBA. The tool compares the reads.
//   mode 'figure': the case as asked          mode 'empty': the same view without its figure (for the coverage mask)
//   mode 'mesh':   a mesh path's picture (`path`, mesh-path.ts), or `{ skipped }` when none is registered
/* eslint-disable @typescript-eslint/no-explicit-any -- the vendored renderer is untyped JavaScript */
import type { CaseSpec } from './cases';
import { meshPath } from './mesh-path';
import './terrain-path';

if (import.meta.env.VITE_DEBUG_TOOLS !== '1') throw new Error('the compare harness needs VITE_DEBUG_TOOLS=1');

const WIDTH = 640;
const HEIGHT = 360;
const FRAMES = 10;
/** The frozen scene clock (seconds) and the hour of day: noon. */
const TIME = 10;
const HOUR = 12;
/** Where the figures stand: Hearthmere's plaza, as in the shader bench; the field is an arbitrary open point. */
const SITES = { town: [3.5, 6.5], field: [80, -60] } as const;
/** The dungeon view's crypt (`createDungeonChunks`): a fixed seed. */
const DUNGEON_SEED = 4242;
/** `ZoneStats.terrain` of a crypt (zone-ground.ts). */
const TERRAIN_CRYPT = 1;

export interface RenderResult {
  w: number;
  h: number;
  /** RGBA, row 0 at the top, base64. */
  rgba: string;
  /** Pixel rectangle of the figure (a figure case). */
  crop: { x: number; y: number; w: number; h: number } | null;
}

const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));

function seedRandom(): void {
  let seed = 12345;
  Math.random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
}

async function boot(): Promise<{
  render(spec: CaseSpec, mode: 'figure' | 'empty' | 'mesh', path?: string): Promise<RenderResult | { skipped: true }>;
}> {
  seedRandom();
  const mod: any = await import('@repo/renderer-three/pencil');
  const { PencilView, makeEntity, CLASS_LOOKS, TUNICS, HAIRS, pencilOf, dungeonGen } = mod;
  const canvas = document.getElementById('view') as HTMLCanvasElement;
  const view = new PencilView(canvas, { graphics: 'high' });
  view.resize(WIDTH, HEIGHT, 1);
  const gl = view.renderer.gl as WebGL2RenderingContext;
  while (!view.renderer.ready()) await nextFrame();
  const lookOfKit = (kit: number): any =>
    Object.values<any>(CLASS_LOOKS).find((l) => l.kit === kit) ?? CLASS_LOOKS.warden;
  const buf = new Uint8Array(gl.drawingBufferWidth * gl.drawingBufferHeight * 4);
  const flipped = new Uint8Array(buf.length);
  const sp = { x: 0, y: 0, w: 0 };

  const human = (i: number, kit: number, over: Record<string, unknown> = {}): any => {
    const e = makeEntity('player', 'humanoid');
    const look = lookOfKit(kit);
    e.extra = look.kit;
    e.colors = [pencilOf(TUNICS[i % TUNICS.length]), look.pencils[1], pencilOf(HAIRS[i % HAIRS.length])];
    e.seed = 0.37;
    Object.assign(e, over);
    return e;
  };

  const place = (e: any, x: number, z: number): void => {
    e.x = x;
    e.z = z;
    e.y = view.world.surface(x, z);
  };

  /** The entities of a case; the first is the one the camera follows (and the figure a crop frames). */
  // The dungeon view's ground and where it stands: the crypt's way out (its entrance room), made once.
  let crypt: { gen: () => unknown; at: readonly [number, number] } | null = null;
  const dungeon = async (): Promise<NonNullable<typeof crypt>> => {
    if (crypt) return crypt;
    const engine: any = await import('@repo/engine');
    const chunks = (await engine.loadSimWasm()).createDungeonChunks(DUNGEON_SEED, 'crypt');
    const out = engine.createZoneChunkOut();
    const exit = chunks.exit() ?? { x: 0, z: 0 };
    crypt = {
      gen: () =>
        dungeonGen(DUNGEON_SEED, false, out, (cx: number, cz: number, o: unknown) => chunks.zoneChunk(cx, cz, o)),
      at: [exit.x + 2, exit.z + 2],
    };
    return crypt;
  };

  const entities = (spec: CaseSpec, mode: string): { list: any[]; at: readonly [number, number]; focus: any } => {
    if (spec.kind === 'figure' && spec.figure) {
      const f = spec.figure;
      const e = human(0, f.kit, {
        face: f.face,
        hairStyle: f.hairStyle,
        cloak: f.cloak,
        gear: f.gear,
        move: f.pose === 'walk' ? 1 : 0,
        walk: f.pose === 'walk' ? 1.3 : 0,
        action: f.pose === 'attack' ? 1 : f.pose === 'cast' ? 2 : 0,
        actionT: f.pose === 'attack' || f.pose === 'cast' ? 0.5 : 0,
        grow: mode === 'empty' ? 0 : 1,
      });
      place(e, SITES.town[0], SITES.town[1]);
      return { list: [e], at: SITES.town, focus: null };
    }
    const at = spec.view === 'field' ? SITES.field : spec.view === 'dungeon' && crypt ? crypt.at : SITES.town;
    const hero = human(0, 0, { grow: 0 });
    place(hero, at[0], at[1]);
    const list: any[] = [hero];
    if (spec.view === 'boss') {
      const boss = makeEntity('monster', 'colossus');
      boss.rank = 2;
      boss.scale = 2.4;
      boss.seed = 0.37;
      place(boss, at[0] + 2, at[1]);
      list.push(boss);
    } else if (spec.view === 'crowd') {
      for (let i = 0; i < 24; i++) {
        const kit = [0, 2, 3, 5, 6][i % 5] as number;
        const e = human(i + 1, kit, { yaw: (i % 8) * 0.8, move: i % 3 === 0 ? 1 : 0, walk: i * 0.7, hairStyle: i % 8 });
        place(e, at[0] + (i % 6) * 1.4, at[1] + Math.floor(i / 6) * 1.5);
        list.push(e);
      }
    } else {
      for (let i = 0; i < 6; i++) {
        const e = human(i + 1, [0, 2, 3, 5, 6, 0][i] as number, { yaw: i * 1.1, hairStyle: i });
        place(e, at[0] + (i % 3) * 1.8, at[1] + Math.floor(i / 3) * 1.8);
        list.push(e);
      }
    }
    return { list, at, focus: spec.view === 'boss' ? list[1] : null };
  };

  const read = (): Uint8Array => {
    const w = gl.drawingBufferWidth;
    const h = gl.drawingBufferHeight;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, buf);
    for (let y = 0; y < h; y++) flipped.set(buf.subarray((h - 1 - y) * w * 4, (h - y) * w * 4), y * w * 4);
    return flipped;
  };

  const base64 = (bytes: Uint8Array): string => {
    let s = '';
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return btoa(s);
  };

  return {
    async render(spec, mode, name) {
      seedRandom();
      const path = mode === 'mesh' ? meshPath(name) : null;
      if (mode === 'mesh' && !path) return { skipped: true };
      if (spec.view === 'dungeon') {
        const c = await dungeon();
        view.setGround(TERRAIN_CRYPT, DUNGEON_SEED, c.gen);
      } else view.setGround(0, 0, null);
      if (path?.enable) await path.enable(view, true);
      const { list, at, focus } = entities(spec, mode);
      const hero = list[0];
      view.fill(at[0], at[1]);
      const g = view.camera.goal;
      g.yaw = spec.yaw;
      g.pitch = spec.pitch;
      g.distance = spec.distance;
      view.snap(focus ? focus.x : hero.x, focus ? focus.y : hero.y, focus ? focus.z : hero.z);
      const scene: any = {
        entities: list,
        player: hero,
        target: null,
        hour: HOUR,
        time: TIME,
        hurt: 0,
        fade: 1,
        paused: false,
        focus,
      };
      for (let i = 0; i < FRAMES; i++) {
        view.render(scene, 1 / 60);
        await nextFrame();
      }
      view.render(scene, 1 / 60);
      if (path?.draw) path.draw(canvas, spec, scene, view);
      const w = gl.drawingBufferWidth;
      const h = gl.drawingBufferHeight;
      let crop: RenderResult['crop'] = null;
      if (spec.kind === 'figure') {
        // The figure's box on screen: its feet and its head, a margin, a minimum size.
        const feet = view.project(hero.x, hero.y, hero.z, sp) ? { x: sp.x * w, y: sp.y * h } : null;
        const head = view.project(hero.x, hero.y + 1.9 * hero.scale, hero.z, sp) ? { x: sp.x * w, y: sp.y * h } : null;
        if (feet && head) {
          const hh = Math.max(56, Math.abs(feet.y - head.y) * 1.5);
          const cx = (feet.x + head.x) / 2;
          const cy = (feet.y + head.y) / 2;
          const x0 = Math.max(0, Math.round(cx - hh / 2));
          const y0 = Math.max(0, Math.round(cy - hh / 2));
          crop = {
            x: x0,
            y: y0,
            w: Math.min(w, Math.round(cx + hh / 2)) - x0,
            h: Math.min(h, Math.round(cy + hh / 2)) - y0,
          };
        }
      }
      const rgba = base64(read());
      if (path?.enable) await path.enable(view, false);
      return { w, h, rgba, crop };
    },
  };
}

declare global {
  interface Window {
    __compare?: Awaited<ReturnType<typeof boot>>;
    __compareError?: string;
  }
}

boot().then(
  (api) => {
    window.__compare = api;
    document.title = 'ready';
  },
  (error) => {
    window.__compareError = String(error?.stack ?? error);
    document.title = 'failed';
  },
);
