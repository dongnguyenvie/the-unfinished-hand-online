// What the drawn moves share (pencil-moves.ts, horned-warden-moves.ts, strike-moves.ts).
import type { FxOpts } from './pencil-fx';
import type { PencilEntity, Vec3 } from './pencil-types';

export const PAPER_DUST: Vec3 = [222 / 255, 206 / 255, 176 / 255];
export const GRAPHITE: Vec3 = [70 / 255, 62 / 255, 60 / 255];

/** A Special event's `value` (rb_sim_content `SpecialKind`). */
export const SPECIAL_CHARGE = 1;
export const SPECIAL_CLOUD = 2;
export const SPECIAL_SHOT = 3;
export const SPECIAL_SLAM = 4;
/** The wire's action of a monster in its special. */
export const ACTION_SPECIAL = 3;
/** The wire's action may trail its event by this much (s). */
export const GRACE = 0.35;
/** Below this speed (m/s) a runner has stopped, once it has been that slow for `STOP_S`. */
export const STOPPED = 3;
export const STOP_S = 0.07;

export function pose(e: PencilEntity, id: number, k: number): void {
  e.action = id;
  e.actionT = k;
}

export function reset(o: FxOpts): void {
  o.size = 0.1;
  o.life = 0.5;
  o.color = PAPER_DUST;
  o.alpha = 1;
  o.vx = 0;
  o.vy = 0;
  o.vz = 0;
  o.grow = 0;
  o.gravity = 0;
  o.drag = 0;
  o.rot = 0;
  o.spin = 0;
  o.ground = false;
  o.aspect = 1;
  o.follow = null;
  o.dy = 0;
}
