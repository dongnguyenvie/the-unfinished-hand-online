// The mount a rider sits on (mmo.md §13.3): a horse folded from one sheet of paper, drawn as a procedural figure in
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
