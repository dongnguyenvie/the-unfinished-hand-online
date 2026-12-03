// Beams over great drops (issue 192, docs/specs/client.md "Drop beams"): a tall pencil shaft over a legendary, unique
// or set item on the ground, tinted by its rarity and readable from far, and a short one over a rare. Nothing is
// spawned: PencilView puts one upright quad of the effect pass per beam after the particles every frame (PencilFx
// `upright`), straight from the drop figures it draws, so a beam ends the frame its drop is picked up or despawns and a
// frame allocates nothing. The shape joins the effect shader (no program of its own, nothing to warm).
import { RarityClass } from './gear/art';
import type { PencilFx } from './pencil-fx';
import type { PencilEntity, Vec3 } from './pencil-types';
import { registerFx } from './vendor/gfx/passes/fx.js';

export const BEAM_FX = ['pillar'] as const;

// uv is the quad, x across (-1..1) and y from the ground (-1) to the top (1); `vMore.y` its height over its width. A
// shaft that narrows and fades as it rises, two wobbly edges in the rarity's pencil, a pale core, and on a full beam
// hatching that climbs in steps (the pencil's twos) with a few ticks rising through it. A cheap beam (alpha below
// 0.75: Graphics Low) is the edges and a flat wash.
registerFx(
  'pillar',
  `
vec4 fx_pillar(vec2 uv, float life, float seed, vec4 col) {
  float asp = max(vMore.y, 1.0);
  float y = uv.y * 0.5 + 0.5;
  float step8 = floor(uTime * 8.0) / 8.0;
  float x = uv.x + 0.06 * sin(uv.y * asp * 0.55 + seed * 9.0 + step8 * 1.3);
  float wide = mix(0.7, 0.32, y);
  float d = abs(x) - wide;
  float fade = smoothstep(0.0, 0.025, y) * (1.0 - smoothstep(0.3, 1.0, y));
  float full = step(0.75, col.a);
  float pulse = 0.85 + 0.15 * sin(uTime * 2.6 + seed * 6.2832);
  vec2 q = vec2(x * 2.0, uv.y * asp - step8 * 1.6);
  float strokes = smoothstep(0.3, 0.5, 0.5 + 0.5 * sin(dot(q, vec2(0.7, 0.71)) * 9.0))
                * (0.6 + 0.4 * hash12(floor(q * vec2(1.0, 0.8)) + seed));
  float fill = body(d) * mix(0.32, 0.18 + 0.55 * strokes, full);
  vec2 tk = vec2(uv.x * 2.5, uv.y * asp * 0.5 - step8 * 2.0);
  float tick = step(0.82, hash12(floor(tk) + seed)) * step(abs(fract(tk.y) - 0.5), 0.32)
             * (1.0 - smoothstep(0.08, 0.16, abs(fract(tk.x) - 0.5))) * body(d) * full;
  float core = body(abs(x) - wide * 0.28) * 0.6;
  float rim = pen(d) + pen(abs(x + 0.05 * sin(uv.y * asp * 1.3 + seed * 4.0)) - wide * 0.8) * 0.35 * full;
  vec3 ink = col.rgb * 0.7;
  vec4 c = over(mark(ink, saturate(rim) * 0.9), mark(mix(col.rgb, FX_PAPER, 0.6), core));
  c = over(c, over(mark(col.rgb * 0.8, tick), mark(col.rgb, fill)));
  return c * fade * pulse;
}`,
  'reference',
);

/** The pencil of each rarity class's beam: rare mustard, legendary orange, unique gold, set green. */
const TINTS: readonly (Vec3 | null)[] = [
  null,
  null,
  [226 / 255, 176 / 255, 52 / 255],
  [232 / 255, 112 / 255, 50 / 255],
  [246 / 255, 196 / 255, 64 / 255],
  [96 / 255, 160 / 255, 84 / 255],
];
/** Half height and half width of a great drop's beam and a rare's (m), and the share a cheap one keeps. */
const TALL = 6.5;
const SHORT = 1.7;
const HALF_W = 0.34;
const RARE_W = 0.22;
const CHEAP = 0.75;
/** Beams farther than this from the camera's focus are left out (m); there are a few at most. */
const RANGE = 90;
const MAX_BEAMS = 24;

/** The minimap blip kind of a great drop (minimap.js): 7 legendary, 8 unique or set; -1 for any other figure. */
export function dropBlip(e: PencilEntity): number {
  if (e.archetype !== 'gear_item' || e.dead) return -1;
  return e.gear === RarityClass.legendary ? 7 : e.gear >= RarityClass.unique ? 8 : -1;
}

/**
 * Puts the beams of the drops in `entities` near (`fx`, `fz`) after `fx.write`. `cheap` draws the Graphics Low beam:
 * shorter, thinner and flat.
 */
export function putDropBeams(
  fx: PencilFx,
  entities: readonly PencilEntity[],
  fx0: number,
  fz0: number,
  cheap: boolean,
): void {
  let n = 0;
  for (let i = 0; i < entities.length && n < MAX_BEAMS; i++) {
    const e = entities[i] as PencilEntity;
    if (e.archetype !== 'gear_item' || e.dead || e.grow <= 0) continue;
    const tint = TINTS[e.gear];
    if (!tint) continue;
    const dx = e.x - fx0;
    const dz = e.z - fz0;
    if (dx * dx + dz * dz > RANGE * RANGE) continue;
    const great = e.gear >= RarityClass.legendary;
    const k = cheap ? CHEAP : 1;
    const h = (great ? TALL : SHORT) * k * e.grow;
    const w = (great ? HALF_W : RARE_W) * k;
    if (fx.upright('pillar', e.x, e.y + h, e.z, w, h / w, tint, cheap ? 0.7 : 1, e.seed)) n++;
  }
}
