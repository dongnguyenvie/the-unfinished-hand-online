// The tamer's four companions (docs/content/variety.md), drawn as procedural figures in the pen-and-pencil
// style of the vendored critters: signed distance shapes, three pencils (eColA body, eColB trim, eColC detail),
// ink lines from penLine and the same pose inputs (ePose.x walk phase, .y action, .z action progress, .w move).
// Original work of brushwild-online; it only uses the vendored shader library. Plain JavaScript like the
// vendored archetypes: pencil-view.ts imports it before the renderer compiles its figure programs.
import { registerArchetype } from './vendor/gfx/passes/entities.js';
import { glsl } from './vendor/gfx/shaderlib.js';

const PET_EYE = glsl`
float petEye(vec2 e, float r) {
  float blink = step(0.965, fract(uTime * 0.19 + eLook.x * 3.0));
  return smoothstep(r, r * 0.75, length(e / vec2(1.0, mix(1.0, 0.12, blink))));
}
`;

/** Blot Mastiff: a heavy hound made of one ink blot, drips under its belly, a collar in the trim pencil. */
registerArchetype({
  id: 'blotmastiff',
  boundY: 0.5,
  boundR: 0.95,
  steps: 52,
  glsl:
    PET_EYE +
    glsl`
float mBob, mLunge, mHead, mTail;
void entPose() {
  float mv = ePose.w;
  mBob = abs(sin(ePose.x)) * 0.05 * mv + 0.01 * sin(uTime * 2.2 + eLook.x * 6.0);
  mLunge = 0.0; mHead = 0.0;
  if (ePose.y > 0.5 && ePose.y < 1.5) {
    float k = sin(saturate(ePose.z) * PI);
    mLunge = k * 0.28; mHead = k * 0.35;
  }
  if (ePose.y > 4.5) mBob -= 0.18 * saturate(ePose.z + 0.5);
  mTail = sin(uTime * 7.0 + eLook.x * 5.0) * (0.3 + 0.5 * (1.0 - mv));
}
vec3 mHeadPos() { return vec3(0.0, 0.62 + mBob + mHead * 0.2, 0.42 + mLunge); }
float entMap(vec3 p, out float mat) {
  p.z -= mLunge * 0.5;
  float s = sin(ePose.x) * ePose.w;
  float body = sdEllipsoid(p - vec3(0.0, 0.5 + mBob, 0.0), vec3(0.3, 0.24, 0.46));
  vec3 h = mHeadPos();
  float head = length(p - h) - 0.2;
  float snout = sdCapsule(p, h + vec3(0.0, -0.04, 0.08), h + vec3(0.0, -0.07, 0.27 + mHead * 0.06), 0.1);
  vec3 ep = p - h; ep.x = abs(ep.x);
  float ear = sdEllipsoid(ep - vec3(0.15, 0.06, -0.06), vec3(0.05, 0.13, 0.08));
  float d = smin(body, min(head, snout), 0.08);
  d = smin(d, ear, 0.03);
  float legs = 1e3;
  for (int i = 0; i < 4; i++) {
    float fx = (i % 2 == 0) ? -0.17 : 0.17;
    float fz = (i < 2) ? 0.26 : -0.26;
    float ph = (i == 0 || i == 3) ? s : -s;
    vec3 top = vec3(fx, 0.42 + mBob, fz);
    vec3 foot = vec3(fx, 0.06, fz + ph * 0.16);
    legs = min(legs, sdTaper(p, top, foot, 0.085, 0.06));
  }
  d = smin(d, legs, 0.05);
  float tail = sdTaper(p, vec3(0.0, 0.6 + mBob, -0.42), vec3(mTail * 0.18, 0.78 + mBob, -0.62), 0.06, 0.03);
  d = smin(d, tail, 0.04);
  mat = 0.0;
  float drips = min(length(p - vec3(0.08, 0.24 + mBob - 0.04 * fract(uTime * 0.6), 0.1)) - 0.04,
                    length(p - vec3(-0.1, 0.27 + mBob - 0.05 * fract(uTime * 0.5 + 0.4), -0.12)) - 0.035);
  if (drips < d) { d = drips; mat = 0.0; }
  float collar = sdTorusY((p - h - vec3(0.0, -0.17, -0.1)) * vec3(1.0, 1.6, 1.0), 0.17, 0.035);
  if (collar < d) { d = collar; mat = 1.0; }
  return d * 0.85;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  p.z -= mLunge * 0.5;
  if (mat > 0.5) { s.albedo = eColB; s.cover = 0.9; s.ink = penLine(p.y - 0.4) * 0.4; return; }
  vec3 h = mHeadPos();
  float belly = smoothstep(0.42, 0.3, p.y - mBob) * step(abs(p.z), 0.36);
  s.albedo = mix(eColA, eColC, belly * 0.75);
  s.cover = mix(0.92, 0.35, belly);
  s.wrap = 0.3;
  s.ink = penLine(p.x * 0.6 + sin(p.z * 9.0) * 0.02) * 0.25;
  vec3 f = p - h;
  if (f.z > 0.05) {
    vec2 e = vec2(abs(f.x) - 0.085, f.y - 0.06);
    float eye = petEye(e, 0.035);
    if (eye > 0.3) { s.albedo = eColB; s.cover = 1.0; s.solid = 1.0; s.ink = 0.0; }
    float nose = smoothstep(0.05, 0.035, length(vec2(f.x, f.y + 0.05) - vec2(0.0, 0.0))) * step(0.33, f.z);
    if (nose > 0.5) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; }
  }
}
`,
});

/** Quill Finch: a small bird of three pen strokes, hovering on quick wings with a long quill tail. */
registerArchetype({
  id: 'quillfinch',
  boundY: 0.95,
  boundR: 0.7,
  steps: 40,
  glsl:
    PET_EYE +
    glsl`
vec3 fC; float fFlap, fDart;
void entPose() {
  float t = uTime * 3.0 + eLook.x * 6.28;
  fFlap = sin(uTime * 22.0 + eLook.x * 9.0);
  fDart = 0.0;
  if (ePose.y > 0.5 && ePose.y < 1.5) fDart = sin(saturate(ePose.z) * PI) * 0.35;
  float drop = ePose.y > 4.5 ? saturate(ePose.z + 0.6) * 0.75 : 0.0;
  fC = vec3(0.0, 0.95 + 0.06 * sin(t) - drop, fDart);
}
float entMap(vec3 p, out float mat) {
  vec3 c = p - fC;
  c.zy = rot2(-fDart * 0.6) * c.zy;
  float body = sdEllipsoid(c, vec3(0.13, 0.12, 0.2));
  float head = length(c - vec3(0.0, 0.08, 0.15)) - 0.1;
  float d = smin(body, head, 0.05);
  mat = 0.0;
  float beak = sdTaper(c, vec3(0.0, 0.07, 0.22), vec3(0.0, 0.05, 0.36), 0.035, 0.004);
  if (beak < d) { d = beak; mat = 2.0; }
  vec3 w = c; w.x = abs(w.x);
  w.xy = rot2(0.25 + fFlap * 0.75) * (w.xy - vec2(0.08, 0.04));
  float wing = sdEllipsoid(w - vec3(0.17, 0.0, -0.02), vec3(0.19, 0.022, 0.1));
  if (wing < d) { d = wing; mat = 1.0; }
  float tail = sdTaper(c, vec3(0.0, 0.0, -0.16), vec3(0.0, 0.07, -0.48), 0.05, 0.012);
  if (tail < d) { d = tail; mat = 3.0; }
  return d * 0.85;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 c = p - fC;
  c.zy = rot2(-fDart * 0.6) * c.zy;
  if (mat > 2.5) {
    float along = -c.z;
    s.albedo = eColA; s.cover = 0.85;
    s.ink = max(penLine(c.x), penLine(fract(along * 18.0) - 0.5) * step(0.25, along) * 0.5);
    return;
  }
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.9; return; }
  if (mat > 0.5) { s.albedo = eColA; s.cover = 0.8; s.wrap = 0.5; s.ink = penLine(c.z + 0.02) * 0.6; return; }
  float breast = smoothstep(0.0, -0.08, c.y) * step(0.0, c.z);
  s.albedo = mix(eColA, eColB, breast);
  s.cover = mix(0.82, 0.7, breast);
  s.wrap = 0.4;
  vec3 h = c - vec3(0.0, 0.08, 0.15);
  if (h.z > 0.0) {
    float eye = petEye(vec2(abs(h.x) - 0.055, h.y - 0.02), 0.022);
    if (eye > 0.3) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; }
  }
}
`,
});

/** Hatch Beetle: a cross-hatched dome shell on six legs, with poisoned mandibles. */
registerArchetype({
  id: 'hatchbeetle',
  boundY: 0.36,
  boundR: 0.85,
  steps: 48,
  glsl:
    PET_EYE +
    glsl`
float bBob, bSnap;
void entPose() {
  bBob = abs(sin(ePose.x * 1.5)) * 0.025 * ePose.w + 0.006 * sin(uTime * 2.0 + eLook.x * 6.0);
  bSnap = 0.0;
  if (ePose.y > 0.5 && ePose.y < 1.5) bSnap = sin(saturate(ePose.z) * PI);
  if (ePose.y > 4.5) bBob -= 0.1 * saturate(ePose.z + 0.5);
}
float entMap(vec3 p, out float mat) {
  vec3 q = p - vec3(0.0, 0.3 + bBob, -0.02);
  float shell = sdEllipsoid(q, vec3(0.34, 0.24, 0.42));
  shell = max(shell, -(q.y + 0.08));
  float under = sdEllipsoid(q - vec3(0.0, -0.06, 0.0), vec3(0.3, 0.1, 0.38));
  vec3 hp = p - vec3(0.0, 0.26 + bBob, 0.42 + bSnap * 0.05);
  float head = sdEllipsoid(hp, vec3(0.16, 0.12, 0.12));
  mat = 0.0;
  float d = shell;
  float body = min(under, head);
  if (body < d) { d = body; mat = 1.0; }
  vec3 m = hp; m.x = abs(m.x);
  m.xz = rot2(-0.35 + bSnap * 0.55) * (m.xz - vec2(0.07, 0.08));
  float jaw = sdTaper(m, vec3(0.0, -0.02, 0.0), vec3(0.03, -0.03, 0.16), 0.03, 0.01);
  if (jaw < d) { d = jaw; mat = 2.0; }
  float s = sin(ePose.x * 1.5) * ePose.w;
  vec3 l = p; float side = l.x < 0.0 ? -1.0 : 1.0; l.x = abs(l.x);
  float legs = 1e3;
  for (int i = 0; i < 3; i++) {
    float z = 0.22 - float(i) * 0.22;
    float ph = (i == 1 ? -s : s) * side;
    vec3 a = vec3(0.24, 0.22 + bBob, z);
    vec3 knee = vec3(0.42, 0.22 + bBob, z + ph * 0.06);
    vec3 foot = vec3(0.46, 0.02, z + ph * 0.12);
    legs = min(legs, min(sdCapsule(l, a, knee, 0.03), sdCapsule(l, knee, foot, 0.025)));
  }
  if (legs < d) { d = legs; mat = 1.0; }
  return d * 0.85;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.85; s.ink = 0.0; return; }
  if (mat > 0.5) {
    s.albedo = eColB; s.cover = 0.75; s.wrap = 0.3;
    vec3 hp = p - vec3(0.0, 0.26 + bBob, 0.42 + bSnap * 0.05);
    if (hp.z > 0.06) {
      float eye = petEye(vec2(abs(hp.x) - 0.08, hp.y - 0.03), 0.026);
      if (eye > 0.3) { s.albedo = eColC; s.cover = 1.0; s.solid = 1.0; }
    }
    return;
  }
  vec3 q = p - vec3(0.0, 0.3 + bBob, -0.02);
  float hatch = max(penLine((fract((q.x + q.z) * 9.0 + eLook.x) - 0.5) / 9.0),
                    penLine((fract((q.x - q.z) * 9.0) - 0.5) / 9.0));
  float seam = penLine(q.x) * step(-0.05, q.y);
  s.albedo = eColA;
  s.cover = 0.86;
  s.wrap = 0.25;
  s.ink = max(hatch * 0.55, seam);
}
`,
});

/** Smudge Moth: a soft grey moth rubbed out of a thumbprint, wide smudged wings and a faint glow. */
registerArchetype({
  id: 'smudgemoth',
  boundY: 1.0,
  boundR: 0.8,
  steps: 40,
  glsl:
    PET_EYE +
    glsl`
vec3 oC; float oFlap, oCast;
void entPose() {
  float t = uTime * 1.7 + eLook.x * 6.28;
  oFlap = sin(uTime * 9.0 + eLook.x * 7.0);
  oCast = 0.0;
  if (ePose.y > 0.5 && ePose.y < 1.5) oCast = sin(saturate(ePose.z) * PI);
  float drop = ePose.y > 4.5 ? saturate(ePose.z + 0.6) * 0.8 : 0.0;
  oC = vec3(0.05 * sin(t * 0.8), 1.0 + 0.09 * sin(t) - drop, 0.0);
}
float entMap(vec3 p, out float mat) {
  vec3 c = p - oC;
  float body = sdTaper(c, vec3(0.0, -0.02, -0.18), vec3(0.0, 0.03, 0.1), 0.06, 0.09);
  float head = length(c - vec3(0.0, 0.05, 0.16)) - 0.075;
  float d = smin(body, head, 0.05);
  mat = 0.0;
  vec3 w = c; w.x = abs(w.x);
  w.xy = rot2(0.15 + oFlap * (0.55 + oCast * 0.3)) * (w.xy - vec2(0.05, 0.02));
  float fore = sdEllipsoid(w - vec3(0.24, 0.0, 0.06), vec3(0.24, 0.018, 0.15));
  float hind = sdEllipsoid(w - vec3(0.17, -0.01, -0.12), vec3(0.15, 0.016, 0.11));
  float wing = min(fore, hind);
  if (wing < d) { d = wing; mat = 1.0; }
  vec3 a = c; a.x = abs(a.x);
  float ant = sdCapsule(a, vec3(0.02, 0.1, 0.2), vec3(0.09, 0.22, 0.3), 0.01);
  if (ant < d) { d = ant; mat = 2.0; }
  return d * 0.85;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  vec3 c = p - oC;
  if (mat > 1.5) { s.albedo = INK_BLACK; s.cover = 0.9; return; }
  if (mat > 0.5) {
    vec3 w = c; w.x = abs(w.x);
    vec2 v = voronoi(w.xz * 7.0 + eLook.x * 13.0);
    float spot = smoothstep(0.32, 0.2, v.x);
    s.albedo = mix(eColA, eColC, spot * 0.8);
    s.cover = mix(0.55, 0.8, spot);
    s.wrap = 0.7;
    s.glow = 0.25 + oCast * 0.4;
    s.ink = penLine((v.x - 0.26) / 7.0) * 0.35;
    return;
  }
  s.albedo = eColB;
  s.cover = 0.6;
  s.soft = 0.6;
  s.wrap = 0.6;
  vec3 h = c - vec3(0.0, 0.05, 0.16);
  if (h.z > 0.0) {
    float eye = petEye(vec2(abs(h.x) - 0.04, h.y), 0.022);
    if (eye > 0.3) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; }
  }
}
`,
});
