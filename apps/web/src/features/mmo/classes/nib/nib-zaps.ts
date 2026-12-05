// The Storm-Nib's lightning that lasts a moment (docs/content/skill-effects.md §4.11): a crackle between two nibs, a
// jump of a chain through them, a bolt down on one, and the storm ring that stays on a second nib. Held quads put again
// each frame from records made in the constructor.
import { type FxOpts, NIB_OVER, type PencilEntity } from '@repo/renderer-three/pencil';

import type { EmberContext } from '../ember/ember-kit';

export type NibColor = NonNullable<FxOpts['color']>;

/** Segments and rings kept at once; past it the oldest goes. */
const ZAPS = 32;
const SPOTS = 6;
/** How far from the hero they are drawn. */
const RANGE = 48;
/** Half widths on the ground and in the air, and the height of a spark between two nib heads. */
const GROUND_HALF = 0.5;
const AIR_HALF = 0.26;
const AIR_HALF_BIG = 0.42;
const AIR_UP = 0.8;
/** A bolt out of the sky: its half width and half height. */
const DOWN_HALF = 0.45;
const DOWN_TALL = 3;
/** The point of its life a vendored shape is held at. */
const POSE = 0.7;

interface Zap {
  from: number;
  until: number;
  ax: number;
  az: number;
  bx: number;
  bz: number;
  /** The `nibwire` mode on the ground, -1 for none. */
  mode: number;
  color: NibColor;
  /** `LINE_*` of the spark in the air, -1 for none; with `big` it is thick. */
  air: number;
  big: boolean;
  /** Out of the sky onto (ax, az). */
  down: boolean;
  seed: number;
}

interface Spot {
  from: number;
  until: number;
  x: number;
  z: number;
  r: number;
  color: NibColor;
  alpha: number;
}

export class NibZaps {
  private readonly zaps: Zap[];
  private readonly spots: Spot[];
  private next = 0;

  constructor(private readonly ctx: EmberContext) {
    this.zaps = Array.from({ length: ZAPS }, () => ({
      from: 0,
      until: 0,
      ax: 0,
      az: 0,
      bx: 0,
      bz: 0,
      mode: -1,
      color: [1, 1, 1] as NibColor,
      air: -1,
      big: false,
      down: false,
      seed: 0,
    }));
    this.spots = Array.from({ length: SPOTS }, () => ({
      from: 0,
      until: 0,
      x: 0,
      z: 0,
      r: 1,
      color: [1, 1, 1] as NibColor,
      alpha: 1,
    }));
  }

  reset(): void {
    for (let i = 0; i < ZAPS; i++) (this.zaps[i] as Zap).until = 0;
    for (let i = 0; i < SPOTS; i++) (this.spots[i] as Spot).until = 0;
  }

  /** Lightning from (ax, az) to (bx, bz), `dur` seconds from `delay` on: `mode` along the ground, `air` between heads. */
  add(
    ax: number,
    az: number,
    bx: number,
    bz: number,
    mode: number,
    color: NibColor,
    air: number,
    dur: number,
    delay = 0,
    big = false,
  ): Zap {
    const z = this.take();
    z.ax = ax;
    z.az = az;
    z.bx = bx;
    z.bz = bz;
    z.mode = mode;
    z.color = color;
    z.air = air;
    z.big = big;
    z.down = false;
    z.from = this.ctx.now + delay;
    z.until = z.from + dur;
    return z;
  }

  /** A bolt out of the sky onto (x, z). */
  fall(x: number, z: number, color: NibColor, air: number, dur: number): void {
    this.add(x, z, x, z, -1, color, air, dur, 0, true).down = true;
  }

  /** A storm ring that stays at (x, z) for `dur` seconds. */
  spot(x: number, z: number, r: number, color: NibColor, alpha: number, dur: number): void {
    let at = this.spots[0] as Spot;
    for (let i = 1; i < SPOTS; i++) {
      const s = this.spots[i] as Spot;
      if (s.until < at.until) at = s;
    }
    at.x = x;
    at.z = z;
    at.r = r;
    at.color = color;
    at.alpha = alpha;
    at.from = this.ctx.now;
    at.until = this.ctx.now + dur;
  }

  /** A strip of lightning along the ground, put for this frame. */
  wire(
    mode: number,
    ax: number,
    az: number,
    bx: number,
    bz: number,
    color: NibColor,
    alpha: number,
    amount: number,
    seed: number,
  ): void {
    const dx = bx - ax;
    const dz = bz - az;
    const long = Math.sqrt(dx * dx + dz * dz);
    if (long < 0.2) return;
    const { fx, world } = this.ctx.host.view;
    const x = (ax + bx) / 2;
    const z = (az + bz) / 2;
    const half = Math.min(GROUND_HALF, long / 2);
    const code = mode + Math.max(0, Math.min(0.99, amount));
    fx.put(
      'nibwire',
      x,
      world.surface(x, z) + 0.09,
      z,
      half,
      Math.atan2(dx, dz),
      long / 2 / half,
      color,
      alpha,
      true,
      seed,
      code,
    );
  }

  draw(hero: PencilEntity, time: number): void {
    const { fx, world } = this.ctx.host.view;
    for (let i = 0; i < ZAPS; i++) {
      const z = this.zaps[i] as Zap;
      if (time >= z.until || time < z.from) continue;
      if ((z.ax - hero.x) ** 2 + (z.az - hero.z) ** 2 > RANGE * RANGE) continue;
      const left = (z.until - time) / Math.max(0.01, z.until - z.from);
      const amount = Math.min(0.99, left * 1.3);
      if (z.mode >= 0) this.wire(z.mode, z.ax, z.az, z.bx, z.bz, z.color, 1, amount, z.seed);
      if (z.air < 0) continue;
      const code = z.air + (z.big ? NIB_OVER : 0) + amount;
      if (z.down) {
        const y = world.surface(z.ax, z.az) + DOWN_TALL;
        const tall = DOWN_TALL / DOWN_HALF;
        fx.along('nibbeam', z.ax, y, z.az, DOWN_HALF, tall, 0, Math.PI / 2, z.color, 1, z.seed, code);
        continue;
      }
      const dx = z.bx - z.ax;
      const dz = z.bz - z.az;
      const long = Math.sqrt(dx * dx + dz * dz);
      if (long < 0.2) continue;
      const half = z.big ? AIR_HALF_BIG : AIR_HALF;
      const y = (world.surface(z.ax, z.az) + world.surface(z.bx, z.bz)) / 2 + AIR_UP;
      const yaw = Math.atan2(dx, dz);
      const x = (z.ax + z.bx) / 2;
      fx.along('nibbeam', x, y, (z.az + z.bz) / 2, half, long / 2 / half, yaw, 0, z.color, 1, z.seed, code);
    }
    for (let i = 0; i < SPOTS; i++) {
      const s = this.spots[i] as Spot;
      if (time >= s.until) continue;
      const y = world.surface(s.x, s.z) + 0.08;
      const fade = Math.min(1, (s.until - time) / 0.5) * Math.min(1, (time - s.from) / 0.15);
      // A held ring is drawn at three quarters of its size.
      fx.put('ring', s.x, y, s.z, s.r * 1.3, 0, 1, s.color, s.alpha * fade, true, 0.4, POSE);
      fx.put('arc', s.x, y + 0.02, s.z, s.r, time * 5, 1, s.color, s.alpha * fade, true, 0.7, 0.3);
    }
  }

  private take(): Zap {
    const z = this.zaps[this.next] as Zap;
    this.next = (this.next + 1) % ZAPS;
    z.seed = (this.next * 0.137) % 1;
    return z;
  }
}
