// The ground rings under elites and bosses (issue 246): an ink halo with two rings and slow ticks for a boss, one thin
// small ring for an elite, in the pencils of their figures (entities.js). As with the drop beams (drop-beams.ts) nothing
// is spawned: PencilView puts one ground decal of the effect pass per ranked monster after the particles every frame
// (PencilFx `put`), so a ring ends the frame its monster dies and a frame allocates nothing. The shapes join the effect
// shader (no program of their own, nothing to warm), and every Graphics tier draws them.
import type { PencilFx } from './pencil-fx';
import type { PencilEntity } from './pencil-types';
import { BOSS_PENCIL, ELITE_PENCIL } from './vendor/gfx/passes/entities.js';
import { FX_CORE, registerFx } from './vendor/gfx/passes/fx.js';

export const RANK_FX = ['rank_elite', 'rank_boss'] as const;

registerFx(
  'rank_elite',
  `
vec4 fx_rank_elite(vec2 uv, float life, float seed, vec4 col) {
  float a = pen(wobbly(uv, seed) - 0.84) + pen(wobbly(uv, seed + 0.41) - 0.8) * 0.3;
  return mark(col.rgb * 0.82, saturate(a) * min(col.a, 1.0));
}`,
  FX_CORE,
);

// A soft halo inside a heavy double ring, with short strokes outside it that turn on the pencil's twos.
registerFx(
  'rank_boss',
  `
vec4 fx_rank_boss(vec2 uv, float life, float seed, vec4 col) {
  float r = wobbly(uv, seed);
  float ring = pen(r - 0.8) + pen(r - 0.775) + pen(wobbly(uv, seed + 0.5) - 0.69) * 0.7;
  float ang = atan(uv.y, uv.x) + floor(uTime * 6.0) * 0.05;
  float tick = (1.0 - step(0.07, abs(fract(ang * 2.2282) - 0.5))) * step(0.86, r) * step(r, 0.97);
  float halo = smoothstep(0.3, 0.76, r) * (1.0 - smoothstep(0.78, 0.86, r)) * (0.2 + 0.2 * hatch(uv, seed));
  return over(mark(col.rgb * 0.72, saturate(ring + tick) * min(col.a, 1.0)), mark(col.rgb, halo));
}`,
  FX_CORE,
);

/** Rings farther than this from the camera's focus are left out (m), and the most drawn in a frame. */
const RANGE = 60;
const MAX_RINGS = 32;
/** A burrowed monster (`extra` bit 2, variety-archetypes.js): no ring gives its place away. */
const BURROWED = 2;

/** Puts the rings of the elites and bosses in `entities` near (`fx0`, `fz0`) after `fx.write`. */
export function putRankRings(fx: PencilFx, entities: readonly PencilEntity[], fx0: number, fz0: number): void {
  let n = 0;
  for (let i = 0; i < entities.length && n < MAX_RINGS; i++) {
    const e = entities[i] as PencilEntity;
    if (e.kind !== 'monster' || e.rank < 1 || e.dead || e.grow <= 0 || (e.extra & BURROWED) !== 0) continue;
    const dx = e.x - fx0;
    const dz = e.z - fz0;
    if (dx * dx + dz * dz > RANGE * RANGE) continue;
    const boss = e.rank >= 2;
    // Wider than the target's mark (radius x 2.1 + 0.25, pencil-view.ts) on a boss, so both read.
    const body = e.radius * e.scale;
    const size = (boss ? body * 2.4 + 0.8 : body * 1.8 + 0.3) * e.grow;
    const color = boss ? BOSS_PENCIL : ELITE_PENCIL;
    if (fx.put(boss ? 'rank_boss' : 'rank_elite', e.x, e.y + 0.1, e.z, size, 0, 1, color, 1, true, e.seed)) n++;
  }
}
