// The two endgame props of brushwild-online (docs/specs/mmo.md §14.2, §14.3), drawn in the pencil
// style of the vendored props. They register after them, so their types are 33 and 34: the same
// ids as `PropId::TierStatue` and `PropId::RiftObelisk` in the Rust terrain, which owns their
// collision. Keep reach, height, collide, map and light equal to that table. Plain JavaScript:
// vendor/world/sites.js imports it, and scripts/check-terrain-parity.mjs loads that chain in node.
import { glsl } from './vendor/gfx/shaderlib.js';
import { registerProp } from './vendor/world/props.js';

/** A hooded stone figure on a stepped plinth with four tally notches, one per world tier. */
registerProp({
  id: 'tier_statue',
  reach: 1.0,
  height: 3.3,
  collide: 0.7,
  map: [0.9, 0.78, 0.4],
  glsl: glsl`
float sdf_tier_statue(vec3 q, Prop pr, out float mat) {
  float step1 = sdRoundBox(q - vec3(0.0, 0.14, 0.0), vec3(0.72, 0.14, 0.72), 0.04);
  float plinth = sdRoundBox(q - vec3(0.0, 0.72, 0.0), vec3(0.46, 0.46, 0.46), 0.05);
  float cap = sdRoundBox(q - vec3(0.0, 1.22, 0.0), vec3(0.56, 0.08, 0.56), 0.03);
  float base = min(step1, min(plinth, cap));
  float robe = sdTaper(q, vec3(0.0, 1.35, 0.0), vec3(0.0, 2.45, 0.0), 0.4, 0.2);
  float head = length(q - vec3(0.0, 2.73, 0.0)) - 0.21;
  float hood = sdConeUp(q - vec3(0.0, 2.72, -0.07), 0.25, 0.46);
  float arm = sdCapsule(q, vec3(0.16, 2.2, 0.14), vec3(0.34, 2.5, 0.4), 0.075);
  float figure = min(min(robe, head), min(hood, arm));
  float lamp = length(q - vec3(0.34, 2.68, 0.42)) - 0.11;
  float stone = min(base, figure);
  mat = lamp < stone ? 1.0 : 0.0;
  return min(stone, lamp) * 0.85;
}
void mat_tier_statue(vec3 q, float mat, Prop pr, inout Surf s) {
  if (mat > 0.5) { s.albedo = P_BUTTER; s.cover = 0.15; s.glow = 0.75; return; }
  float n = vnoise(q.xy * 3.5 + q.z * 2.7 + pr.seed * 6.0);
  s.albedo = mix(P_STONE, P_CLAY, 0.15 + 0.25 * n);
  s.cover = mix(0.48, 0.74, n);
  s.moss = q.y < 1.3 ? 0.4 : 0.0;
  float band = step(0.45, q.y) * step(q.y, 1.0) * step(0.4, q.z) * step(abs(q.x), 0.34);
  float notch = band * smoothstep(0.045, 0.02, abs(fract((q.x + 0.34) * 5.9) - 0.5) / 5.9);
  s.albedo = mix(s.albedo, P_MUSTARD, notch);
  s.cover = mix(s.cover, 0.95, notch);
  s.glow = notch * (0.25 + 0.45 * uNight);
  s.ink = penLine(abs(fract(q.y * 2.6) - 0.5) / 2.6) * 0.3 * step(q.y, 1.15);
}`,
});

/** A leaning tapered obelisk with a violet seam and a floating shard: the way into a rift. */
registerProp({
  id: 'rift_obelisk',
  reach: 0.9,
  height: 4.1,
  collide: 0.6,
  map: [0.62, 0.45, 0.95],
  light: { color: [0.62, 0.42, 1.0], radius: 7, y: 3.6, always: true },
  glsl: glsl`
float sdf_rift_obelisk(vec3 q, Prop pr, out float mat) {
  float base = min(sdCylinder(q, 0.82, 0.14), sdCylinder(q, 0.6, 0.28));
  float w = max(0.36 - 0.07 * q.y, 0.1);
  float shaft = sdRoundBox(q - vec3(0.0, 1.65, 0.0), vec3(w, 1.4, w), 0.04);
  float seam = sdBox(q - vec3(0.0, 1.65, 0.0), vec3(0.05, 1.46, w + 0.2));
  shaft = max(shaft, -seam) * 0.85;
  vec3 c = q - vec3(0.0, 3.6 + 0.1 * sin(uTime * 1.2 + pr.seed * 9.0), 0.0);
  c.xz = rot2(uTime * 0.6) * c.xz;
  float shard = (abs(c.x) + abs(c.y) * 0.6 + abs(c.z) - 0.3) * 0.55;
  float core = sdBox(q - vec3(0.0, 1.65, 0.0), vec3(0.04, 1.3, max(w - 0.1, 0.03)));
  float stone = min(base, shaft);
  float light = min(shard, core);
  mat = light < stone ? 1.0 : 0.0;
  return min(stone, light);
}
void mat_rift_obelisk(vec3 q, float mat, Prop pr, inout Surf s) {
  if (mat > 0.5) {
    s.albedo = mix(P_DUSK, P_ROSE, 0.35 + 0.25 * sin(uTime * 1.7 - q.y * 3.0));
    s.cover = 0.35; s.glow = 0.85;
    return;
  }
  float n = vnoise(q.xy * 4.0 + q.z * 3.0 + pr.seed * 3.0);
  s.albedo = mix(P_CHARCOAL, P_SLATE, 0.45 * n);
  s.cover = mix(0.62, 0.86, n);
  s.ink = penLine(abs(fract(vnoise(vec2(q.x + q.z, q.y) * 2.2) * 3.0) - 0.5) * 0.3) * 0.5;
}`,
});
