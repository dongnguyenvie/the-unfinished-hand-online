// The world's two paths side by side, at fixed places of the real overworld and in a crypt (issue 338, P4: the mesh
// terrain with the mesh props against the raymarched world pass). Not part of the game's build:
// `node apps/web/tools/world-bench.mjs` serves world-bench.html and drives it in a headed Chrome.
//   __world.shot(scene, hour, path)        a still picture, the clock held
//   __world.time(scene, mode, rounds)      ms a whole frame, GPU busy: standing (held frames as in play) or running
//   ?cold=ray|mesh                         no scenes: the view made as the game makes it, timed to its first frames (a
//                                          fresh browser profile each, `tools/world-bench.mjs --cold`)
// Pictures and times come from one page, so the two paths see the same ground, figures and GPU clock.
/* eslint-disable @typescript-eslint/no-explicit-any -- the vendored renderer is untyped JavaScript */
export {};

const params = new URLSearchParams(location.search);
const graphics = params.get('graphics') ?? 'high';
const CRYPT_SEED = 4242;

interface Scene {
  x: number;
  z: number;
  yaw: number;
  pitch?: number;
  distance?: number;
  /** A crypt's entrance room (x and z are from its way out), not the overworld. */
  crypt?: boolean;
  boss?: boolean;
  /** Where the figures run: radians, 0 along +x. */
  run?: number;
}

/** The overworld of GAME.SEED: each place was picked for what stands there. */
const SCENES: Record<string, Scene> = {
  town: { x: 3.5, z: 6.5, yaw: 0.785 },
  houses: { x: 2, z: -6, yaw: 0.2, pitch: 0.36, distance: 10.5 },
  field: { x: 80, z: -60, yaw: 0.785, pitch: 0.5, distance: 13 },
  forest: { x: -180, z: 172, yaw: 0.785, run: 0.9 },
  pines: { x: -884, z: -404, yaw: 2.2, pitch: 0.45, distance: 14 },
  birches: { x: -628, z: -148, yaw: 2.2, pitch: 0.36, distance: 10.5 },
  marsh: { x: -52, z: 364, yaw: 0.6, pitch: 0.4, distance: 11 },
  shore: { x: -436, z: 876, yaw: 0.785, pitch: 0.42, distance: 16 },
  farm: { x: 258, z: 516, yaw: 0.2, pitch: 0.4, distance: 14 },
  camp: { x: 259, z: 254, yaw: 0.2, pitch: 0.4, distance: 9 },
  delve: { x: 0, z: -249, yaw: 0.3, pitch: 0.4, distance: 12 },
  beacon: { x: -786, z: 752, yaw: 0.5, pitch: 0.36, distance: 13 },
  boss: { x: -256, z: -506, yaw: 0.785, pitch: 0.6, distance: 17, boss: true },
  dungeon: { x: 2, z: 2, yaw: 0.785, crypt: true },
};

const nextFrame = (): Promise<number> => new Promise((r) => requestAnimationFrame(r));

/** A seeded Math.random, so both paths get the same particles and choices. */
function seedRandom(): void {
  let seed = 12345;
  Math.random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
}

/**
 * A cold start as the game's (mmo-boot.tsx): the view made with the raymarched world or the mesh one, its loop polling,
 * the first frames of the title drawn. Times from the view's making, ms, each frame to its end on the GPU.
 */
async function cold(path: string) {
  seedRandom();
  const mod: any = await import('@repo/renderer-three/pencil');
  const { loadProps } = await import('../features/mmo/mesh-world');
  const canvas = document.getElementById('view') as HTMLCanvasElement;
  const t0 = performance.now();
  const now = (): number => +(performance.now() - t0).toFixed(0);
  const view = new mod.PencilView(canvas, { graphics, meshWorld: path === 'mesh' ? loadProps : undefined });
  view.fill(3.5, 6.5);
  view.resize(canvas.clientWidth, canvas.clientHeight, 1);
  const gl = view.renderer.gl as WebGL2RenderingContext;
  const first: { name: string; at: number }[] = [];
  view.watchHitches((name: string) => first.push({ name, at: now() }), null);
  const hero = mod.makeEntity('player', 'humanoid');
  hero.x = 3.5;
  hero.z = 6.5;
  hero.y = view.world.surface(3.5, 6.5);
  view.snap(hero.x, hero.y, hero.z);
  const scene = { entities: [hero], player: hero, target: null, hour: 12, time: 0, hurt: 0, fade: 1, paused: true };
  while (!view.ready()) await nextFrame();
  const ready = now();
  const px = new Uint8Array(4);
  const frames: number[] = [];
  for (let i = 0; i < 4; i++) {
    const a = performance.now();
    scene.time += 1 / 60;
    view.render(scene, 1 / 60);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    frames.push(+(performance.now() - a).toFixed(0));
    if (i === 0) frames.push(now());
    await nextFrame();
  }
  (window as any).__view = { view, scene };
  const programs = ((gl as any).programList as any[]).map((p) => p.name);
  return {
    path,
    state: view.meshWorldState,
    ready,
    firstFrame: frames[0],
    drawnAt: frames[1],
    next: frames.slice(2),
    first,
    programs,
  };
}

async function boot() {
  seedRandom();
  const mod: any = await import('@repo/renderer-three/pencil');
  const { PencilView, makeEntity, CLASS_LOOKS, TUNICS, pencilOf, dungeonGen, READABLE_NIGHT } = mod;
  const canvas = document.getElementById('view') as HTMLCanvasElement;
  const { loadProps } = await import('../features/mmo/mesh-world');
  const view = new PencilView(canvas, { graphics });
  view.resize(canvas.clientWidth, canvas.clientHeight, devicePixelRatio);
  const r = view.renderer;
  const gl = r.gl as WebGL2RenderingContext;
  while (!view.ready()) await nextFrame();
  const usePath = (path: string): Promise<void> => view.useMeshWorld(path === 'mesh', loadProps);

  let crypt: { gen: () => unknown; x: number; z: number } | null = null;
  const dungeon = async () => {
    if (crypt) return crypt;
    const engine: any = await import('@repo/engine');
    const chunks = (await engine.loadSimWasm()).createDungeonChunks(CRYPT_SEED, 'crypt');
    const out = engine.createZoneChunkOut();
    const exit = chunks.exit() ?? { x: 0, z: 0 };
    const fill = (cx: number, cz: number, o: unknown) => chunks.zoneChunk(cx, cz, o);
    return (crypt = { gen: () => dungeonGen(CRYPT_SEED, false, out, fill), x: exit.x, z: exit.z });
  };

  const pixel = new Uint8Array(4);
  const sync = (): void => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixel);
  };

  /** Puts the scene up: its ground, its figures and its camera. */
  const setUp = async (name: string, hour: number) => {
    const s = SCENES[name];
    if (!s) throw new Error(`no scene ${name}`);
    seedRandom();
    let { x, z } = s;
    if (s.crypt) {
      const c = await dungeon();
      view.setGround(1, CRYPT_SEED, c.gen);
      x += c.x;
      z += c.z;
    } else view.setGround(0, 0, null);
    view.setNightCap(s.crypt ? 1 : READABLE_NIGHT);
    const cls = ['warden', 'emberwright', 'strider'];
    const list: any[] = [];
    for (let i = 0; i < 6; i++) {
      const e = makeEntity('player', 'humanoid');
      const look = CLASS_LOOKS[cls[i % 3] as string];
      e.extra = look.kit;
      e.colors = [pencilOf(TUNICS[i % TUNICS.length]), look.pencils[1], look.pencils[2]];
      e.seed = 0.37;
      e.yaw = i * 1.1;
      e.hairStyle = i;
      e.x = x + (i ? (i % 3) * 1.8 - 2.2 : 0);
      e.z = z + (i ? Math.floor(i / 3) * 1.8 - 2.4 : 0);
      e.y = view.world.surface(e.x, e.z);
      list.push(e);
    }
    if (s.boss) {
      const b = makeEntity('monster', 'colossus');
      b.rank = 2;
      b.scale = 2.4;
      b.seed = 0.37;
      b.x = x + 4;
      b.z = z - 1;
      b.y = view.world.surface(b.x, b.z);
      list.push(b);
      r.entityPass.program('colossus');
      while (!r.entityPass.ready('colossus')) await nextFrame();
    }
    const hero = list[0];
    view.fill(x, z);
    const g = view.camera.goal;
    g.yaw = s.yaw;
    g.pitch = s.pitch ?? 0.8;
    g.distance = s.distance ?? 15.5;
    view.snap(hero.x, hero.y, hero.z);
    r.held.drop();
    return {
      s,
      scene: { entities: list, player: hero, target: null, hour, time: 10, hurt: 0, fade: 1, paused: false },
    };
  };

  return {
    scenes: Object.keys(SCENES),
    /**
     * A run at 5.4 m/s: the middle of the picture (a third of it each way) at `shots` moments 4 frames apart, and how much
     * a pixel changes from one frame to the next, of 255, over the whole run: strokes that swim or shimmer add to it.
     */
    async strip(name: string, path: string, shots: number): Promise<{ urls: string[]; flicker: number }> {
      await usePath(path);
      const { s, scene } = await setUp(name, 12);
      const hero = scene.player;
      hero.move = 1;
      const w = canvas.width,
        h = canvas.height;
      const c = document.createElement('canvas');
      c.width = w;
      c.height = h;
      const x = c.getContext('2d', { willReadFrequently: true })!;
      const cut = document.createElement('canvas');
      cut.width = Math.round(w / 3);
      cut.height = Math.round(h / 3);
      const y = cut.getContext('2d')!;
      const urls: string[] = [];
      let last: Uint8ClampedArray | null = null;
      let sum = 0;
      const frames = shots * 4;
      for (let i = -40; i < frames; i++) {
        scene.time += 1 / 60;
        hero.x += Math.cos(s.run ?? 0) * 0.09;
        hero.z += Math.sin(s.run ?? 0) * 0.09;
        hero.y = view.world.surface(hero.x, hero.z);
        hero.walk += 0.12;
        view.render(scene, 1 / 60);
        if (i < 0) {
          await nextFrame();
          continue;
        }
        x.drawImage(canvas, 0, 0);
        const d = x.getImageData(0, 0, w, h).data;
        if (last) {
          let e = 0;
          for (let k = 0; k < d.length; k += 4) e += Math.abs(d[k + 1]! - last[k + 1]!);
          sum += e / (d.length / 4);
        }
        last = d;
        if (i % 4 === 0) {
          y.drawImage(canvas, w / 3, h / 3, w / 3, h / 3, 0, 0, cut.width, cut.height);
          urls.push(cut.toDataURL('image/png'));
        }
        await nextFrame();
      }
      return { urls, flicker: +(sum / (frames - 1)).toFixed(2) };
    },
    /** A PNG data URL: 30 frames to settle (the clock held at `time`), then the picture. */
    async shot(name: string, hour: number, path: string, time = 10): Promise<string> {
      await usePath(path);
      const { scene } = await setUp(name, hour);
      scene.time = time;
      for (let i = 0; i < 30; i++) {
        view.render(scene, 1 / 60);
        await nextFrame();
      }
      r.held.drop();
      view.render(scene, 1 / 60);
      return canvas.toDataURL('image/png');
    },
    /**
     * `rounds` of `n` frames back to back for each path in turn (ray, mesh, mesh, ray): ms a whole frame with the GPU
     * busy (its clock up), and the CPU ms inside `render()`. 'stand': held frames as in play; 'whole': standing, each
     * frame drawn whole; 'run': the hero and the camera run at 5.4 m/s.
     */
    async time(name: string, mode: 'stand' | 'whole' | 'run', rounds: number, n = 120) {
      const out: Record<string, { frame: number[]; cpu: number[]; cpu95: number[]; held: number[] }> = {
        ray: { frame: [], cpu: [], cpu95: [], held: [] },
        mesh: { frame: [], cpu: [], cpu95: [], held: [] },
      };
      for (let k = 0; k < rounds * 2; k++) {
        const path = k % 4 === 1 || k % 4 === 2 ? 'mesh' : 'ray';
        await usePath(path);
        const { s, scene } = await setUp(name, 12);
        const hero = scene.player;
        const dx = Math.cos(s.run ?? 0) * 0.09;
        const dz = Math.sin(s.run ?? 0) * 0.09;
        if (mode === 'run') hero.move = 1;
        const step = (): void => {
          scene.time += 1 / 60;
          if (mode === 'run') {
            hero.x += dx;
            hero.z += dz;
            hero.y = view.world.surface(hero.x, hero.z);
            hero.walk += 0.12;
          }
          if (mode === 'whole') r.held.drop();
          view.render(scene, 1 / 60);
        };
        for (let i = 0; i < 40; i++) {
          step();
          await nextFrame();
        }
        sync();
        view.profile(true, 'cpu');
        const t0 = performance.now();
        for (let i = 0; i < n; i++) step();
        sync();
        const ms = (performance.now() - t0) / n;
        const p: any = view.readProfile();
        view.profile(false);
        const o = out[path]!;
        o.frame.push(+ms.toFixed(3));
        o.cpu.push(+p.cpuMs.p50.toFixed(3));
        o.cpu95.push(+p.cpuMs.p95.toFixed(3));
        o.held.push(+p.held.share.toFixed(2));
        await nextFrame();
      }
      return out;
    },
    /**
     * The mesh world's held frames against a whole one: 70 frames standing with the clock running, then the rows of the
     * world target whose distances a whole frame draws otherwise (0: no seam at the tiles' edges).
     */
    async seams(name: string): Promise<number> {
      await this.shot(name, 12, 'mesh');
      const { scene } = await setUp(name, 12);
      for (let i = 0; i < 70; i++) {
        scene.time += 1 / 60;
        view.render(scene, 1 / 60);
      }
      const t = r.targets.scene;
      const read = (): Float32Array => {
        const out = new Float32Array(t.width * t.height * 4);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, t.fbo);
        gl.readBuffer(gl.COLOR_ATTACHMENT1);
        gl.readPixels(0, 0, t.width, t.height, gl.RGBA, gl.FLOAT, out);
        gl.readBuffer(gl.COLOR_ATTACHMENT0);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
        return out;
      };
      if (!r.held.last) throw new Error('the frame was not held');
      const held = read();
      r.held.drop();
      view.render(scene, 1 / 60);
      const whole = read();
      let rows = 0;
      for (let y = 0; y < t.height; y++) {
        let off = 0;
        for (let x = 0; x < t.width; x++) {
          const i = (y * t.width + x) * 4 + 2;
          if (Math.abs(held[i]! - whole[i]!) > 0.02 * whole[i]!) off++;
        }
        if (off > t.width * 0.05) rows++;
      }
      return rows;
    },
    stats: () => ({ ...view.meshPropStats, ...view.meshTerrainInfo() }),
    view,
  };
}

const coldPath = params.get('cold');
(coldPath ? cold(coldPath) : boot()).then(
  (api) => {
    (window as any).__world = api;
    document.title = 'ready';
  },
  (error) => {
    (window as any).__worldError = String(error?.stack ?? error);
    document.title = 'failed';
  },
);
