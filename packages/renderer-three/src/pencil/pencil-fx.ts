// Pencil particles: hits, slashes, dust, rings, motes. Port of procedural-rpg src/game/fx.ts (MIT,
// THIRD_PARTY_NOTICES.md) without the game bus: the scene calls the effect methods itself. Particles come from a
// pool, so after warm-up a frame allocates nothing.
import { FX_FLOATS, fxType } from './vendor/gfx/passes/fx.js';
import { BEAST_FX } from './beast-fx';
import { BRANCH_FX } from './branch-glyphs';
import { EMBER_FX } from './ember-glyphs';
import { GLOSS_FX } from './gloss-glyphs';
import { TAMER_FX } from './tamer-glyphs';
import { STRIDER_FX } from './strider-glyphs';
import { HORNED_WARDEN_FX } from './horned-warden-fx';
import { BEAM_FX } from './drop-beams';
import { TETHER_FX } from './tether-lines';
import { RANK_FX } from './rank-rings';
import { OPENING_FX } from './opening-marks';
import { GLYPH_FX } from './pencil-glyphs';
import { QUILL_FX, QuillBook } from './pencil-quills';
import { SkillSchedule } from './skill-schedule';
import { TelegraphBook } from './pencil-telegraphs';
import type { PencilEntity, Vec3 } from './pencil-types';

const MAX = 900;
const MAX_LIGHTS = 32;
/**
 * Spawn bands (docs/content/skill-effects.md §6.2): `spawn` hands out a particle while fewer than this many are live,
 * so a crowd's decoration can never block a mark the player has to read. Reserved: telegraphs, the own hero's held
 * marks, Words, the Barrier ring. Normal: area marks of a recipe, hit and kill bursts. Decor: every thin scatter and
 * other heroes' wind-ups.
 */
export const FX_RESERVED = MAX;
export const FX_NORMAL = 780;
export const FX_DECOR = 640;
const C = (r: number, g: number, b: number): Vec3 => [r / 255, g / 255, b / 255];

export const FX_COLORS = {
  GOLD: C(244, 190, 62),
  WHITE: C(232, 226, 212),
  DUST: C(226, 188, 130),
  SKY: C(136, 180, 216),
  LEAFY: C(116, 168, 90),
  RED: C(214, 70, 52),
  FLAME: C(240, 158, 74),
  MUSTARD: C(226, 176, 52),
  FROST: C(150, 196, 226),
  INK: C(74, 77, 94),
  VIOLET: C(150, 120, 190),
  POISON: C(132, 170, 80),
  CYAN: C(86, 200, 222),
  INDIGO: C(66, 72, 150),
  OCHRE: C(196, 142, 72),
  CHAR: C(64, 52, 46),
  ASH: C(150, 146, 140),
} as const;
const { GOLD, WHITE, DUST, SKY, LEAFY, FLAME } = FX_COLORS;

export type FxType =
  | 'mote'
  | 'leaf'
  | 'spark'
  | 'burst'
  | 'slash'
  | 'ring'
  | 'orb'
  | 'puff'
  | 'heal'
  | 'mark'
  | 'click'
  | 'beam'
  | 'zone'
  | 'lane'
  | 'cloud'
  | 'ripple'
  | 'streak'
  | 'arc'
  | 'sigil'
  | 'vortex'
  | 'hex'
  | 'bit'
  | 'shock'
  | 'laser'
  | (typeof GLYPH_FX)[number]
  | (typeof BEAM_FX)[number]
  | (typeof TETHER_FX)[number]
  | (typeof RANK_FX)[number]
  | (typeof OPENING_FX)[number]
  | (typeof QUILL_FX)[number]
  | (typeof HORNED_WARDEN_FX)[number]
  | (typeof BEAST_FX)[number]
  | (typeof BRANCH_FX)[number]
  | (typeof EMBER_FX)[number]
  | (typeof GLOSS_FX)[number]
  | (typeof STRIDER_FX)[number]
  | (typeof TAMER_FX)[number];

const FX_IDS: readonly FxType[] = [
  'mote',
  'leaf',
  'spark',
  'burst',
  'slash',
  'ring',
  'orb',
  'puff',
  'heal',
  'mark',
  'click',
  'beam',
  'zone',
  'lane',
  'cloud',
  'ripple',
  'streak',
  'arc',
  'sigil',
  'vortex',
  'hex',
  'bit',
  'shock',
  'laser',
  ...GLYPH_FX,
  ...BEAM_FX,
  ...TETHER_FX,
  ...RANK_FX,
  ...OPENING_FX,
  ...QUILL_FX,
  ...HORNED_WARDEN_FX,
  ...BEAST_FX,
  ...BRANCH_FX,
  ...EMBER_FX,
  ...GLOSS_FX,
  ...TAMER_FX,
  ...STRIDER_FX,
];

export interface FxOpts {
  size?: number;
  life?: number;
  color?: Vec3;
  alpha?: number;
  vx?: number;
  vy?: number;
  vz?: number;
  grow?: number;
  gravity?: number;
  drag?: number;
  rot?: number;
  spin?: number;
  ground?: boolean;
  aspect?: number;
  follow?: PencilEntity | null;
  dy?: number;
  hold?: boolean;
  sway?: number;
  /** Seconds this stays as a held mark (docs/content/skill-effects.md §3.2): drawn complete, then it fades. */
  held?: number;
  /** The avatar slot whose held mark it is, for `releaseHeld`. */
  owner?: number;
}

export interface Particle {
  type: number;
  x: number;
  y: number;
  z: number;
  vx: number;
  vy: number;
  vz: number;
  size: number;
  grow: number;
  life: number;
  max: number;
  color: Vec3;
  alpha: number;
  gravity: number;
  drag: number;
  rot: number;
  spin: number;
  ground: number;
  aspect: number;
  follow: PencilEntity | null;
  dy: number;
  hold: boolean;
  seed: number;
  sway: number;
  /** Seconds left of a timed hold, 0 for none. */
  left: number;
  owner: number;
}

export interface FxLight {
  x: number;
  y: number;
  z: number;
  r: number;
  life: number;
  max: number;
}

/** What the ambient motes need to know about the place. */
export interface AmbientContext {
  x: number;
  z: number;
  night: number;
  /** The biome's particle kind: pollen, petals, leaves, snow, ... */
  particles: string;
  wind: readonly [number, number];
  surface(x: number, z: number): number;
}

/** The elements of a Damage event, in order: physical, fire, frost, storm, poison, shadow. */
export const ELEMENT_FX: readonly Vec3[] = [
  FX_COLORS.WHITE,
  FX_COLORS.FLAME,
  FX_COLORS.FROST,
  FX_COLORS.SKY,
  FX_COLORS.POISON,
  FX_COLORS.VIOLET,
];

/** The forms of a hit (`PencilFx.hit`). */
export const HIT_CRIT = 1;
/** A tick of damage over time: loose strokes only, half as many. */
export const HIT_DOT = 2;
export const HIT_BLOCKED = 4;
/** An element crit that lights the ground: the own hero's, or one on its target. */
export const HIT_LIGHT = 8;
/** Hits a frame that draw their loose strokes; the rest draw their stamp alone (§6.3). */
const SPARK_HITS = 24;

/** The stamp and the loose strokes of a hit of one element (§4.1). */
interface HitLook {
  shape: FxType;
  size: number;
  life: number;
  bit: FxType;
  count: number;
  /** The strokes' own colour, in place of the hit's. */
  bitColor: Vec3 | null;
  /** How the strokes move: thrown like sparks, rising like ash, or dripping. */
  gravity: number;
  rise: number;
}

const look = (
  shape: FxType,
  size: number,
  life: number,
  bit: FxType,
  count: number,
  gravity = 9,
  rise = 1,
  bitColor: Vec3 | null = null,
): HitLook => ({ shape, size, life, bit, count, gravity, rise, bitColor });

// By element. A stamp other than the burst stands upright over the struck figure.
const HIT_LOOKS: readonly HitLook[] = [
  look('burst', 0.6, 0.2, 'spark', 4),
  look('flames', 0.5, 0.25, 'bit', 3, -3, 0.8, FX_COLORS.ASH),
  look('snowflake', 0.45, 0.3, 'bit', 3),
  look('asterisk', 0.45, 0.18, 'spark', 4),
  look('burst', 0.5, 0.2, 'mote', 4, 6, 0.4),
  look('inkblot', 0.4, 0.25, 'bit', 3),
];

const NO_OPTS: FxOpts = {};
/** The point of its life a timed hold is drawn at: every shape is complete there and none has begun to fade. */
const HELD_POSE = 0.5;
/** A held mark that ends plays its shape's own fade, from here, over this many seconds. */
const FADE_FROM = 0.76;
const FADE_S = 0.35;

function endHold(p: Particle): void {
  p.left = 0;
  p.owner = -1;
  p.hold = false;
  p.life = FADE_FROM;
  p.max = FADE_S / (1 - FADE_FROM);
}
/** An upright quad's axis pitch (fx.js FX_VS `iMore.w`). */
const UP = Math.PI / 2;

/**
 * The particle types the Graphics setting may thin out (fx density below 1): sparks, dust and motes. Areas, rings,
 * marks, beams and every telegraph are always drawn.
 */
const THIN: readonly FxType[] = ['mote', 'leaf', 'spark', 'puff', 'bit', 'streak', 'scrap'];
export function isThinFx(type: FxType): boolean {
  return THIN.includes(type);
}
/** Beyond this distance from the camera's focus (squared), thin particles are kept at half the density. */
const FAR2 = 30 * 30;
/**
 * The most THIN particles kept in a frame before the Graphics setting's density (issue 170): in a crowd's fight past
 * it, each is kept by its seed at THIN_MAX over their number, so the fx pass costs no more than this many sparks.
 */
const THIN_MAX = 240;

/** The camera, as `write()` reads it: position, axes and the tangents of the half field of view. */
export interface FxView {
  pos: readonly number[];
  fwd: readonly number[];
  right: readonly number[];
  up: readonly number[];
  tan: readonly number[];
  target: readonly number[];
}

export class PencilFx {
  readonly data = new Float32Array(MAX * FX_FLOATS);
  count = 0;
  private readonly pool: Particle[] = [];
  private readonly live: Particle[] = [];
  private readonly lightPool: FxLight[] = [];
  readonly lights: FxLight[] = [];
  private ambientTimer = 0;
  private readonly T = new Map<FxType, number>();
  /** Skill casts waiting on the effects' clock, and the on-hit windows (skill-vfx.ts). */
  readonly casts = new SkillSchedule();
  /** The countdowns on the ground (pencil-telegraphs.ts). */
  readonly warns = new TelegraphBook();
  /** Quills in the air and stuck in the ground (pencil-quills.ts). */
  readonly quills = new QuillBook();
  /** The camera shake asked for since the view last took it (`shake`). */
  shakeAsked = 0;
  /** Hits drawn since the last step, for SPARK_HITS. */
  private hits = 0;
  /** One options object for the impact effects, which run many times a frame. */
  private readonly impact: Required<Omit<FxOpts, 'follow' | 'dy' | 'hold' | 'sway' | 'spin' | 'held' | 'owner'>> = {
    size: 0,
    life: 0,
    color: WHITE,
    alpha: 1,
    vx: 0,
    vy: 0,
    vz: 0,
    grow: 0,
    gravity: 0,
    drag: 0,
    rot: 0,
    ground: false,
    aspect: 1,
  };
  /** Graphics Low, set by the view each frame: some marks of other heroes are left out. */
  low = false;

  /** 1 for a type in THIN, by type number. */
  private readonly thin = new Uint8Array(256);
  /** The share of THIN particles THIN_MAX leaves (1: all); falls at once, comes back over about a second. */
  private crowd = 1;

  constructor() {
    for (const id of FX_IDS) this.T.set(id, fxType(id) as number);
    for (const id of THIN) this.thin[this.T.get(id) as number] = 1;
  }

  /** A new particle, or null when `band` (FX_RESERVED, FX_NORMAL, FX_DECOR) is full. */
  spawn(type: FxType, x: number, y: number, z: number, o: FxOpts = NO_OPTS, band: number = FX_NORMAL): Particle | null {
    if (this.live.length >= band) return null;
    const p = this.pool.pop() ?? ({} as Particle);
    p.type = this.T.get(type) ?? 0;
    p.x = x;
    p.y = y;
    p.z = z;
    p.vx = o.vx ?? 0;
    p.vy = o.vy ?? 0;
    p.vz = o.vz ?? 0;
    p.size = o.size ?? 0.3;
    p.grow = o.grow ?? 0;
    p.life = 0;
    p.max = o.life ?? 0.5;
    p.color = o.color ?? WHITE;
    p.alpha = o.alpha ?? 1;
    p.gravity = o.gravity ?? 0;
    p.drag = o.drag ?? 0;
    p.rot = o.rot ?? 0;
    p.spin = o.spin ?? 0;
    p.ground = o.ground ? 1 : 0;
    p.aspect = o.aspect ?? 1;
    p.follow = o.follow ?? null;
    p.dy = o.dy ?? 0;
    p.hold = o.hold ?? false;
    p.seed = Math.random();
    p.sway = o.sway ?? 0;
    p.left = o.held ?? 0;
    p.owner = p.left > 0 ? (o.owner ?? -1) : -1;
    if (p.left > 0) {
      p.hold = true;
      p.life = HELD_POSE;
    }
    this.live.push(p);
    return p;
  }

  /** Ends the held marks of the avatar in slot `owner`: its next set takes their place. */
  releaseHeld(owner: number): void {
    for (let i = 0; i < this.live.length; i++) {
      const p = this.live[i] as Particle;
      if (p.left > 0 && p.owner === owner) endHold(p);
    }
  }

  /** Ends `owner`'s held marks within `r` of a point: the one mark there is used up (a sprung trap). */
  releaseHeldAt(owner: number, x: number, z: number, r: number): void {
    for (let i = 0; i < this.live.length; i++) {
      const p = this.live[i] as Particle;
      if (p.left > 0 && p.owner === owner && (p.x - x) ** 2 + (p.z - z) ** 2 <= r * r) endHold(p);
    }
  }

  release(p: Particle | null | undefined): void {
    if (p) {
      p.hold = false;
      p.life = Math.max(p.life, 0.6);
    }
  }

  light(x: number, y: number, z: number, r: number, life = 0.25): void {
    if (this.lights.length >= MAX_LIGHTS) return;
    const l = this.lightPool.pop() ?? ({} as FxLight);
    l.x = x;
    l.y = y;
    l.z = z;
    l.r = r;
    l.life = life;
    l.max = life;
    this.lights.push(l);
  }

  update(dt: number, amb: AmbientContext | null): void {
    const live = this.live;
    let w = 0;
    for (let i = 0; i < live.length; i++) {
      const p = live[i] as Particle;
      if (!p.hold) p.life += dt / p.max;
      else if (p.left > 0 && (p.left -= dt) <= 0) endHold(p);
      // A timed hold goes with the figure it follows; an untimed one waits for its `release`.
      if (p.life >= 1 || (p.follow && p.follow.dead && (!p.hold || p.left > 0))) {
        this.pool.push(p);
        continue;
      }
      if (p.follow) {
        p.x = p.follow.x;
        p.y = p.follow.y + p.dy;
        p.z = p.follow.z;
      } else {
        p.vy -= p.gravity * dt;
        if (p.drag) {
          const k = Math.exp(-p.drag * dt);
          p.vx *= k;
          p.vy *= k;
          p.vz *= k;
        }
        p.x += (p.vx + Math.sin(p.life * 9 + p.seed * 30) * p.sway) * dt;
        p.y += p.vy * dt;
        p.z += p.vz * dt;
      }
      p.size += p.grow * dt;
      p.rot += p.spin * dt;
      live[w++] = p;
    }
    live.length = w;
    let lw = 0;
    for (let i = 0; i < this.lights.length; i++) {
      const l = this.lights[i] as FxLight;
      l.life -= dt;
      if (l.life > 0) this.lights[lw++] = l;
      else this.lightPool.push(l);
    }
    this.lights.length = lw;
    // After the pool has stepped, so a stamp that comes due is drawn from its start.
    this.casts.step(dt, this);
    this.warns.step(this);
    this.quills.step(dt);
    this.hits = 0;
    if (amb) this.ambient(dt, amb);
  }

  clear(): void {
    for (const p of this.live) this.pool.push(p);
    this.live.length = 0;
    for (const l of this.lights) this.lightPool.push(l);
    this.lights.length = 0;
    this.casts.clear();
    this.warns.clear();
    this.quills.clear();
    this.shakeAsked = 0;
  }

  /** Asks the camera to shake (§4.3). Asks never add up: the view takes the largest. */
  shake(amount: number): void {
    if (amount > this.shakeAsked) this.shakeAsked = amount;
  }

  /**
   * Packs the particles to draw. With `view`, a particle wholly off screen is left out (its quad's bounding sphere is
   * outside the frustum: the picture is the same). `density` below 1 (the Graphics setting) keeps that share of the
   * THIN particles, half of it beyond 30 m from the focus, chosen by each particle's seed so none flickers. Past
   * THIN_MAX of them (a crowd's fight) that share shrinks too.
   */
  write(density = 1, view: FxView | null = null): void {
    const d = this.data;
    const live = this.live;
    let thinLive = 0;
    for (let i = 0; i < live.length; i++) thinLive += this.thin[(live[i] as Particle).type] as number;
    const crowd = thinLive > THIN_MAX ? THIN_MAX / thinLive : 1;
    this.crowd = crowd < this.crowd ? crowd : this.crowd + (crowd - this.crowd) * 0.05;
    // Back to exactly 1 once near it: below 1 the far particles would stay at half the density.
    if (this.crowd > 0.995) this.crowd = 1;
    const keep = density * this.crowd;
    let n = 0;
    for (let i = 0; i < live.length; i++) {
      const p = live[i] as Particle;
      if (keep < 1 && this.thin[p.type] && view) {
        const dx = p.x - (view.target[0] as number);
        const dz = p.z - (view.target[2] as number);
        if (p.seed >= (dx * dx + dz * dz > FAR2 ? keep * 0.5 : keep)) continue;
      }
      if (view && !this.inView(p, view)) continue;
      const o = n++ * FX_FLOATS;
      d[o] = p.x;
      d[o + 1] = p.y;
      d[o + 2] = p.z;
      d[o + 3] = p.size;
      d[o + 4] = p.type;
      d[o + 5] = p.life;
      d[o + 6] = p.seed;
      d[o + 7] = p.rot;
      d[o + 8] = p.color[0];
      d[o + 9] = p.color[1];
      d[o + 10] = p.color[2];
      d[o + 11] = p.alpha;
      d[o + 12] = p.ground;
      d[o + 13] = p.aspect;
      d[o + 14] = p.hold ? 0 : p.max;
      d[o + 15] = 0;
    }
    this.count = n;
    this.quills.write(this);
  }

  /**
   * Adds one held quad after `write`, for a mark placed again every frame (the auto-walk guide, pencil-guide.ts): no
   * particle, so nothing to release. `life` is the point of its shape's life it is drawn at: a shape that draws itself
   * on needs one past its drawing. False when the list is full.
   */
  put(
    type: FxType,
    x: number,
    y: number,
    z: number,
    size: number,
    rot: number,
    aspect: number,
    color: Vec3,
    alpha: number,
    ground: boolean,
    seed: number,
    life = 0,
  ): boolean {
    if (this.count >= MAX) return false;
    const d = this.data;
    const o = this.count++ * FX_FLOATS;
    d[o] = x;
    d[o + 1] = y;
    d[o + 2] = z;
    d[o + 3] = size;
    d[o + 4] = this.T.get(type) ?? 0;
    d[o + 5] = life;
    d[o + 6] = seed;
    d[o + 7] = rot;
    d[o + 8] = color[0];
    d[o + 9] = color[1];
    d[o + 10] = color[2];
    d[o + 11] = alpha;
    d[o + 12] = ground ? 1 : 0;
    d[o + 13] = aspect;
    d[o + 14] = 0;
    d[o + 15] = 0;
    return true;
  }

  /**
   * Like `put`, a quad standing upright: centred on (x, y, z), `half` wide each way and `aspect` times that high each
   * way, turned about the vertical to face the camera (fx.js FX_VS, axis mode). A drop's beam (drop-beams.ts).
   */
  upright(
    type: FxType,
    x: number,
    y: number,
    z: number,
    half: number,
    aspect: number,
    color: Vec3,
    alpha: number,
    seed: number,
  ): boolean {
    return this.along(type, x, y, z, half, aspect, 0, UP, color, alpha, seed, 0);
  }

  /**
   * Like `upright`, a quad along an axis of its own (`yaw` about the vertical, then `pitch` up), turned about it to face
   * the camera: a quill (pencil-quills.ts).
   */
  along(
    type: FxType,
    x: number,
    y: number,
    z: number,
    half: number,
    aspect: number,
    yaw: number,
    pitch: number,
    color: Vec3,
    alpha: number,
    seed: number,
    life: number,
  ): boolean {
    if (this.count >= MAX) return false;
    const d = this.data;
    const o = this.count++ * FX_FLOATS;
    d[o] = x;
    d[o + 1] = y;
    d[o + 2] = z;
    d[o + 3] = half;
    d[o + 4] = this.T.get(type) ?? 0;
    d[o + 5] = life;
    d[o + 6] = seed;
    d[o + 7] = yaw;
    d[o + 8] = color[0];
    d[o + 9] = color[1];
    d[o + 10] = color[2];
    d[o + 11] = alpha;
    // Axis mode.
    d[o + 12] = 2;
    d[o + 13] = aspect;
    d[o + 14] = 0;
    d[o + 15] = pitch;
    return true;
  }

  /** Whether the particle's quad can touch the view (fx.js FX_VS: a quad of half size 1.35 size x aspect). */
  private inView(p: Particle, v: FxView): boolean {
    const r = p.size * 1.92 * Math.max(1, Math.abs(p.aspect)) + 0.25;
    const vx = p.x - (v.pos[0] as number);
    const vy = p.y - (v.pos[1] as number);
    const vz = p.z - (v.pos[2] as number);
    const z = vx * (v.fwd[0] as number) + vy * (v.fwd[1] as number) + vz * (v.fwd[2] as number);
    if (z < -r) return false;
    const tx = v.tan[0] as number;
    const ty = v.tan[1] as number;
    const x = Math.abs(vx * (v.right[0] as number) + vy * (v.right[1] as number) + vz * (v.right[2] as number));
    const y = Math.abs(vx * (v.up[0] as number) + vy * (v.up[1] as number) + vz * (v.up[2] as number));
    return x - z * tx <= r * Math.sqrt(1 + tx * tx) && y - z * ty <= r * Math.sqrt(1 + ty * ty);
  }

  /**
   * A hit at (x, y, z) (§4.1). `element` -1 is the plain burst, for a hit taken, in `color`; 0 to 5 draw that
   * element's stamp and strokes in `color`. `form` is a mix of the HIT_ bits.
   */
  hit(x: number, y: number, z: number, element = -1, color: Vec3 = WHITE, form = 0): void {
    if (form & HIT_BLOCKED) {
      this.spawn('hex', x, y, z, this.stamp(0.4, 0.2, WHITE));
      return;
    }
    const crit = (form & HIT_CRIT) !== 0;
    const dot = (form & HIT_DOT) !== 0;
    const sparks = this.hits++ < SPARK_HITS;
    const kind = element < 0 ? undefined : HIT_LOOKS[element];
    if (!kind) {
      if (!dot) {
        const o = this.stamp(crit ? 1.1 : 0.7, 0.22, color);
        o.rot = Math.random() * 6;
        this.spawn('burst', x, y, z, o);
      }
      if (!sparks) return;
      const n = crit ? 9 : 5;
      this.scatter('spark', x, y, z, dot ? n >> 1 : n, color, 9, 1);
      if (!dot) this.light(x, y, z, crit ? 5 : 3.5, 0.14);
      return;
    }
    if (!dot) {
      // First, so the crit's spikes lie behind the element's stamp.
      if (crit && sparks) this.spawn('spikes', x, y, z, this.stamp(1, 0.22, color));
      const o = this.stamp(kind.size, kind.life, color);
      if (kind.shape === 'burst') o.rot = Math.random() * 6;
      this.spawn(kind.shape, x, y, z, o);
      if (crit && sparks && form & HIT_LIGHT) this.light(x, y, z, 4, 0.12);
    }
    if (!sparks) return;
    const n = dot ? (kind.count + 1) >> 1 : crit ? kind.count * 2 : kind.count;
    this.scatter(kind.bit, x, y, z, n, kind.bitColor ?? color, kind.gravity, kind.rise);
  }

  /** A drawn cut across a struck figure at (x, y, z): the story companion's blow. */
  stroke(x: number, y: number, z: number, color: Vec3): void {
    const o = this.stamp(1.2, 0.28, color);
    o.rot = Math.random() * 6;
    this.spawn('slash', x, y, z, o);
  }

  /** An elite's or a boss's death at (x, z) on the ground at `y` (§4.4). */
  killBurst(x: number, y: number, z: number, boss: boolean): void {
    const k = boss ? 1.5 : 1;
    const ground = y + 0.08;
    let o = this.stamp(2.4 * k, 0.45, WHITE);
    o.ground = true;
    o.grow = k;
    this.spawn('ring', x, ground, z, o);
    o = this.stamp(1.4 * k, 1.2, FX_COLORS.INK);
    o.ground = true;
    o.rot = Math.random() * 6;
    this.spawn('inkblot', x, ground, z, o);
    if (boss) {
      o = this.stamp(4, 0.5, FX_COLORS.INK);
      o.ground = true;
      this.spawn('shock', x, ground, z, o);
      this.spawn('spikes', x, y + 1.5, z, this.stamp(2.2, 0.3, GOLD));
    }
    const streaks = boss ? 16 : 10;
    for (let i = 0; i < streaks; i++) {
      const a = ((i + Math.random() * 0.5) / streaks) * 6.283;
      const cos = Math.cos(a);
      const sin = Math.sin(a);
      o = this.stamp(0.12 * k, 0.35, WHITE);
      o.ground = true;
      o.aspect = 5;
      o.rot = Math.atan2(cos, sin);
      o.vx = cos * 6;
      o.vz = sin * 6;
      this.spawn('streak', x + cos, y + 0.5, z + sin, o, FX_DECOR);
    }
    this.scatter('bit', x, y + 0.9, z, boss ? 10 : 6, GOLD, 9, 1.4);
    this.light(x, y + 1, z, boss ? 9 : 6, boss ? 0.35 : 0.25);
  }

  /** The shared options set for one still quad. */
  private stamp(size: number, life: number, color: Vec3): PencilFx['impact'] {
    const o = this.impact;
    o.size = size;
    o.life = life;
    o.color = color;
    o.vx = 0;
    o.vy = 0;
    o.vz = 0;
    o.grow = 0;
    o.gravity = 0;
    o.drag = 0;
    o.rot = 0;
    o.ground = false;
    o.aspect = 1;
    return o;
  }

  /** `n` loose strokes thrown out from a point. */
  private scatter(
    type: FxType,
    x: number,
    y: number,
    z: number,
    n: number,
    color: Vec3,
    gravity: number,
    rise: number,
  ): void {
    for (let i = 0; i < n; i++) {
      const a = Math.random() * 6.283;
      const s = 2.5 + Math.random() * 3.5;
      const size = type === 'mote' ? 0.07 + Math.random() * 0.05 : 0.16 + Math.random() * 0.14;
      const o = this.stamp(size, 0.25 + Math.random() * 0.2, color);
      o.vx = Math.cos(a) * s;
      o.vy = (1 + Math.random() * 3) * rise;
      o.vz = Math.sin(a) * s;
      o.gravity = gravity;
      o.drag = 2;
      o.rot = a;
      this.spawn(type, x, y, z, o, FX_DECOR);
    }
  }

  slash(e: PencilEntity, radius: number, color: Vec3 = WHITE): void {
    this.spawn('slash', e.x, e.y + 0.8 * e.scale, e.z, { size: radius, life: 0.3, color, ground: true, rot: -e.yaw });
  }

  dust(x: number, y: number, z: number, n = 2, color: Vec3 = DUST): void {
    for (let i = 0; i < n; i++) {
      this.spawn('puff', x + (Math.random() - 0.5) * 0.3, y + 0.1, z + (Math.random() - 0.5) * 0.3, {
        size: 0.14 + Math.random() * 0.1,
        grow: 0.5,
        life: 0.45,
        color,
        alpha: 0.55,
        vx: (Math.random() - 0.5) * 0.6,
        vy: 0.5 + Math.random() * 0.4,
        vz: (Math.random() - 0.5) * 0.6,
        drag: 2,
      });
    }
  }

  poof(e: PencilEntity, color: Vec3 = WHITE): void {
    for (let i = 0; i < 9; i++) {
      const a = Math.random() * 6.283;
      const s = 1 + Math.random() * 1.6;
      this.spawn('puff', e.x, e.y + e.height * 0.4, e.z, {
        size: 0.3 + Math.random() * 0.25,
        grow: 0.8,
        life: 0.55,
        color,
        alpha: 0.85,
        vx: Math.cos(a) * s,
        vy: 0.6 + Math.random() * 1.6,
        vz: Math.sin(a) * s,
        drag: 2.5,
      });
    }
    this.spawn('ring', e.x, e.y + 0.08, e.z, { size: 1.5, life: 0.4, color, ground: true });
  }

  heal(e: PencilEntity, color: Vec3 = LEAFY): void {
    for (let i = 0; i < 7; i++) {
      this.spawn(
        'heal',
        e.x + (Math.random() - 0.5) * 0.9,
        e.y + 0.3 + Math.random() * 0.8,
        e.z + (Math.random() - 0.5) * 0.9,
        {
          size: 0.16,
          life: 0.8 + Math.random() * 0.4,
          color,
          vy: 0.9 + Math.random() * 0.6,
        },
      );
    }
    this.spawn('ring', e.x, e.y + 0.08, e.z, { size: 1.6, life: 0.5, color, ground: true });
  }

  sparkle(x: number, y: number, z: number, color: Vec3 = GOLD, n = 6): void {
    for (let i = 0; i < n; i++) {
      const a = Math.random() * 6.283;
      this.spawn('spark', x, y, z, {
        size: 0.14 + Math.random() * 0.1,
        life: 0.4 + Math.random() * 0.3,
        color,
        vx: Math.cos(a) * 1.4,
        vy: 1.5 + Math.random() * 1.5,
        vz: Math.sin(a) * 1.4,
        gravity: 3,
        drag: 1.5,
      });
    }
  }

  click(x: number, y: number, z: number): void {
    this.spawn('click', x, y + 0.1, z, { size: 0.75, life: 0.5, color: WHITE, ground: true });
  }

  /** A cast flash in front of a figure (procedural-rpg's `cast` handler). */
  cast(e: PencilEntity, color: Vec3): void {
    const fx = -Math.sin(e.yaw);
    const fz = Math.cos(e.yaw);
    const x = e.x + fx * 0.45;
    const y = e.y + 1.35;
    const z = e.z + fz * 0.45;
    this.spawn('burst', x, y, z, { size: 0.42, life: 0.18, color, rot: Math.random() * 6 });
    for (let i = 0; i < 5; i++) {
      const a = Math.random() * 6.283;
      this.spawn('spark', x, y, z, {
        size: 0.12,
        life: 0.3,
        color,
        vx: Math.cos(a) * 1.6 + fx * 1.5,
        vy: 0.8 + Math.random(),
        vz: Math.sin(a) * 1.6 + fz * 1.5,
        drag: 3,
      });
    }
    this.light(x, y, z, 3.5, 0.12);
  }

  blast(x: number, y: number, z: number, r: number, color: Vec3 = FLAME): void {
    this.spawn('ring', x, y + 0.08, z, { size: r, life: 0.42, color, ground: true });
    this.spawn('burst', x, y + 0.6, z, {
      size: Math.min(2.2, 0.6 + r * 0.35),
      life: 0.26,
      color,
      rot: Math.random() * 6,
    });
    const n = Math.round(6 + r * 3);
    for (let i = 0; i < n; i++) {
      const a = Math.random() * 6.283;
      const s = 1.5 + Math.random() * r * 1.2;
      this.spawn('spark', x, y + 0.3, z, {
        size: 0.2,
        life: 0.5,
        color,
        vx: Math.cos(a) * s,
        vy: 2 + Math.random() * 3,
        vz: Math.sin(a) * s,
        gravity: 6,
        drag: 1.5,
      });
    }
    this.light(x, y + 1, z, Math.max(4, r * 1.6), 0.25);
  }

  private ambient(dt: number, a: AmbientContext): void {
    this.ambientTimer -= dt;
    if (this.ambientTimer > 0 || this.live.length > MAX - 120) return;
    this.ambientTimer = 0.09;
    const kind = a.night > 0.6 ? 'fireflies' : a.particles;
    const ang = Math.random() * 6.283;
    const r = 3 + Math.random() * 22;
    const x = a.x + Math.cos(ang) * r;
    const z = a.z + Math.sin(ang) * r;
    const y = a.surface(x, z);
    const [wx, wz] = a.wind;
    if (kind === 'fireflies') {
      this.spawn('mote', x, y + 0.4 + Math.random() * 1.6, z, {
        size: 0.09,
        life: 3 + Math.random() * 2,
        color: WHITE,
        alpha: 1,
        vx: (Math.random() - 0.5) * 0.5,
        vz: (Math.random() - 0.5) * 0.5,
        sway: 0.5,
      });
    } else if (kind === 'petals' || kind === 'leaves') {
      const col = kind === 'petals' ? PETAL : Math.random() < 0.5 ? LEAF_A : LEAF_B;
      this.spawn('leaf', x, y + 3 + Math.random() * 3, z, {
        size: 0.09,
        life: 5,
        color: col,
        vx: wx * 0.9,
        vy: -0.75,
        vz: wz * 0.9,
        sway: 0.7,
        rot: Math.random() * 6,
        spin: 1.5,
      });
    } else if (kind === 'snow') {
      this.spawn('mote', x, y + 2 + Math.random() * 5, z, {
        size: 0.06,
        life: 5,
        color: WHITE,
        alpha: 1,
        vx: wx * 0.6,
        vy: -0.9,
        vz: wz * 0.6,
        sway: 0.4,
      });
    } else if (Math.random() < 0.6) {
      this.spawn('mote', x, y + 0.3 + Math.random() * 2.2, z, {
        size: 0.045,
        life: 4,
        color: DUST,
        alpha: 0.7,
        vx: wx * 0.35,
        vy: 0.08,
        vz: wz * 0.35,
        sway: 0.3,
      });
    }
  }
}

const PETAL = C(232, 150, 150);
const LEAF_A = C(232, 164, 48);
const LEAF_B = C(224, 92, 70);
export { SKY as FX_SKY };
