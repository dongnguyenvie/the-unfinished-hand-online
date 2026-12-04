// The hero's pictures (docs/decisions.md "The heroes are modelled"): the new style and the classic one drawn by the game's
// own renderer in the same light, place and camera. Debug only: `pnpm hero:sheet` (tools/hero-sheet.mjs) serves
// hero-sheet.html with VITE_DEBUG_TOOLS=1 and asks `window.__sheet.shot(spec)` for one frame at a time.
/* eslint-disable @typescript-eslint/no-explicit-any -- the vendored renderer is untyped JavaScript */
import { content } from '@repo/contract';
import { CLASS_LOOKS, makeEntity, PencilView, type PencilEntity } from '@repo/renderer-three/pencil';

import { figureFiles } from '../features/mmo/mesh-figures';
import { loadProps } from '../features/mmo/world-props';

if (import.meta.env.VITE_DEBUG_TOOLS !== '1') throw new Error('the hero sheet needs VITE_DEBUG_TOOLS=1');

export interface Fig {
  /** 'classic' or 'new': a hero (all of one shot are drawn the same way); any other name is a monster's archetype. */
  style: string;
  x: number;
  z: number;
  yaw?: number;
  /** 0 Warden, 2 Emberwright, 3 Strider, 5 Glossator, 6 Tamer. */
  kit?: number;
  hair?: number;
  face?: number;
  cloak?: number;
  /** Kit flags (1 shield, 2 two-handed). */
  gear?: number;
  colors?: [number, number, number][];
  /** Worn items by content key, `tier` 0 to 4, `rarity` 0 to 3. */
  wear?: (string | null)[];
  tier?: number;
  rarity?: number;
  /** The upgrade level of every worn piece (its glow). */
  up?: number;
  action?: number;
  actionT?: number;
  move?: number;
  walk?: number;
  way?: number;
  scale?: number;
  npc?: boolean;
  seed?: number;
}

export interface Shot {
  w: number;
  h: number;
  dpr?: number;
  at: readonly [number, number];
  /** What the camera looks at, from `at`. */
  look?: readonly [number, number];
  yaw: number;
  pitch: number;
  distance: number;
  aim?: number;
  /** Only the middle of the picture, this many css px square. */
  crop?: number;
  hour?: number;
  time?: number;
  figs: Fig[];
  /** Level of detail: by size on screen, or always this one. */
  lod?: 0 | 1;
}

const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));
const pen = (c: [number, number, number]): [number, number, number] => [c[0] / 255, c[1] / 255, c[2] / 255];

function seedRandom(): void {
  let seed = 12345;
  Math.random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
}

async function boot() {
  seedRandom();
  const canvas = document.getElementById('view') as HTMLCanvasElement;
  const view = new PencilView(canvas, {
    graphics: 'high',
    props: loadProps,
    meshFigures: { all: true, files: figureFiles() },
  });
  view.resize(1200, 800, 1);
  while (!view.ready()) await nextFrame();
  const gl = view.renderer.gl as WebGL2RenderingContext;
  let last = '';
  let row = 1;
  const rows = new Map<string, number>();
  const outfit = (f: Fig): number => {
    if (!f.wear) return 0;
    const key = JSON.stringify([f.wear, f.tier, f.rarity, f.up]);
    const held = rows.get(key);
    if (held) return held;
    const ids = content.ITEM_BASE as Readonly<Record<string, number>>;
    const words = f.wear.map((k) =>
      k ? (ids[k] as number) | ((f.tier ?? 1) << 10) | ((f.rarity ?? 1) << 13) : 0xffff,
    );
    const r = view.gear.outfit(row++, words, (f.up ?? 0) * 0x1111111);
    rows.set(key, r);
    return r;
  };
  const entity = (f: Fig, shot: Shot): PencilEntity => {
    const hero = f.style === 'classic' || f.style === 'new';
    const e = makeEntity(hero ? (f.npc ? 'npc' : 'player') : 'monster', hero ? 'humanoid' : f.style) as any;
    const look = Object.values(CLASS_LOOKS).find((l) => l.kit === f.kit) ?? CLASS_LOOKS['warden']!;
    e.colors = f.colors ? f.colors.map(pen) : look.pencils;
    e.seed = f.seed ?? 0.37;
    e.x = shot.at[0] + f.x;
    e.z = shot.at[1] + f.z;
    e.y = view.world.surface(e.x, e.z);
    e.yaw = f.yaw ?? 0;
    e.grow = 1;
    e.scale = f.scale ?? 1;
    e.move = f.move ?? 0;
    e.walk = f.walk ?? 0;
    e.way = f.way ?? 0;
    e.action = f.action ?? 0;
    e.actionT = f.actionT ?? 0;
    if (hero) {
      e.extra = f.kit ?? 0;
      e.hairStyle = f.hair ?? 0;
      e.face = f.face ?? 0;
      e.cloak = f.cloak ?? 0;
      e.gear = f.gear ?? (f.kit === 0 ? 1 : f.kit === 3 ? 4 : 0);
      e.outfit = outfit(f);
    }
    return e as PencilEntity;
  };
  return {
    async shot(shot: Shot): Promise<string> {
      seedRandom();
      const dpr = shot.dpr ?? 1;
      canvas.style.width = `${shot.w}px`;
      canvas.style.height = `${shot.h}px`;
      view.resize(shot.w, shot.h, dpr);
      const list = shot.figs.map((f) => entity(f, shot));
      const kinds = [...new Set(list.map((e) => e.archetype))];
      const modelled = shot.figs.some((f) => f.style === 'new');
      view.setHeroStyle(modelled);
      view.wantMeshFigures(kinds);
      view.fill(shot.at[0], shot.at[1]);
      const g = view.camera.goal;
      g.yaw = shot.yaw;
      g.pitch = shot.pitch;
      g.distance = shot.distance;
      view.camera.yaw = shot.yaw;
      view.camera.pitch = shot.pitch;
      view.camera.distance = shot.distance;
      // The camera follows this unseen one.
      const eye = makeEntity('player', 'humanoid') as any;
      eye.x = shot.at[0] + (shot.look?.[0] ?? 0);
      eye.z = shot.at[1] + (shot.look?.[1] ?? 0);
      eye.y = view.world.surface(eye.x, eye.z);
      eye.grow = 0;
      view.snap(eye.x, eye.y, eye.z);
      const scene: any = {
        entities: [eye, ...list],
        player: eye,
        target: null,
        hour: shot.hour ?? 12,
        time: shot.time ?? 10,
        hurt: 0,
        fade: 1,
        paused: false,
        focus: null,
      };
      for (let i = 0; !view.meshFiguresSettled(); i++) {
        if (i > 900) throw new Error('the figures did not load');
        view.render(scene, 1 / 60);
        await nextFrame();
      }
      view.warmMeshFigures();
      for (const p of (view as any).frame.meshFigures?.passes ?? [])
        if (p.rig.archetype === 'hero' || p.rig.archetype === 'humanoid')
          p.level1Across = shot.lod === 0 ? 0 : shot.lod === 1 ? Infinity : p.rig.archetype === 'hero' ? 220 : 300;
      // `aim`: the height over the ground the picture is centred on, whatever the camera looks past.
      const cam = view.camera as any;
      const place = JSON.stringify([shot.at, shot.look, shot.yaw, shot.pitch, shot.distance, shot.aim, shot.w, shot.h]);
      const settle = place === last ? 6 : 40;
      last = place;
      cam.lift = 0;
      for (let i = 0; i < settle; i++) {
        if (shot.aim !== undefined) {
          const s = Math.min(Math.max((shot.pitch - 0.24) / 0.38, 0), 1);
          const ahead = cam.portrait ? -0.25 : 1.5 * (1 - s * s * (3 - 2 * s));
          cam.lift = (cam.target[1] - eye.y + ahead - shot.aim) / Math.cos(shot.pitch);
        }
        view.render(scene, 1 / 60);
        await nextFrame();
      }
      view.render(scene, 1 / 60);
      gl.finish();
      if (!shot.crop) return canvas.toDataURL('image/png');
      const cut = document.createElement('canvas');
      const side = shot.crop * dpr;
      cut.width = cut.height = side;
      cut.getContext('2d')!.drawImage(canvas, (side - canvas.width) / 2, (side - canvas.height) / 2);
      return cut.toDataURL('image/png');
    },
    /**
     * Milliseconds a frame takes, its GPU work included (the canvas is read back): `count` runners of a style round the
     * square, the median of `frames` frames with every figure in a new pose.
     */
    async bench(style: string, count: number, frames: number, shot: Shot): Promise<number> {
      const figs: Fig[] = [];
      for (let i = 0; i < count; i++)
        figs.push({
          style,
          x: ((i % 6) - 2.5) * 1.4,
          z: (Math.floor(i / 6) - 2) * 1.4,
          yaw: i,
          kit: [0, 2, 3, 5, 6][i % 5],
          move: 1,
          walk: i,
          seed: i / count,
        });
      await this.shot({ ...shot, figs });
      const list = figs.map((f) => entity(f, shot));
      const eye = makeEntity('player', 'humanoid') as any;
      eye.x = shot.at[0];
      eye.z = shot.at[1];
      eye.y = view.world.surface(eye.x, eye.z);
      eye.grow = 0;
      const scene: any = {
        entities: [eye, ...list],
        player: eye,
        target: null,
        hour: 12,
        time: 10,
        hurt: 0,
        fade: 1,
        paused: false,
        focus: null,
      };
      const px = new Uint8Array(4);
      const took: number[] = [];
      for (let i = 0; i < frames + 20; i++) {
        scene.time += 1 / 12;
        for (const e of list) e.walk += 0.5;
        const t = performance.now();
        view.render(scene, 1 / 60);
        gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
        if (i >= 20) took.push(performance.now() - t);
        if (i % 8 === 7) await nextFrame();
      }
      return took.sort((a, b) => a - b)[took.length >> 1]!;
    },
    /** The figure passes' numbers: triangles and bytes of each, and what the last frame drew. */
    stats(): Record<string, unknown> {
      const out: Record<string, unknown> = {};
      for (const p of (view as any).frame.meshFigures?.passes ?? [])
        if (p.rig.archetype === 'hero' || p.rig.archetype === 'humanoid') out[p.rig.archetype] = { ...p.stats };
      return out;
    },
  };
}

declare global {
  interface Window {
    __sheet?: Awaited<ReturnType<typeof boot>>;
    __sheetError?: string;
  }
}

boot().then(
  (api) => {
    window.__sheet = api;
    document.title = 'ready';
  },
  (error) => {
    window.__sheetError = String(error?.stack ?? error);
    document.title = 'failed';
  },
);
