// Quills (the Bristlehog's moves, docs/content/skill-effects.md §4.6): drawn needles that fly from a body to a point on
// the ground, stick there for a moment and fade, and the marks that go with them. A quill's whole flight is known when
// it is thrown, so it lands exactly where it was sent. Like the drop beams they are not particles: the book puts one quad
// each after the particles. Every record is made in the constructor, so a throw and a frame allocate nothing.
import type { PencilFx } from './pencil-fx';
import type { Vec3 } from './pencil-types';
import { registerFx } from './vendor/gfx/passes/fx.js';

export const QUILL_FX = ['quill', 'scratch', 'scrap', 'dizzy', 'homing'] as const;

// A needle along uv.y, its point at +1: a pale shaft with an ink outline, banded in the quill's own colour.
registerFx(
  'quill',
  `
vec4 fx_quill(vec2 uv, float life, float seed, vec4 col) {
  float y = uv.y * 0.5 + 0.5;
  float wide = 0.62 * smoothstep(0.0, 0.1, y) * (1.0 - smoothstep(0.35, 1.0, y)) + 0.1;
  float a = max(gPx2.x, 0.02);
  float d = abs(uv.x) - wide;
  float ends = step(0.02, y) * step(y, 0.99);
  float fill = (1.0 - smoothstep(-a, a, d)) * ends;
  float rim = (1.0 - smoothstep(a, 2.2 * a, abs(d))) * ends;
  float band = step(0.55, fract(y * 2.6 + 0.2));
  vec3 c = mix(FX_PAPER, col.rgb, band);
  c = mix(c, FX_INK * 0.6, step(0.8, y));
  return over(mark(FX_INK * 0.7, rim), mark(c, fill)) * (1.0 - life) * min(col.a, 1.0);
}`,
  'monsters',
);

// An arrow along uv.y with its head at +1 and two pairs of vanes at the tail: a missile on its way back to its caster,
// which must not be read the wrong way round.
registerFx(
  'homing',
  `
vec4 fx_homing(vec2 uv, float life, float seed, vec4 col) {
  float ax = abs(uv.x);
  float shaft = max(ax - 0.13, max(uv.y - 0.55, -0.9 - uv.y));
  float head = max(ax - (1.0 - uv.y) * 2.1, 0.45 - uv.y);
  float vane = min(abs(uv.y + 0.66 + ax * 0.22), abs(uv.y + 0.88 + ax * 0.22)) - 0.045;
  vane = max(vane, ax - 0.85);
  float d = min(shaft, min(head, vane));
  vec4 c = mark(FX_PAPER, body(d - 0.16) * 0.8);
  c = over(mark(col.rgb * 0.8, body(d)), c);
  return c * step(abs(uv.y), 0.99) * min(col.a, 1.0);
}`,
  'monsters',
);

// A stretch of the track quills scratch in the paper: broken pencil strokes along uv.y. The size is the half width.
registerFx(
  'scratch',
  `
vec4 fx_scratch(vec2 uv, float life, float seed, vec4 col) {
  // Furrows, each stretch a little beside the last.
  float lane = uv.x * 2.2 + 0.18 * sin(uv.y * 4.0 + seed * 30.0) + (seed - 0.5) * 0.7;
  float id = floor(lane + 0.5);
  float at = lane - id;
  float h = hash12(vec2(id + 7.0, floor(seed * 61.0)));
  float from = mix(-1.0, -0.2, h), to = mix(0.3, 1.0, fract(h * 7.3));
  float w = mix(0.05, 0.2, fract(h * 3.7)) * (1.0 - smoothstep(0.2, 1.0, abs(uv.y)));
  float aa = max(gPx2.x * 2.2, 0.03);
  float ink = (1.0 - smoothstep(w, w + aa, abs(at))) * step(from, uv.y) * step(uv.y, to) * step(abs(id), 1.5);
  // The pricks of its quills: short slanted nicks in rows across it.
  float row = uv.y * 2.5 + uv.x * 0.5;
  float col2 = uv.x * 3.0;
  float nick = hash12(vec2(floor(row) + 3.0, floor(col2) + floor(seed * 97.0)));
  vec2 c = vec2(fract(col2) - 0.5, fract(row) - 0.5 + (nick - 0.5) * 0.4);
  c.x += c.y * 0.6;
  ink = max(ink, step(0.45, nick) * step(abs(c.y), 0.3) * (1.0 - smoothstep(0.1, 0.24, abs(c.x))));
  float grain = 0.55 + 0.45 * step(0.35, hash12(floor(uv * vec2(9.0, 14.0)) + seed * 17.0));
  float show = 1.0 - smoothstep(0.55, 1.0, life);
  return mark(col.rgb, saturate(ink) * grain * show * step(abs(uv.x), 0.98) * min(col.a, 1.0));
}`,
  'monsters',
);

// A torn bit of paper, tumbling.
registerFx(
  'scrap',
  `
vec4 fx_scrap(vec2 uv, float life, float seed, vec4 col) {
  float flip = max(abs(cos(life * 15.0 + seed * 30.0)), 0.25);
  vec2 q = vec2(uv.x, uv.y / flip);
  float d = max(max(dot(q, vec2(0.8, 0.6)), dot(q, vec2(-0.9, 0.35 + 0.3 * seed))), -q.y * 0.9 - 0.1 * q.x) - 0.45;
  float show = step(life, 0.9) * min(col.a, 1.0);
  return over(mark(FX_INK, pen(d) * 0.8 * show), mark(mix(FX_PAPER, vec3(1.0), 0.4), body(d) * show));
}`,
  'monsters',
);

// Dizzy: a scribbled loop seen from the side with two drawn stars going round on it. The aspect squashes it flat.
registerFx(
  'dizzy',
  `
vec4 fx_dizzy(vec2 uv, float life, float seed, vec4 col) {
  float turn = floor(uTime * 12.0) / 12.0 * 5.0;
  vec2 q = uv * vec2(1.0, 2.4);
  float r = length(q), ang = atan(q.y, q.x);
  float loop = (pen(r - 0.72 - 0.05 * sin(ang * 3.0 + turn)) + 0.6 * pen(r - 0.6 + 0.05 * sin(ang * 2.0 - turn)))
             * step(0.15, fract((ang + turn) / 6.2832));
  vec4 c = mark(FX_INK * 0.8, saturate(loop) * 0.9);
  for (int i = 0; i < 3; i++) {
    float a = turn + float(i) * 2.0944;
    vec2 s = uv - vec2(cos(a) * 0.72, sin(a) * 0.3);
    float sa = atan(s.x, s.y);
    float star = length(s) - 0.17 * (0.62 + 0.38 * cos(sa * 5.0));
    c = over(over(mark(FX_INK, pen(star)), mark(col.rgb, body(star))), c);
  }
  return c * step(0.03, life) * (1.0 - smoothstep(0.85, 1.0, life)) * min(col.a, 1.0);
}`,
  'monsters',
);

/** Quills alive at once. One more takes the place of the oldest. */
export const QUILL_MAX = 192;
/** A quill's half length over its half width, and an arrow's on its way back. */
const SLIM = 9;
const HOMING_SLIM = 4;
/** How steeply a stuck quill stands (rad, its point down), and how much of it is in the ground. */
const STUCK = -0.95;
const SUNK = 0.6;
/** The last part of its stay is a fade (s). */
const FADE = 0.4;

interface Quill {
  t: number;
  /** Seconds of its flight and of its whole life; 0 for a free record. */
  fly: number;
  life: number;
  x0: number;
  y0: number;
  z0: number;
  x1: number;
  y1: number;
  z1: number;
  arc: number;
  yaw: number;
  /** Half its length (m). */
  size: number;
  color: Vec3;
  seed: number;
  /** An arrow on its way back, not a quill. */
  homing: boolean;
}

const NO_COLOR: Vec3 = [1, 1, 1];

export class QuillBook {
  private readonly all: Quill[] = [];
  private next = 0;
  /** Live quills. */
  live = 0;

  constructor() {
    for (let i = 0; i < QUILL_MAX; i++) {
      this.all.push({
        t: 0,
        fly: 0,
        life: 0,
        x0: 0,
        y0: 0,
        z0: 0,
        x1: 0,
        y1: 0,
        z1: 0,
        arc: 0,
        yaw: 0,
        size: 0,
        color: NO_COLOR,
        seed: 0,
        homing: false,
      });
    }
  }

  /**
   * Throws a quill of half length `size` from (x0, y0, z0): its point is in the ground at (x1, y1, z1) after `fly`
   * seconds, over an arc `arc` high, and it stands there for `stay` seconds (0: it is gone as it arrives).
   */
  shoot(
    x0: number,
    y0: number,
    z0: number,
    x1: number,
    y1: number,
    z1: number,
    fly: number,
    stay: number,
    arc: number,
    size: number,
    color: Vec3,
  ): void {
    const q = this.all[this.next] as Quill;
    this.next = (this.next + 1) % QUILL_MAX;
    if (q.life === 0) this.live++;
    q.t = 0;
    q.fly = fly;
    q.life = fly + stay;
    q.x0 = x0;
    q.y0 = y0;
    q.z0 = z0;
    q.x1 = x1;
    q.y1 = y1;
    q.z1 = z1;
    q.arc = arc;
    q.yaw = Math.atan2(x1 - x0, z1 - z0);
    q.size = size;
    q.color = color;
    q.seed = Math.random();
    q.homing = false;
  }

  /**
   * A missile on its way back (mmo.md §15.16): an arrow of half length `size` flies level from (x0, y0, z0), its head
   * first, and is gone as it reaches (x1, y1, z1) `fly` seconds later.
   */
  homeward(
    x0: number,
    y0: number,
    z0: number,
    x1: number,
    y1: number,
    z1: number,
    fly: number,
    size: number,
    color: Vec3,
  ): void {
    const at = this.next;
    this.shoot(x0, y0, z0, x1, y1, z1, fly, 0, 0, size, color);
    (this.all[at] as Quill).homing = true;
  }

  step(dt: number): void {
    if (this.live === 0) return;
    for (let i = 0; i < QUILL_MAX; i++) {
      const q = this.all[i] as Quill;
      if (q.life === 0) continue;
      q.t += dt;
      if (q.t < q.life) continue;
      q.life = 0;
      this.live--;
    }
  }

  write(fx: PencilFx): void {
    if (this.live === 0) return;
    for (let i = 0; i < QUILL_MAX; i++) {
      const q = this.all[i] as Quill;
      if (q.life === 0) continue;
      const k = Math.min(1, q.t / q.fly);
      const dx = q.x1 - q.x0;
      const dz = q.z1 - q.z0;
      const flat = Math.sqrt(dx * dx + dz * dz);
      let pitch = STUCK;
      // How far the quill's middle lies behind its point.
      let back = q.size * (1 - SUNK);
      if (k < 1) {
        pitch = Math.atan2(q.y1 - q.y0 + q.arc * 4 * (1 - 2 * k), Math.max(flat, 0.01));
        back = q.size;
      }
      const c = Math.cos(pitch) * back;
      const tipY = q.y0 + (q.y1 - q.y0) * k + q.arc * 4 * k * (1 - k);
      // One with no stay is caught as it arrives: it never fades on the way.
      const fade = q.life > q.fly ? Math.max(0, 1 - (q.life - q.t) / FADE) : 0;
      const slim = q.homing ? HOMING_SLIM : SLIM;
      fx.along(
        q.homing ? 'homing' : 'quill',
        q.x0 + dx * k - Math.sin(q.yaw) * c,
        tipY - Math.sin(pitch) * back,
        q.z0 + dz * k - Math.cos(q.yaw) * c,
        q.size / slim,
        slim,
        q.yaw,
        pitch,
        q.color,
        1 - fade,
        q.seed,
        0,
      );
    }
  }

  clear(): void {
    for (let i = 0; i < QUILL_MAX; i++) (this.all[i] as Quill).life = 0;
    this.live = 0;
  }
}
