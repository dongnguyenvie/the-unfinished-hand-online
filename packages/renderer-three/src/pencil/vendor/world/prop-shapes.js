// Vendored from procedural-rpg src/world/props.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md).
//
// brushwild-online: the shapes (signed distances) of the props in props.js and, the last two, in endgame-props.js. The
// game draws the baked meshes (mesh-props/), so only `pnpm bake:props` (apps/web/src/dev/bake-props.ts) imports this
// file: it must not reach the shipped bundle. A prop is its shape here and its paint (`mat_*`) in its registry entry.
import { glsl, registerChunk } from '../gfx/shaderlib.js';
import { PROPS } from './props.js';
import '../../endgame-props.js';

export const SHAPES = {
  tree: glsl`
float sdf_tree(vec3 q, Prop pr, out float mat) {
  q.xz += 0.035 * sin(uTime * 1.2 + pr.seed * 30.0) * max(q.y - 1.2, 0.0) * vec2(0.8, 0.5);
  float trunk = sdTaper(q, vec3(0.0), vec3(0.06, 2.3, 0.02), 0.2, 0.1);
  float bound = length(q - vec3(0.0, 3.0, 0.0)) - 1.75;
  if (bound > 0.7) { mat = trunk < bound ? 0.0 : 1.0; return min(trunk, bound); }
  vec3 w = vec3(pr.seed - 0.5, 0.0, fract(pr.seed * 7.3) - 0.5) * 0.3;
  float can = length(q - vec3(0.0, 3.0, 0.0)) - 1.05;
  can = smin(can, length(q - vec3(0.66, 2.5, 0.3) - w) - 0.78, 0.16);
  can = smin(can, length(q - vec3(-0.6, 2.6, -0.4) + w) - 0.76, 0.16);
  can = smin(can, length(q - vec3(-0.15, 2.45, 0.74) - w.zyx) - 0.68, 0.16);
  can = smin(can, length(q - vec3(0.2, 3.75, -0.2) + w.zyx) - 0.66, 0.16);
  can += 0.06 * sin(q.x * 4.7 + pr.seed * 17.0) * sin(q.y * 5.1) * sin(q.z * 4.9 + 1.3);
  can += 0.022 * sin(q.x * 10.3 + 2.0) * sin(q.y * 9.1 + pr.seed * 9.0) * sin(q.z * 9.7);
  mat = trunk < can ? 0.0 : 1.0;
  return min(trunk, can) * 0.7;
}`,
  pine: glsl`
float sdf_pine(vec3 q, Prop pr, out float mat) {
  q.xz += 0.02 * sin(uTime * 1.1 + pr.seed * 30.0) * max(q.y - 1.0, 0.0) * vec2(0.7, 0.4);
  float trunk = sdCylinder(q, 0.15, 1.6);
  float fr = 0.07 * sin(q.x * 5.0 + pr.seed * 20.0) * sin(q.z * 5.0 + q.y * 2.0);
  float c1 = sdConeUp(q - vec3(0.0, 0.9, 0.0), 1.3 + fr, 2.3);
  float c2 = sdConeUp(q - vec3(0.0, 2.3, 0.0), 1.05 + fr, 2.1);
  float c3 = sdConeUp(q - vec3(0.0, 3.6, 0.0), 0.75 + fr, 2.0);
  float can = min(c1, min(c2, c3)) - 0.05;
  mat = trunk < can ? 0.0 : 1.0;
  return min(trunk, can) * 0.82;
}`,
  bush: glsl`
float sdf_bush(vec3 q, Prop pr, out float mat) {
  mat = 1.0;
  q.xz += 0.02 * sin(uTime * 1.6 + pr.seed * 30.0) * q.y;
  float d = length(q - vec3(0.0, 0.42, 0.0)) - 0.6;
  d = smin(d, length(q - vec3(0.48, 0.33, 0.15)) - 0.44, 0.2);
  d = smin(d, length(q - vec3(-0.4, 0.36, -0.25)) - 0.48, 0.2);
  d += 0.04 * sin(q.x * 7.0 + pr.seed * 9.0) * sin(q.y * 7.5) * sin(q.z * 6.5);
  return d * 0.82;
}`,
  palm: glsl`
float sdf_palm(vec3 q, Prop pr, out float mat) {
  vec3 b = vec3(0.22, 1.6, 0.0), c = vec3(0.55, 3.1, 0.0);
  float trunk = min(sdTaper(q, vec3(0.0), b, 0.17, 0.12), sdTaper(q, b, c, 0.12, 0.09));
  vec3 h = q - c;
  h.xz -= 0.04 * sin(uTime * 1.3 + pr.seed * 30.0);
  float bound = length(h) - 1.2;
  if (bound > 0.6) { mat = 0.0; return min(trunk, bound); }
  float sec = TAU / 7.0;
  float a = mod(atan(h.z, h.x) + sec * 0.5, sec) - sec * 0.5;
  float r = length(h.xz);
  vec3 f = vec3(r * cos(a), h.y, r * sin(a));
  float droop = 0.35 * f.x - 0.48 * f.x * f.x;
  vec3 g = vec3(f.x - 0.57, f.y - droop, f.z);
  float frond = sdRoundBox(g, vec3(0.55, 0.025, 0.17 * (1.0 - 0.75 * abs(g.x) / 0.55) + 0.03), 0.02) * 0.6;
  float nuts = length(h - vec3(0.0, -0.12, 0.0)) - 0.17;
  mat = trunk < min(frond, nuts) ? 0.0 : (frond < nuts ? 1.0 : 2.0);
  return min(trunk, min(frond, nuts));
}`,
  mushroom: glsl`
float sdf_mushroom(vec3 q, Prop pr, out float mat) {
  float stem = sdTaper(q, vec3(0.0), vec3(0.04, 0.72, 0.0), 0.14, 0.09);
  vec3 c = q - vec3(0.04, 0.7, 0.0);
  float cap = max(length(c * vec3(1.0, 1.55, 1.0)) - 0.6, -c.y - 0.03) * 0.65;
  vec3 c2 = q - vec3(-0.42, 0.3, 0.3);
  float small = min(sdCapsule(q, vec3(-0.4, 0.0, 0.28), vec3(-0.42, 0.3, 0.3), 0.06),
                    max(length(c2 * vec3(1.0, 1.5, 1.0)) - 0.26, -c2.y - 0.02) * 0.65);
  float caps = min(cap, small);
  mat = stem < caps ? 0.0 : 1.0;
  return min(stem, caps);
}`,
  rock: glsl`
const vec3 ROCK_N[5] = vec3[5](vec3(0.83, 0.52, 0.21), vec3(-0.61, 0.61, 0.51), vec3(0.1, 0.7, -0.71),
                              vec3(-0.5, 0.31, -0.81), vec3(0.3, 0.9, 0.31));
float rockBody(vec3 c, float r, float seed) {
  float d = length(c * vec3(1.0, 1.2, 1.0)) - r;
  for (int i = 0; i < 5; i++) d = max(d, dot(c, ROCK_N[i]) - r * (0.62 + 0.25 * fract(seed * (7.0 + float(i) * 3.3))));
  return d - 0.04;
}
float sdf_rock(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  float d = rockBody(q - vec3(0.0, 0.3, 0.0), 0.95, pr.seed);
  vec3 c2 = q - vec3(0.75, 0.1, 0.35);
  c2.xz = c2.zx;
  return min(d, rockBody(c2, 0.45, pr.seed + 0.37)) * 0.9;
}`,
  crystal: glsl`
float crystalShard(vec3 q, float r, float h) {
  float hx = max(abs(q.x) * 0.866 + abs(q.z) * 0.5, abs(q.z));
  float d = max(hx - r, -q.y);
  return max(d, (q.y - h) * 0.55 + hx * 0.85) * 0.8;
}
float sdf_crystal(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  float d = crystalShard(q, 0.26, 1.9);
  vec3 a = q; a.xy = rot2(0.5) * a.xy;
  d = min(d, crystalShard(a - vec3(0.12, 0.0, 0.1), 0.18, 1.3));
  vec3 b = q; b.zy = rot2(-0.6) * b.zy; b.xy = rot2(-0.35) * b.xy;
  d = min(d, crystalShard(b - vec3(-0.1, 0.0, -0.05), 0.16, 1.15));
  return d;
}`,
  stone: glsl`
float sdf_stone(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  q.xy = rot2(0.06 * (pr.seed - 0.5) * 4.0) * q.xy;
  float w = 0.42 - 0.06 * q.y;
  return sdRoundBox(q - vec3(0.0, 1.2, 0.0), vec3(w, 1.25, 0.22), 0.1) * 0.9;
}`,
  house: glsl`
float sdf_house(vec3 q, Prop pr, out float mat) {
  float body = sdBox(q - vec3(0.0, 1.25, 0.0), vec3(2.2, 1.25, 1.7));
  vec2 rz = vec2(abs(q.z), q.y);
  float side = dot(rz - vec2(2.15, 2.3), vec2(0.572, 0.82));
  float roof = max(max(side, 2.3 - q.y), abs(q.x) - 2.5);
  float gable = max(max(side + 0.22, 2.3 - q.y), abs(q.x) - 2.2);
  float chim = sdBox(q - vec3(1.25, 3.5, 0.7), vec3(0.27, 0.75, 0.27));
  float walls = min(body, gable);
  float step_ = sdBox(q - vec3(0.0, 0.08, 1.9), vec3(0.6, 0.08, 0.25));
  mat = 0.0;
  float d = walls;
  if (roof < d) { d = roof; mat = 1.0; }
  if (chim < d) { d = chim; mat = 2.0; }
  if (step_ < d) { d = step_; mat = 2.0; }
  return d;
}`,
  lamp: glsl`
float sdf_lamp(vec3 q, Prop pr, out float mat) {
  float post = min(sdCylinder(q, 0.055, 2.35), sdCylinder(q, 0.13, 0.25));
  float glass = sdRoundBox(q - vec3(0.0, 2.55, 0.0), vec3(0.15, 0.2, 0.15), 0.04);
  float cap = sdConeUp(q - vec3(0.0, 2.74, 0.0), 0.27, 0.22);
  float iron = min(post, cap);
  mat = glass < iron ? 1.0 : 0.0;
  return min(iron, glass);
}`,
  waystone: glsl`
float sdf_waystone(vec3 q, Prop pr, out float mat) {
  float base = min(sdCylinder(q, 1.05, 0.16), sdCylinder(q, 0.75, 0.32));
  float w = 0.4 - 0.065 * q.y;
  float mono = sdRoundBox(q - vec3(0.0, 1.7, 0.0), vec3(w, 1.45, w * 0.72), 0.06) * 0.9;
  float orb = length(q - vec3(0.0, 3.55 + 0.08 * sin(uTime * 1.4), 0.0)) - 0.2;
  float stone = min(base, mono);
  mat = orb < stone ? 1.0 : 0.0;
  return min(stone, orb);
}`,
  stall: glsl`
float sdf_stall(vec3 q, Prop pr, out float mat) {
  float counter = sdBox(q - vec3(0.0, 0.5, 0.0), vec3(1.2, 0.5, 0.55));
  vec3 a = vec3(abs(q.x) - 1.18, q.y, abs(q.z) - 0.55);
  float posts = sdCylinder(a, 0.05, 2.1);
  vec3 r = q - vec3(0.0, 2.2, 0.15);
  r.zy = rot2(0.28) * r.zy;
  float awn = sdBox(r, vec3(1.4, 0.035, 0.95));
  float goods = length(vec3(mod(q.x + 0.3, 0.6) - 0.3, q.y - 1.08, q.z)) - 0.15;
  goods = max(goods, abs(q.x) - 1.1);
  float wood = min(counter, posts);
  mat = 0.0;
  float d = wood;
  if (awn < d) { d = awn; mat = 1.0; }
  if (goods < d) { d = goods; mat = 2.0; }
  return d;
}`,
  well: glsl`
float sdf_well(vec3 q, Prop pr, out float mat) {
  float ring = max(sdCylinder(q, 0.78, 0.7), -(length(q.xz) - 0.56));
  float water = sdCylinder(q, 0.6, 0.45);
  vec3 a = vec3(abs(q.x) - 0.7, q.y, q.z);
  float posts = sdCylinder(a, 0.06, 1.9);
  float roof = sdConeUp(q - vec3(0.0, 1.85, 0.0), 1.05, 0.62);
  mat = 0.0;
  float d = ring;
  if (posts < d) { d = posts; mat = 1.0; }
  if (roof < d) { d = roof; mat = 2.0; }
  if (water < d) { d = water; mat = 3.0; }
  return d;
}`,
  birch: glsl`
float sdf_birch(vec3 q, Prop pr, out float mat) {
  q.xz += 0.03 * sin(uTime * 1.3 + pr.seed * 30.0) * max(q.y - 1.5, 0.0) * vec2(0.8, 0.5);
  float trunk = sdTaper(q, vec3(0.0), vec3(0.16 * (pr.seed - 0.5), 3.6, 0.0), 0.11, 0.05);
  float bound = length(q - vec3(0.0, 3.5, 0.0)) - 1.4;
  if (bound > 0.6) { mat = trunk < bound ? 0.0 : 1.0; return min(trunk, bound); }
  float can = length((q - vec3(0.0, 3.9, 0.0)) * vec3(1.0, 0.8, 1.0)) - 0.76;
  can = smin(can, length(q - vec3(0.5, 3.2, 0.2)) - 0.55, 0.14);
  can = smin(can, length(q - vec3(-0.45, 3.35, -0.3)) - 0.53, 0.14);
  can = smin(can, length(q - vec3(-0.1, 2.85, 0.5)) - 0.45, 0.14);
  can += 0.04 * sin(q.x * 6.0 + pr.seed * 17.0) * sin(q.y * 6.3) * sin(q.z * 5.9);
  mat = trunk < can ? 0.0 : 1.0;
  return min(trunk, can) * 0.75;
}`,
  willow: glsl`
float sdf_willow(vec3 q, Prop pr, out float mat) {
  float trunk = sdTaper(q, vec3(0.0), vec3(0.1, 2.0, 0.05), 0.24, 0.14);
  vec3 c = q - vec3(0.0, 2.3, 0.0);
  c.xz += 0.04 * sin(uTime * 1.1 + pr.seed * 30.0 + q.y * 1.5) * max(2.3 - q.y, 0.0);
  float dome = length(c * vec3(1.0, 0.82, 1.0)) - 1.55;
  float hollow = length((c + vec3(0.0, 0.5, 0.0)) * vec3(1.0, 0.7, 1.0)) - 1.25;
  float can = max(max(dome, -hollow), 0.55 - q.y);
  can += 0.07 * sin(atan(c.z, c.x) * 9.0 + pr.seed * 20.0) * smoothstep(1.6, 0.6, q.y);
  mat = trunk < can ? 0.0 : 1.0;
  return min(trunk, can) * 0.7;
}`,
  deadtree: glsl`
float sdf_deadtree(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  float d = sdTaper(q, vec3(0.0), vec3(0.1, 2.4, 0.0), 0.2, 0.09);
  d = min(d, sdTaper(q, vec3(0.06, 1.5, 0.0), vec3(0.9, 2.6, 0.2), 0.08, 0.03));
  d = min(d, sdTaper(q, vec3(0.05, 1.9, 0.0), vec3(-0.75, 2.9, -0.25), 0.07, 0.03));
  d = min(d, sdTaper(q, vec3(0.1, 2.4, 0.0), vec3(0.25, 3.4, 0.45), 0.06, 0.02));
  d = min(d, sdTaper(q, vec3(0.6, 2.25, 0.13), vec3(1.05, 2.3, -0.3), 0.04, 0.02));
  return d;
}`,
  reeds: glsl`
float sdf_reeds(vec3 q, Prop pr, out float mat) {
  float sec = TAU / 5.0;
  float k = floor(atan(q.z, q.x) / sec + 0.5);
  float ca = k * sec;
  float h = 1.1 + 0.5 * fract(sin(k * 12.9898 + pr.seed * 78.233) * 43758.5453);
  vec3 root = vec3(cos(ca) * 0.26, 0.0, sin(ca) * 0.26);
  vec3 top = vec3(root.x * 1.7 + 0.05 * sin(uTime * 1.8 + pr.seed * 30.0 + k), h, root.z * 1.7);
  float stem = sdCapsule(q, root, top, 0.026);
  float head = sdCapsule(q, mix(root, top, 0.72), mix(root, top, 0.94), 0.058);
  mat = head < stem ? 1.0 : 0.0;
  return min(stem, head) * 0.8;
}`,
  bigcap: glsl`
float sdf_bigcap(vec3 q, Prop pr, out float mat) {
  float lean = 0.24 * (pr.seed - 0.5);
  float stem = sdTaper(q, vec3(0.0), vec3(lean, 2.7, 0.0), 0.3, 0.2);
  vec3 c = q - vec3(lean, 2.7, 0.0);
  float bound = length(c) - 1.72;
  if (bound > 0.6) { mat = stem < bound ? 0.0 : 1.0; return min(stem, bound); }
  float cap = max(length(c * vec3(1.0, 1.7, 1.0)) - 1.6, -c.y - 0.05) * 0.58;
  mat = stem < cap ? 0.0 : 1.0;
  return min(stem, cap);
}`,
  stump: glsl`
float sdf_stump(vec3 q, Prop pr, out float mat) {
  float d = sdCylinder(q, 0.34 + 0.04 * sin(atan(q.z, q.x) * 5.0 + pr.seed * 9.0), 0.42);
  float root = sdTaper(vec3(abs(q.x), q.y, abs(q.z)), vec3(0.24, 0.14, 0.24), vec3(0.5, 0.0, 0.5), 0.09, 0.04);
  mat = (q.y > 0.4 && d < root) ? 1.0 : 0.0;
  return min(d, root) * 0.85;
}`,
  cairn: glsl`
float sdf_cairn(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  float d = rockBody(q - vec3(0.0, 0.28, 0.0), 0.55, pr.seed);
  vec3 b = q - vec3(0.05, 0.75, 0.0);
  b.xz = b.zx;
  d = min(d, rockBody(b, 0.38, pr.seed + 0.3));
  d = min(d, rockBody(q - vec3(-0.03, 1.12, 0.04), 0.24, pr.seed + 0.6));
  return d * 0.9;
}`,
  chest: glsl`
float sdf_chest(vec3 q, Prop pr, out float mat) {
  float box = sdRoundBox(q - vec3(0.0, 0.3, 0.0), vec3(0.52, 0.29, 0.36), 0.03);
  vec3 l = q - vec3(0.0, 0.58, 0.0);
  if (pr.pal > 0.5) { l = q - vec3(0.0, 0.58, -0.36); l.yz = rot2(1.3) * l.yz; l.z -= 0.36; }
  float lid = max(max(length(l.yz * vec2(1.0, 0.86)) - 0.31, -l.y), abs(l.x) - 0.54);
  float latch = sdRoundBox(q - vec3(0.0, 0.5, 0.38), vec3(0.07, 0.1, 0.03), 0.012);
  float d = min(box, lid);
  mat = latch < d ? 2.0 : (lid < box ? 1.0 : 0.0);
  return min(d, latch) * 0.9;
}`,
  beacon: glsl`
float sdf_beacon(vec3 q, Prop pr, out float mat) {
  float tower = sdTaper(q, vec3(0.0, 0.0, 0.0), vec3(0.0, 7.3, 0.0), 1.2, 0.82);
  float gallery = sdCylinder(q - vec3(0.0, 7.2, 0.0), 1.2, 0.28);
  float bowl = sdCylinder(q - vec3(0.0, 7.48, 0.0), 0.55, 0.32);
  float fire = sdEllipsoid(q - vec3(0.0, 8.35, 0.0), vec3(0.42, 0.66, 0.42));
  float stone = min(tower, min(gallery, bowl));
  mat = fire < stone ? 1.0 : 0.0;
  return min(stone, fire) * 0.85;
}`,
  haystack: glsl`
float sdf_haystack(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  return max(sdEllipsoid(q - vec3(0.0, 0.5, 0.0), vec3(0.95, 0.92, 0.95)), -q.y);
}`,
  fence: glsl`
float sdf_fence(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  float posts = min(sdCylinder(vec3(abs(q.x) - 1.1, q.y, q.z), 0.07, 1.0), sdCylinder(q, 0.07, 0.95));
  float rails = min(sdBox(q - vec3(0.0, 0.75, 0.0), vec3(1.2, 0.05, 0.03)), sdBox(q - vec3(0.0, 0.4, 0.0), vec3(1.2, 0.05, 0.03)));
  return min(posts, rails);
}`,
  scarecrow: glsl`
float sdf_scarecrow(vec3 q, Prop pr, out float mat) {
  float pole = min(sdCylinder(q, 0.05, 1.9), sdCapsule(q, vec3(-0.75, 1.35, 0.0), vec3(0.75, 1.35, 0.0), 0.045));
  float shirt = min(sdRoundBox(q - vec3(0.0, 1.12, 0.0), vec3(0.3, 0.36, 0.13), 0.08), sdCapsule(q, vec3(-0.62, 1.35, 0.0), vec3(0.62, 1.35, 0.0), 0.1));
  float head = length(q - vec3(0.0, 1.78, 0.0)) - 0.2;
  float hat = min(sdCylinder(q - vec3(0.0, 1.9, 0.0), 0.36, 0.035), sdConeUp(q - vec3(0.0, 1.9, 0.0), 0.2, 0.3));
  mat = 0.0;
  float d = pole;
  if (shirt < d) { d = shirt; mat = 1.0; }
  if (head < d) { d = head; mat = 2.0; }
  if (hat < d) { d = hat; mat = 3.0; }
  return d;
}`,
  windmill: glsl`
float sdf_windmill(vec3 q, Prop pr, out float mat) {
  float tower = max(sdTaper(q, vec3(0.0), vec3(0.0, 4.2, 0.0), 1.05, 0.7), q.y - 4.2);
  float cap = sdConeUp(q - vec3(0.0, 4.2, 0.0), 0.86, 0.9);
  vec3 h = q - vec3(0.0, 3.9, 0.9);
  h.xy = rot2(floor(uTime * 12.0) / 12.0 * 0.55 + pr.seed * 6.0) * h.xy;
  h.xy = abs(h.xy);
  if (h.y > h.x) h.xy = h.yx;
  float sails = min(sdBox(h - vec3(1.25, 0.15, 0.0), vec3(0.92, 0.2, 0.025)), sdBox(h - vec3(1.1, 0.0, 0.0), vec3(1.15, 0.035, 0.035)));
  sails = min(sails, sdCapsule(q, vec3(0.0, 3.9, 0.6), vec3(0.0, 3.9, 0.98), 0.09));
  mat = 0.0;
  float d = tower;
  if (cap < d) { d = cap; mat = 1.0; }
  if (sails < d) { d = sails; mat = 2.0; }
  return d * 0.85;
}`,
  tent: glsl`
float sdf_tent(vec3 q, Prop pr, out float mat) {
  float side = dot(vec2(abs(q.z), q.y) - vec2(1.05, 0.0), vec2(0.795, 0.607));
  float cloth = max(max(side, -q.y), abs(q.x) - 1.2);
  float poles = sdCylinder(vec3(abs(q.x) - 1.2, q.y, q.z), 0.04, 1.52);
  mat = poles < cloth ? 1.0 : 0.0;
  return min(cloth, poles);
}`,
  campfire: glsl`
float sdf_campfire(vec3 q, Prop pr, out float mat) {
  float sec = TAU / 7.0;
  float ca = floor(atan(q.z, q.x) / sec + 0.5) * sec;
  float stones = length(q - vec3(cos(ca) * 0.5, 0.07, sin(ca) * 0.5)) - 0.13;
  float logs = min(sdCapsule(q, vec3(-0.3, 0.1, -0.12), vec3(0.3, 0.16, 0.14), 0.07), sdCapsule(q, vec3(-0.14, 0.12, 0.28), vec3(0.16, 0.16, -0.3), 0.07));
  float tk = floor(uTime * 12.0);
  float fl = 0.5 + 0.12 * sin(tk * 2.1 + pr.seed * 9.0);
  vec3 f = q - vec3(0.03 * sin(tk * 1.7), 0.2, 0.0);
  float flame = sdEllipsoid(f - vec3(0.0, fl * 0.5, 0.0), vec3(0.17, fl * 0.55, 0.17));
  mat = 0.0;
  float d = stones;
  if (logs < d) { d = logs; mat = 1.0; }
  if (flame < d) { d = flame; mat = 2.0; }
  return d * 0.9;
}`,
  pillar: glsl`
float sdf_pillar(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  float h = 1.0 + 2.4 * pr.seed;
  float shaft = sdCylinder(q, 0.3 + 0.02 * cos(atan(q.z, q.x) * 10.0), h);
  shaft = max(shaft, dot(q - vec3(0.0, h - 0.15, 0.0), vec3(0.432, 0.864, 0.259)));
  float base = sdBox(q - vec3(0.0, 0.1, 0.0), vec3(0.42, 0.1, 0.42));
  return min(shaft, base) * 0.9;
}`,
  signpost: glsl`
float sdf_signpost(vec3 q, Prop pr, out float mat) {
  float post = sdCylinder(q, 0.06, 1.7);
  float boards = min(sdBox(q - vec3(0.28, 1.45, 0.0), vec3(0.42, 0.13, 0.03)), sdBox(q - vec3(-0.25, 1.1, 0.0), vec3(0.38, 0.12, 0.03)));
  mat = boards < post ? 1.0 : 0.0;
  return min(post, boards);
}`,
  delve: glsl`
float sdf_delve(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  vec3 d = q - vec3(0.0, 0.0, 0.95);
  float door = min(sdBox(vec3(d.x, d.y - 0.62, 0.0), vec3(0.62, 0.62, 1.0)), length(d.xy - vec2(0.0, 1.22)) - 0.62);
  float hole = max(door, abs(d.z) - 0.62);
  float body;
  if (pr.pal < 0.5) {
    body = sdRoundBox(q - vec3(0.0, 1.25, 0.0), vec3(1.6, 1.25, 1.0), 0.06);
    body = min(body, sdRoundBox(q - vec3(0.0, 2.62, 0.0), vec3(1.85, 0.16, 1.2), 0.05));
    body = min(body, sdRoundBox(q - vec3(0.0, 2.98, 0.0), vec3(0.5, 0.24, 0.5), 0.05));
  } else {
    body = length((q - vec3(0.0, 0.4, -0.2)) * vec3(0.55, 0.75, 0.72)) - 1.2;
    body = smin(body, length((q - vec3(1.0, 0.25, -0.5)) * vec3(0.8, 1.0, 0.9)) - 0.95, 0.45);
    body = smin(body, length((q - vec3(-1.05, 0.2, -0.3)) * vec3(0.85, 1.0, 0.9)) - 0.9, 0.45);
    body += 0.06 * sin(q.x * 5.1 + pr.seed * 7.0) * sin(q.y * 4.3) * sin(q.z * 4.7);
  }
  float d0 = max(body, -hole);
  if (door < 0.02 && q.z < 0.45) mat = 1.0;
  return d0 * 0.85;
}`,
  torch: glsl`
float sdf_torch(vec3 q, Prop pr, out float mat) {
  float post = sdCylinder(q, 0.055, 1.78);
  float cup = sdCylinder(q - vec3(0.0, 1.72, 0.0), 0.16, 0.16) - 0.01;
  float flame = length((q - vec3(0.0, 2.08 + 0.03 * sin(uTime * 9.0 + pr.seed * 20.0), 0.0)) * vec3(1.0, 0.6, 1.0)) - 0.14;
  float iron = min(post, cup);
  mat = flame < iron ? 1.0 : 0.0;
  return min(iron, flame);
}`,
  tier_statue: glsl`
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
}`,
  rift_obelisk: glsl`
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
}`,
};

registerChunk('props', () => `
struct Prop { int type; vec3 base; float rot; float scale; float seed; float pal; };
${PROPS.map((p) => SHAPES[p.id] + p.glsl).join('\n')}
float propSdf(vec3 q, Prop pr, out float mat) {
  mat = 0.0;
  switch (pr.type) {
${PROPS.map((p) => `    case ${p.type}: return sdf_${p.id}(q, pr, mat);`).join('\n')}
  }
  return 1e3;
}
bool propSeeThrough(int type, float mat) {
  if (mat < 0.5 || mat > 1.5) return false;
  return ${PROPS.filter((p) => p.seeThrough).map((p) => `type == ${p.type}`).join(' || ') || 'false'};
}
void propMat(vec3 q, float mat, Prop pr, inout Surf s) {
  switch (pr.type) {
${PROPS.map((p) => `    case ${p.type}: mat_${p.id}(q, mat, pr, s); break;`).join('\n')}
  }
}
`);
