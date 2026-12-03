// The scene runner of the mesh compare harness (issue #338, P0a). Debug only: it needs `VITE_DEBUG_TOOLS=1` (the tool
// `tools/compare-mesh.mjs` sets it), so no production bundle holds it: nothing imports this module from the game.
//
// Fixed seeds, fixed cameras and a frozen clock: a case is built from its `CaseSpec`, drawn for a few frames so the
// camera, the ground and the held 12 Hz poses settle, and read back as RGBA. The tool compares the reads.
//   mode 'figure': the case as asked          mode 'empty': the same view without its figure (for the coverage mask)
//   mode 'mesh':   a mesh path's picture (`path`, mesh-path.ts), or `{ skipped }` when none is registered
//   mode 'props':  the same frame with the world's props drawn as baked, instanced meshes (issue 338, P4b; mesh-props/pass.ts),
//                  on the mesh terrain too when `path` is 'terrain' (P4a with P4b: the props cast into its shadow map)
// A figure case is drawn on a larger canvas than a view case (FIGURE_SIZE), so its crop is at least MIN_CROP pixels,
// and returns the figures' depth too: the distance the entity pass writes (its second target, metres), NaN where no
// figure is; a 'mesh' render with the figures path (P1) says how many figures it drew as meshes.
/* eslint-disable @typescript-eslint/no-explicit-any -- the vendored renderer is untyped JavaScript */
import type { CaseSpec } from './cases';
import { ARCHETYPES } from '../../../../../packages/renderer-three/src/pencil/vendor/gfx/passes/entities.js';
import { loadProps } from '../../features/mmo/mesh-world';
import { meshPath } from './mesh-path';
import './figures-path';
import './terrain-path';

if (import.meta.env.VITE_DEBUG_TOOLS !== '1') throw new Error('the compare harness needs VITE_DEBUG_TOOLS=1');

const WIDTH = 640;
const HEIGHT = 360;
/** A figure case's canvas: the figure at the middle distance fills about 270 px of it (crop 1.5 × its height). */
const FIGURE_SIZE = 1152;
const MIN_CROP = 256;
const FRAMES = 10;
/** The frozen scene clock (seconds) and the hour of day: noon. */
const TIME = 10;
const HOUR = 12;
/** Where the figures stand: Hearthmere's plaza, as in the shader bench; the field is an arbitrary open point. */
const SITES = { town: [3.5, 6.5], field: [80, -60], prop: [82, -46] } as const;
/** The dungeon view's crypt (`createDungeonChunks`): a fixed seed. */
const DUNGEON_SEED = 4242;
/** `ZoneStats.terrain` of a crypt (zone-ground.ts). */
const TERRAIN_CRYPT = 1;
const CHUNK = 32;
const CELL = 4;
const CELLS = CHUNK / CELL;

export interface RenderResult {
  w: number;
  h: number;
  /** RGBA, row 0 at the top, base64. */
  rgba: string;
  /** Pixel rectangle of the figure (a figure case). */
  crop: { x: number; y: number; w: number; h: number } | null;
  /** The figures' distance from the camera (metres, NaN where none is), Float32 base64, rows as `rgba` (figure cases). */
  depth: string | null;
  /** Figures the mesh path drew as meshes (mode 'mesh'), the rest were raymarched. */
  meshed: number | null;
  /** Of those, the figures drawn at the bake's level 1 (MeshFigurePass.level1Across). */
  meshLevel1: number | null;
}

const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));

function seedRandom(): void {
  let seed = 12345;
  Math.random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
}

async function boot(): Promise<{
  render(
    spec: CaseSpec,
    mode: 'figure' | 'empty' | 'mesh' | 'props',
    path?: string,
  ): Promise<RenderResult | { skipped: true }>;
}> {
  seedRandom();
  const mod: any = await import('@repo/renderer-three/pencil');
  const { PencilView, makeEntity, CLASS_LOOKS, TUNICS, HAIRS, pencilOf, dungeonGen, PROPS } = mod;
  const canvas = document.getElementById('view') as HTMLCanvasElement;
  const view = new PencilView(canvas, { graphics: 'high' });
  view.resize(WIDTH, HEIGHT, 1);
  const gl = view.renderer.gl as WebGL2RenderingContext;
  while (!view.renderer.ready()) await nextFrame();
  const sizeFor = (spec: CaseSpec): void => {
    const [w, h] = spec.kind === 'figure' ? [FIGURE_SIZE, FIGURE_SIZE] : [WIDTH, HEIGHT];
    if (gl.drawingBufferWidth !== w || gl.drawingBufferHeight !== h) {
      canvas.style.width = `${w}px`;
      canvas.style.height = `${h}px`;
      view.resize(w, h, 1);
    }
  };
  const lookOfKit = (kit: number): any =>
    Object.values<any>(CLASS_LOOKS).find((l) => l.kit === kit) ?? CLASS_LOOKS.warden;
  const big = FIGURE_SIZE * FIGURE_SIZE * 4;
  const buf = new Uint8Array(big);
  const flipped = new Uint8Array(big);
  const aux = new Float32Array(big);
  const depth = new Float32Array(big / 4);
  const sp = { x: 0, y: 0, w: 0 };

  const human = (i: number, kit: number, over: Record<string, unknown> = {}): any => {
    const e = makeEntity('player', 'humanoid');
    // Kits 1 and 4 have no class look: the warden's pencils, the kit as asked.
    const look = lookOfKit(kit);
    e.extra = kit;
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

  /** A creature, pet, drop or missile case's one entity (issue #338, P3): fixed pencils and seed, the pose as asked. */
  const creatureOf = (c: NonNullable<CaseSpec['creature']>, mode: string, walkAt?: number): any => {
    const e = makeEntity(c.entity, c.archetype);
    e.colors = [pencilOf(TUNICS[0]), pencilOf(TUNICS[1]), pencilOf(HAIRS[0])];
    e.seed = 0.37;
    e.extra = c.extra;
    e.rank = c.rank;
    e.scale = c.rank === 2 ? 1.55 : c.rank === 1 ? 1.28 : 1;
    e.move = c.pose === 'walk' ? 1 : 0;
    e.walk = c.pose === 'walk' ? (walkAt ?? 1.3) : c.entity === 'missile' ? 0.3 : 0;
    e.action = c.pose === 'attack' ? 1 : c.pose === 'cast' ? 2 : 0;
    e.actionT = c.pose === 'attack' || c.pose === 'cast' ? 0.5 : 0;
    e.lift = c.entity === 'missile' ? 0.6 : 0;
    e.grow = mode === 'empty' ? 0 : 1;
    return e;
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
    if (spec.kind === 'figure' && spec.creature) {
      const e = creatureOf(spec.creature, mode, spec.walk);
      place(e, SITES.town[0], SITES.town[1]);
      return { list: [e], at: SITES.town, focus: null };
    }
    if (spec.kind === 'figure' && spec.figure) {
      const f = spec.figure;
      const e = human(0, f.kit, {
        face: f.face,
        hairStyle: f.hairStyle,
        cloak: f.cloak,
        gear: f.gear,
        move: f.pose === 'walk' ? 1 : 0,
        walk: f.pose === 'walk' ? (spec.walk ?? 1.3) : 0,
        action: f.pose === 'attack' ? 1 : f.pose === 'cast' ? 2 : 0,
        actionT: f.pose === 'attack' || f.pose === 'cast' ? 0.5 : 0,
        grow: mode === 'empty' ? 0 : 1,
      });
      place(e, SITES.town[0], SITES.town[1]);
      return { list: [e], at: SITES.town, focus: null };
    }
    const at =
      spec.view === 'field'
        ? SITES.field
        : spec.view === 'prop'
          ? SITES.prop
          : spec.view === 'dungeon' && crypt
            ? crypt.at
            : SITES.town;
    const hero = human(0, 0, { grow: 0 });
    place(hero, at[0], at[1]);
    const list: any[] = [hero];
    if (spec.view === 'prop') {
      // Nobody stands at the prop: a figure would hide it and, near a house or a tree, turn on the SDF's see-through
      // reveal (the player's). The hero stands well away, out of view; an unseen entity holds the camera.
      place(hero, at[0] + 30, at[1]);
      const mark = human(1, 0, { grow: 0 });
      place(mark, at[0], at[1]);
      list.push(mark);
      return { list, at, focus: mark };
    }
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

  /**
   * Clears the cells around the prop site and stamps `spec.prop` in the middle one (the world's chunk texture, as
   * worldgen's `stamp` writes it), so the marched path and the props path both draw it alone. `restore` regenerates it.
   */
  const stampProp = (spec: CaseSpec): { cx: number; cz: number; def: any } | null => {
    if (!spec.prop) return null;
    const def = (PROPS as any[]).find((p) => p.id === spec.prop!.id);
    if (!def) throw new Error(`no prop ${spec.prop.id}`);
    const [x, z] = SITES.prop;
    const cx = Math.floor(x / CHUNK),
      cz = Math.floor(z / CHUNK);
    const chunk = view.world.chunk(cx, cz);
    const mid = CELLS / 2;
    for (let j = 0; j < CELLS; j++)
      for (let i = 0; i < CELLS; i++)
        if (Math.abs(i - mid) <= 2 && Math.abs(j - mid) <= 2) chunk.propsA[(j * CELLS + i) * 4 + 3] = 0;
    const o = (mid * CELLS + mid) * 4;
    const px = cx * CHUNK + (mid + 0.5) * CELL;
    const pz = cz * CHUNK + (mid + 0.5) * CELL;
    chunk.propsA[o] = chunk.propsA[o + 1] = 0;
    chunk.propsA[o + 2] = view.world.surface(px, pz);
    chunk.propsA[o + 3] = def.type;
    chunk.propsB[o] = 40;
    chunk.propsB[o + 1] = 127;
    chunk.propsB[o + 2] = spec.prop.seed * 255;
    chunk.propsB[o + 3] = spec.prop.pal;
    view.renderer.worldTex.refresh(cx, cz);
    return { cx, cz, def };
  };
  /** Puts the chunk back as the world generates it. */
  const restoreProp = (at: { cx: number; cz: number }): void => {
    view.world.refreshAt(at.cx * CHUNK + 1, at.cz * CHUNK + 1);
    view.renderer.worldTex.refresh(at.cx, at.cz);
  };

  const read = (): Uint8Array => {
    const w = gl.drawingBufferWidth;
    const h = gl.drawingBufferHeight;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, buf);
    for (let y = 0; y < h; y++) flipped.set(buf.subarray((h - 1 - y) * w * 4, (h - y) * w * 4), y * w * 4);
    return flipped.subarray(0, w * h * 4);
  };

  /** The entity target's second attachment: x the distance, w 1 where a figure was written (entities.js oAux). */
  const readDepth = (): Float32Array | null => {
    const ent = view.renderer.targets.ent;
    const w = gl.drawingBufferWidth;
    const h = gl.drawingBufferHeight;
    if (ent.width !== w || ent.height !== h) return null;
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, ent.fbo);
    gl.readBuffer(gl.COLOR_ATTACHMENT1);
    gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, aux);
    gl.readBuffer(gl.COLOR_ATTACHMENT0);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++) {
        const i = ((h - 1 - y) * w + x) * 4;
        depth[y * w + x] = (aux[i + 3] as number) > 0.5 ? (aux[i] as number) : NaN;
      }
    return depth.subarray(0, w * h);
  };

  const base64 = (bytes: Uint8Array): string => {
    let s = '';
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return btoa(s);
  };

  return {
    async render(spec, mode, name) {
      seedRandom();
      const path = mode === 'mesh' || (mode === 'props' && name === 'terrain') ? meshPath(name) : null;
      if (mode === 'mesh' && !path) return { skipped: true };
      sizeFor(spec);
      if (spec.view === 'dungeon') {
        const c = await dungeon();
        view.setGround(TERRAIN_CRYPT, DUNGEON_SEED, c.gen);
      } else view.setGround(0, 0, null);
      if (path?.enable) await path.enable(view, true, spec);
      // compare-mesh --meshlod=<px>: the mesh figures' level 1 limit (each pass' level1Across, a set's passes too).
      const meshLod = (window as any).__meshLod as number | undefined;
      const figs = (view as any).frame.meshFigures;
      if (meshLod !== undefined && figs) for (const p of figs.passes ?? [figs]) p.level1Across = meshLod;
      if (mode === 'props') await view.setMeshProps(true, loadProps);
      const { list, at, focus } = entities(spec, mode);
      const hero = list[0];
      view.fill(at[0], at[1]);
      const stamped = stampProp(spec);
      const g = view.camera.goal;
      g.yaw = spec.yaw;
      g.pitch = spec.pitch;
      g.distance = stamped
        ? Math.max(7, Math.min(40, Math.max(stamped.def.height, 2 * stamped.def.reach) * 2.4))
        : spec.distance;
      const lift = stamped ? stamped.def.height * 0.4 : 0;
      view.snap(focus ? focus.x : hero.x, (focus ? focus.y : hero.y) + lift, focus ? focus.z : hero.z);
      const scene: any = {
        entities: list,
        player: hero,
        target: null,
        hour: HOUR,
        time: spec.time ?? TIME,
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
      const meshed = path ? ((view as any).frame.meshFigures?.count ?? 0) : null;
      // A MeshFigureSet (P3) has no stats of its own: its passes' level 1 figures, summed.
      const drawn = (view as any).frame.meshFigures;
      let meshLevel1: number | null = null;
      if (path) {
        meshLevel1 = 0;
        for (const p of drawn?.passes ?? (drawn ? [drawn] : [])) meshLevel1 += p.stats?.level1 ?? 0;
      }
      const w = gl.drawingBufferWidth;
      const h = gl.drawingBufferHeight;
      let crop: RenderResult['crop'] = null;
      if (spec.kind === 'figure') {
        // The figure's box on screen: its feet and its head, a margin, a minimum size.
        const feet = view.project(hero.x, hero.y, hero.z, sp) ? { x: sp.x * w, y: sp.y * h } : null;
        // A creature's top is its bounding sphere's (archetype boundY + boundR); a figure's 1.9 m.
        const def = spec.creature
          ? (ARCHETYPES.get(hero.archetype) as { boundY: number; boundR: number } | undefined)
          : undefined;
        const top = def ? def.boundY + def.boundR * 0.8 : 1.9;
        const head = view.project(hero.x, hero.y + top * hero.scale + hero.lift, hero.z, sp)
          ? { x: sp.x * w, y: sp.y * h }
          : null;
        if (feet && head) {
          const hh = Math.max(MIN_CROP, Math.abs(feet.y - head.y) * 1.5);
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
      const z = spec.kind === 'figure' ? readDepth() : null;
      if (path?.enable) await path.enable(view, false);
      if (mode === 'props') await view.setMeshProps(false, loadProps);
      if (stamped) restoreProp(stamped);
      return {
        w,
        h,
        rgba,
        crop,
        depth: z ? base64(new Uint8Array(z.buffer, z.byteOffset, z.byteLength)) : null,
        meshed,
        meshLevel1,
      };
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
