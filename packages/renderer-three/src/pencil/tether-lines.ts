// The lines of tethers (docs/specs/mmo.md §15.14, issue #403), drawn by hand between their two ends at chest height: a
// slack one sags, one near its breaking length pulls straight and thins, and one that snaps flicks back to both ends.
// Two looks: the lash, a twisted cord on a foe (Lead-Lash), and the braid, two strands to an ally (Great Beast).
//
// As with the drop beams (drop-beams.ts) nothing is spawned: PencilView puts the pieces of every line as axis quads of
// the effect pass after the particles each frame (PencilFx `along`), so all lines go in its one instanced draw and a
// frame allocates nothing. The two shapes join the effect shader (no program of their own, nothing to warm).
import type { PencilFx } from './pencil-fx';
import type { PencilEntity, Vec3 } from './pencil-types';
import { registerFx } from './vendor/gfx/passes/fx.js';

export const TETHER_FX = ['lash', 'braid'] as const;

export const TETHER_FOE = 0;
export const TETHER_ALLY = 1;

// A piece of a line: uv.x across it (one unit is the quad's half width, `vPosSize.w` metres, three radii of the cord),
// uv.y along it, `vMore.y` its half length in those units, `vParams.y` the metres along the whole line at its middle, so
// the strokes run on over the joints. Round ends reach one radius past the piece, so the pieces of a bent line meet.
registerFx(
  'lash',
  `
float td_ink(float d) { return 1.0 - smoothstep(0.5 * gPx2.x, 1.6 * gPx2.x, abs(d)); }
vec4 fx_lash(vec2 uv, float life, float seed, vec4 col) {
  float y = uv.y * vMore.y;
  float s = vParams.y + y * vPosSize.w;
  float step8 = floor(uTime * 8.0);
  float x = uv.x - 0.06 * sin(s * 5.3 + seed * 21.0) - 0.035 * sin(s * 14.0 + step8 * 2.1 + seed * 7.0);
  float past = max(abs(y) - (vMore.y - 0.333), 0.0);
  float r = max(0.34, 1.3 * gPx2.x);
  float d = length(vec2(x, past)) - r;
  // The twist: slanted strokes across the cord, left out where they would be finer than the pixels.
  float fine = 1.0 - smoothstep(0.028, 0.05, gPx2.x * vPosSize.w);
  float twist = step(0.6, fract(s * 6.0 - x * 0.7 + seed)) * fine;
  float grain = hash12(floor(vec2(s * 30.0, x * 6.0)) + seed);
  vec3 core = mix(col.rgb, FX_INK * 0.55, max(twist * 0.9, 0.22 * step(0.7, grain)));
  return over(mark(FX_INK * 0.55, td_ink(d)), mark(core, body(d))) * col.a;
}`,
  'tamer',
);

registerFx(
  'braid',
  `
vec4 fx_braid(vec2 uv, float life, float seed, vec4 col) {
  float y = uv.y * vMore.y;
  float s = vParams.y + y * vPosSize.w;
  float turn = s * 6.5 + seed * 6.2832;
  float swing = 0.36 * sin(turn);
  float x = uv.x - 0.025 * sin(s * 12.0 + floor(uTime * 8.0) * 1.7);
  float past = max(abs(y) - (vMore.y - 0.333), 0.0);
  float r = max(0.17, 0.85 * gPx2.x);
  float d1 = length(vec2(x - swing, past)) - r;
  float d2 = length(vec2(x + swing, past)) - r;
  vec4 a = over(mark(FX_INK * 0.7, td_ink(d1) * 0.75), mark(col.rgb, body(d1)));
  vec4 b = over(mark(FX_INK * 0.7, td_ink(d2) * 0.75), mark(mix(col.rgb, FX_PAPER, 0.5), body(d2)));
  return (cos(turn) > 0.0 ? over(a, b) : over(b, a)) * col.a;
}`,
  'tamer',
);

/** The pencil of each look, and the paler one of another player's line. */
const OWN: readonly Vec3[] = [
  [196 / 255, 84 / 255, 46 / 255],
  [92 / 255, 150 / 255, 74 / 255],
];
const OTHERS: readonly Vec3[] = [
  [206 / 255, 134 / 255, 104 / 255],
  [136 / 255, 174 / 255, 120 / 255],
];
/** The radius of a slack cord of each look (m): the braid's strands are thinner and swing about it. */
const RADIUS: readonly number[] = [0.075, 0.092];
/** Another player's line is drawn this much thinner. */
const OTHERS_THIN = 0.82;
/** A line is taut from this share of its breaking length, and thins from there to `THIN` of its radius at the break. */
const TAUT_AT = 0.66;
const THIN = 0.45;
/** It trembles past this share. */
const TREMBLE_AT = 0.86;
/** The most a slack line hangs under its ends (m), and the share of that it also lies to either side in a lazy S: from
 * the high camera a hang alone hardly shows on a line that runs up the screen. */
const SAG = 0.9;
const SNAKE = 0.42;
/** Pieces of a hanging line, in full and on Graphics Low. */
const PIECES = 7;
const PIECES_LOW = 4;
/** Lines farther than this from the camera's focus are left out (m). */
const RANGE = 48;
/** A joint of a hanging line stays this far over the ground. */
const CLEAR = 0.12;
/** Lines drawn at once, and flicks in flight. */
export const MAX_TETHER_LINES = 64;
const MAX_FLICKS = 16;
const FLICK_S = 0.42;
const FLICK_PIECES = 4;
/** `ax ay az bx by bz look own seed start` of a flick; `start` is `FREE`, `NEW` or the scene time it began. */
const FLICK = 10;
const FREE = -2;
const NEW = -1;

/** The lines of a scene. The page says every frame which ones hold (`begin`, `line`), and when one snaps. */
export class TetherLines {
  private count = 0;
  private readonly from: (PencilEntity | null)[] = new Array<PencilEntity | null>(MAX_TETHER_LINES).fill(null);
  private readonly to: (PencilEntity | null)[] = new Array<PencilEntity | null>(MAX_TETHER_LINES).fill(null);
  private readonly look = new Uint8Array(MAX_TETHER_LINES);
  private readonly own = new Uint8Array(MAX_TETHER_LINES);
  private readonly far = new Float32Array(MAX_TETHER_LINES);
  private readonly seed = new Float32Array(MAX_TETHER_LINES);
  private readonly flicks = new Float64Array(MAX_FLICKS * FLICK).fill(FREE);
  /** The ends of the line at hand: `ax ay az bx by bz`. */
  private readonly ends = new Float64Array(6);
  private surface: ((x: number, z: number) => number) | null = null;

  /** Forgets the lines of the last frame. Flicks play on. */
  begin(): void {
    this.count = 0;
  }

  /** A line that holds this frame. `breakAt` is the stretch it snaps at, from the holder to the far figure's side. */
  line(from: PencilEntity, to: PencilEntity, look: number, own: boolean, breakAt: number, seed: number): void {
    if (this.count >= MAX_TETHER_LINES) return;
    const i = this.count++;
    this.from[i] = from;
    this.to[i] = to;
    this.look[i] = look;
    this.own[i] = own ? 1 : 0;
    this.far[i] = breakAt;
    this.seed[i] = seed;
  }

  /** The line between these two snapped: both halves flick back to their ends. */
  snap(from: PencilEntity, to: PencilEntity, look: number, own: boolean, seed: number): void {
    const f = this.flicks;
    // A free one, else the oldest.
    let at = 0;
    for (let o = 0; o < MAX_FLICKS * FLICK; o += FLICK) {
      if ((f[o + 9] as number) < (f[at + 9] as number)) at = o;
    }
    this.reach(from, to);
    for (let k = 0; k < 6; k++) f[at + k] = this.ends[k] as number;
    f[at + 6] = look;
    f[at + 7] = own ? 1 : 0;
    f[at + 8] = seed;
    f[at + 9] = NEW;
  }

  clear(): void {
    this.count = 0;
    this.from.fill(null);
    this.to.fill(null);
    this.flicks.fill(FREE);
  }

  /** Puts every line and flick near (`fx0`, `fz0`) into `fx` after its `write`. `low`: Graphics Low. */
  draw(
    fx: PencilFx,
    surface: (x: number, z: number) => number,
    fx0: number,
    fz0: number,
    time: number,
    low: boolean,
  ): void {
    this.surface = surface;
    for (let i = 0; i < this.count; i++) {
      const from = this.from[i] as PencilEntity;
      const dx = from.x - fx0;
      const dz = from.z - fz0;
      if (dx * dx + dz * dz <= RANGE * RANGE) this.cord(fx, i, from, this.to[i] as PencilEntity, time, low);
    }
    const f = this.flicks;
    for (let o = 0; o < MAX_FLICKS * FLICK; o += FLICK) {
      let start = f[o + 9] as number;
      if (start === FREE) continue;
      if (start === NEW) start = f[o + 9] = time;
      const age = (time - start) / FLICK_S;
      if (age >= 1 || age < 0) f[o + 9] = FREE;
      else this.flick(fx, o, age);
    }
  }

  /** Writes the two ends of a line into `ends`: chest height, on the side of each figure that faces the other. */
  private reach(from: PencilEntity, to: PencilEntity): void {
    const dx = to.x - from.x;
    const dz = to.z - from.z;
    const d = Math.sqrt(dx * dx + dz * dz);
    const a = d > 1e-3 ? Math.min(from.radius * from.scale * 0.6, d * 0.25) / d : 0;
    const b = d > 1e-3 ? Math.min(to.radius * to.scale * 0.7, d * 0.3) / d : 0;
    const e = this.ends;
    e[0] = from.x + dx * a;
    e[1] = from.y + chest(from);
    e[2] = from.z + dz * a;
    e[3] = to.x - dx * b;
    e[4] = to.y + chest(to);
    e[5] = to.z - dz * b;
  }

  private cord(fx: PencilFx, i: number, from: PencilEntity, to: PencilEntity, time: number, low: boolean): void {
    this.reach(from, to);
    const e = this.ends;
    const ax = e[0] as number;
    const ay = e[1] as number;
    const az = e[2] as number;
    const bx = e[3] as number;
    const by = e[4] as number;
    const bz = e[5] as number;
    const away = Math.hypot(to.x - from.x, to.z - from.z);
    const breakAt = Math.max(0.5, this.far[i] as number);
    const stretch = Math.max(0, away - to.radius * to.scale) / breakAt;
    const slack = Math.max(0, 1 - stretch / TAUT_AT);
    const sag = slack > 0 ? Math.pow(slack, 0.75) * Math.min(SAG, 0.32 + 0.22 * away) : 0;
    const tight = Math.min(1, Math.max(0, (stretch - TAUT_AT) / (1 - TAUT_AT)));
    const look = this.look[i] as number;
    const own = this.own[i] !== 0;
    const radius = (RADIUS[look] as number) * (own ? 1 : OTHERS_THIN) * (1 - (1 - THIN) * tight);
    const color = (own ? OWN : OTHERS)[look] as Vec3;
    const seed = this.seed[i] as number;
    const shake =
      !low && stretch > TREMBLE_AT
        ? Math.sin(time * 71 + seed * 40) * 0.05 * Math.min(1, (stretch - TREMBLE_AT) / (1 - TREMBLE_AT))
        : 0;
    const pieces = sag > 0.04 ? (low ? PIECES_LOW : PIECES) : shake !== 0 ? 2 : 1;
    const length = Math.hypot(bx - ax, bz - az) || 1;
    // Across the line, flat: the way a slack one lies in its S and a taut one trembles.
    const sideX = -(bz - az) / length;
    const sideZ = (bx - ax) / length;
    let px = ax;
    let py = ay;
    let pz = az;
    let run = 0;
    for (let k = 1; k <= pieces; k++) {
      const t = k / pieces;
      const bow = 4 * t * (1 - t);
      const across = shake * bow + sag * SNAKE * Math.sin(t * 6.2832) * (seed < 0.5 ? 1 : -1);
      const x = ax + (bx - ax) * t + sideX * across;
      const z = az + (bz - az) * t + sideZ * across;
      let y = ay + (by - ay) * t - sag * bow;
      if (sag > 0.04 && k < pieces) y = Math.max(y, (this.surface as (x: number, z: number) => number)(x, z) + CLEAR);
      run = piece(fx, look, px, py, pz, x, y, z, radius, color, 1, seed, run);
      px = x;
      py = y;
      pz = z;
    }
  }

  /** Both halves of a snapped line, `age` 0..1: each whips back toward its end, curling, and fades. */
  private flick(fx: PencilFx, o: number, age: number): void {
    const f = this.flicks;
    const look = f[o + 6] as number;
    const own = f[o + 7] !== 0;
    const seed = f[o + 8] as number;
    const color = (own ? OWN : OTHERS)[look] as Vec3;
    const radius = (RADIUS[look] as number) * (own ? 0.8 : 0.66) * (1 - 0.4 * age);
    const alpha = 1 - age * age;
    const left = 0.5 * Math.pow(1 - age, 1.6) + 0.05;
    for (let half = 0; half < 2; half++) {
      const near = o + half * 3;
      const other = o + (1 - half) * 3;
      const ex = f[near] as number;
      const ey = f[near + 1] as number;
      const ez = f[near + 2] as number;
      const gx = (f[other] as number) - ex;
      const gy = (f[other + 1] as number) - ey;
      const gz = (f[other + 2] as number) - ez;
      const length = Math.hypot(gx, gz) || 1;
      const turn = half === 0 ? 1 : -1;
      let px = ex;
      let py = ey;
      let pz = ez;
      let run = 0;
      for (let k = 1; k <= FLICK_PIECES; k++) {
        const t = k / FLICK_PIECES;
        const along = left * t;
        const curl = Math.sin(t * 4.2 + age * 9) * Math.min(0.9, length * 0.14) * age * t * turn;
        const x = ex + gx * along - (gz / length) * curl;
        const z = ez + gz * along + (gx / length) * curl;
        const y = ey + gy * along + (Math.sin(t * 3.1416) * 0.7 * age - age * age * 0.8 * t);
        run = piece(fx, look, px, py, pz, x, y, z, radius, color, alpha, seed + half * 0.31, run);
        px = x;
        py = y;
        pz = z;
      }
    }
  }
}

/** How high over its feet a figure's chest is. */
function chest(e: PencilEntity): number {
  return e.lift + Math.min(1.7, Math.max(0.4, e.height * e.scale * 0.6)) * e.grow;
}

/** One straight piece of a line, `run` metres along it. Returns the metres at its end. */
function piece(
  fx: PencilFx,
  look: number,
  ax: number,
  ay: number,
  az: number,
  bx: number,
  by: number,
  bz: number,
  radius: number,
  color: Vec3,
  alpha: number,
  seed: number,
  run: number,
): number {
  const dx = bx - ax;
  const dy = by - ay;
  const dz = bz - az;
  const flat = Math.sqrt(dx * dx + dz * dz);
  const length = Math.sqrt(flat * flat + dy * dy);
  const half = radius * 3;
  fx.along(
    look === TETHER_ALLY ? 'braid' : 'lash',
    (ax + bx) * 0.5,
    (ay + by) * 0.5,
    (az + bz) * 0.5,
    half,
    (length * 0.5 + radius) / half,
    Math.atan2(dx, dz),
    Math.atan2(dy, flat),
    color,
    alpha,
    seed,
    run + length * 0.5,
  );
  return run + length;
}
