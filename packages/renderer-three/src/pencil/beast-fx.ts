// The Ink-Drake's spit (docs/content/skill-effects.md §4.8): the drop, and the pool of wet ink it leaves, flat on the
// ground. The pool's rim is where it hurts, so its size is the hazard's radius.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const BEAST_FX = ['inkpool', 'inkdrop'] as const;

// It runs out from the middle in a tenth of a second, lies wet with two lit strokes that drift, and in its last fifth
// dries from the middle outwards: the rim is whole to the end.
registerFx(
  'inkpool',
  `
vec4 fx_inkpool(vec2 uv, float life, float seed, vec4 col) {
  float t = life * vMore.z, r = length(uv), ang = atan(uv.y, uv.x);
  float out1 = smoothstep(0.0, 0.14, t);
  // Lobes of the spill, inside the rim.
  float lobe = 0.86 + 0.05 * sin(ang * 5.0 + seed * 30.0) + 0.04 * sin(ang * 9.0 - seed * 17.0);
  float wet = body(r - lobe * out1);
  float dry = smoothstep(0.8, 1.0, life);
  float grain = hash12(floor(uv * 26.0) + floor(seed * 31.0));
  float fill = wet * mix(0.62, 0.62 * step(dry, grain), step(0.001, dry));
  float turn = floor(uTime * 4.0) * 0.12;
  float ring1 = abs(fract(r * 2.6 - turn) - 0.5) / 2.6;
  float gleam = step(ring1, 0.012 + 0.5 * gPx) * step(0.35, sin(ang * 2.0 + seed * 20.0 + r * 3.0)) * step(r, 0.74) * (1.0 - dry);
  float rim = step(0.955, r) * step(r, 0.995);
  vec4 c = mark(col.rgb * 0.75, fill);
  c = over(mark(vec3(0.70, 0.80, 0.82), gleam * 0.7 * out1), c);
  return over(mark(col.rgb * 0.5, rim * 0.9), c) * min(col.a, 1.0);
}`,
  'monsters',
);

// A fat drop that wobbles in the air, with one wet glint.
registerFx(
  'inkdrop',
  `
vec4 fx_inkdrop(vec2 uv, float life, float seed, vec4 col) {
  float ang = atan(uv.y, uv.x);
  float beat = floor(uTime * 12.0) * 1.7;
  float d = length(uv) - 0.72 - 0.1 * sin(ang * 2.0 + beat + seed * 20.0) - 0.05 * sin(ang * 3.0 - beat);
  float glint = body(length((uv - vec2(-0.24, 0.28)) * vec2(1.0, 1.5)) - 0.15);
  return over(mark(vec3(0.70, 0.80, 0.82), glint), mark(col.rgb * 0.75, body(d))) * min(col.a, 1.0);
}`,
  'monsters',
);
