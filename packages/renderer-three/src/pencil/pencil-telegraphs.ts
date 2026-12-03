// The telegraphs on the ground (docs/content/skill-effects.md §4.5): a `warnring`, a `warnlane` or a
// `warnfan` (the part of a circle ahead of the monster) counting down, and
// the `shock` when it resolves. A quill roll's lane has no shock: what is left of it stays drawn ahead of the hog
// until the run ends. A companion's charge (mmo.md §15.17) is such a runner's lane too, in the friendly `allylane`. Every record is made in the constructor, so a telegraph allocates nothing here. The countdown
// runs on the effects' clock, which stands still in a hit pause with the marks themselves.
import { FX_COLORS, FX_RESERVED, type FxOpts, type Particle, type PencilFx } from './pencil-fx';
import type { PencilEntity, Vec3 } from './pencil-types';

/** Telegraphs that can be live at once. One more drops the oldest. */
export const WARN_MAX = 16;
/** The smallest radius (a lane's length) drawn: a smaller one is lost on a phone. */
const MIN_SIZE = 1.5;
const RESOLVE_LIFE = 0.3;
/** How far along its countdown a runner's lane is drawn: hatched halfway in. */
const HELD_LANE = 0.5;
const RUN_ALPHA = 0.7;
/** The longest a runner's lane is kept, if its end is never told (s). */
const RUN_S = 2.5;
/** How far above its runner's feet a charge's lane lies, as a telegraph above the ground. */
const RUSH_LIFT = 0.08;

/** What a countdown is drawn as: the shapes of a Telegraph event (rb_sim_world `telegraph_shape`). */
export const WARN_CIRCLE = 0;
export const WARN_LANE = 1;
export const WARN_SECTOR = 2;

/** How `warnfan` and `shockfan` are told the radians a sector opens to each side (skill-glyphs.ts). */
const fanAspect = (open: number): number => 1 + open / 10;

/** How a countdown ends: with a shock, with nothing (the mover draws its own), or as a runner's lane. */
export const WARN_SHOCK = 0;
export const WARN_QUIET = 1;
export const WARN_RUN = 2;

/** One live telegraph. The book owns it: a listener reads it and keeps nothing. */
export interface Telegraph {
  used: boolean;
  due: number;
  order: number;
  /** The slot that sent it. */
  actor: number;
  boss: boolean;
  lane: boolean;
  /** The radians a sector opens to each side of its direction. 0: not a sector. */
  open: number;
  /** A WARN_ ending, and whether its runner is on its way. */
  end: number;
  running: boolean;
  /** A circle's or a sector's centre, or where a lane starts. */
  x: number;
  z: number;
  /** The height its marks lie at. */
  y: number;
  /** A circle's or a sector's radius, or a lane's length, as drawn. */
  size: number;
  /** How far a lane reaches to each side of its centre line: the special's hit width. 0 for the others. */
  half: number;
  /** A lane's or a sector's direction. */
  dirX: number;
  dirZ: number;
  /** The figure they turn with: the special's direction is its yaw, which is not on the event. */
  turn: PencilEntity | null;
  /** A charge: who will run the lane, which starts at it until it does, and what it points at, else (`toX`, `toZ`). */
  runner: PencilEntity | null;
  aimAt: PencilEntity | null;
  toX: number;
  toZ: number;
  /** A lane's mark, and the seconds its runner's lane is kept. */
  stroke: 'warnlane' | 'allylane';
  runFor: number;
  mark: Particle | null;
  /** The mark's seed: a pooled particle handed out again has another. */
  seed: number;
}

export class TelegraphBook {
  /** Told when a countdown ends. */
  onResolve: ((warn: Telegraph) => void) | null = null;
  private readonly all: Telegraph[] = [];
  private live = 0;
  private order = 0;
  private readonly opts: FxOpts = {};

  constructor() {
    for (let i = 0; i < WARN_MAX; i++) {
      this.all.push({
        used: false,
        due: 0,
        order: 0,
        actor: 0,
        boss: false,
        lane: false,
        open: 0,
        end: WARN_SHOCK,
        running: false,
        x: 0,
        z: 0,
        y: 0,
        size: 0,
        half: 0,
        dirX: 0,
        dirZ: 1,
        turn: null,
        runner: null,
        aimAt: null,
        toX: 0,
        toZ: 0,
        stroke: 'warnlane',
        runFor: RUN_S,
        mark: null,
        seed: 0,
      });
    }
  }

  /**
   * Draws a countdown of `seconds` on the ground at height `y`. `size` is a circle's or a sector's radius or a lane's
   * length. A lane reaches `half` metres to each side, a sector opens `half` radians to each. Both point along (`dirX`, `dirZ`), or along the yaw of `turn` while it counts down.
   */
  add(
    fx: PencilFx,
    actor: number,
    boss: boolean,
    x: number,
    y: number,
    z: number,
    shape: number,
    size: number,
    half: number,
    seconds: number,
    color: Vec3,
    dirX: number,
    dirZ: number,
    turn: PencilEntity | null,
  ): void {
    if (!(seconds > 0)) return;
    const w = this.free();
    w.used = true;
    this.live++;
    w.due = fx.casts.clock + seconds;
    w.order = this.order++;
    w.actor = actor;
    w.boss = boss;
    const lane = shape === WARN_LANE;
    const fan = shape === WARN_SECTOR;
    w.lane = lane;
    w.open = fan ? half : 0;
    w.end = WARN_SHOCK;
    w.running = false;
    w.x = x;
    w.z = z;
    w.y = y;
    w.size = Math.max(MIN_SIZE, size);
    w.half = lane ? half : 0;
    w.dirX = dirX;
    w.dirZ = dirZ;
    w.turn = lane || fan ? turn : null;
    const o = this.opts;
    o.color = color;
    o.size = lane ? w.half : w.size;
    o.aspect = lane ? w.size / 2 / w.half : fan ? fanAspect(half) : 1;
    o.life = seconds;
    o.ground = true;
    o.rot = 0;
    w.mark = fx.spawn(lane ? 'warnlane' : fan ? 'warnfan' : 'warnring', x, y, z, o, FX_RESERVED);
    w.seed = w.mark?.seed ?? 0;
    if (lane || fan) this.aim(w);
  }

  /**
   * A companion's charge: a lane `size` long and `half` to each side from `runner` toward `aimAt`, or else
   * (`toX`, `toZ`), that stays with it for `seconds` and is then run for `running` seconds. A `friendly` one is drawn
   * in its own style, a rival's as a telegraph.
   */
  rush(
    fx: PencilFx,
    actor: number,
    runner: PencilEntity,
    aimAt: PencilEntity | null,
    toX: number,
    toZ: number,
    size: number,
    half: number,
    seconds: number,
    running: number,
    friendly: boolean,
  ): void {
    const dx = (aimAt?.x ?? toX) - runner.x;
    const dz = (aimAt?.z ?? toZ) - runner.z;
    const len = Math.sqrt(dx * dx + dz * dz);
    const w = this.free();
    w.used = true;
    this.live++;
    w.due = fx.casts.clock + seconds;
    w.order = this.order++;
    w.actor = actor;
    w.boss = false;
    w.lane = true;
    w.open = 0;
    w.end = WARN_RUN;
    w.running = false;
    w.x = runner.x;
    w.z = runner.z;
    w.y = runner.y + RUSH_LIFT;
    w.size = Math.max(MIN_SIZE, size);
    w.half = half;
    w.dirX = len > 0.01 ? dx / len : -Math.sin(runner.yaw);
    w.dirZ = len > 0.01 ? dz / len : Math.cos(runner.yaw);
    w.turn = null;
    w.runner = runner;
    w.aimAt = aimAt;
    w.toX = toX;
    w.toZ = toZ;
    w.stroke = friendly ? 'allylane' : 'warnlane';
    w.runFor = running;
    const o = this.opts;
    o.color = friendly ? FX_COLORS.SKY : FX_COLORS.RED;
    o.size = w.half;
    o.aspect = w.size / 2 / w.half;
    o.life = seconds;
    o.ground = true;
    o.rot = 0;
    w.mark = fx.spawn(w.stroke, w.x, w.y, w.z, o, FX_RESERVED);
    w.seed = w.mark?.seed ?? 0;
    this.lay(w);
  }

  /** The latest countdown of `actor` ends as `end` says. */
  ends(actor: number, end: number): void {
    let last: Telegraph | null = null;
    for (let i = 0; i < WARN_MAX; i++) {
      const w = this.all[i] as Telegraph;
      if (w.used && w.actor === actor && (!last || w.order > last.order)) last = w;
    }
    if (last) last.end = end;
  }

  /** The sender is gone: its countdowns end without resolving. */
  cancel(actor: number): void {
    if (this.live === 0) return;
    for (let i = 0; i < WARN_MAX; i++) {
      const w = this.all[i] as Telegraph;
      if (w.used && w.actor === actor) this.drop(w);
    }
  }

  /** Turns the lanes and sectors and resolves what has come due. */
  step(fx: PencilFx): void {
    if (this.live === 0) return;
    for (let i = 0; i < WARN_MAX; i++) {
      const w = this.all[i] as Telegraph;
      if (!w.used) continue;
      if (w.due > fx.casts.clock) {
        if (w.running) this.run(w);
        else if (w.runner) this.follow(w);
        else if (w.turn) this.aim(w);
        continue;
      }
      if (w.running) {
        this.drop(w);
        continue;
      }
      if (w.runner) {
        // The charge sets off: from where it stands, down the lane as it was last drawn.
        this.follow(w);
        w.turn = w.runner;
        w.runner = null;
        this.start(fx, w);
        continue;
      }
      if (w.end !== WARN_SHOCK) {
        this.onResolve?.(w);
        if (w.end === WARN_RUN && w.turn) this.start(fx, w);
        else this.drop(w);
        continue;
      }
      const o = this.opts;
      o.color = FX_COLORS.INK;
      // A lane's shock is the lane's own box, a sector's stays in it.
      o.size = w.lane ? w.half : w.size;
      o.aspect = w.lane ? w.size / 2 / w.half : w.open > 0 ? fanAspect(w.open) : 1;
      o.life = RESOLVE_LIFE;
      o.ground = true;
      o.rot = Math.atan2(w.dirX, w.dirZ);
      // From the record: the pool may have taken the mark back in this same step.
      const mid = w.lane ? w.size / 2 : 0;
      const shock = w.open > 0 ? 'shockfan' : 'shock';
      fx.spawn(shock, w.x + w.dirX * mid, w.y, w.z + w.dirZ * mid, o, FX_RESERVED);
      this.onResolve?.(w);
      this.drop(w);
    }
  }

  clear(): void {
    for (let i = 0; i < WARN_MAX; i++) {
      const w = this.all[i] as Telegraph;
      w.used = false;
      w.mark = null;
      w.turn = null;
      w.runner = null;
      w.aimAt = null;
    }
    this.live = 0;
  }

  /** The countdown is over and the runner sets off: its lane, half hatched, until it is run. */
  private start(fx: PencilFx, w: Telegraph): void {
    // A friendly charge keeps its own pencil: its countdown's mark may be gone by now.
    const color =
      w.stroke === 'allylane' ? FX_COLORS.SKY : w.mark && w.mark.seed === w.seed ? w.mark.color : FX_COLORS.RED;
    if (w.mark && w.mark.seed === w.seed) w.mark.life = 1;
    const o = this.opts;
    o.color = color;
    o.size = w.half;
    o.aspect = w.size / 2 / w.half;
    o.alpha = RUN_ALPHA;
    o.life = w.runFor;
    o.ground = true;
    o.rot = Math.atan2(w.dirX, w.dirZ);
    w.mark = fx.spawn(w.stroke, w.x, w.y, w.z, o, FX_RESERVED);
    o.alpha = 1;
    if (w.mark) {
      w.mark.hold = true;
      w.mark.life = HELD_LANE;
    }
    w.seed = w.mark?.seed ?? 0;
    w.running = true;
    w.due = fx.casts.clock + w.runFor;
    this.run(w);
  }

  /** Lays the mark over what the runner has still to run: from its body to the lane's end. */
  private run(w: Telegraph): void {
    const e = w.turn;
    const mark = w.mark;
    if (!e || !mark || mark.seed !== w.seed) return;
    const went = Math.min(w.size, Math.max(0, (e.x - w.x) * w.dirX + (e.z - w.z) * w.dirZ));
    const mid = (w.size + went) / 2;
    mark.aspect = Math.max(0.1, (w.size - went) / 2 / w.half);
    mark.x = w.x + w.dirX * mid;
    mark.z = w.z + w.dirZ * mid;
  }

  /** Lays the mark along its direction: a lane's from its start, a sector's round its middle. */
  private aim(w: Telegraph): void {
    if (w.turn) {
      w.dirX = -Math.sin(w.turn.yaw);
      w.dirZ = Math.cos(w.turn.yaw);
    }
    const mark = w.mark;
    if (!mark || mark.seed !== w.seed) return;
    mark.rot = Math.atan2(w.dirX, w.dirZ);
    if (!w.lane) return;
    mark.x = w.x + (w.dirX * w.size) / 2;
    mark.z = w.z + (w.dirZ * w.size) / 2;
  }

  private drop(w: Telegraph): void {
    // Its life run out, the particle goes back to the pool at the next step.
    if (w.mark && w.mark.seed === w.seed) {
      w.mark.hold = false;
      w.mark.life = 1;
    }
    w.mark = null;
    w.turn = null;
    w.runner = null;
    w.aimAt = null;
    w.running = false;
    w.used = false;
    this.live--;
  }

  /** A record for a new countdown, the oldest given up when all are live; its lane is a monster's until said. */
  private free(): Telegraph {
    let w = this.all[0] as Telegraph;
    for (let i = 0; i < WARN_MAX; i++) {
      const c = this.all[i] as Telegraph;
      if (!c.used) {
        w = c;
        break;
      }
      if (c.order < w.order) w = c;
    }
    if (w.used) this.drop(w);
    w.stroke = 'warnlane';
    w.runFor = RUN_S;
    return w;
  }

  /** Before a charge its lane starts at the runner and points at its mark. */
  private follow(w: Telegraph): void {
    const e = w.runner;
    if (!e) return;
    const dx = (w.aimAt?.x ?? w.toX) - e.x;
    const dz = (w.aimAt?.z ?? w.toZ) - e.z;
    const len = Math.sqrt(dx * dx + dz * dz);
    w.x = e.x;
    w.z = e.z;
    if (len > 0.01) {
      w.dirX = dx / len;
      w.dirZ = dz / len;
    }
    this.lay(w);
  }

  /** Puts a lane's mark along its direction from its start. */
  private lay(w: Telegraph): void {
    const mark = w.mark;
    if (!mark || mark.seed !== w.seed) return;
    mark.rot = Math.atan2(w.dirX, w.dirZ);
    mark.x = w.x + (w.dirX * w.size) / 2;
    mark.z = w.z + (w.dirZ * w.size) / 2;
  }
}

/** Whether (x, z) is inside the telegraph as drawn. */
export function telegraphHolds(w: Telegraph, x: number, z: number): boolean {
  const dx = x - w.x;
  const dz = z - w.z;
  const along = dx * w.dirX + dz * w.dirZ;
  if (!w.lane) {
    const d2 = dx * dx + dz * dz;
    return d2 <= w.size * w.size && (w.open === 0 || along >= Math.cos(w.open) * Math.sqrt(d2));
  }
  return along >= 0 && along <= w.size && Math.abs(dx * w.dirZ - dz * w.dirX) <= w.half;
}
