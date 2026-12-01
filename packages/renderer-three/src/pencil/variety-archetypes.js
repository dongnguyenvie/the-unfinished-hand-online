// The monster and boss figures of docs/content/bosses.md, drawn in the pencil style of the vendored critters:
// ray-marched signed-distance figures, hatched and outlined. Six families (scrawlhorn, wickmoth, needlewife, rubworm,
// midge, mantlet), eight new bosses, fourteen older ones and the treasure creature (blot_thief). Every shape is
// procedural: no mesh, no bitmap.
// Plain JavaScript like endgame-props.js: it registers into the vendored archetype table (and so is loaded after it).
//
// A figure is a `body` (signed distance and a material id) and an optional `detail` (ink and cover for the
// material). Material ids: 0 body (colour A), 1 trim (B), 2 skin or pale (C), 3 ink black, 4 glow.
// The monster state rides in `eExtra`: bit 1 guard up (shield), bit 2 under the ground (burrowed), see
// apps/web/src/features/mmo/mmo-zone.ts. Pose actions are 1 attack, 2 cast, 3 hurt, 4 lunge, 5 shoot.
import { registerArchetype } from './vendor/gfx/passes/entities.js';
import { glsl } from './vendor/gfx/shaderlib.js';

const PRELUDE = glsl`
float qBob, qLunge, qCast, qHurt, qUnder, qGuard;
#define ADD(dd, mm) { float _t = (dd); if (_t < d) { d = _t; mat = mm; } }
void entPose() {
  float mv = ePose.w, at = saturate(ePose.z);
  qBob = abs(sin(ePose.x)) * 0.05 * mv + 0.012 * sin(uTime * 2.0 + eLook.x * 6.0);
  qLunge = 0.0; qCast = 0.0; qHurt = 0.0;
  if (ePose.y > 0.5 && ePose.y < 1.5) qLunge = sin(at * PI) * 0.22;
  if (ePose.y > 1.5 && ePose.y < 2.5) qCast = sin(at * PI);
  if (ePose.y > 2.5 && ePose.y < 3.5) qHurt = 1.0 - at;
  if (ePose.y > 3.5 && ePose.y < 4.5) qLunge = sin(at * PI) * 0.42;
  if (ePose.y > 4.5) qCast = sin(at * PI);
  qGuard = step(0.5, mod(eExtra, 2.0));
  qUnder = step(1.5, mod(eExtra, 4.0));
}
vec3 xf(vec3 p) {
  p.z -= qLunge - qHurt * 0.07;
  p.y -= qBob;
  p.y += qUnder * uBound.x * 1.15;
  return p;
}
float leg(vec3 p, vec3 hip, float ph, float len, float r) {
  float a = ePose.x + ph;
  vec3 foot = hip + vec3(0.0, -len + max(cos(a), 0.0) * ePose.w * 0.1, sin(a) * ePose.w * 0.16);
  foot.y = max(foot.y, r * 0.8);
  return sdCapsule(p, hip, foot, r);
}
float legs2(vec3 p, vec3 hip, float len, float r) {
  return leg(vec3(abs(p.x), p.y, p.z), hip, p.x < 0.0 ? PI : 0.0, len, r);
}
float legs4(vec3 p, float hx, float hy, float zf, float zb, float len, float r) {
  bool fr = p.z > (zf + zb) * 0.5;
  float ph = (p.x < 0.0 ? PI : 0.0) + (fr ? 0.0 : PI);
  return leg(vec3(abs(p.x), p.y, p.z), vec3(hx, hy, fr ? zf : zb), ph, len, r);
}
float eyes(vec3 p, vec3 c, float sp, float r) {
  return min(length(p - c - vec3(sp, 0.0, 0.0)), length(p - c + vec3(sp, 0.0, 0.0))) - r;
}
float scribble(vec3 q, float freq, float ang) {
  float u = q.x * cos(ang) + q.y * sin(ang) + q.z * 0.4;
  return penLine((fract(u * freq + vnoise(q.xz * 3.0 + q.y) * 0.35) - 0.5) / freq);
}
float rings(float v, float freq) { return penLine((fract(v * freq) - 0.5) / freq); }
`;

const WRAP = (selfGuard) => glsl`
float entMap(vec3 p0, out float mat) {
  vec3 p = xf(p0);
  float d = body(p, mat);
  if (qUnder > 0.5) {
    d = max(d, -p0.y);
    float mound = sdEllipsoid(p0 - vec3(0.0, 0.0, 0.0), vec3(uBound.y * 0.5, 0.15, uBound.y * 0.5));
    ADD(mound, 2.0)
  }
  ${
    selfGuard
      ? ''
      : `if (qGuard > 0.5) {
    float plate = sdRoundBox(p - vec3(0.0, uBound.x * 0.95, uBound.y * 0.62), vec3(uBound.y * 0.45, uBound.x * 0.75, 0.05), 0.03);
    ADD(plate, 1.0)
  }`
  }
  return d * 0.9;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 q = xf(p);
  if (mat > 3.5) { s.albedo = mix(eColC, P_BUTTER, 0.55); s.cover = 0.25; s.glow = 0.9; s.wrap = 0.5; return; }
  if (mat > 2.5) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; s.ink = 0.0; return; }
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.76; s.wrap = 0.3; }
  else if (mat > 0.5) { s.albedo = eColB; s.cover = 0.82; s.wrap = 0.4; }
  else { s.albedo = eColA; s.cover = 0.85; s.wrap = 0.35; }
  detail(q, mat, s);
}
`;

const FIGURES = [];
const figure = (id, y, r, body, detail = '', selfGuard = false) => FIGURES.push({ id, y, r, body, detail, selfGuard });

// ---- families ------------------------------------------------------------------------------------------------

figure(
  'scrawlhorn',
  0.6,
  0.95,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.62, -0.05), vec3(0.34, 0.3, 0.52)); mat = 0.0;
  vec3 hc = vec3(0.0, 0.68 - qLunge * 0.4, 0.58);
  d = smin(d, sdEllipsoid(p - hc, vec3(0.17, 0.17, 0.23)), 0.1);
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(min(sdTaper(m, hc + vec3(0.1, 0.1, -0.04), hc + vec3(0.34, 0.2, 0.08), 0.06, 0.035),
          sdCapsule(m, hc + vec3(0.34, 0.2, 0.08), hc + vec3(0.3, 0.42, 0.26), 0.03)), 1.0)
  ADD(legs4(p, 0.2, 0.42, 0.28, -0.3, 0.42, 0.05), 2.0)
  ADD(sdCapsule(p, vec3(0.0, 0.7, -0.5), vec3(0.0, 0.86, -0.64), 0.03), 0.0)
  ADD(eyes(p, hc + vec3(0.0, 0.04, 0.17), 0.09, 0.028), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = max(scribble(q, 12.0, 0.7) * 0.6, scribble(q, 9.0, -0.6) * 0.35);
  if (mat > 0.5 && mat < 1.5) s.ink = rings(q.y * 1.0 + length(q.xz), 14.0) * 0.6;
}`,
);

figure(
  'wickmoth',
  0.85,
  0.95,
  glsl`
float body(vec3 p, out float mat) {
  float fl = sin(uTime * 16.0 + eLook.x * 9.0);
  p.y -= 0.3 * (1.0 - qUnder);
  float d = sdEllipsoid(p - vec3(0.0, 0.62, 0.0), vec3(0.15, 0.19, 0.2)); mat = 0.0;
  ADD(sdEllipsoid(p - vec3(0.0, 0.5, -0.28), vec3(0.13, 0.12, 0.26)), 4.0)
  ADD(length(p - vec3(0.0, 0.76, 0.2)) - 0.12, 2.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.04, 0.84, 0.28), vec3(0.14, 1.04, 0.42), 0.012), 3.0)
  vec3 w = m - vec3(0.1, 0.7, -0.02);
  w.xy = rot2(0.45 * fl + 0.2) * w.xy;
  ADD(sdEllipsoid(w - vec3(0.26, 0.0, -0.02), vec3(0.3, 0.025, 0.22)), 1.0)
  ADD(eyes(p, vec3(0.0, 0.78, 0.3), 0.06, 0.03), 3.0)
  ADD(sdCapsule(m, vec3(0.06, 0.5, 0.05), vec3(0.14, 0.18, 0.14), 0.014), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat > 0.5 && mat < 1.5) { s.cover = 0.4; s.ink = rings(length(q.xz - vec2(0.1, 0.0)), 12.0) * 0.55; }
  if (mat < 0.5) s.ink = rings(q.z, 11.0) * 0.45;
}`,
);

figure(
  'needlewife',
  0.75,
  1.0,
  glsl`
float body(vec3 p, out float mat) {
  p.z -= p.y * 0.14;
  float d = sdTaper(p, vec3(0.0, 0.02, 0.0), vec3(0.0, 0.95, 0.0), 0.3, 0.13); mat = 0.0;
  ADD(sdEllipsoid(p - vec3(0.0, 1.13, 0.1), vec3(0.1, 0.13, 0.11)), 2.0)
  ADD(length(p - vec3(0.0, 1.31, 0.0)) - 0.07, 1.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.13, 0.95, 0.05), vec3(0.2, 0.78, 0.36), 0.035), 2.0)
  ADD(sdCapsule(vec3(p.x, p.y, p.z), vec3(0.2, 0.78, 0.35), vec3(0.2, 0.78, 0.82 + qCast * 0.2), 0.012), 3.0)
  ADD(sdCapsule(p, vec3(0.2, 0.78, 0.38), vec3(0.2 + 0.05 * sin(uTime * 2.0), 0.4, 0.46), 0.008), 1.0)
  ADD(eyes(p, vec3(0.0, 1.15, 0.2), 0.045, 0.02), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = rings(atan(q.z, q.x), 4.0) * 0.5 + scribble(q, 10.0, 1.2) * 0.25;
}`,
);

figure(
  'rubworm',
  0.35,
  0.85,
  glsl`
float body(vec3 p, out float mat) {
  float d = 1e3; mat = 0.0;
  for (int i = 0; i < 5; i++) {
    float f = float(i);
    vec3 c = vec3(0.0, 0.27 + 0.09 * sin(ePose.x * 1.5 - f) * ePose.w, 0.5 - f * 0.27);
    d = smin(d, length(p - c) - (0.27 - f * 0.026), 0.14);
  }
  ADD(sdCapsule(p, vec3(0.0, 0.3, 0.7), vec3(0.0, 0.3, 0.82), 0.17), 2.0)
  ADD(eyes(p, vec3(0.0, 0.42, 0.6), 0.1, 0.032), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = rings(q.z, 5.0) * 0.65;
  else if (mat > 1.5) { s.ink = scribble(q, 16.0, 0.3) * 0.4; }
}`,
);

figure(
  'midge',
  0.6,
  0.6,
  glsl`
float body(vec3 p, out float mat) {
  float fl = sin(uTime * 22.0 + eLook.x * 11.0);
  p.y -= 0.12 * (1.0 - qUnder);
  float d = length(p - vec3(0.0, 0.7, 0.0)) - 0.12; mat = 0.0;
  ADD(sdEllipsoid(p - vec3(0.0, 0.65, -0.18), vec3(0.1, 0.09, 0.17)), 1.0)
  ADD(length(p - vec3(0.0, 0.74, 0.13)) - 0.08, 0.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(length(m - vec3(0.055, 0.77, 0.17)) - 0.042, 3.0)
  vec3 w = m - vec3(0.05, 0.8, -0.02);
  w.xy = rot2(0.5 * fl + 0.3) * w.xy;
  ADD(sdEllipsoid(w - vec3(0.17, 0.0, -0.04), vec3(0.2, 0.012, 0.09)), 2.0)
  for (int k = 0; k < 3; k++) {
    float z = 0.06 - float(k) * 0.07;
    ADD(sdCapsule(m, vec3(0.05, 0.62, z), vec3(0.14, 0.42, z + 0.07), 0.01), 3.0)
  }
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat > 0.5 && mat < 1.5) s.ink = rings(q.z, 18.0) * 0.8;
  if (mat > 1.5) s.cover = 0.3;
}`,
);

figure(
  'mantlet',
  0.75,
  0.9,
  glsl`
float body(vec3 p, out float mat) {
  float d = legs2(p, vec3(0.1, 0.45, 0.0), 0.42, 0.06); mat = 2.0;
  ADD(sdRoundBox(p - vec3(0.0, 0.72, 0.0), vec3(0.2, 0.27, 0.14), 0.06), 0.0)
  ADD(length(p - vec3(0.0, 1.12, 0.03)) - 0.12, 2.0)
  ADD(sdEllipsoid(p - vec3(0.0, 1.18, 0.02), vec3(0.15, 0.1, 0.15)), 1.0)
  ADD(sdCapsule(p, vec3(0.18, 0.88, 0.04), vec3(0.26, 0.74, 0.32), 0.04), 2.0)
  float up = qGuard * 0.12;
  float sc = 1.0 + qGuard * 0.28;
  ADD(sdRoundBox((p - vec3(0.0, 0.72 + up, 0.34 + qGuard * 0.06)) / sc, vec3(0.32, 0.4, 0.04), 0.03) * sc, 1.0)
  ADD(eyes(p, vec3(0.0, 1.13, 0.14), 0.05, 0.022), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat > 0.5 && mat < 1.5) {
    vec2 u = abs(q.xy - vec2(0.0, 0.8));
    float bord = penLine(max(u.x - 0.27, u.y - 0.33));
    float cross = penLine(min(u.x, u.y * 0.7)) * step(0.0, q.z - 0.3);
    s.ink = max(bord, cross * 0.6);
    s.cover = 0.9;
  }
}`,
  true,
);

// ---- new bosses ------------------------------------------------------------------------------------------------

figure(
  'old_hog',
  0.85,
  1.4,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.82, -0.05), vec3(0.5, 0.46, 0.72)); mat = 0.0;
  vec3 hc = vec3(0.0, 0.78 - qLunge * 0.3, 0.74);
  d = smin(d, sdEllipsoid(p - hc, vec3(0.3, 0.28, 0.36)), 0.14);
  ADD(sdEllipsoid(p - hc - vec3(0.0, -0.08, 0.32), vec3(0.15, 0.12, 0.14)), 2.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(min(sdCapsule(m, hc + vec3(0.14, -0.14, 0.28), hc + vec3(0.26, -0.24, 0.52), 0.045),
          sdCapsule(m, hc + vec3(0.26, -0.24, 0.52), hc + vec3(0.3, 0.0, 0.58), 0.032)), 2.0)
  ADD(sdConeUp(m - hc - vec3(0.2, 0.2, -0.1), 0.1, 0.22), 1.0)
  for (int i = 0; i < 6; i++) {
    float z = -0.55 + float(i) * 0.19;
    ADD(sdCapsule(p, vec3(0.0, 1.12, z), vec3(0.0, 1.4, z - 0.07), 0.035), 1.0)
  }
  ADD(legs4(p, 0.3, 0.55, 0.42, -0.45, 0.5, 0.1), 0.0)
  ADD(eyes(p, hc + vec3(0.0, 0.08, 0.28), 0.12, 0.035), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = max(scribble(q, 10.0, 0.5) * 0.7, scribble(q, 8.0, -0.8) * 0.5);
}`,
);

figure(
  'amber_matron',
  0.8,
  1.45,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.95, -0.5), vec3(0.55, 0.55, 0.8)); mat = 1.0;
  ADD(sdEllipsoid(p - vec3(0.0, 0.9, 0.25), vec3(0.3, 0.28, 0.3)), 0.0)
  ADD(sdEllipsoid(p - vec3(0.0, 1.0, 0.65), vec3(0.2, 0.18, 0.2)), 0.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.07, 0.9, 0.8), vec3(0.11, 0.78, 1.02), 0.03), 3.0)
  for (int k = 0; k < 3; k++) {
    float a = float(k) - 1.0;
    ADD(sdCapsule(p, vec3(a * 0.05, 1.12, 0.62), vec3(a * 0.14, 1.36, 0.58), 0.022), 2.0)
  }
  for (int i = 0; i < 3; i++) {
    float f = float(i);
    float ph = (p.x < 0.0 ? PI : 0.0) + f * 2.1;
    vec3 hip = vec3(0.24, 0.8, 0.45 - f * 0.4);
    vec3 knee = hip + vec3(0.5, 0.3, 0.12);
    vec3 foot = vec3(0.98, 0.04, hip.z + 0.2 + sin(ePose.x + ph) * ePose.w * 0.12);
    ADD(min(sdCapsule(m, hip, knee, 0.045), sdCapsule(m, knee, foot, 0.035)), 2.0)
  }
  ADD(eyes(p, vec3(0.0, 1.05, 0.8), 0.08, 0.035), 4.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat > 0.5 && mat < 1.5) {
    vec2 v = voronoi(q.xz * 3.0 + q.y * 1.7);
    float blob = smoothstep(0.17, 0.1, v.x);
    s.cover = mix(0.5, 0.15, blob); s.glow = 0.18;
    s.albedo = mix(eColB, INK_BLACK, blob * 0.8);
    s.ink = penLine((v.x - 0.14) / 3.0) * 0.5;
  }
}`,
);

figure(
  'hush_poser',
  0.9,
  1.0,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdCylinder(p, 0.36, 0.05); mat = 2.0;
  float sw = ePose.w * 0.05 * sin(ePose.x);
  ADD(min(sdCapsule(p, vec3(-0.09, 0.82, 0.0), vec3(-0.1, 0.07, sw), 0.075),
          sdCapsule(p, vec3(0.09, 0.82, 0.0), vec3(0.15, 0.07, -sw), 0.07)), 0.0)
  ADD(sdTaper(p, vec3(0.0, 0.78, 0.0), vec3(0.0, 1.22, 0.02), 0.15, 0.18), 0.0)
  ADD(sdEllipsoid(p - vec3(0.02, 1.4, 0.03), vec3(0.1, 0.13, 0.1)), 2.0)
  float up = 0.15 * qLunge * 3.0 + qCast * 0.2;
  ADD(min(sdCapsule(p, vec3(0.19, 1.2, 0.0), vec3(0.42, 1.5 + up, 0.05), 0.045),
          sdCapsule(p, vec3(0.42, 1.5 + up, 0.05), vec3(0.34, 1.78 + up, 0.12), 0.04)), 0.0)
  ADD(min(sdCapsule(p, vec3(-0.19, 1.2, 0.0), vec3(-0.42, 1.0, 0.04), 0.045),
          sdCapsule(p, vec3(-0.42, 1.0, 0.04), vec3(-0.2, 0.86, 0.06), 0.04)), 0.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) { s.cover = 0.55; s.ink = max(scribble(q, 7.0, 1.5) * 0.35, penLine(q.y - 1.0) * 0.6); }
  if (mat > 1.5 && q.y > 1.2) s.ink = penLine(q.y - 1.38) * step(abs(q.x - 0.02), 0.07) * 0.6;
}`,
);

figure(
  'lantern_mother',
  1.0,
  1.4,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdTaper(p, vec3(0.0, 0.02, 0.0), vec3(0.0, 1.2, 0.0), 0.42, 0.17); mat = 0.0;
  ADD(sdConeUp(p - vec3(0.0, 1.12, 0.0), 0.22, 0.46), 1.0)
  ADD(length(p - vec3(0.0, 1.27, 0.12)) - 0.09, 3.0)
  ADD(eyes(p, vec3(0.0, 1.28, 0.2), 0.045, 0.02), 4.0)
  ADD(sdCapsule(p, vec3(0.36, 0.05, 0.22), vec3(0.36, 1.92, 0.22), 0.025), 3.0)
  ADD(sdCapsule(p, vec3(0.14, 1.0, 0.05), vec3(0.34, 1.05, 0.2), 0.04), 2.0)
  vec3 l = p - vec3(0.36, 1.72, 0.22);
  ADD(length(l) - 0.13, 4.0)
  ADD(sdTorusY(l - vec3(0.0, -0.2, 0.0), 0.17, 0.015), 3.0)
  ADD(sdTorusY(l - vec3(0.0, 0.2, 0.0), 0.17, 0.015), 3.0)
  vec2 a = abs(l.xz) - 0.12;
  ADD(max(length(max(a, vec2(0.0))) - 0.014, abs(l.y) - 0.21), 3.0)
  for (int k = 0; k < 3; k++) {
    float a2 = uTime * 0.9 + float(k) * 2.094;
    ADD(length(p - vec3(0.58 * cos(a2), 1.15 + 0.1 * sin(a2 * 2.0), 0.58 * sin(a2))) - 0.07, 4.0)
  }
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = rings(atan(q.z, q.x), 5.0) * 0.5 + scribble(q, 9.0, 1.3) * 0.25;
  if (mat > 0.5 && mat < 1.5) s.ink = rings(q.y, 12.0) * 0.5;
}`,
);

figure(
  'gall',
  0.9,
  1.35,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.7, 0.0), vec3(0.62, 0.5, 0.58)); mat = 0.0;
  vec3 m = vec3(abs(p.x), p.yz);
  d = smin(d, length(m - vec3(0.5, 1.0, 0.1)) - 0.3, 0.2);
  d = smin(d, length(p - vec3(0.0, 1.22, 0.22)) - 0.2, 0.15);
  d += (vnoise3(p * 4.0) - 0.5) * 0.1;
  ADD(legs2(p, vec3(0.3, 0.38, 0.0), 0.38, 0.17), 0.0)
  ADD(sdEllipsoid(p - vec3(0.0, 0.72, 0.52), vec3(0.22, 0.16, 0.1)), 4.0)
  ADD(sdRoundBox(p - vec3(-0.78, 0.8, 0.28), vec3(0.09, 0.55, 0.4), 0.03), 2.0)
  float sw = qLunge * 1.6;
  ADD(sdCapsule(p, vec3(0.68, 0.7, 0.1), vec3(0.8, 1.45 - sw, 0.6 + sw * 0.5), 0.05), 3.0)
  ADD(sdRoundBox(p - vec3(0.8, 1.55 - sw, 0.6 + sw * 0.5), vec3(0.23, 0.17, 0.17), 0.03), 2.0)
  ADD(eyes(p, vec3(0.0, 1.26, 0.38), 0.08, 0.035), 4.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) {
    vec2 v = voronoi(q.xy * 3.5 + q.z * 2.0);
    s.ink = max(penLine((v.x - 0.12) / 3.5) * 0.7, scribble(q, 8.0, 0.4) * 0.4);
    s.cover = mix(0.88, 0.5, smoothstep(0.13, 0.05, v.x));
  }
  if (mat > 1.5) s.ink = rings(q.y, 10.0) * 0.4;
}`,
);

figure(
  'undermarker',
  0.5,
  1.9,
  glsl`
float body(vec3 p, out float mat) {
  // A pencil that learned to crawl: four overlapping carapace plates, a ferrule collar, a wooden cone and a graphite tip.
  float d = sdEllipsoid(p - vec3(0.0, 0.44, 0.45), vec3(0.5, 0.36, 0.36)); mat = 0.0;
  ADD(sdEllipsoid(p - vec3(0.0, 0.42, -0.1), vec3(0.47, 0.34, 0.34)), 0.0)
  ADD(sdEllipsoid(p - vec3(0.0, 0.4, -0.62), vec3(0.4, 0.3, 0.32)), 0.0)
  ADD(sdEllipsoid(p - vec3(0.0, 0.37, -1.1), vec3(0.3, 0.25, 0.3)), 0.0)
  ADD(sdTaper(p, vec3(0.0, 0.3, -1.3), vec3(0.0, 0.18, -1.8), 0.14, 0.02), 3.0)
  ADD(sdTaper(p, vec3(0.0, 0.42, 0.8), vec3(0.0, 0.42, 1.0), 0.27, 0.27), 1.0)
  ADD(sdTaper(p, vec3(0.0, 0.42, 0.98), vec3(0.0, 0.4, 1.38), 0.27, 0.07), 2.0)
  ADD(sdTaper(p, vec3(0.0, 0.4, 1.34), vec3(0.0, 0.38, 1.62), 0.07, 0.006), 3.0)
  for (int k = 0; k < 4; k++) {
    float f = float(k);
    ADD(sdConeUp(p - vec3(0.0, 0.7 - f * 0.05, 0.4 - f * 0.5), 0.07, 0.26 - f * 0.03), 1.0)
  }
  vec3 m = vec3(abs(p.x), p.yz);
  float jaw = qCast * 0.12;
  ADD(min(sdCapsule(m, vec3(0.26, 0.34, 0.86), vec3(0.58 + jaw, 0.3, 1.16), 0.045), sdCapsule(m, vec3(0.58 + jaw, 0.3, 1.16), vec3(0.4, 0.24, 1.5), 0.03)), 3.0)
  for (int j = 0; j < 3; j++) {
    float f = float(j);
    float ph = (p.x < 0.0 ? PI : 0.0) + f * 2.1;
    float z0 = 0.55 - f * 0.55;
    vec3 knee = vec3(0.86, 0.66, z0 + 0.06);
    vec3 foot = vec3(1.04 + f * 0.04, 0.0, z0 + 0.12 + sin(ePose.x + ph) * ePose.w * 0.1);
    ADD(min(sdCapsule(m, vec3(0.38, 0.32, z0), knee, 0.04), sdCapsule(m, knee, foot, 0.028)), 2.0)
  }
  ADD(eyes(p, vec3(0.0, 0.66, 0.74), 0.13, 0.035), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = max(rings(q.z * 1.0 + 0.15 * q.y, 9.0) * 0.55, scribble(q, 11.0, 0.9) * 0.45);
  if (mat > 0.5 && mat < 1.5) s.ink = rings(q.z, 40.0) * 0.45;
  if (mat > 1.5 && mat < 2.5) s.ink = penLine(fract(atan(q.y - 0.4, q.x) * 1.9) - 0.5) * 0.5;
}`,
);

figure(
  'thread_widow',
  0.6,
  1.5,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.72, -0.5), vec3(0.5, 0.46, 0.66)); mat = 0.0;
  ADD(sdEllipsoid(p - vec3(0.0, 0.66, 0.2), vec3(0.3, 0.25, 0.3)), 1.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.07, 0.56, 0.5), vec3(0.08, 0.34, 0.62), 0.03), 3.0)
  for (int i = 0; i < 4; i++) {
    float f = float(i);
    float ph = (p.x < 0.0 ? PI : 0.0) + f * 1.6;
    vec3 hip = vec3(0.2, 0.68, 0.42 - f * 0.22);
    vec3 knee = vec3(0.7 + f * 0.04, 1.08, hip.z + 0.1 + 0.12 * (1.5 - f) * 0.4);
    vec3 foot = vec3(1.0 + f * 0.04, 0.04, hip.z + (1.5 - f) * 0.2 + sin(ePose.x + ph) * ePose.w * 0.1);
    ADD(min(sdCapsule(m, hip, knee, 0.035), sdCapsule(m, knee, foot, 0.026)), 2.0)
  }
  for (int e = 0; e < 4; e++) {
    float f = float(e);
    ADD(length(p - vec3((f - 1.5) * 0.045, 0.74 + 0.02 * mod(f, 2.0), 0.46)) - 0.028, 3.0)
  }
  ADD(sdCapsule(p, vec3(0.0, 0.5, -1.12), vec3(0.0, 0.0 + sin(uTime * 1.3) * 0.03, -1.55), 0.01), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) {
    float hg = penLine(abs(q.x) - 0.12 * abs(q.z + 0.5) * 1.6) * step(0.0, q.y - 0.7);
    s.ink = max(hg * 0.8, rings(q.z, 7.0) * 0.3);
    s.albedo = mix(eColA, eColC, smoothstep(0.1, 0.0, abs(q.x) - 0.1 * abs(q.z + 0.5)) * step(0.0, q.y - 0.8) * 0.0);
  }
}`,
);

figure(
  'last_frame',
  1.1,
  1.6,
  glsl`
float body(vec3 p, out float mat) {
  float d = legs2(p, vec3(0.26, 0.74, 0.0), 0.72, 0.12); mat = 0.0;
  float outer = sdRoundBox(p - vec3(0.0, 1.55, 0.0), vec3(0.72, 0.86, 0.12), 0.05);
  float inner = sdBox(p - vec3(0.0, 1.55, 0.0), vec3(0.5, 0.66, 0.2));
  ADD(max(outer, -inner), 1.0)
  ADD(sdBox(p - vec3(0.0, 1.55, -0.03), vec3(0.5, 0.66, qGuard > 0.5 ? 0.09 : 0.02)), qGuard > 0.5 ? 1.0 : 2.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(length(m - vec3(0.72, 2.41, 0.12)) - 0.07, 4.0)
  ADD(length(m - vec3(0.72, 0.69, 0.12)) - 0.07, 4.0)
  float lift = qLunge * 1.3;
  ADD(sdCapsule(m, vec3(0.78, 1.8, 0.0), vec3(0.98, 1.05 + lift, 0.3 + lift * 0.4), 0.09), 0.0)
  ADD(length(m - vec3(0.98, 0.92 + lift, 0.34 + lift * 0.4)) - 0.15, 1.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat > 0.5 && mat < 1.5) s.ink = max(penLine(max(abs(q.x) - 0.6, abs(q.y - 1.55) - 0.76)) * 0.8, rings(q.y + q.x, 6.0) * 0.2);
  if (mat > 1.5 && mat < 2.5) {
    float sky = scribble(q * vec3(1.0, 1.0, 0.0), 14.0, 1.4) * step(1.6, q.y) * 0.5;
    float hill = penLine(q.y - 1.5 - 0.1 * sin(q.x * 6.0)) * 0.7;
    s.ink = max(sky, hill); s.cover = 0.55;
  }
}`,
  true,
);

// ---- the older bosses --------------------------------------------------------------------------------------------

figure(
  'inkwell',
  1.0,
  1.4,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.78, 0.0), vec3(0.7, 0.72, 0.7)); mat = 0.0;
  ADD(sdCylinder(p - vec3(0.0, 1.35, 0.0), 0.3, 0.3), 1.0)
  ADD(sdTorusY(p - vec3(0.0, 1.68, 0.0), 0.3, 0.06), 1.0)
  float blob = smin(length(p - vec3(0.0, 1.85, 0.0)) - 0.32, length(p - vec3(0.2 * sin(uTime * 1.5), 2.02, 0.1)) - 0.22, 0.2);
  ADD(blob, 3.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.28, 1.7, 0.2), vec3(0.58, 1.0, 0.45), 0.08), 3.0)
  ADD(sdCapsule(m, vec3(0.6, 0.9, 0.05), vec3(0.98, 0.5 + 0.2 * qLunge * 4.0, 0.5), 0.1), 3.0)
  ADD(legs2(p, vec3(0.35, 0.28, 0.1), 0.28, 0.12), 3.0)
  ADD(eyes(p, vec3(0.0, 1.0, 0.64), 0.2, 0.1), 4.0)
  ADD(eyes(p, vec3(0.0, 1.0, 0.72), 0.2, 0.045), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) {
    float lab = step(0.0, q.z) * smoothstep(0.55, 0.45, abs(q.x)) * step(abs(q.y - 0.65), 0.28);
    s.albedo = mix(eColA, P_CREAM, lab); s.cover = mix(0.85, 0.15, lab);
    s.ink = max(scribble(q, 12.0, 1.3) * 0.35, lab * rings(q.y, 20.0) * 0.5);
  }
}`,
);

figure(
  'cellar_heart',
  0.6,
  0.9,
  glsl`
float body(vec3 p, out float mat) {
  float pu = 1.0 + 0.06 * sin(uTime * 5.0);
  vec3 q = p / pu;
  vec3 m = vec3(abs(q.x), q.yz);
  float d = length(m - vec3(0.2, 0.78, 0.0)) - 0.34; mat = 0.0;
  d = smin(d, sdTaper(q, vec3(0.0, 0.18, 0.0), vec3(0.0, 0.7, 0.0), 0.04, 0.4), 0.2);
  d *= pu;
  ADD(sdCapsule(m, vec3(0.12, 1.0, 0.0), vec3(0.18, 1.4, 0.05), 0.07), 1.0)
  ADD(legs2(p, vec3(0.15, 0.3, 0.0), 0.28, 0.035), 3.0)
  ADD(eyes(p, vec3(0.0, 0.8, 0.34), 0.0, 0.07), 4.0)
  ADD(eyes(p, vec3(0.0, 0.8, 0.4), 0.0, 0.032), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = max(scribble(q, 9.0, 1.0) * 0.6, penLine(abs(q.x) - 0.04 * sin(q.y * 9.0)) * 0.5);
}`,
);

figure(
  'varnam_shroud',
  0.85,
  0.95,
  glsl`
float body(vec3 p, out float mat) {
  float a = atan(p.z, p.x);
  float d = sdTaper(p, vec3(0.0, 0.0, 0.0), vec3(0.0, 1.5, 0.0), 0.6, 0.2); mat = 0.0;
  d += 0.045 * sin(a * 6.0 + uTime * 1.2) * smoothstep(0.7, 0.0, p.y);
  ADD(length(p - vec3(0.0, 1.62, 0.04)) - 0.23, 0.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.26, 1.28, 0.1), vec3(0.44, 0.86, 0.44 + qLunge), 0.09), 0.0)
  float fr = sdRoundBox(p - vec3(0.0, 1.02, 0.4), vec3(0.23, 0.31, 0.03), 0.02);
  float fi = sdBox(p - vec3(0.0, 1.02, 0.4), vec3(0.17, 0.25, 0.1));
  ADD(max(fr, -fi), 1.0)
  ADD(sdBox(p - vec3(0.0, 1.02, 0.39), vec3(0.17, 0.25, 0.01)), 2.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) { s.cover = 0.6; s.ink = max(rings(q.y + 0.1 * sin(atan(q.z, q.x) * 6.0), 8.0) * 0.4, scribble(q, 6.0, 1.5) * 0.3); }
  if (mat > 1.5) {
    vec2 f = q.xy - vec2(0.0, 1.0);
    float eye = step(length(vec2(abs(f.x) - 0.06, f.y - 0.04)), 0.02);
    s.ink = max(eye, penLine(f.y + 0.07 + f.x * f.x * 2.0) * 0.5 * step(abs(f.x), 0.07));
    s.cover = 0.35;
  }
}`,
);

figure(
  'pourer',
  0.9,
  1.2,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.82, 0.0), vec3(0.55, 0.76, 0.5)); mat = 0.0;
  ADD(sdTaper(p, vec3(0.0, 1.45, 0.0), vec3(0.0, 1.8, 0.0), 0.24, 0.22), 0.0)
  ADD(sdCapsule(p, vec3(0.0, 1.78, 0.0), vec3(0.0, 1.7, 0.56), 0.1), 1.0)
  float low = mix(0.15, 1.0, qCast) ;
  ADD(sdCapsule(p, vec3(0.0, 1.66, 0.6), vec3(0.0, 0.2 + low * 0.0, 0.84), 0.045 + 0.02 * qCast), 3.0)
  ADD(min(sdCapsule(p, vec3(-0.5, 1.3, 0.0), vec3(-0.78, 1.0, 0.0), 0.05),
          sdCapsule(p, vec3(-0.78, 1.0, 0.0), vec3(-0.55, 0.55, 0.0), 0.05)), 1.0)
  ADD(legs2(p, vec3(0.22, 0.28, 0.0), 0.28, 0.09), 3.0)
  ADD(eyes(p, vec3(0.0, 1.05, 0.46), 0.17, 0.065), 4.0)
  ADD(eyes(p, vec3(0.0, 1.05, 0.52), 0.17, 0.028), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) {
    float band = penLine(q.y - 0.55) + penLine(q.y - 1.35);
    s.ink = max(band * 0.7, scribble(q, 10.0, 1.1) * 0.4);
    float mouth = penLine(q.y - 0.8 - 0.08 * q.x * q.x * 6.0) * step(abs(q.x), 0.18) * step(0.0, q.z);
    s.ink = max(s.ink, mouth);
  }
}`,
);

figure(
  'gilt_kite',
  0.9,
  1.0,
  glsl`
float body(vec3 p, out float mat) {
  vec3 q = p - vec3(0.0, 1.05, 0.0);
  q.yz = rot2(-0.25) * q.yz;
  q.xy = rot2(0.03 * sin(uTime * 2.0)) * q.xy;
  vec3 r = q;
  r.xy = rot2(0.7854) * r.xy;
  float d = sdRoundBox(r * vec3(1.0, 0.62, 1.0), vec3(0.34, 0.34, 0.02), 0.02) * 0.62; mat = 0.0;
  ADD(sdCapsule(q, vec3(0.0, -0.5, 0.0), vec3(0.0, 0.5, 0.0), 0.014), 3.0)
  ADD(sdCapsule(q, vec3(-0.34, 0.0, 0.0), vec3(0.34, 0.0, 0.0), 0.014), 3.0)
  for (int i = 0; i < 5; i++) {
    float f = float(i);
    ADD(length(p - vec3(0.14 * sin(f * 1.3 + uTime * 2.0), 0.75 - f * 0.17, -0.1 * f - 0.1)) - 0.06, 1.0)
  }
  ADD(eyes(q, vec3(0.0, 0.12, 0.03), 0.08, 0.03), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) { s.glow = 0.22; s.ink = max(rings(abs(q.x) + abs(q.y * 0.6), 9.0) * 0.45, 0.0); }
}`,
);

figure(
  'blot_grandmother',
  0.8,
  1.2,
  glsl`
float body(vec3 p, out float mat) {
  float w = 0.03 * sin(p.y * 9.0 + uTime * 2.0);
  float d = length(p - vec3(0.0, 0.55, 0.0)) - 0.62; mat = 0.0;
  vec3 m = vec3(abs(p.x), p.yz);
  d = smin(d, length(m - vec3(0.38, 0.4, 0.28)) - 0.34, 0.2);
  d = smin(d, length(p - vec3(0.0, 1.08, 0.1)) - 0.38, 0.25) + w;
  ADD(sdEllipsoid(p - vec3(0.0, 1.33, 0.0), vec3(0.42, 0.2, 0.42)), 1.0)
  ADD(sdTorusY(p - vec3(0.0, 1.17, 0.12), 0.4, 0.04), 1.0)
  for (int k = 0; k < 2; k++) {
    float s = k == 0 ? 1.0 : -1.0;
    vec3 a = vec3(0.5 * s, 0.85, 0.0);
    ADD(sdCapsule(p, a, vec3(0.85 * s, 0.12, 0.3 + qLunge), 0.1), 1.0)
  }
  ADD(eyes(p, vec3(0.0, 1.1, 0.44), 0.13, 0.03), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) {
    s.ink = max(scribble(q, 8.0, 0.8) * 0.4, penLine(q.y - 0.95 - 0.1 * q.x * q.x * 4.0) * step(abs(q.x), 0.18) * step(0.0, q.z) * 0.8);
  }
  if (mat > 0.5) s.ink = rings(length(q.xz), 10.0) * 0.4;
}`,
);

figure(
  'colossus',
  1.1,
  1.7,
  glsl`
float body(vec3 p, out float mat) {
  float d = legs2(p, vec3(0.3, 0.95, 0.0), 0.95, 0.2); mat = 0.0;
  ADD(sdRoundBox(p - vec3(0.0, 1.45, 0.0), vec3(0.5, 0.5, 0.3), 0.08), 0.0)
  ADD(sdRoundBox(p - vec3(0.0, 2.08, 0.05), vec3(0.18, 0.2, 0.18), 0.04), 1.0)
  vec3 m = vec3(abs(p.x), p.yz);
  float lift = qLunge * 2.0;
  ADD(sdCapsule(m, vec3(0.58, 1.75, 0.0), vec3(0.76, 1.0 + lift, 0.18 + lift * 0.5), 0.17), 0.0)
  ADD(length(m - vec3(0.78, 0.78 + lift, 0.3 + lift * 0.5)) - 0.27, 1.0)
  // Pauldrons, a belt and a collar of the lighter trim, so the torso is not one slab.
  ADD(sdRoundBox(m - vec3(0.64, 1.93, 0.0), vec3(0.2, 0.13, 0.25), 0.05), 1.0)
  ADD(sdRoundBox(p - vec3(0.0, 1.0, 0.0), vec3(0.5, 0.07, 0.3), 0.03), 1.0)
  ADD(sdRoundBox(p - vec3(0.0, 1.9, 0.02), vec3(0.3, 0.05, 0.26), 0.02), 1.0)
  // The outline drawn a hand's width off the chest: a thin frame, misregistered, floating in front.
  vec2 fq = abs(p.xy - vec2(0.09, 1.52)) - vec2(0.46, 0.4);
  float fr = length(max(fq, vec2(0.0))) + min(max(fq.x, fq.y), 0.0);
  ADD(max(abs(fr) - 0.014, abs(p.z - 0.42) - 0.012), 3.0)
  ADD(sdCapsule(p, vec3(-0.12, 1.86, 0.385), vec3(0.04, 1.66, 0.39), 0.016), 3.0)
  ADD(sdCapsule(p, vec3(0.04, 1.66, 0.39), vec3(-0.06, 1.46, 0.39), 0.016), 3.0)
  ADD(sdCapsule(p, vec3(-0.06, 1.46, 0.39), vec3(0.08, 1.25, 0.39), 0.016), 3.0)
  ADD(abs(sdCapsule(m, vec3(0.7, 0.4, 0.0), vec3(0.74, 0.04, 0.0), 0.2)) - 0.012, 3.0)
  ADD(eyes(p, vec3(0.0, 2.1, 0.22), 0.07, 0.025), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = max(scribble(q, 8.0, 0.8) * 0.5, scribble(q, 6.0, -0.5) * 0.35);
  if (mat > 0.5 && mat < 1.5) s.ink = scribble(q, 14.0, 0.4) * 0.5;
}`,
);

figure(
  'rasp_mother',
  0.8,
  1.1,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdTaper(p, vec3(0.0, 0.02, 0.0), vec3(0.0, 1.35, 0.0), 0.45, 0.15); mat = 0.0;
  p.z -= (p.y > 1.1 ? (p.y - 1.1) * 0.5 : 0.0);
  ADD(sdConeUp(p - vec3(0.0, 1.22, 0.0), 0.23, 0.62), 1.0)
  ADD(length(p - vec3(0.0, 1.38, 0.16)) - 0.1, 3.0)
  ADD(eyes(p, vec3(0.0, 1.4, 0.24), 0.045, 0.02), 4.0)
  vec3 m = vec3(abs(p.x), p.yz);
  float reach = 0.55 + qLunge * 0.8;
  ADD(sdCapsule(m, vec3(0.14, 1.1, 0.05), vec3(0.3, 0.88, reach), 0.035), 2.0)
  for (int k = 0; k < 5; k++) {
    float f = float(k) - 2.0;
    ADD(sdCapsule(m, vec3(0.3 + f * 0.05, 0.88, reach), vec3(0.3 + f * 0.065, 0.5, reach + 0.2), 0.014), 3.0)
  }
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = max(rings(atan(q.z, q.x), 5.0) * 0.45, scribble(q, 12.0, 1.2) * 0.35);
}`,
);

figure(
  'pumice_gutter',
  0.8,
  1.3,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.7, 0.0), vec3(0.75, 0.68, 0.68)); mat = 0.0;
  d += (vnoise3(p * 5.0) - 0.5) * 0.12;
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.65, 0.75, 0.1), vec3(0.9, 0.2, 0.4 + qLunge * 1.4), 0.16), 0.0)
  ADD(legs2(p, vec3(0.3, 0.3, 0.0), 0.3, 0.14), 0.0)
  ADD(sdTaper(p, vec3(0.3, 1.1, -0.05), vec3(0.45, 1.7, 0.1), 0.15, 0.13), 2.0)
  ADD(sdCapsule(p, vec3(0.45, 1.7, 0.1), vec3(0.45, 1.66, 0.62), 0.12), 2.0)
  ADD(sdCapsule(p, vec3(0.45, 1.6, 0.65), vec3(0.45, 0.6 + sin(uTime * 6.0) * 0.05, 0.7), 0.025), 3.0)
  ADD(eyes(p, vec3(0.0, 0.95, 0.62), 0.2, 0.065), 3.0)
  ADD(eyes(p, vec3(0.0, 0.95, 0.66), 0.2, 0.025), 4.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) {
    vec2 v = voronoi(q.xy * 6.0 + q.z * 3.0);
    float pore = smoothstep(0.2, 0.1, v.x);
    s.cover = mix(0.86, 0.3, pore); s.ink = penLine((v.x - 0.2) / 6.0) * 0.7;
  }
  if (mat > 1.5) s.ink = rings(q.y, 12.0) * 0.5;
}`,
);

figure(
  'study_flood',
  0.75,
  1.3,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdEllipsoid(p - vec3(0.0, 0.7, -0.1), vec3(0.82, 0.7, 0.5)); mat = 0.0;
  d = max(d, -sdEllipsoid(p - vec3(0.0, 0.85 + 0.06 * sin(uTime * 2.0), 0.5), vec3(0.95, 0.55, 0.42)));
  ADD(sdEllipsoid(p - vec3(0.0, 0.14, 0.0), vec3(0.95, 0.14, 0.9)), 1.0)
  for (int i = 0; i < 5; i++) {
    float f = float(i) - 2.0;
    ADD(length(p - vec3(f * 0.3, 1.3 + 0.05 * sin(uTime * 3.0 + f), 0.12 + 0.05 * f * f)) - (0.15 - 0.012 * f * f), 2.0)
  }
  ADD(eyes(p, vec3(0.0, 0.72, 0.28), 0.18, 0.045), 4.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = rings(q.y + 0.07 * sin(q.x * 6.0 + uTime * 1.5), 9.0) * 0.6;
  if (mat > 0.5 && mat < 1.5) s.ink = rings(length(q.xz), 8.0) * 0.5;
}`,
);

figure(
  'study_fire',
  0.8,
  1.0,
  glsl`
float body(vec3 p, out float mat) {
  p.x += sin(uTime * 6.0 + p.y * 4.0) * 0.05 * p.y;
  float d = sdTaper(p, vec3(0.0, 0.1, 0.0), vec3(0.0, 0.72, 0.0), 0.5, 0.3); mat = 0.0;
  d = smin(d, sdTaper(p, vec3(0.0, 0.6, 0.0), vec3(0.0, 1.5, 0.0), 0.32, 0.0), 0.2);
  ADD(sdTaper(p, vec3(0.0, 0.2, 0.04), vec3(0.0, 0.95, 0.04), 0.3, 0.05), 4.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdTaper(m, vec3(0.3, 0.8, 0.0), vec3(0.58, 1.2 + qLunge, 0.15), 0.1, 0.0), 1.0)
  ADD(eyes(p, vec3(0.0, 0.92, 0.28), 0.1, 0.034), 3.0)
  for (int k = 0; k < 4; k++) {
    float f = float(k);
    float t = fract(uTime * 0.5 + f * 0.27);
    ADD(length(p - vec3(0.4 * sin(f * 2.3), 0.9 + t * 1.2, 0.4 * cos(f * 2.3))) - 0.04 * (1.0 - t), 4.0)
  }
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) { s.glow = 0.3; s.ink = scribble(q, 10.0, 1.5) * 0.55; }
}`,
);

figure(
  'study_grief',
  0.8,
  1.0,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdTaper(p, vec3(0.0, 0.02, 0.0), vec3(0.0, 1.3, 0.05), 0.36, 0.14); mat = 0.0;
  ADD(length(p - vec3(0.0, 1.4, 0.14)) - 0.13, 2.0)
  ADD(sdConeUp(p - vec3(0.0, 1.28, 0.02), 0.2, 0.42), 1.0)
  ADD(sdEllipsoid(p - vec3(0.0, 0.85 + 0.02 * sin(uTime * 1.5), -0.22), vec3(0.3, 0.75, 0.04)), 1.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.14, 1.1, 0.06), vec3(0.02, 0.9, 0.3), 0.04), 2.0)
  for (int k = 0; k < 3; k++) {
    float t = fract(uTime * 0.5 + float(k) * 0.33);
    ADD(length(p - vec3(0.05 * (float(k) - 1.0), 1.32 - t * 0.9, 0.27)) - 0.028 * (1.0 - t * 0.5), 4.0)
  }
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) s.ink = max(rings(atan(q.z, q.x), 3.0) * 0.4, scribble(q, 7.0, 1.4) * 0.3);
  if (mat > 0.5 && mat < 1.5) { s.cover = 0.5; s.ink = rings(q.x + 0.1 * sin(q.y * 6.0), 12.0) * 0.45; }
}`,
);

figure(
  'study_road',
  0.9,
  1.1,
  glsl`
float body(vec3 p, out float mat) {
  float d = legs2(p, vec3(0.14, 0.58, 0.0), 0.56, 0.065); mat = 3.0;
  ADD(sdCapsule(p, vec3(0.0, 0.5, 0.0), vec3(0.0, 1.62, 0.0), 0.1), 3.0)
  ADD(sdCylinder(p - vec3(0.0, 0.5, 0.0), 0.56, 0.06), 1.0)
  ADD(sdRoundBox(p - vec3(0.4, 1.45, 0.0), vec3(0.34, 0.1, 0.025), 0.02), 0.0)
  ADD(sdRoundBox(p - vec3(-0.38, 1.2 + qCast * 0.1, 0.0), vec3(0.32, 0.1, 0.025), 0.02), 0.0)
  ADD(length(p - vec3(0.0, 1.78, 0.0)) - 0.15, 4.0)
  ADD(eyes(p, vec3(0.0, 1.78, 0.13), 0.06, 0.028), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat > 0.5 && mat < 1.5) {
    s.albedo = mix(eColB, INK_DARK, 0.3);
    float dash = step(0.5, fract(atan(q.z, q.x) * 2.5)) * step(abs(length(q.xz) - 0.35), 0.03);
    s.albedo = mix(s.albedo, P_CREAM, dash); s.ink = rings(length(q.xz), 7.0) * 0.3;
  }
  if (mat < 0.5) s.ink = penLine(abs(fract(q.x * 6.0) - 0.5) / 6.0) * 0.5;
}`,
);

figure(
  'study_pumice',
  0.9,
  1.2,
  glsl`
float body(vec3 p, out float mat) {
  float d = sdCapsule(p, vec3(0.0, 0.35, 0.0), vec3(0.0, 1.3, 0.0), 0.4); mat = 0.0;
  d = smin(d, sdEllipsoid(p - vec3(0.0, 1.5, 0.06), vec3(0.4, 0.34, 0.42)), 0.15);
  d += (vnoise3(p * 6.0) - 0.5) * 0.07;
  ADD(sdEllipsoid(p - vec3(0.0, 1.58, 0.36), vec3(0.27, 0.24, 0.1)), 2.0)
  ADD(legs2(p, vec3(0.25, 0.4, 0.0), 0.38, 0.12), 1.0)
  vec3 m = vec3(abs(p.x), p.yz);
  ADD(sdCapsule(m, vec3(0.34, 1.0, 0.1), vec3(0.5, 0.45, 0.3 + qLunge * 1.6), 0.09), 0.0)
  ADD(eyes(p, vec3(0.0, 1.0, 0.38), 0.14, 0.04), 3.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) {
    vec2 f = q.xy * vec2(1.0, 0.8) - vec2(0.0, 0.7);
    float whorl = rings(length(f), 9.0) * step(0.0, q.z) * step(q.y, 1.2);
    s.ink = max(whorl * 0.6, scribble(q, 9.0, 0.6) * 0.3);
    vec2 v = voronoi(q.xy * 7.0 + q.z * 3.0);
    s.cover = mix(0.88, 0.45, smoothstep(0.14, 0.06, v.x));
  }
}`,
);

// ---- the treasure creature (issue #191) ------------------------------------------------------------------------
// An ink blot on two stubby legs with a fat satchel on its back, coins peeking out, dripping as it runs. It never
// attacks, so it has no attack pose of its own; the satchel swings with its stride.

figure(
  'blot_thief',
  0.6,
  0.8,
  glsl`
float body(vec3 p, out float mat) {
  float wob = sin(uTime * 5.0 + eLook.x * 7.0);
  float d = sdEllipsoid(p - vec3(0.0, 0.5, 0.0), vec3(0.3, 0.34 + 0.02 * wob, 0.28)); mat = 0.0;
  d = smin(d, length(p - vec3(0.2, 0.32, 0.12)) - 0.12, 0.1);
  d = smin(d, length(p - vec3(-0.18, 0.62, 0.08)) - 0.1, 0.1);
  d = smin(d, length(p - vec3(0.06, 0.8 + 0.02 * wob, -0.04)) - 0.09, 0.08);
  d += (vnoise3(p * 7.0) - 0.5) * 0.04;
  ADD(legs2(p, vec3(0.12, 0.24, 0.0), 0.24, 0.05), 0.0)
  vec3 sp = p - vec3(0.0, 0.52, -0.34);
  sp.xy = rot2(0.25 * sin(ePose.x) * ePose.w) * sp.xy;
  ADD(sdRoundBox(sp, vec3(0.2, 0.16, 0.1), 0.05), 1.0)
  ADD(sdRoundBox(sp - vec3(0.0, 0.14, 0.07), vec3(0.21, 0.035, 0.06), 0.02), 1.0)
  ADD(sdCapsule(p, vec3(-0.22, 0.72, -0.28), vec3(0.24, 0.3, 0.2), 0.025), 1.0)
  ADD(length(sp - vec3(0.1, 0.2, 0.0)) - 0.05, 4.0)
  ADD(length(sp - vec3(-0.06, 0.22, -0.02)) - 0.045, 4.0)
  ADD(eyes(p, vec3(0.0, 0.62, 0.24), 0.09, 0.055), 2.0)
  ADD(eyes(p, vec3(0.0, 0.62, 0.29), 0.09, 0.022), 3.0)
  float t = fract(uTime * 0.8 + eLook.x);
  ADD(length(p - vec3(0.16, 0.34 - t * 0.3, 0.18)) - 0.035 * (1.0 - t), 0.0)
  return d;
}`,
  glsl`
void detail(vec3 q, float mat, inout Surf s) {
  if (mat < 0.5) { s.albedo = mix(eColA, INK_BLACK, 0.35); s.ink = max(scribble(q, 11.0, 0.9) * 0.5, scribble(q, 7.0, -0.7) * 0.3); }
  if (mat > 0.5 && mat < 1.5) s.ink = rings(q.y + q.x * 0.3, 16.0) * 0.45;
  if (mat > 1.5 && mat < 2.5) { s.albedo = P_CREAM; s.cover = 0.9; }
}`,
);

// ---- sketch soldiers (issue #189) ------------------------------------------------------------------------------
// The Glossator's drafts: unfinished pencil figures. The pencil fill runs out towards one side (bare paper with
// loose hatching), the construction lines were never rubbed out and a graphite smudge trails behind the heels.

const DRAFT_DETAIL = glsl`
void detail(vec3 q, float mat, inout Surf s) {
  float n = vnoise3(q * 5.0 + eLook.x * 13.0);
  // How much of the figure is still only drawn in outline: more up one side and at the feet.
  float bare = smoothstep(0.42, 0.62, n + q.x * 0.35 + (0.45 - q.y) * 0.3);
  s.cover = mix(s.cover, 0.08, bare);
  float guide = max(rings(q.y + q.x * 0.18, 5.0), rings(q.x - q.y * 0.1, 4.0));
  s.ink = max(scribble(q, 14.0, 0.8) * 0.55 * (1.0 - bare), guide * 0.5 * bare);
  if (mat > 0.5 && mat < 1.5) { s.cover = max(s.cover, 0.35); s.ink = max(s.ink, scribble(q, 18.0, -0.5) * 0.45); }
}`;

// The manikin both drafts start from: stick legs, a lopsided trunk, an oval head, two loose guide strokes and the
// smudge on the ground.
const DRAFT_FRAME = glsl`
float draftFrame(vec3 p, out float mat) {
  float d = legs2(p, vec3(0.11, 0.5, 0.0), 0.48, 0.042); mat = 2.0;
  ADD(sdTaper(p, vec3(0.0, 0.48, 0.0), vec3(0.015, 0.92, 0.01), 0.1, 0.17), 0.0)
  ADD(sdEllipsoid(p - vec3(0.01, 1.14, 0.02), vec3(0.13, 0.16, 0.13)), 2.0)
  ADD(sdCapsule(p, vec3(-0.24, 1.33, 0.0), vec3(0.2, 1.2, 0.0), 0.007), 3.0)
  ADD(sdCapsule(p, vec3(0.03, 1.42, -0.01), vec3(-0.05, 0.3, -0.02), 0.006), 3.0)
  float smudge = sdEllipsoid(p - vec3(0.02, 0.04, -0.24), vec3(0.2, 0.03, 0.3));
  ADD(smudge + (vnoise3(p * 11.0) - 0.5) * 0.06, 1.0)
  ADD(eyes(p, vec3(0.01, 1.17, 0.14), 0.045, 0.02), 3.0)
  return d;
}`;

figure(
  'draftsword',
  0.75,
  0.85,
  DRAFT_FRAME +
    glsl`
float body(vec3 p, out float mat) {
  float d = draftFrame(p, mat);
  // A paper-boat helmet.
  ADD(sdTaper(p, vec3(0.0, 1.24, 0.0), vec3(0.0, 1.46, -0.03), 0.15, 0.015), 1.0)
  // The shield arm holds a half-drawn buckler; the sword arm swings with the attack.
  ADD(sdCapsule(p, vec3(-0.15, 0.86, 0.0), vec3(-0.26, 0.68, 0.18), 0.038), 2.0)
  ADD(sdEllipsoid(p - vec3(-0.27, 0.68, 0.24), vec3(0.15, 0.18, 0.03)), 0.0)
  vec3 hand = vec3(0.26, 0.72 + qCast * 0.3, 0.2 + qLunge * 0.6);
  vec3 tip = hand + vec3(0.04, 0.5 - qLunge * 1.4, 0.16 + qLunge * 1.1);
  ADD(sdCapsule(p, vec3(0.15, 0.86, 0.0), hand, 0.038), 2.0)
  ADD(sdTaper(p, hand, tip, 0.035, 0.006), 1.0)
  ADD(sdCapsule(p, hand + vec3(-0.08, 0.02, 0.0), hand + vec3(0.08, 0.02, 0.0), 0.018), 3.0)
  return d;
}`,
  DRAFT_DETAIL,
  true,
);

figure(
  'draftbow',
  0.75,
  0.85,
  DRAFT_FRAME +
    glsl`
float body(vec3 p, out float mat) {
  float d = draftFrame(p, mat);
  // A hood, and a quiver of pencils on the back.
  ADD(sdTaper(p, vec3(0.0, 1.22, -0.05), vec3(0.0, 1.38, -0.2), 0.14, 0.02), 0.0)
  ADD(sdCapsule(p, vec3(0.1, 0.62, -0.17), vec3(-0.05, 0.98, -0.2), 0.06), 1.0)
  ADD(sdCapsule(p, vec3(-0.07, 1.0, -0.2), vec3(-0.15, 1.16, -0.21), 0.012), 3.0)
  ADD(sdCapsule(p, vec3(-0.03, 1.0, -0.2), vec3(-0.06, 1.19, -0.21), 0.012), 3.0)
  // The bow: two limbs out of one grip, and a string pulled back while it shoots.
  vec3 grip = vec3(0.1, 0.9, 0.4);
  ADD(sdCapsule(p, vec3(0.15, 0.88, 0.0), grip, 0.036), 2.0)
  vec3 top = grip + vec3(0.0, 0.4, -0.12), low = grip + vec3(0.0, -0.4, -0.12);
  ADD(min(sdCapsule(p, grip, grip + vec3(0.0, 0.24, 0.0), 0.022),
          sdCapsule(p, grip + vec3(0.0, 0.24, 0.0), top, 0.018)), 1.0)
  ADD(min(sdCapsule(p, grip, grip + vec3(0.0, -0.24, 0.0), 0.022),
          sdCapsule(p, grip + vec3(0.0, -0.24, 0.0), low, 0.018)), 1.0)
  vec3 nock = vec3(0.1, 0.9, 0.28 - qCast * 0.22);
  ADD(min(sdCapsule(p, top, nock, 0.006), sdCapsule(p, nock, low, 0.006)), 3.0)
  ADD(sdCapsule(p, vec3(-0.15, 0.86, 0.0), nock, 0.034), 2.0)
  ADD(sdCapsule(p, nock, nock + vec3(0.0, 0.0, 0.36), 0.009), 3.0)
  return d;
}`,
  DRAFT_DETAIL,
  true,
);

for (const f of FIGURES) {
  registerArchetype({
    id: f.id,
    boundY: f.y,
    boundR: f.r,
    steps: 56,
    glsl: PRELUDE + f.body + f.detail + WRAP(f.selfGuard),
  });
}

/** The archetype ids this file registers: the bestiary page and the tests list them. */
export const VARIETY_ARCHETYPES = FIGURES.map((f) => f.id);
