// The mark on a foe whose guard is down for the player (mmo.md §15.16, "openings"): a mustard seam torn across it and
// held by three ink stitches, standing upright at its middle and facing the camera. It is no ground mark (the target
// ring, rank rings and telegraphs lie there) and no tally stroke. As with the rank rings nothing is spawned: the game
// puts one quad of the effect pass per open foe after the particles every frame (PencilFx `put`), so a mark ends the
// frame its opening does and a frame allocates nothing.
import type { PencilFx } from './pencil-fx';
import type { PencilEntity, Vec3 } from './pencil-types';
import { registerFx } from './vendor/gfx/passes/fx.js';

export const OPENING_FX = ['seam'] as const;

// The seam runs along a slant, wide in the middle and shut at its ends; a patch of paper under it keeps it readable on
// a dark figure.
registerFx(
  'seam',
  `
float omStitch(vec2 q, float at) {
  vec2 a = vec2(at - 0.13, -0.5), b = vec2(at + 0.13, 0.5);
  vec2 pa = q - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba))) - 0.065;
}
vec4 fx_seam(vec2 uv, float life, float seed, vec4 col) {
  vec2 q = vec2(0.766 * uv.x + 0.643 * uv.y, 0.766 * uv.y - 0.643 * uv.x);
  float wide = 0.3 * saturate(1.0 - q.x * q.x * 1.2);
  float slit = max(abs(q.y) - wide, abs(q.x) - 0.92);
  float stitches = min(omStitch(q, -0.42), min(omStitch(q, 0.0), omStitch(q, 0.42)));
  float under = max(abs(q.y) - wide - 0.12, abs(q.x) - 0.98);
  vec4 c = mark(FX_PAPER, body(min(under, stitches - 0.06)) * 0.85);
  c = over(mark(col.rgb, body(slit)), c);
  c = over(mark(FX_INK * 0.7, pen(slit) * 0.95), c);
  c = over(mark(FX_INK * 0.55, body(stitches)), c);
  return c * min(col.a, 1.0);
}`,
  'reference',
);

/** The seam's pencil (`FX_COLORS.MUSTARD`; pencil-fx.ts imports this file, so it is not read from there). */
const MUSTARD: Vec3 = [226 / 255, 176 / 255, 52 / 255];
/** The mark's half size in metres, by the figure under it. */
const MIN_HALF = 0.23;
const MAX_HALF = 0.36;
/** How far up a figure it sits, of its height. */
const AT_HEIGHT = 0.62;

/**
 * Puts the mark on `e` after `fx.write`, `grow` times its size. `cam` is the camera's position: the mark is drawn that
 * way out of the figure, so the figure never hides it. False when the list is full.
 */
export function putOpeningMark(fx: PencilFx, cam: Vec3, e: PencilEntity, grow: number): boolean {
  const scale = e.scale * e.grow;
  const body = e.radius * scale;
  const half = Math.min(MAX_HALF, Math.max(MIN_HALF, body * 0.45));
  const y = e.y + e.lift + e.height * scale * AT_HEIGHT;
  const dx = cam[0] - e.x;
  const dy = cam[1] - y;
  const dz = cam[2] - e.z;
  // Not Math.hypot, which allocates in V8.
  const k = (body + 0.35) / Math.max(1, Math.sqrt(dx * dx + dy * dy + dz * dz));
  return fx.put('seam', e.x + dx * k, y + dy * k, e.z + dz * k, half * grow, 0, 1, MUSTARD, 1, false, e.seed);
}
