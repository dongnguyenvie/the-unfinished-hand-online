// Owns the pencil renderer (vendored raw WebGL2, see ./vendor) and turns a PencilScene into its frame. Port of
// procedural-rpg src/game/view.ts and the render half of src/game/game.ts (MIT, THIRD_PARTY_NOTICES.md),
// rewritten so building a frame allocates nothing: casters and lights live in fixed arrays sorted in place, the
// pose is a per-figure Float32Array, the site blips are cached.
import { GAME, RENDER, WORLD } from './vendor/config.js';
import { Camera } from './vendor/gfx/camera.js';
import { ARCHETYPES, INSTANCE_FLOATS, RANK_FLAG } from './vendor/gfx/passes/entities.js';
import { Renderer } from './vendor/gfx/renderer.js';
import './baked/beasts';
import './baked/drawn-monsters';
import './baked/horned-warden';
import './variety-archetypes.js';
import './pet-archetypes.js';
import './story-props.js';
import { World } from './vendor/world/world.js';
import type { MeshFigureSet } from './baked/figure-set';
import type { DungeonGen } from './dungeon-ground';
import { dropBlip, putDropBeams } from './drop-beams';
import { wayBits } from './gait';
import { GearPass } from './gear/pass';
import type { MeshPropStats } from './mesh-props/pass';
import { HERO, MeshFigureSwitch, type MeshFiguresInfo } from './mesh-figures';
import { loadPropFile, type PropFile } from './prop-file';
import { createEnv, updateEnv, type PencilEnv } from './pencil-env';
import { FX_RESERVED, PencilFx, type AmbientContext, type Particle } from './pencil-fx';
import { PencilGuide } from './pencil-guide';
import { FLYING_ARCHETYPES } from './pencil-looks';
import { POSE_ROLL } from './pencil-moves';
import { DISGUISED } from './strike-moves';
import { putRankRings } from './rank-rings';
import { TetherLines } from './tether-lines';
import { SPRITE_LIVE, SPRITE_MARCH, SpriteCache, copyFloats } from './sprite-cache';
import { makeEntity, type PencilEntity, type PencilScene } from './pencil-types';

type V3 = [number, number, number];
type M4 = [
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
  number,
];

const DRAW_RANGE = 78;
const CASTER_RANGE = 45;
const LIGHT_RANGE = 44;
const MAX_LIGHT_SLOTS = 96;
const MAX_FIGURES = 512;
const SITE_REFRESH = 8;
const MAX_SITES = 24;

interface Batch {
  data: Float32Array;
  count: number;
}
interface LightSlot {
  x: number;
  y: number;
  z: number;
  r: number;
  k: number;
  d: number;
}
interface PropLight {
  always?: boolean;
  y: number;
  radius: number;
  forward?: number;
}
interface Prop {
  def: { light?: PropLight };
  rot: number;
  x: number;
  y: number;
  z: number;
  scale: number;
}
export interface Site {
  name: string;
  kind: string;
  x: number;
  z: number;
  clear?: number;
  safe?: number;
  town?: boolean;
  npcs: { id: string; name: string; role: string; x: number; z: number }[];
}
/** The props of a site a player can click (mmo.md §14.2, §14.3; endgame-props.js). */
export type Landmark = 'tier_statue' | 'rift_obelisk';

export interface Biome {
  id: string;
  name: string;
  rock: number[];
  particles: string;
  monsters?: [string, number][];
}

/** What `navigator.getBattery()` gives (the Battery Status API, not in every browser's types). */
interface BatteryLike {
  charging: boolean;
  addEventListener(type: 'chargingchange', fn: () => void): void;
}

/** The Graphics setting (Settings): 'auto' adapts the resolution to the frame time; the others are fixed. */
export type PencilGraphics = 'auto' | 'high' | 'medium' | 'low';

export interface PencilViewOptions {
  seed?: number;
  /** The Graphics setting (default 'low', as the Settings default). */
  graphics?: PencilGraphics;
  /** The same as `graphics: 'low'` (the `?lite` URL flag). */
  lite?: boolean;
  /** A phone or tablet (touch mode): 'auto' starts at a lower scale and climbs no higher than the usual start. */
  compact?: boolean;
  /**
   * A phone or tablet, whose browser kills a page that takes much GPU memory: a figure's raymarched program is made only
   * for what a zone shows (`wantFigures`), one at a time, and only where its meshes are not drawn; the sprite cache's atlas
   * is smaller. Ignored where a first draw is dear (`heavyFirstDraws`).
   */
  sparing?: boolean;
  /**
   * The pencil strokes as they were before those that lie on the figure (strokes.js): the programs are made with the
   * one or the other, so this cannot change on a page.
   */
  classicStrokes?: boolean;
  /**
   * Which figures march in one loop (passes/entities.js ENT_ONE_LOOP): 'all', 'large' (the default on ANGLE D3D11) or
   * 'none' (elsewhere). For the shader bench.
   */
  entLoop?: 'all' | 'large' | 'none';
  /**
   * The figures' baked models (issue 338, mesh-figures.ts), by file name (`humanoid-body.glb`, `<rig>.glb`,
   * `<model>.clips.bin`). `all`: the production switch, every baked archetype drawn as meshes once its own are ready.
   * Without `all`, or without this option, nothing loads: a figure drawn only as meshes keeps its stand-in (stand-ins.js).
   */
  meshFigures?: { all: boolean; files: Readonly<Record<string, () => Promise<ArrayBuffer>>> };
  /** Gets the baked props' file (`props.bin`), again after a try that failed (prop-file.ts). */
  props: PropFile;
}

/** Why the game cannot be drawn: the props' file did not come, or the GPU or its driver cannot do it. */
export type ViewFailure = 'files' | 'draw';

/** What `readProfile()` returns: means over the frames since `profile(true)`. */
export interface RenderProfile {
  frames: number;
  /** Mean GPU ms per pass (0: not measured), and the mean whole frame. */
  gpu: Record<string, number>;
  /** CPU ms inside `render()` (fx, world textures, frame build, GL calls): mean, p50, p95. */
  cpuMs: { mean: number; p50: number; p95: number };
  /** Wall-clock frame step (the caller's `real`), ms: mean, p50, p95. */
  frameMs: { mean: number; p50: number; p95: number };
  scale: number;
  quality: string;
  /** The Graphics setting, the canvas' pixel ratio and the fx density it gave. */
  graphics: string;
  dpr: number;
  fxDensity: number;
  /** Internal (world) and entity target sizes, and the canvas. */
  size: { inner: [number, number]; ent: [number, number]; canvas: [number, number] };
  /** Mean figures and particles drawn per frame. */
  figures: number;
  particles: number;
  /**
   * The sprite cache (sprite-cache.ts), mean per frame: figures marched into their cell, composited from it, and
   * drawn live; `marchShare` is the cells' marched pixels over the entity target's.
   */
  sprites: { marched: number; cached: number; live: number; marchShare: number };
  gpuTimer: boolean;
  /** What adapt() reads as the frame's GPU ms (the whole-frame timer query or fence probe, smoothed). */
  adaptGpu: number;
  /**
   * Graphics 'auto' (renderer.js adapt, issue 170): ms it may still move the scale (0: held), what the next settle
   * point does (-1, 0, 1), its GPU budget in ms, the highest scale it may take, and whether the GPU reads as integrated
   * and the browser says it runs on battery.
   */
  auto: { settleMs: number; want: number; budgetMs: number; max: number; integrated: boolean; battery: boolean };
  /** How the passes were timed: 'fence' (the default), 'query' or 'cpu' (not timed; `gpu` is all 0). */
  timerMode: string;
  /**
   * Held frames (held-frame.js): whether they are on, the share of frames held, and the share of the world's tiles a
   * held frame redrew.
   */
  held: { on: boolean; share: number; tileShare: number };
}

const PROFILE_FRAMES = 4096;
/** The longest hit pause, and the shortest time from the end of one to the start of the next. */
const PAUSE_MAX_MS = 120;
const PAUSE_APART_S = 0.4;
/** The strongest camera shake (the offset is shake² × 0.35 m). */
const SHAKE_MAX = 0.4;
/**
 * The portrait's framing (`portrait`): the height it holds (a hero with a tall hat) and the middle of that over the
 * ground, where the portrait camera aims (the target is 1 up, camera.js portrait looks 0.25 below it), its pitch and
 * its yaw from the figure's (rad): a three-quarter view of the face, the figure looking a little to the viewer's right.
 */
const PORTRAIT_H = 2.25;
const PORTRAIT_MID = 1.05;
const PORTRAIT_AIM = 0.75;
const PORTRAIT_PITCH = 0.16;
const PORTRAIT_TURN = -Math.PI / 2;

/** A point on screen: x, y in 0..1 from the top left, `w` the clip depth. */
export interface ScreenPoint {
  x: number;
  y: number;
  w: number;
}

export class PencilView {
  /** The ground drawn: the overworld, or a dungeon's after `setGround`. */
  world: World;
  /** The overworld, kept while a dungeon's ground is shown. */
  private readonly overworld: World;
  /** The ground `setGround` last chose: 0 the overworld, else `1 + theme` with its seed. */
  private groundKind = 0;
  private groundSeed = 0;
  readonly renderer: Renderer;
  /** Item looks and worn outfits, and the pass that draws them. */
  readonly gear: GearPass;
  /** The instance floats of a dropped item: no raymarched figure takes them. */
  private readonly aloneData = new Float32Array(INSTANCE_FLOATS);
  /** Marches small and far figures into an atlas and reuses the picture while it holds (sprite-cache.ts). */
  readonly sprites: SpriteCache;
  private figuresDrawn = 0;
  readonly camera = new Camera();
  readonly env: PencilEnv = createEnv();
  readonly fx = new PencilFx();
  /** The auto-walk trail and the map pin (pencil-guide.ts). */
  readonly guide = new PencilGuide();
  /** The game's own held quads, put again every frame after the particles (the class resource on the hero). */
  /** The lines of tethers, as the page says them each frame (tether-lines.ts). */
  readonly tethers = new TetherLines();
  heldMarks: { draw(fx: PencilFx, player: PencilEntity, time: number): void } | null = null;
  /** Follows the scene's target with a ground ring. */
  private mark: Particle | null = null;
  private markFollow: PencilEntity | null = null;
  private readonly batches = new Map<string, Batch>();
  private readonly look = { hurt: 0, fade: 0 };
  /** `portrait`: the camera it puts back, its one figure and the scene it draws (made once). */
  private readonly portraitState = {
    yaw: 0,
    pitch: 0,
    distance: 0,
    portrait: false,
    shift: 0,
    lift: 0,
    shake: 0,
    target: [0, 0, 0],
    was: [0, 0, 0],
  };
  private readonly portraitList: PencilEntity[] = [];
  private readonly portraitScene: PencilScene = {
    entities: this.portraitList,
    player: makeEntity('player', 'humanoid'),
    target: null,
    hour: 12,
    time: 0,
    hurt: 0,
    fade: 1,
    paused: false,
  };
  /** While `portrait` draws: its figure is drawn live, not into the sprite cache. */
  private portraitOn = false;
  private readonly frame;
  private readonly casterIdx = new Int32Array(MAX_FIGURES);
  private readonly casterDist = new Float32Array(MAX_FIGURES);
  private readonly lights: LightSlot[] = [];
  private lightN = 0;
  private readonly sites: Site[] = [];
  private siteCount = 0;
  private sitesAt: [number, number] = [Infinity, Infinity];
  private readonly camTarget = [0, 0, 0];
  private readonly groundAt: (x: number, z: number) => number;
  private readonly ambient: AmbientContext;
  private readonly addPropLight: (p: Prop) => void;
  private tick = -1;
  // The hit pause (`pause()`), seconds: how much is left, and how long until another may start.
  private pauseLeft = 0;
  private pauseGap = 0;
  /** This frame is inside a hit pause: the figures keep their drawing. */
  private held = false;
  /** The Settings switch "Screen shake and hit pause": off, `pause` and `shake` do nothing. */
  impactMotion = true;
  /** Frames drawn since the view was made (0 while its programs compile: the loading screen waits for one). */
  framesDrawn = 0;
  /** Ground chunks a frame may build (each generated and uploaded; more while a loading screen covers the picture). */
  groundBudget = 2;
  /** Ground chunks around the hero still to build after the last frame (0: the ground in reach is all there). */
  groundPending = 0;
  // Profiling (`profile()`): per-frame samples in fixed rings, read at the end.
  private profiling = false;
  private profN = 0;
  private profFigures = 0;
  private profParticles = 0;
  private readonly profCpu = new Float32Array(PROFILE_FRAMES);
  private readonly profDt = new Float32Array(PROFILE_FRAMES);
  private night = 0;
  private nightCap = 1;
  private px = 0;
  private pz = 0;
  /** The heroes are drawn in the new style (`setHeroStyle`); and one was drawn in the old one. */
  private newHeroes = false;
  private oldHeroSeen = false;
  private heroTick = -1;
  /** The figures as meshes: the production switch (`PencilViewOptions.meshFigures`); null without the option. */
  private readonly figs: MeshFigureSwitch | null;
  private propsLoaded = false;
  private failure: { why: ViewFailure; error: Error } | null = null;
  private failed: ((why: ViewFailure, error: Error) => void) | null = null;

  constructor(canvas: HTMLCanvasElement, opts: PencilViewOptions) {
    this.world = this.overworld = new World(opts.seed ?? GAME.SEED);
    this.renderer = new Renderer(canvas, this.world, {
      graphics: opts.lite ? 'low' : (opts.graphics ?? 'low'),
      compact: opts.compact === true,
      sparing: opts.sparing === true,
      entLoop: opts.entLoop,
      meshFigures: opts.meshFigures?.all === true,
      classicStrokes: opts.classicStrokes === true,
    });
    // 'auto' climbs less on battery, where the browser says (issue 170). Chrome and Edge have getBattery; Safari and
    // Firefox do not, and nothing changes there.
    const nav = (typeof navigator === 'undefined' ? null : navigator) as
      (Navigator & { getBattery?: () => Promise<BatteryLike> }) | null;
    nav?.getBattery?.().then(
      (b) => {
        const on = (): void => this.renderer.setBattery(!b.charging);
        on();
        b.addEventListener('chargingchange', on);
      },
      () => {},
    );
    this.gear = new GearPass(this.renderer.gl);
    this.sprites = new SpriteCache(this.renderer.gl, this.sparing);
    // Every program compiles from the start, in the background where the browser can (issue 119); both draw into the
    // entity target, so warmNext() warms them after the figures (issue 168).
    this.renderer.warmExtra.push(this.gear.warm(), this.sprites.prepare());
    for (let i = 0; i < MAX_LIGHT_SLOTS; i++) this.lights.push({ x: 0, y: 0, z: 0, r: 0, k: 0, d: 0 });
    this.groundAt = (x, z) => this.world.surface(x, z);
    this.ambient = {
      x: 0,
      z: 0,
      night: 0,
      particles: 'pollen',
      wind: this.env.wind,
      surface: this.groundAt,
    };
    this.addPropLight = (pr) => {
      const l = pr.def.light;
      if (!l) return;
      const k = l.always ? 0.3 + 0.7 * this.night : this.night;
      if (k < 0.05) return;
      const o = l.forward ?? 0;
      this.pushLight(
        pr.x - Math.sin(pr.rot) * o,
        pr.y + l.y * pr.scale,
        pr.z + Math.cos(pr.rot) * o,
        l.radius,
        k * (l.always ? 0.55 : 1),
      );
    };
    this.frame = {
      camera: this.camera,
      env: this.env,
      focus: this.camera.target,
      time: 0,
      timeTwos: 0,
      timeHero: 0,
      far: 600,
      dpr: 1,
      look: this.look,
      casters: new Float32Array(RENDER.MAX_CASTERS * 4),
      casterCount: 0,
      lightPos: new Float32Array(RENDER.MAX_LIGHTS * 4),
      lightCol: new Float32Array(RENDER.MAX_LIGHTS * 3),
      lightCount: 0,
      batches: this.batches,
      gear: this.gear,
      sprites: this.sprites,
      meshFigures: null as MeshFigureSet | null,
      fx: this.fx,
      reveal: [0, 0, 0, 0],
    };
    loadPropFile(opts.props, this.renderer.props).then(
      () => (this.propsLoaded = true),
      (e: unknown) => this.fail('files', e),
    );
    this.figs = opts.meshFigures
      ? new MeshFigureSwitch(this.renderer, this.frame, this.sprites, this.gear, opts.meshFigures)
      : null;
    const figs = this.figs;
    if (figs) {
      this.renderer.drawnAsMeshes = (id: string) => figs.drawn(id);
      this.renderer.replacedByMeshes = (id: string) => figs.replaces(id);
    }
  }

  /** Where the figures as meshes are, by archetype (mesh-figures.ts); null without `PencilViewOptions.meshFigures`. */
  get meshFiguresInfo(): MeshFiguresInfo | null {
    return this.figs?.info() ?? null;
  }

  /**
   * How the players' figures are drawn: the modelled hero (hero/pass.ts), where the figures are drawn as meshes, or the
   * humanoid. Townsfolk are always the humanoid. The modelled one's file is fetched when first wanted; until it is there,
   * or for good when it fails, a hero is the humanoid. The strokes are `PencilViewOptions.classicStrokes`.
   */
  setHeroStyle(modelled: boolean): void {
    const on = modelled && this.figs?.all === true;
    if (on === this.newHeroes) return;
    this.newHeroes = on;
    this.sprites.dropArchetype('humanoid');
    if (on) this.figs?.want([HERO]);
  }

  /** Whether the heroes are (to be) drawn in the new style. */
  get heroStyleNew(): boolean {
    return this.newHeroes;
  }

  /**
   * The archetypes a zone shows load their meshes first (with the switch on). Ids without a baked model are skipped.
   */
  wantMeshFigures(ids: Iterable<string> | null): void {
    if (ids) this.figs?.want(ids);
  }

  /**
   * At a zone's loading screen: the figure meshes that are ready draw their programs once, off screen, and are drawn from
   * the next frame, in view or not (each first draw may hold the page for seconds on D3D11). False when none was.
   */
  warmMeshFigures(): boolean {
    return this.figs?.warmLate() ?? false;
  }

  /** True when no figure mesh a zone asked for is still loading or linking (a loading screen may wait for it). */
  meshFiguresSettled(): boolean {
    return this.figs?.settled() ?? true;
  }

  /** What of the props the last frame drew. */
  get propStats(): MeshPropStats {
    return this.renderer.props.stats;
  }

  /** The ground's patches of the last frame and the sun's shadow map's builds so far (the debug kit). */
  get groundStats(): { patches: number; shadowBuilds: number } {
    const t = this.renderer.terrain;
    return { patches: t.patches, shadowBuilds: t.shadows.builds };
  }

  private fail(why: ViewFailure, e: unknown): void {
    if (this.failure) return;
    const error = e instanceof Error ? e : new Error(String(e));
    console.error(`The game cannot be drawn (${why}):`, error);
    this.failure = { why, error };
    this.failed?.(why, error);
  }

  /** Called once when nothing can be drawn on this page any more, or never could. Without it `ready()` throws the error. */
  onFailed(fn: (why: ViewFailure, error: Error) => void): void {
    this.failed = fn;
    if (this.failure) fn(this.failure.why, this.failure.error);
  }

  /**
   * Called once when the game goes on at Graphics Low, whatever the setting says, for the rest of the visit: a program or
   * a target of the other settings failed (renderer.js dropToLow).
   */
  onDroppedToLow(fn: () => void): void {
    this.renderer.onDrop = fn;
    if (this.renderer.onlyLow) fn();
  }

  /** `world.surface` as a bound function, built once for the guide's per-frame dashes. */
  private readonly surfaceOf = (x: number, z: number): number => this.world.surface(x, z) as number;

  /** The ground (or water) height at a point, for something placed once. May build a chunk: not per frame. */
  surfaceAt(x: number, z: number): number {
    return this.world.surface(x, z) as number;
  }

  /**
   * The ground of the zone (once per zone, from its welcome): `gen` a dungeon's generator (`dungeonGen`) for `kind`
   * (`1 + theme`) and `seed` (nothing changes without it), null for the overworld. The world textures rebuild
   * around the camera.
   */
  setGround(kind: number, seed: number, gen: (() => DungeonGen) | null): void {
    if (kind === this.groundKind && (kind === 0 || seed === this.groundSeed)) return;
    if (kind !== 0 && !gen) return;
    this.groundKind = kind;
    this.groundSeed = seed;
    let world = this.overworld;
    if (kind !== 0 && gen) {
      const g = gen();
      world = new World(seed, g);
      g.height = (x, z) => world.height(x, z) as number;
    }
    this.world = world;
    this.renderer.setWorld(world);
    // What a cast of the old ground left waiting is not drawn on the new one.
    this.fx.casts.clear();
    this.siteCount = 0;
    this.sitesAt[0] = Infinity;
    this.sitesAt[1] = Infinity;
  }

  /** Builds the world textures around a point at once (a load screen, not a frame). */
  fill(x: number, z: number): void {
    while (this.renderer.worldTex.update(x, z, 16) > 0) {
      /* keep building */
    }
  }

  /** Puts the camera on its goal and its target without the glide. */
  snap(x: number, y: number, z: number): void {
    const c = this.camera;
    c.target[0] = x;
    c.target[1] = y + 1;
    c.target[2] = z;
    c.yaw = c.goal.yaw;
    c.pitch = c.goal.pitch;
    c.distance = c.goal.distance;
  }

  resize(cssW: number, cssH: number, dpr: number): void {
    this.renderer.resize(Math.max(1, Math.round(cssW)), Math.max(1, Math.round(cssH)), Math.min(dpr || 1, 2));
  }

  /** Applies the Graphics setting now (resolution, shadow map, fx density); nothing after `onDroppedToLow`. */
  setGraphics(mode: PencilGraphics): void {
    if (!this.renderer.onlyLow && mode !== this.renderer.graphics) this.renderer.setGraphics(mode);
  }

  /**
   * The most night drawn (0 to 1; 1: the full night of the hour). Outdoors with Dark nights off it is
   * `READABLE_NIGHT`; only the look changes, the hour and its rules do not.
   */
  setNightCap(cap: number): void {
    this.nightCap = Math.min(1, Math.max(0, cap));
  }

  /**
   * A settle point for Graphics 'auto' (renderer.js settle, issue 170): `zone` when a zone loads (the scale may move for
   * a few seconds), otherwise a menu, the map or the window put aside (only the change play asked for is made). In
   * play 'auto' holds its scale; the canvas' pixel ratio changes only here. Nothing in the other settings.
   */
  settle(zone: boolean): void {
    this.renderer.settle(zone);
  }

  /** The frame-rate cap the page draws at (0: none), for 'auto' (renderer.js setFrameCap). */
  setFrameCap(fps: number): void {
    this.renderer.setFrameCap(fps);
  }

  /** The Graphics setting in use. */
  get graphics(): PencilGraphics {
    return this.renderer.graphics as PencilGraphics;
  }

  /** Where the minimap is drawn, in CSS pixels from the canvas' top left; radius 0 hides it. */
  setMapRect(cx: number, cy: number, radius: number, width: number): void {
    const r = this.renderer.minimap.rect;
    r[0] = cx;
    r[1] = cy;
    r[2] = radius;
    r[3] = 0.62 * Math.max(1, 150 / Math.max(width, 1));
  }

  /** The minimap keeps north up, as the zone map, instead of turning with the camera. */
  setMapNorthUp(on: boolean): void {
    this.renderer.minimap.north = on ? 1 : 0;
  }

  biomeAt(x: number, z: number): Biome {
    return this.world.biome(x, z) as Biome;
  }

  /** The site (town, camp, shrine, ...) whose ground the point is on, or null. */
  siteAt(x: number, z: number): Site | null {
    const s = this.world.sites.near(x, z) as Site | null;
    if (!s) return null;
    const reach = s.clear ?? 12;
    return (s.x - x) ** 2 + (s.z - z) ** 2 < reach * reach ? s : null;
  }

  nearestSite(x: number, z: number): Site | null {
    return this.world.sites.near(x, z) as Site | null;
  }

  /**
   * True once the props are here, every program is linked and frames draw (a first visit on Windows compiles for a few
   * seconds: the loading screen shows meanwhile). Never waits where the browser has KHR_parallel_shader_compile. False
   * on a lost context, and after a failure (`onFailed`).
   */
  ready(): boolean {
    if (this.failure) {
      if (!this.failed) throw this.failure.error;
      return false;
    }
    if (this.renderer.lost) return false;
    try {
      // Both, so that the one's programs link beside the other's.
      const world = this.renderer.worldReady() as boolean,
        rest = this.renderer.ready() as boolean;
      return world && rest && this.propsLoaded;
    } catch (e) {
      this.fail('draw', e);
      return false;
    }
  }

  /**
   * Builds one more program for its first draw ahead of time (renderer.js warmNext: every figure, then the gear and the
   * sprite composite); false when none was ready (none left, one still linking, or no frame drawn yet). Each holds the
   * GPU for up to about 2 s on Windows: for a screen where that does not show (the loading screen, a zone's entry).
   */
  warmNext(): boolean {
    return this.renderer.warmNext();
  }

  /**
   * From now on only these figure archetypes (and those asked for later) compile after the first frame, and
   * `warmNext()` warms them in this order (renderer.js want, issue 168). Without a call every figure does; null adds
   * every figure to the list. On a phone (`sparing`) they compile one at a time, without a call or with null none does
   * until it is seen, and none whose meshes are drawn.
   */
  wantFigures(ids: Iterable<string> | null): void {
    this.renderer.want(ids);
  }

  /**
   * Debug only (issue 338): from now on the figures `pass` covers are drawn by it, as baked part meshes, instead of
   * raymarched; null goes back to raymarching every figure. Its program joins the warm-up list.
   */
  useMeshFigures(pass: MeshFigureSet | null): void {
    this.frame.meshFigures = pass;
    if (this.figs) this.figs.override(pass !== null);
    if (!pass) return;
    // One program, or a set's (baked/figure-set.ts).
    for (const w of [pass.warm()].flat()) if (!this.renderer.warmExtra.includes(w)) this.renderer.warmExtra.push(w);
  }

  /** The share of `warmNext()`'s programs drawn at least once (0 to 1); 0 before the first frame. */
  warmProgress(): number {
    return this.renderer.warmProgress();
  }

  /**
   * Starts a figure's compile in the background ahead of the zone that shows it, without drawing it or adding it to the
   * warm-up list (renderer.js preload). True once it is linked or there is nothing to wait for.
   */
  preloadFigure(id: string): boolean {
    // Where meshes replace a figure's program (D3D11, issue 429), it is its meshes that come ahead of time.
    if (this.renderer.meshFirst) this.figs?.want([id]);
    return this.renderer.preload(id);
  }

  /** The first loading screen is gone: figures waited for in view get their meshes' first draws as they come. */
  loadingScreenGone(): void {
    if (this.figs) this.figs.live = true;
  }

  /** True once this figure's program was made (by a frame, the warm-up list or `preloadFigure`). */
  figureCompiled(id: string): boolean {
    return this.renderer.compiled(id);
  }

  /**
   * A fence behind everything sent to the GPU so far: the returned test is true once the GPU got there (or the context
   * is lost), so a loading screen knows a warm-up's draws are done and no longer hold the page. Test it once a frame at
   * most (a fence's state only moves between tasks), and not again after it said true.
   */
  gpuFence(): () => boolean {
    const gl = this.renderer.gl as WebGL2RenderingContext;
    const sync = this.renderer.lost ? null : gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    return () => {
      if (!sync || this.renderer.lost || gl.isContextLost()) return true;
      if (gl.getSyncParameter(sync, gl.SYNC_STATUS) !== gl.SIGNALED) return false;
      gl.deleteSync(sync);
      return true;
    };
  }

  /**
   * The debug kit's hitch log (issue 168): `firstDraw` gets each program's name at its first draw (a warm-up's too),
   * `note` what Auto changed (`auto scale 0.71`, `auto world quality low`) and what a resize made again (the canvas, the
   * world or the figure targets, with their size). Null removes them.
   */
  watchHitches(firstDraw: ((name: string) => void) | null, note: ((what: string) => void) | null): void {
    const gl = this.renderer.gl as WebGL2RenderingContext & {
      onFirstDraw?: ((name: string) => void) | null;
      onNote?: ((what: string) => void) | null;
    };
    gl.onFirstDraw = firstDraw;
    gl.onNote = note;
  }

  /** True on a phone or tablet (`PencilViewOptions.sparing`): only the figures asked for or seen are made. */
  get sparing(): boolean {
    return this.renderer.sparing === true;
  }

  /**
   * True where a program's first draw (the first frame, `warmNext()`) holds the GPU process, and with it the painting of
   * the whole page, for 0.5–3 s: ANGLE D3D11 (Chrome and Edge on Windows). The loading screen then stays until every
   * program is warmed (mmo-boot.tsx, issue 168).
   */
  get heavyFirstDraws(): boolean {
    return this.renderer.heavyFirstDraws === true;
  }

  /** Ground chunks put on the GPU and programs drawn for the first time since the view began (hitch-causes.ts). */
  get groundDrawn(): number {
    return this.renderer.worldTex.gen;
  }
  get firstDraws(): number {
    return (this.renderer.gl as WebGL2RenderingContext & { firstDraws?: number }).firstDraws ?? 0;
  }

  /** The internal scale of the world pass: what Auto graphics reached, or the preset's (the performance report). */
  get renderScale(): number {
    return Number(this.renderer.scale) || 0;
  }

  /** The WebGL renderer string, unmasked where the browser allows (`WEBGL_debug_renderer_info`), else the masked one. */
  gpuName(): string {
    const gl = this.renderer.gl as WebGL2RenderingContext;
    const info = gl.getExtension('WEBGL_debug_renderer_info');
    const name: unknown = gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER);
    return typeof name === 'string' ? name : '';
  }

  /** The share of the programs linked (0 to 1). */
  compileProgress(): number {
    return this.renderer.progress();
  }

  /** True once the WebGL context was lost (the GPU process restarted or the driver reset): nothing is drawn then. */
  get contextLost(): boolean {
    return this.renderer.lost;
  }

  /** Called once when the WebGL context is lost. */
  onContextLost(fn: () => void): void {
    this.renderer.onLost = fn;
    if (this.renderer.lost) fn();
  }

  /**
   * A hit pause (docs/content/skill-effects.md §4.3), a picture-only stop of up to 120 ms: effects, figure poses and
   * floaters hold, while the camera and the world clock run on. Refused (false) with `impactMotion` off, for a still
   * camera and within 400 ms of the last one. The caller does not ask for one while its own hero dashes or leaps.
   */
  pause(ms: number): boolean {
    if (!this.impactMotion || this.camera.still || this.pauseGap > 0 || !(ms > 0)) return false;
    this.pauseLeft = Math.min(ms, PAUSE_MAX_MS) / 1000;
    this.pauseGap = this.pauseLeft + PAUSE_APART_S;
    return true;
  }

  /** Shakes the camera by `amount` (§4.3): a stronger shake takes over, none adds up. */
  shake(amount: number): void {
    if (this.impactMotion) this.camera.shake = Math.max(this.camera.shake, Math.min(amount, SHAKE_MAX));
  }

  /** A hit pause is running: what moves over the picture (the floating numbers) holds too. */
  get hitPaused(): boolean {
    return this.pauseLeft > 0;
  }

  /** Draws one frame (nothing until `ready()`). `real` is the wall-clock step in seconds. */
  render(scene: PencilScene, real: number): void {
    if (!this.ready()) return;
    const t0 = this.profiling ? performance.now() : 0;
    const p = scene.player;
    const r = this.renderer;
    const biome = this.biomeAt(p.x, p.z);
    updateEnv(this.env, scene.hour, biome.rock, this.nightCap);
    this.env.cloud = 0.36 + 0.24 * Math.sin(scene.time / 83 + p.x * 0.002) * Math.cos(scene.time / 131 + p.z * 0.0017);
    this.look.hurt = scene.hurt;
    this.look.fade = scene.fade;

    const a = this.ambient;
    a.x = p.x;
    a.z = p.z;
    a.night = this.env.hourNight;
    a.particles = biome.particles;
    const stopped = Math.min(this.pauseLeft, real);
    this.pauseLeft -= stopped;
    this.pauseGap = Math.max(0, this.pauseGap - real);
    this.held = stopped > 0;
    this.fx.low = r.quality === 'low';
    this.fx.update(real - stopped, a);
    if (this.fx.shakeAsked > 0) {
      this.shake(this.fx.shakeAsked);
      this.fx.shakeAsked = 0;
    }

    this.groundPending = r.worldTex.update(p.x, p.z, this.groundBudget);
    const focus = scene.focus;
    this.camTarget[0] = focus ? focus.x : p.x;
    this.camTarget[1] = (focus ? this.groundAt(focus.x, focus.z) : p.y) + 1;
    this.camTarget[2] = focus ? focus.z : p.z;
    this.camera.update(real, this.camTarget, r.size.cssW / r.size.cssH, this.groundAt);
    r.adapt(real * 1000);
    r.render(this.build(scene));
    this.framesDrawn++;
    if (this.profiling) {
      const k = this.profN++ % PROFILE_FRAMES;
      this.profCpu[k] = performance.now() - t0;
      this.profDt[k] = real * 1000;
      this.profFigures += this.figuresDrawn;
      this.profParticles += this.fx.count;
    }
  }

  /**
   * Draws `fig` alone, in a midday light, from a little to its right at the height of a standing person, and copies the
   * picture into `out` (a 2D canvas; the bag's paper doll). It renders a whole frame into the view's own canvas, so call
   * it in the same task just before `render()`, which draws over it before the page shows it. `scene` gives the place
   * (its player) and the time; nothing in it is changed. No canvas or WebGL context of its own; it allocates nothing
   * but `out`'s 2D context, once. `turn` (rad) turns the figure from the three-quarter view, the face going to the
   * viewer's right as it grows. `bare` (rgb 0..1): the figure alone on that flat colour, without the ground, the
   * props or the sky (the panel's paper, so that only the hero shows). Returns false when nothing could be drawn.
   */
  portrait(
    scene: PencilScene,
    fig: PencilEntity,
    out: HTMLCanvasElement,
    turn = 0,
    bare: readonly [number, number, number] | null = null,
  ): boolean {
    // After the play's first frame: the portrait takes its shadow map.
    if (!this.ready() || this.framesDrawn === 0 || out.width < 1 || out.height < 1) return false;
    if (this.contextLost) return false;
    const r = this.renderer;
    const W = r.canvas.width;
    const H = r.canvas.height;
    const ctx = out.getContext('2d');
    if (!ctx || W < 1 || H < 1) return false;
    const c = this.camera;
    const s = this.portraitState;
    s.yaw = c.yaw;
    s.pitch = c.pitch;
    s.distance = c.distance;
    s.portrait = c.portrait;
    s.shift = c.shift;
    s.lift = c.lift;
    s.shake = c.shake;
    for (let i = 0; i < 3; i++) {
      s.target[i] = c.target[i]!;
      s.was[i] = c.was[i]!;
    }
    const map = r.minimap.rect;
    const mapRadius = map[2] ?? 0;

    // The middle of the frame, in `out`'s shape, holds the figure with its hat.
    const aspect = out.width / out.height;
    const ch = Math.min(0.9 * H, (0.9 * W) / aspect);
    const cw = ch * aspect;
    const tan = Math.tan(c.fov / 2);
    const ground = this.groundAt(fig.x, fig.z);
    c.portrait = true;
    c.shift = 0;
    c.lift = PORTRAIT_AIM - PORTRAIT_MID;
    c.shake = 0;
    c.yaw = fig.yaw + PORTRAIT_TURN - turn;
    c.pitch = PORTRAIT_PITCH;
    c.distance = Math.min(18, Math.max(2.5, PORTRAIT_H / (0.92 * (ch / H) * 2 * tan)));
    const t = this.camTarget;
    t[0] = fig.x;
    t[1] = ground + 1;
    t[2] = fig.z;
    for (let i = 0; i < 3; i++) c.target[i] = c.was[i] = t[i]!;
    c.update(0, t, r.size.cssW / r.size.cssH, this.groundAt);

    const ps = this.portraitScene;
    this.portraitList[0] = fig;
    ps.player = scene.player;
    ps.time = scene.time;
    updateEnv(this.env, 12, this.biomeAt(fig.x, fig.z).rock, this.nightCap);
    this.look.hurt = 0;
    this.look.fade = 1;
    map[2] = 0;
    // The portrait's drawing does not count as the play's: the figures in the world keep their twos.
    const tick = this.tick;
    const heroTick = this.heroTick;
    this.portraitOn = true;
    const b = r.bare as Float32Array;
    if (bare) {
      b[0] = bare[0];
      b[1] = bare[1];
      b[2] = bare[2];
      b[3] = 1;
    }
    try {
      r.renderAside(this.build(ps));
      ctx.clearRect(0, 0, out.width, out.height);
      ctx.drawImage(r.canvas, (W - cw) / 2, (H - ch) / 2, cw, ch, 0, 0, out.width, out.height);
    } finally {
      b[3] = 0;
      this.portraitOn = false;
      this.tick = tick;
      this.heroTick = heroTick;
      this.portraitList[0] = scene.player;
      map[2] = mapRadius;
      c.yaw = s.yaw;
      c.pitch = s.pitch;
      c.distance = s.distance;
      c.portrait = s.portrait;
      c.shift = s.shift;
      c.lift = s.lift;
      for (let i = 0; i < 3; i++) {
        c.target[i] = s.target[i]!;
        c.was[i] = s.was[i]!;
      }
      c.update(0, c.was[0] === c.was[0] ? c.was : c.target, r.size.cssW / r.size.cssH, this.groundAt);
      c.shake = s.shake;
    }
    return true;
  }

  /**
   * Starts (or stops) measuring the CPU time of `render()` and, unless `mode` is 'cpu', the GPU time per pass
   * (`pass-timer.js`: 'fence' is right everywhere but stalls the GPU; 'query' is wrong on ANGLE Metal). A debug and
   * test tool.
   */
  profile(on: boolean, mode: 'query' | 'fence' | 'cpu' = 'fence'): boolean {
    this.profiling = on;
    this.profN = 0;
    this.profFigures = 0;
    this.profParticles = 0;
    this.sprites.resetStats();
    this.renderer.passTimer.enable(on && mode !== 'cpu', mode);
    this.renderer.held.read();
    return on;
  }

  /** What was measured since `profile(true)`. Allocates (call it once at the end, not per frame). */
  readProfile(): RenderProfile {
    const n = Math.min(this.profN, PROFILE_FRAMES);
    const stats = (a: Float32Array) => {
      const v = Array.from(a.subarray(0, n)).sort((x, y) => x - y);
      const q = (f: number) => v[Math.min(v.length - 1, Math.floor(f * v.length))] ?? 0;
      return { mean: v.reduce((x, y) => x + y, 0) / Math.max(1, v.length), p50: q(0.5), p95: q(0.95) };
    };
    const r = this.renderer;
    const t = r.targets;
    return {
      frames: this.profN,
      gpu: r.passTimer.read(),
      cpuMs: stats(this.profCpu),
      frameMs: stats(this.profDt),
      scale: r.scale,
      quality: r.quality,
      graphics: r.graphics,
      dpr: r.size.dpr,
      fxDensity: r.fxDensity,
      size: {
        inner: [t.scene.width, t.scene.height],
        ent: [t.ent.width, t.ent.height],
        canvas: [r.size.width, r.size.height],
      },
      figures: this.profFigures / Math.max(1, this.profN),
      particles: this.profParticles / Math.max(1, this.profN),
      sprites: this.sprites.readStats(t.ent.width * t.ent.height),
      gpuTimer: r.passTimer.available,
      adaptGpu: r.perf.gpu,
      auto: {
        settleMs: r.perf.settle,
        want: r.perf.want,
        budgetMs: r.budget,
        max: r.autoMax,
        integrated: r.integrated,
        battery: r.onBattery,
      },
      timerMode: r.passTimer.on ? r.passTimer.mode : 'cpu',
      held: (() => {
        const h = r.held.read();
        return { on: r.held.on, share: h.frames ? h.held / h.frames : 0, tileShare: h.tileShare };
      })(),
    };
  }

  /** Projects a world point; false when it is behind the camera. Allocates nothing. */
  project(x: number, y: number, z: number, out: ScreenPoint): boolean {
    const m = this.camera.viewProj as unknown as M4;
    const w = m[3] * x + m[7] * y + m[11] * z + m[15];
    if (w <= 0.05) return false;
    out.x = ((m[0] * x + m[4] * y + m[8] * z + m[12]) / w) * 0.5 + 0.5;
    out.y = 0.5 - ((m[1] * x + m[5] * y + m[9] * z + m[13]) / w) * 0.5;
    out.w = w;
    return true;
  }

  /** The ground under a screen point (0..1 from the top left), or null. Input-rate, may allocate. */
  pickGround(sx: number, sy: number): { x: number; y: number; z: number } | null {
    const ray = this.camera.ray(sx * 2 - 1, 1 - sy * 2);
    return this.world.raycast(ray.origin, ray.dir);
  }

  /** The nearest live figure under a screen point, or null. Input-rate. */
  pickEntity(sx: number, sy: number, list: readonly PencilEntity[], skip: PencilEntity | null): PencilEntity | null {
    const ray = this.camera.ray(sx * 2 - 1, 1 - sy * 2);
    const o = ray.origin as V3;
    const d = ray.dir as V3;
    let best: PencilEntity | null = null;
    let bestT = Infinity;
    for (const e of list) {
      if (e === skip || e.dead || e.grow < 0.5 || e.kind === 'missile') continue;
      if (e.kind === 'monster' && (e.extra & DISGUISED) !== 0) continue;
      const s = e.scale * e.grow;
      const cy = e.y + e.lift + e.height * s * 0.5;
      const ox = e.x - o[0];
      const oy = cy - o[1];
      const oz = e.z - o[2];
      const t = ox * d[0] + oy * d[1] + oz * d[2];
      if (t < 0) continue;
      const qx = o[0] + d[0] * t - e.x;
      const qy = o[1] + d[1] * t - cy;
      const qz = o[2] + d[2] * t - e.z;
      const rr = Math.max(e.radius * s + 0.35, e.height * s * 0.5);
      if (qx * qx + qy * qy * 0.6 + qz * qz < rr * rr && t < bestT) {
        bestT = t;
        best = e;
      }
    }
    return best;
  }

  /** The landmark of the site around the player under a screen point, or null. Input-rate. */
  pickLandmark(sx: number, sy: number, px: number, pz: number): Landmark | null {
    const site = this.world.sites.near(px, pz) as { structures?: { id: string; x: number; z: number }[] } | null;
    if (!site?.structures) return null;
    const ray = this.camera.ray(sx * 2 - 1, 1 - sy * 2);
    const o = ray.origin as V3;
    const d = ray.dir as V3;
    for (const s of site.structures) {
      if (s.id !== 'tier_statue' && s.id !== 'rift_obelisk') continue;
      const base = this.world.surface(s.x, s.z) as number;
      for (let lift = 0.7; lift < 3.5; lift += 0.9) {
        const ox = s.x - o[0];
        const oy = base + lift - o[1];
        const oz = s.z - o[2];
        const t = ox * d[0] + oy * d[1] + oz * d[2];
        if (t < 0) continue;
        if (Math.hypot(d[0] * t - ox, d[1] * t - oy, d[2] * t - oz) < 0.8) return s.id;
      }
    }
    return null;
  }

  /** The archetype's live batch, with room for one more figure. */
  private liveSlot(id: string): Batch {
    let b = this.batches.get(id);
    if (!b) this.batches.set(id, (b = { data: new Float32Array(INSTANCE_FLOATS * 16), count: 0 }));
    if ((b.count + 1) * INSTANCE_FLOATS > b.data.length) {
      const bigger = new Float32Array(b.data.length * 2);
      bigger.set(b.data);
      b.data = bigger;
    }
    return b;
  }

  private build(scene: PencilScene) {
    const p = scene.player;
    const f = this.frame;
    const cam = this.camera;
    const world = this.world;
    this.batches.forEach(resetBatch);
    this.gear.begin();
    this.gear.still = this.renderer.quality === 'low';
    const figs = this.figs;
    figs?.tick();
    const meshes = f.meshFigures;
    meshes?.begin();
    const sprites = this.sprites;
    const ent = this.renderer.targets.ent;
    sprites.begin(cam, ent.width, ent.height, scene.time, p, scene.target);
    let alone = 0;
    let overflow = 0;
    let meshOverflow = 0;
    const ents = scene.entities;
    const time = scene.time;
    const tick = Math.floor(time * 12);
    const newDrawing = !this.held && tick !== this.tick;
    if (!this.held) this.tick = tick;
    f.timeTwos = tick / 12;
    // The modelled heroes have a new drawing 24 times a second, for smooth motion.
    const newHeroes = this.newHeroes;
    const heroTick = Math.floor(time * 24);
    const newHero = !this.held && heroTick !== this.heroTick;
    if (!this.held) this.heroTick = heroTick;
    f.timeHero = heroTick / 24;
    let casters = 0;
    const N = WORLD.CHUNK;
    const props = scene.props;
    const total = ents.length + (props?.length ?? 0);
    for (let i = 0; i < total; i++) {
      const prop = i >= ents.length;
      const e = (prop ? (props as readonly PencilEntity[])[i - ents.length] : ents[i]) as PencilEntity;
      const ex = e.x - p.x;
      const ez = e.z - p.z;
      const dist = Math.sqrt(ex * ex + ez * ez);
      if (dist > DRAW_RANGE || e.grow <= 0.01) continue;
      const occ = world.chunk(Math.floor(e.x / N), Math.floor(e.z / N)).height[
        ((Math.floor(e.z) & (N - 1)) * N + (Math.floor(e.x) & (N - 1))) * 4 + 1
      ] as number;
      e.shade += (1 - occ * 0.75 - e.shade) * 0.12;
      const pose = e.pose;
      // A rolling ball turns too far between held drawings to read as a turn.
      const hero = newHeroes && e.kind === 'player' && e.archetype === 'humanoid';
      if (newDrawing || (newHero && hero) || pose[3]! < 0 || e.action === POSE_ROLL) {
        pose[0] = e.yaw;
        pose[1] = e.walk;
        pose[2] = e.action;
        pose[3] = e.actionT;
        // The way it runs is held with its walk phase.
        pose[4] = e.archetype === 'humanoid' && e.move > 0.01 ? wayBits(e.way) : 0;
      }
      if (!prop && e.kind !== 'drop' && e.kind !== 'missile' && dist < CASTER_RANGE && casters < MAX_FIGURES) {
        // Insertion into the distance-sorted list.
        let j = casters++;
        while (j > 0 && (this.casterDist[j - 1] as number) > dist) {
          this.casterDist[j] = this.casterDist[j - 1] as number;
          this.casterIdx[j] = this.casterIdx[j - 1] as number;
          j--;
        }
        this.casterDist[j] = dist;
        this.casterIdx[j] = i;
      }
      // Off screen: no figure and no gear (it still casts its shadow above).
      if (!this.inView(e)) continue;

      // A dropped item is a mesh of the gear pass; everything else is a raymarched figure.
      const item = e.archetype === 'gear_item';
      // The humanoid's `eSpare` (humanoid.js): gear + 8 face + 64 geared + 128 helm + 16384 hair style +
      // 131072 cloak.
      const dressed = e.kind === 'player' || e.kind === 'npc';
      const worn = e.kind === 'player' ? this.gear.bodyBits(e.outfit) : 0;
      const spare = (dressed ? e.gear + worn + 16384 * e.hairStyle + 131072 * e.cloak : 0) + 8 * e.face + pose[4]!;
      const rank = e.kind === 'monster' ? e.rank : 0;
      // A figure the mesh passes cover (the switch's, mesh-figures.ts, or the debug kit's) is drawn by them
      // (baked/figure-set.ts), its worn gear by the gear pass as a live figure's. One drawn as meshes
      // (baked/direct.ts) goes to the sprite cache as a raymarched one does; the cache says below whether it is drawn
      // into its cell or live.
      let meshed = hero && meshes !== null && meshes.covers(HERO, e.extra, spare, rank);
      if (!meshed) {
        // A hero waits a moment for its new style rather than change in view.
        if (hero && figs?.heroWaits(this.oldHeroSeen, scene.paused === true)) continue;
        if (e.kind === 'player') this.oldHeroSeen = true;
        meshed = meshes !== null && !item && meshes.covers(e.archetype, e.extra, spare, rank);
      }
      // A figure whose program is still compiling (a creature's, in the first seconds of a first visit) is left out.
      if (!item && !meshed) {
        // On a phone it waits a moment for its meshes rather than have a raymarched program made that they replace.
        if (this.sparing && figs && !this.renderer.figureLinked(e.archetype) && figs.holds(e.archetype)) continue;
        // On D3D11 it waits for meshes that replace its program, as long as they take (issue 429).
        if (this.renderer.meshFirst && figs?.awaits(e.archetype)) continue;
        // Drawn raymarched (or its stand-in): the switch keeps it so while it is in view, and loads it if it takes it.
        figs?.seen(e.archetype);
        if (!this.renderer.entityPass.ready(e.archetype)) continue;
      }
      // A figure goes to the sprite cache, which decides below how it is drawn (live past its last slot). A flat mark
      // on the ground (story-props.js) is always marched: a moved picture's depth would sink it into the ground.
      const onGround = e.archetype === 'story_mark';
      let d: Float32Array = this.aloneData;
      let o = 0;
      let meshLive = false;
      if (meshed && meshes) {
        const pass = meshes.pass;
        o = this.portraitOn ? -1 : sprites.add(e);
        if (o >= 0) {
          d = sprites.stage;
          sprites.meshOf[o / INSTANCE_FLOATS] = pass + 1;
        } else {
          o = meshes.add(e);
          d = meshes.data;
          meshLive = true;
          meshOverflow++;
        }
      } else if (!item) {
        o = onGround || this.portraitOn ? -1 : sprites.add(e);
        if (o >= 0) d = sprites.stage;
        else {
          const b = this.liveSlot(e.archetype);
          d = b.data;
          o = b.count++ * INSTANCE_FLOATS;
          overflow++;
        }
      }
      const c = e.colors;
      d[o] = e.x;
      d[o + 1] = e.y + e.lift;
      d[o + 2] = e.z;
      d[o + 3] = e.scale * e.grow;
      d[o + 4] = pose[0]!;
      d[o + 5] = pose[1]!;
      d[o + 6] = pose[2]!;
      d[o + 7] = pose[3]!;
      d[o + 8] = e.seed;
      d[o + 9] = e.flash;
      d[o + 10] = e.shade;
      d[o + 11] = (e.ghost ? 1 : 0) + (e.hover || e === scene.target ? 2 : 0) + RANK_FLAG * rank;
      const t = e.tint;
      const k = t ? 0.45 : 0;
      d[o + 12] = c[0][0] + (t ? (t[0] - c[0][0]) * k : 0);
      d[o + 13] = c[0][1] + (t ? (t[1] - c[0][1]) * k : 0);
      d[o + 14] = c[0][2] + (t ? (t[2] - c[0][2]) * k : 0);
      d[o + 15] = e.kind === 'drop' ? 0 : e.move;
      d[o + 16] = c[1][0];
      d[o + 17] = c[1][1];
      d[o + 18] = c[1][2];
      d[o + 19] = e.extra;
      d[o + 20] = c[2][0];
      d[o + 21] = c[2][1];
      d[o + 22] = c[2][2];
      d[o + 23] = spare;
      if (meshLive) meshes!.liveLast();
      if (item) {
        this.gear.alone(e.extra, e.gear, d, o);
        alone++;
      } else if (d !== sprites.stage && e.kind === 'player' && e.outfit)
        this.gear.wear(e.outfit, d, o, meshed && meshes ? meshes.styleOf(meshes.pass) : 0);
    }

    // Live figures go to their archetype's batch; worn gear follows what is drawn (a cached figure's pose is the one
    // it was marched with).
    sprites.plan();
    const staged = sprites.n;
    for (let i = 0; i < staged; i++) {
      const e = sprites.figs[i] as PencilEntity;
      const o = i * INSTANCE_FLOATS;
      const mesh = sprites.meshOf[i] as number;
      if (mesh) {
        // A mesh figure: drawn live, or into its cell (one already in its cell is composited as it is).
        const mode = sprites.mode[i];
        if (mode === SPRITE_LIVE) meshes!.stage(mesh - 1, e, sprites.stage, o, null, i);
        else if (mode === SPRITE_MARCH) meshes!.stage(mesh - 1, e, sprites.stage, o, sprites, i);
      } else if (sprites.mode[i] === SPRITE_LIVE) {
        const b = this.liveSlot(e.archetype);
        copyFloats(b.data, b.count++ * INSTANCE_FLOATS, sprites.stage, o, INSTANCE_FLOATS);
      }
      if (e.kind === 'player' && e.outfit)
        this.gear.wear(e.outfit, sprites.drawn, o, mesh ? meshes!.styleOf(mesh - 1) : 0);
    }
    this.figuresDrawn = alone + overflow + staged + meshOverflow;

    f.casterCount = Math.min(casters, RENDER.MAX_CASTERS);
    for (let i = 0; i < f.casterCount; i++) {
      const e = ents[this.casterIdx[i] as number] as PencilEntity;
      const r = Math.max(e.radius, e.height * 0.33) * e.scale * e.grow;
      const o = i * 4;
      f.casters[o] = e.x;
      f.casters[o + 1] = e.y + r * 1.05 + e.lift + (FLYING_ARCHETYPES.has(e.archetype) ? 0.6 : 0);
      f.casters[o + 2] = e.z;
      f.casters[o + 3] = r;
    }

    this.collectLights(scene);
    // Nothing of the play's goes into a portrait: the target's ring stays on its target, no guide, beams or tethers.
    if (!this.portraitOn) this.markTarget(scene.target);

    const rv = f.reveal;
    const hs = this.scratch;
    if (!scene.paused && !p.dead && this.project(p.x, p.y + 0.8, p.z, hs)) {
      rv[0] = hs.x * 2 - 1;
      rv[1] = 1 - hs.y * 2;
      rv[2] = 0.3;
      const cp = cam.pos as V3;
      const rx = cp[0] - p.x;
      const ry = cp[1] - p.y - 0.8;
      const rz = cp[2] - p.z;
      rv[3] = Math.sqrt(rx * rx + ry * ry + rz * rz);
    } else rv[2] = 0;

    f.time = time;
    f.focus = cam.target;
    this.fx.write(this.renderer.fxDensity, cam);
    if (!this.portraitOn) this.drawMarks(scene, ents, time);
    this.minimap(scene);
    return f;
  }

  /** The play's own marks in the effect list, after `fx.write`: the guide, drop beams, rank rings and tethers. */
  private drawMarks(scene: PencilScene, ents: readonly PencilEntity[], time: number): void {
    const p = scene.player;
    const focus = this.camera.target as V3;
    this.guide.drawWorld(this.fx, this.surfaceOf, p.x, p.z, time);
    putDropBeams(this.fx, ents, focus[0], focus[2], this.renderer.quality === 'low');
    putRankRings(this.fx, ents, focus[0], focus[2]);
    this.tethers.draw(this.fx, this.surfaceOf, focus[0], focus[2], time, this.renderer.quality === 'low');
    this.heldMarks?.draw(this.fx, p, time);
  }

  private readonly scratch: ScreenPoint = { x: 0, y: 0, w: 0 };

  /**
   * Whether an entity's bounding sphere touches the view (the camera's frustum, without near and far planes). The
   * sphere is the one the entity shader marches (archetype boundY, boundR), widened by half for held gear and the
   * outline, so a figure at the screen's edge is never cut. Allocates nothing.
   */
  private inView(e: PencilEntity): boolean {
    const def = ARCHETYPES.get(e.archetype) as { boundY: number; boundR: number } | undefined;
    const s = e.scale * e.grow;
    const r = (def ? def.boundR * 1.65 : 1.5) * s + 0.5;
    const cam = this.camera;
    const pos = cam.pos as V3;
    const vx = e.x - pos[0];
    const vy = e.y + e.lift + (def ? def.boundY : 1) * s - pos[1];
    const vz = e.z - pos[2];
    const f = cam.fwd as V3;
    const z = vx * f[0] + vy * f[1] + vz * f[2];
    if (z < -r) return false;
    const R = cam.right as V3;
    const U = cam.up as V3;
    const tx = cam.tan[0] as number;
    const ty = cam.tan[1] as number;
    const x = Math.abs(vx * R[0] + vy * R[1] + vz * R[2]);
    const y = Math.abs(vx * U[0] + vy * U[1] + vz * U[2]);
    // Distance to a side plane through the eye: (|x| - z tan) / sqrt(1 + tan^2).
    return x - z * tx <= r * Math.sqrt(1 + tx * tx) && y - z * ty <= r * Math.sqrt(1 + ty * ty);
  }

  private pushLight(x: number, y: number, z: number, r: number, k: number): void {
    if (this.lightN >= MAX_LIGHT_SLOTS) return;
    const l = this.lights[this.lightN++] as LightSlot;
    l.x = x;
    l.y = y;
    l.z = z;
    l.r = r;
    l.k = k;
    const dx = x - this.px;
    const dz = z - this.pz;
    l.d = Math.sqrt(dx * dx + dz * dz);
  }

  private collectLights(scene: PencilScene): void {
    const p = scene.player;
    const f = this.frame;
    const night = this.env.night;
    this.night = night;
    this.px = p.x;
    this.pz = p.z;
    this.lightN = 0;
    this.world.forEachProp(p.x, p.z, LIGHT_RANGE, this.addPropLight);
    const ents = scene.entities;
    if (night > 0.05) {
      for (let i = 0; i < ents.length; i++) {
        const e = ents[i] as PencilEntity;
        if (e.glow && !e.dead) this.pushLight(e.x, e.y + 1, e.z, 4.5, night * 0.7);
      }
    }
    const fl = this.fx.lights;
    for (let i = 0; i < fl.length; i++) {
      const l = fl[i] as (typeof fl)[number];
      this.pushLight(l.x, l.y, l.z, l.r, (l.life / l.max) * (0.25 + 0.75 * night));
    }
    // Insertion sort by distance: a few dozen lights at most.
    const L = this.lights;
    for (let i = 1; i < this.lightN; i++) {
      const cur = L[i] as LightSlot;
      let j = i - 1;
      while (j >= 0 && (L[j] as LightSlot).d > cur.d) {
        L[j + 1] = L[j] as LightSlot;
        j--;
      }
      L[j + 1] = cur;
    }
    f.lightCount = Math.min(this.lightN, RENDER.MAX_LIGHTS);
    for (let i = 0; i < f.lightCount; i++) {
      const l = L[i] as LightSlot;
      f.lightPos[i * 4] = l.x;
      f.lightPos[i * 4 + 1] = l.y;
      f.lightPos[i * 4 + 2] = l.z;
      f.lightPos[i * 4 + 3] = l.r;
      f.lightCol[i * 3] = l.k;
      f.lightCol[i * 3 + 1] = 0;
      f.lightCol[i * 3 + 2] = 0;
    }
  }

  private markTarget(t: PencilEntity | null): void {
    if (this.mark && (!t || this.markFollow !== t || t.dead)) {
      this.fx.release(this.mark);
      this.mark = null;
      this.markFollow = null;
    }
    if (t && !t.dead && !this.mark && t.kind !== 'drop') {
      this.mark = this.fx.spawn(
        'mark',
        t.x,
        t.y,
        t.z,
        {
          size: t.radius * 2.1 + 0.25,
          color: t.kind === 'monster' ? MARK_FOE : MARK_FRIEND,
          ground: true,
          hold: true,
          follow: t,
          dy: 0.1,
          alpha: 1.2,
        },
        FX_RESERVED,
      );
      this.markFollow = t;
    }
  }

  private minimap(scene: PencilScene): void {
    const p = scene.player;
    const mm = this.renderer.minimap;
    mm.clear();
    const pl = mm.player;
    pl[0] = p.x;
    pl[1] = p.z;
    pl[2] = p.yaw;
    const marks = scene.marks;
    // A quest's area first (kind 6, its radius in metres: minimap.js), so the blips draw over it. There are a few.
    for (let i = 0; marks && i < marks.length; i++) {
      const m = marks[i] as { x: number; z: number; r?: number };
      if ((m.r ?? 0) > 0) mm.add(m, 6, m.r);
    }
    // Then the way out and the guide: the minimap holds 32 blips, and these matter more than a far camp or a crowd.
    if (scene.exit) mm.add(scene.exit, 2, 4.5);
    const chests = scene.inkChests;
    if (chests) {
      for (let i = 0; i < chests.length; i++) mm.add(chests[i] as { x: number; z: number }, 10, 4.2);
    }
    const rect = mm.rect;
    this.guide.drawMap(mm, p.x, p.z, (rect[2] as number) * (rect[3] as number));
    const sx = p.x - this.sitesAt[0];
    const sz = p.z - this.sitesAt[1];
    // Index loops and no Math.hypot (V8's builtin allocates its argument list): this runs every frame.
    if (sx * sx + sz * sz > SITE_REFRESH * SITE_REFRESH) {
      this.sitesAt[0] = p.x;
      this.sitesAt[1] = p.z;
      this.siteCount = this.world.sites.inRangeInto(p.x, p.z, 110, this.sites, MAX_SITES) as number;
    }
    for (let i = 0; i < this.siteCount; i++) {
      const s = this.sites[i] as Site;
      mm.add(s, s.kind === 'dungeon' ? 4 : 2, s.kind === 'town' || s.kind === 'dungeon' ? 4 : 3.2);
    }
    const ents = scene.entities;
    for (let i = 0; i < ents.length; i++) {
      const e = ents[i] as PencilEntity;
      if (e.kind === 'npc') mm.add(e, 1, 2.6);
      else if (e.kind === 'monster' && (e.extra & DISGUISED) !== 0) continue;
      else if (e.kind === 'monster' && !e.dead && e.nemesis) mm.add(e, 9, 3.4);
      else if (e.kind === 'monster' && !e.dead) mm.add(e, e.rank >= 2 ? 4 : 0, e.rank >= 2 ? 4 : e.rank === 1 ? 3 : 2);
      else if (e.kind === 'drop') {
        // A great drop is a larger blip in its rarity's pencil, ringed (minimap.js kinds 7 and 8).
        const great = dropBlip(e);
        mm.add(e, great < 0 ? 3 : great, great < 0 ? 1.4 : 2.4);
      }
    }
    if (marks) {
      for (let i = 0; i < marks.length; i++) {
        const m = marks[i] as { x: number; z: number };
        mm.add(m, 4, 4.5);
      }
    }
    const grounds = scene.grounds;
    if (grounds) {
      for (let i = 0; i < grounds.length; i++) mm.add(grounds[i] as { x: number; z: number }, 3, 4.2);
    }
  }
}

const resetBatch = (b: Batch): void => {
  b.count = 0;
};
const MARK_FOE: [number, number, number] = [0.84, 0.28, 0.2];
const MARK_FRIEND: [number, number, number] = [0.33, 0.42, 0.61];
