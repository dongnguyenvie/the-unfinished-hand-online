// Running one way while facing another (docs/content/skill-effects.md §4.13): a humanoid's legs follow the way it moves. A
// figure's `way` is the angle from its facing to its movement; the humanoid shader reads it from the unused bits 256 to
// 8192 of `eSpare` (vendor/gfx/archetypes/humanoid.js, `wayOf`) and swings the feet along it. Aside and backward the
// steps are shorter, so the walk phase has to run faster by the same factor (`strideCadence`): a planted foot then
// keeps the pace it has running forward.
const TAU = Math.PI * 2;

/** The directions told apart: 5.6 degrees each, 0 the facing itself. */
export const WAY_STEPS = 64;
/** What one step is worth in `eSpare`, and the bits the directions take. */
export const WAY_UNIT = 256;
export const WAY_MASK = (WAY_STEPS - 1) * WAY_UNIT;
/** How much faster the steps come sideways and backward. */
export const CADENCE_SIDE = 0.4;
export const CADENCE_BACK = 0.25;

/** The walk phase's speed against a run straight ahead, for a figure moving `way` radians off its facing. */
export function strideCadence(way: number): number {
  return 1 + CADENCE_SIDE * Math.abs(Math.sin(way)) + CADENCE_BACK * Math.max(0, -Math.cos(way));
}

/**
 * The `way` of a step `(stepX, stepZ)` on the ground by a figure turned `yaw`. A figure at `yaw` faces
 * `(-sin yaw, cos yaw)` (entities.js turns the world into it by `rot2(yaw)`), so the yaw is added to the step's
 * `atan2(x, z)`, not taken from it. Any turn of it may come back: `turnBetween` and `wayBits` take it whole.
 */
export function wayOfStep(stepX: number, stepZ: number, yaw: number): number {
  return Math.atan2(stepX, stepZ) + yaw;
}

/** `way` as the bits of `eSpare`. */
export function wayBits(way: number): number {
  return (Math.round((way / TAU) * WAY_STEPS) & (WAY_STEPS - 1)) * WAY_UNIT;
}

/** `to` seen from `from`, both radians: from -pi to pi. */
export function turnBetween(from: number, to: number): number {
  const d = (to - from) % TAU;
  return d > Math.PI ? d - TAU : d < -Math.PI ? d + TAU : d;
}
