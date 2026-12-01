// The mounts a rider sits on (mmo.md §13.3): a horse, a stag and a bird folded from paper, drawn as procedural figures in
// the pen-and-pencil style of the vendored critters. Signed distance shapes cut flat into facets, the crease lines
// of the fold in ink, three pencils (eColA the sheet, eColB the saddle cloth, mane and tail, eColC the hooves and
// eye) and the same pose inputs (ePose.x walk phase, .w move). Original work of brushwild-online; it only uses the
// vendored shader library. Plain JavaScript like the vendored archetypes: pencil-view.ts imports it before the
// renderer compiles its figure programs.
import { registerArchetype } from './vendor/gfx/passes/entities.js';
import { glsl } from './vendor/gfx/shaderlib.js';

/** Paper Steed: a folded paper horse, faceted body, a paper-strip mane and tail, legs that swing with its speed. */
registerArchetype({
  id: 'paper_steed',
  boundY: 0.78,
  boundR: 1.05,
  steps: 52,
  glsl: glsl`
float hBob, hNod, hSway;
void entPose() {
  float mv = ePose.w;
  hBob = abs(sin(ePose.x)) * 0.06 * mv + 0.012 * sin(uTime * 1.8 + eLook.x * 6.0);
  hNod = sin(ePose.x * 2.0) * 0.07 * mv + 0.025 * sin(uTime * 1.1 + eLook.x * 4.0);
  hSway = sin(uTime * 3.0 + eLook.x * 5.0) * (0.35 + 0.65 * mv);
}
// A folded prism: a box with its four long edges cut off, the facets of a paper fold.
float sdFold(vec3 p, vec3 b) {
  vec3 q = abs(p);
  float cut = (q.x / b.x + q.y / b.y - 1.4) * min(b.x, b.y) * 0.7;
  return max(sdBox(p, b), cut);
}
vec3 hHead() { return vec3(0.0, 1.4 + hBob + hNod, 0.66); }
float entMap(vec3 p, out float mat) {
  float s = sin(ePose.x) * ePose.w;
  float body = sdFold(p - vec3(0.0, 0.9 + hBob, 0.0), vec3(0.2, 0.18, 0.5));
  vec3 h = hHead();
  float neck = sdTaper(p, vec3(0.0, 1.0 + hBob, 0.36), h, 0.13, 0.085);
  float head = sdTaper(p, h, h + vec3(0.0, -0.17, 0.3), 0.11, 0.065);
  head = max(head, abs(p.x) - 0.085);
  vec3 ep = p; ep.x = abs(ep.x);
  float ear = sdTaper(ep, h + vec3(0.05, 0.05, -0.03), h + vec3(0.07, 0.21, -0.07), 0.035, 0.004);
  float d = smin(body, neck, 0.06);
  d = smin(d, min(head, ear), 0.03);
  float legs = 1e3;
  float hooves = 1e3;
  for (int i = 0; i < 4; i++) {
    float fx = (i % 2 == 0) ? -0.12 : 0.12;
    float fz = (i < 2) ? 0.34 : -0.34;
    float ph = (i == 0 || i == 3) ? s : -s;
    vec3 top = vec3(fx, 0.8 + hBob, fz);
    vec3 foot = vec3(fx, 0.06 + max(ph, 0.0) * 0.1, fz + ph * 0.24);
    vec3 knee = mix(top, foot, 0.5) + vec3(0.0, 0.0, (i < 2 ? 0.05 : -0.05) + abs(ph) * 0.04);
    legs = min(legs, min(sdTaper(p, top, knee, 0.07, 0.05), sdTaper(p, knee, foot, 0.05, 0.04)));
    hooves = min(hooves, sdFold(p - foot + vec3(0.0, 0.02, 0.0), vec3(0.055, 0.04, 0.065)));
  }
  d = smin(d, legs, 0.05);
  mat = 0.0;
  if (hooves < d) { d = hooves; mat = 2.0; }
  float mane = sdTaper(p, vec3(0.0, 1.13 + hBob, 0.3), h + vec3(0.0, 0.1, -0.07), 0.06, 0.035);
  mane = max(mane, abs(p.x) - 0.025);
  if (mane < d) { d = mane; mat = 1.0; }
  float tail = sdTaper(p, vec3(0.0, 1.0 + hBob, -0.48), vec3(hSway * 0.12, 0.6 + hBob, -0.78), 0.065, 0.02);
  tail = max(tail, abs(p.x - hSway * 0.06) - 0.03);
  if (tail < d) { d = tail; mat = 1.0; }
  float saddle = sdFold(p - vec3(0.0, 1.07 + hBob, -0.04), vec3(0.23, 0.035, 0.17));
  if (saddle < d) { d = saddle; mat = 1.0; }
  return d * 0.85;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.95; s.solid = 0.6; return; }
  if (mat > 0.5) {
    s.albedo = eColB; s.cover = 0.85; s.wrap = 0.3;
    s.ink = penLine(fract(p.z * 9.0 + p.y * 4.0) - 0.5) * 0.3;
    return;
  }
  s.albedo = eColA; s.cover = 0.72; s.wrap = 0.35;
  vec3 b = p - vec3(0.0, 0.9 + hBob, 0.0);
  // The crease lines of the fold: the ridge along the back and belly, and the diagonal folds across the flank.
  float onBody = step(abs(b.z), 0.5) * step(abs(b.y), 0.2);
  float ridge = penLine(b.x) * onBody;
  float flank = penLine(fract(b.z * 2.4 + abs(b.y) * 2.0) - 0.5) * onBody * step(0.1, abs(b.x)) * 0.5;
  s.ink = max(ridge, flank);
  vec3 f = p - hHead() - vec3(0.0, -0.06, 0.1);
  if (abs(p.x) > 0.06 && f.y > -0.12) {
    float blink = step(0.965, fract(uTime * 0.17 + eLook.x * 3.0));
    float eye = smoothstep(0.034, 0.025, length(vec2(f.z, f.y / mix(1.0, 0.12, blink))));
    if (eye > 0.3) { s.albedo = eColC; s.cover = 1.0; s.solid = 1.0; s.ink = 0.0; }
  }
}
`,
});

/** Ink Stag: a lean paper deer with branching antlers (eColB, the base's trim) and a flicking tail. */
registerArchetype({
  id: 'ink_stag',
  boundY: 0.95,
  boundR: 1.15,
  steps: 52,
  glsl: glsl`
float sBob, sNod, sFlick;
void entPose() {
  float mv = ePose.w;
  sBob = abs(sin(ePose.x)) * 0.07 * mv + 0.012 * sin(uTime * 1.6 + eLook.x * 6.0);
  sNod = sin(ePose.x * 2.0) * 0.05 * mv + 0.03 * sin(uTime * 0.9 + eLook.x * 4.0);
  sFlick = step(0.9, fract(uTime * 0.31 + eLook.x * 2.0)) * sin(uTime * 40.0) * 0.5;
}
float sdFoldS(vec3 p, vec3 b) {
  vec3 q = abs(p);
  float cut = (q.x / b.x + q.y / b.y - 1.4) * min(b.x, b.y) * 0.7;
  return max(sdBox(p, b), cut);
}
vec3 sHead() { return vec3(0.0, 1.5 + sBob + sNod, 0.6); }
float entMap(vec3 p, out float mat) {
  float s = sin(ePose.x) * ePose.w;
  float body = sdFoldS(p - vec3(0.0, 0.95 + sBob, 0.0), vec3(0.17, 0.16, 0.44));
  vec3 h = sHead();
  float neck = sdTaper(p, vec3(0.0, 1.05 + sBob, 0.32), h, 0.11, 0.07);
  float head = sdTaper(p, h, h + vec3(0.0, -0.12, 0.26), 0.09, 0.045);
  head = max(head, abs(p.x) - 0.075);
  vec3 ep = p; ep.x = abs(ep.x);
  float ear = sdTaper(ep, h + vec3(0.06, 0.02, -0.02), h + vec3(0.17, 0.08, -0.06), 0.03, 0.006);
  float d = smin(body, neck, 0.06);
  d = smin(d, min(head, ear), 0.03);
  float legs = 1e3;
  float hooves = 1e3;
  for (int i = 0; i < 4; i++) {
    float fx = (i % 2 == 0) ? -0.1 : 0.1;
    float fz = (i < 2) ? 0.3 : -0.3;
    float ph = (i == 0 || i == 3) ? s : -s;
    vec3 top = vec3(fx, 0.86 + sBob, fz);
    vec3 foot = vec3(fx, 0.05 + max(ph, 0.0) * 0.12, fz + ph * 0.26);
    vec3 knee = mix(top, foot, 0.5) + vec3(0.0, 0.0, (i < 2 ? 0.06 : -0.07) + abs(ph) * 0.04);
    legs = min(legs, min(sdTaper(p, top, knee, 0.055, 0.035), sdTaper(p, knee, foot, 0.035, 0.028)));
    hooves = min(hooves, sdFoldS(p - foot + vec3(0.0, 0.02, 0.0), vec3(0.04, 0.035, 0.05)));
  }
  d = smin(d, legs, 0.04);
  mat = 0.0;
  if (hooves < d) { d = hooves; mat = 2.0; }
  // Antlers: a beam on each side, two tines off it, all in the trim pencil.
  vec3 a0 = h + vec3(0.04, 0.07, -0.04);
  vec3 a1 = a0 + vec3(0.1, 0.2, -0.08);
  vec3 a2 = a1 + vec3(0.06, 0.18, -0.02);
  float antler = min(sdTaper(ep, a0, a1, 0.025, 0.018), sdTaper(ep, a1, a2, 0.018, 0.006));
  antler = min(antler, sdTaper(ep, mix(a0, a1, 0.55), mix(a0, a1, 0.55) + vec3(-0.02, 0.12, 0.08), 0.014, 0.004));
  antler = min(antler, sdTaper(ep, a1, a1 + vec3(0.12, 0.06, 0.02), 0.014, 0.004));
  if (antler < d) { d = antler; mat = 1.0; }
  float tail = sdTaper(p, vec3(0.0, 1.06 + sBob, -0.42), vec3(sFlick * 0.06, 1.12 + sBob, -0.54), 0.05, 0.03);
  if (tail < d) { d = tail; mat = 1.0; }
  float saddle = sdFoldS(p - vec3(0.0, 1.12 + sBob, -0.04), vec3(0.2, 0.035, 0.16));
  if (saddle < d) { d = saddle; mat = 1.0; }
  return d * 0.85;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.95; s.solid = 0.6; return; }
  if (mat > 0.5) {
    s.albedo = eColB; s.cover = 0.85; s.wrap = 0.3;
    s.ink = penLine(fract(p.y * 10.0 + p.z * 3.0) - 0.5) * 0.25;
    return;
  }
  s.albedo = eColA; s.cover = 0.72; s.wrap = 0.35;
  vec3 b = p - vec3(0.0, 0.95 + sBob, 0.0);
  float onBody = step(abs(b.z), 0.44) * step(abs(b.y), 0.18);
  // Ink spots down the flank, the stag's dapple, and the ridge of the fold along its back.
  vec2 cell = fract(vec2(b.z * 6.0, b.y * 7.0)) - 0.5;
  float spot = smoothstep(0.2, 0.12, length(cell)) * onBody * step(0.08, abs(b.x)) * step(0.0, b.y);
  float ridge = penLine(b.x) * onBody;
  s.ink = max(ridge, spot * 0.6);
  vec3 f = p - sHead() - vec3(0.0, -0.04, 0.08);
  if (abs(p.x) > 0.05 && f.y > -0.1) {
    float blink = step(0.965, fract(uTime * 0.19 + eLook.x * 3.0));
    float eye = smoothstep(0.03, 0.022, length(vec2(f.z, f.y / mix(1.0, 0.12, blink))));
    if (eye > 0.3) { s.albedo = eColC; s.cover = 1.0; s.solid = 1.0; s.ink = 0.0; }
  }
}
`,
});

/** Quillwing: a great paper bird with quill-feather wings (eColB) that beat as it runs, and a pen-nib beak. */
registerArchetype({
  id: 'quillwing',
  boundY: 0.85,
  boundR: 1.2,
  steps: 52,
  glsl: glsl`
float qBob, qFlap, qNod;
void entPose() {
  float mv = ePose.w;
  qBob = abs(sin(ePose.x)) * 0.05 * mv + 0.015 * sin(uTime * 1.7 + eLook.x * 6.0);
  // Wings half-spread at a run, folded and stirring at rest.
  qFlap = mix(0.15 + 0.08 * sin(uTime * 1.3 + eLook.x * 5.0), 0.55 + 0.45 * sin(uTime * 7.0 + eLook.x * 3.0), mv);
  qNod = sin(ePose.x * 2.0) * 0.06 * mv + 0.03 * sin(uTime * 1.2 + eLook.x * 2.0);
}
vec3 qHead() { return vec3(0.0, 1.55 + qBob + qNod, 0.48); }
float entMap(vec3 p, out float mat) {
  float s = sin(ePose.x) * ePose.w;
  float body = sdEllipsoid(p - vec3(0.0, 1.0 + qBob, -0.02), vec3(0.25, 0.24, 0.42));
  vec3 h = qHead();
  float neck = sdTaper(p, vec3(0.0, 1.12 + qBob, 0.26), h, 0.12, 0.075);
  float head = sdEllipsoid(p - h, vec3(0.085, 0.09, 0.11));
  float d = smin(body, neck, 0.08);
  d = smin(d, head, 0.04);
  mat = 0.0;
  // Two long legs, bird-jointed, with a foot of three toes.
  float legs = 1e3;
  for (int i = 0; i < 2; i++) {
    float fx = (i == 0) ? -0.11 : 0.11;
    float ph = (i == 0) ? s : -s;
    vec3 hip = vec3(fx, 0.9 + qBob, -0.02);
    vec3 foot = vec3(fx, 0.04 + max(ph, 0.0) * 0.14, ph * 0.3);
    vec3 knee = mix(hip, foot, 0.45) + vec3(0.0, 0.0, -0.12);
    legs = min(legs, min(sdTaper(p, hip, knee, 0.05, 0.03), sdTaper(p, knee, foot, 0.025, 0.02)));
    legs = min(legs, sdTaper(p, foot, foot + vec3(0.0, -0.02, 0.12), 0.018, 0.008));
  }
  if (legs < d) { d = legs; mat = 2.0; }
  // The beak: a pen nib, split down the middle.
  float beak = sdTaper(p, h + vec3(0.0, -0.01, 0.07), h + vec3(0.0, -0.05, 0.27), 0.045, 0.004);
  beak = max(beak, -max(abs(p.x) - 0.004, abs(p.y - h.y + 0.03) - 0.02));
  if (beak < d) { d = beak; mat = 2.0; }
  // Each wing: a broad quill, raised by qFlap about the shoulder.
  vec3 w = p - vec3(0.0, 1.12 + qBob, 0.08);
  w.x = abs(w.x) - 0.2;
  w.xy = rot2(-qFlap * 0.9) * w.xy;
  w.xz = rot2(-0.35) * w.xz;
  float wing = sdTaper(w, vec3(0.0), vec3(0.62, 0.02, -0.34), 0.11, 0.03);
  wing = max(wing, abs(w.y) - 0.025);
  // Tail: three quills fanned out behind, the middle one longest.
  float tail = 1e3;
  for (int i = -1; i <= 1; i++) {
    float fi = float(i);
    vec3 t0 = vec3(fi * 0.05, 1.08 + qBob, -0.4);
    vec3 t1 = vec3(fi * 0.2, 1.2 + qBob + (1.0 - abs(fi)) * 0.05, -0.86 + abs(fi) * 0.14);
    tail = min(tail, max(sdTaper(p, t0, t1, 0.06, 0.015), abs(p.y - mix(t0.y, t1.y, 0.5)) - 0.035));
  }
  float plume = min(wing, tail);
  plume = min(plume, sdTaper(p, h + vec3(0.0, 0.07, -0.02), h + vec3(0.0, 0.24, -0.16), 0.02, 0.004));
  if (plume < d) { d = plume; mat = 1.0; }
  float saddle = sdBox(p - vec3(0.0, 1.2 + qBob, -0.06), vec3(0.2, 0.035, 0.16)) - 0.01;
  if (saddle < d) { d = saddle; mat = 1.0; }
  return d * 0.8;
}
void entSurf(vec3 p, float mat, inout Surf s) {
  if (mat > 1.5) { s.albedo = eColC; s.cover = 0.95; s.solid = 0.6; return; }
  if (mat > 0.5) {
    // A quill's vane: barbs drawn as fine slanted ink lines.
    s.albedo = eColB; s.cover = 0.85; s.wrap = 0.35;
    s.ink = penLine(fract(abs(p.x) * 14.0 + p.z * 6.0) - 0.5) * 0.3;
    return;
  }
  s.albedo = eColA; s.cover = 0.7; s.wrap = 0.4;
  vec3 b = p - vec3(0.0, 1.0 + qBob, -0.02);
  // Breast feathers as scallops of ink.
  vec2 sc = vec2(b.x * 9.0 + floor(b.y * 9.0) * 0.5, b.y * 9.0);
  float scallop = penLine(length(fract(sc) - vec2(0.5, 0.0)) - 0.5) * step(0.0, b.z) * 0.45;
  s.ink = scallop;
  vec3 f = p - qHead() - vec3(0.0, 0.015, 0.04);
  if (abs(p.x) > 0.055) {
    float blink = step(0.96, fract(uTime * 0.21 + eLook.x * 3.0));
    float eye = smoothstep(0.028, 0.02, length(vec2(f.z, f.y / mix(1.0, 0.12, blink))));
    if (eye > 0.3) { s.albedo = eColC; s.cover = 1.0; s.solid = 1.0; s.ink = 0.0; }
  }
}
`,
});
