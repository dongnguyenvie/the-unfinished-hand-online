// The Glossator's Red-Pen marks (docs/content/skill-effects.md §4.10): the corrections over a foe's head (three signs in
// a row, cut, red and ring), the stamp of one sign landing on its body, and the wet red puddle of the Blotch. Each is a held
// quad put again every frame, so no state is kept here: `vParams.y` carries what the shape needs (its bits, a sign, or
// whose the puddle is and how much of it is still wet). They join the one effect program (vendor/gfx/passes/fx.js).
//
import { registerFx } from './vendor/gfx/passes/fx.js';

export const GLOSS_FX = ['corrections', 'corstamp', 'redverdict', 'redpool'] as const;

/** `corrections`'s code: the kinds in bits 0 to 2 (cut 1, red 2, ring 4; all three is 7), then the bits below. */
export const CORRECTION_FADING = 8;
export const CORRECTION_ON_ME = 16;
/** The newest sign pops while the code holds this times its slot plus one (32, 64 or 96 for the cut, red or ring). */
export const CORRECTION_POP = 32;
/** The three kinds all at once: the loop of strike now. */
export const CORRECTION_ALL = 7;
/** The corrections' height over their width. */
export const CORRECTION_ASPECT = 0.5;

// One sign of the corrections, its disc 0.28 in radius: 0 the cut (two parallel slashes), 1 the red (a solid drop),
// 2 the ring (a hollow circle with an overshooting end). Told apart by silhouette: lines, a mass, a hole.
//
// The mark: three round slots in a fixed order. A sign the foe holds is a solid red disc with the sign in paper white; a
// missing one is a dashed graphite rim with the sign faint inside. All three: a paper plate behind and a red loop round the
// row, pulsing (strike now). On the hero's side of it (written on the hero), a dark plate with a point down and the colours
// turned round. Lines here are drawn in CSS pixels (`px`): the pass's `pen` would eat a disc this small.
registerFx(
  'corrections',
  `
float bwRedSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
float bwRedSign(float k, vec2 p) {
  if (k < 0.5) {
    float s1 = bwRedSeg(p, vec2(-0.135, -0.135), vec2(-0.025, 0.135));
    float s2 = bwRedSeg(p, vec2(0.035, -0.135), vec2(0.145, 0.135));
    return min(s1, s2) - 0.037;
  }
  if (k < 1.5) {
    float round_ = length(p - vec2(0.0, -0.045)) - 0.12;
    float cone = max(dot(vec2(abs(p.x), p.y - 0.19), vec2(0.86, 0.51)), 0.016 - p.y);
    return min(round_, cone);
  }
  float a = atan(p.y, p.x);
  float gap = step(0.5, a) * step(a, 1.15);
  float ring = abs(length(p) - 0.12) - 0.036 + gap;
  return min(ring, bwRedSeg(p, vec2(0.045, 0.112), vec2(0.172, 0.082)) - 0.032);
}
float bwRedFill(float d, float aa) { return 1.0 - smoothstep(-aa, aa, d); }
vec4 fx_corrections(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.5);
  float kinds = mod(code, 8.0);
  float fading = step(8.0, mod(code, 16.0));
  float onMe = step(16.0, mod(code, 32.0));
  float pop = floor(code / 32.0) - 1.0;
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  float px = max(gPx2.x, gPx2.y * vMore.y);
  float aa = 0.6 * px;
  float beat = floor(uTime * 8.0);
  p += fading * (vec2(hash12(vec2(beat, 1.0)), hash12(vec2(beat, 2.0))) - 0.5) * 0.08;
  vec3 red = vec3(0.86, 0.11, 0.07);
  vec3 dark = vec3(0.34, 0.04, 0.03);
  vec3 paper = vec3(0.98, 0.95, 0.89);
  vec3 graphite = vec3(0.36, 0.33, 0.31);
  vec4 c = vec4(0.0);
  float all = step(6.5, kinds);
  if (onMe > 0.5) {
    float plate = min(max(abs(p.x) - 0.95, abs(p.y) - 0.33), max(abs(p.x) * 0.45 - p.y * 0.9 - 0.45, p.y + 0.3));
    c = mark(dark, bwRedFill(plate, aa) * 0.96);
    c = over(mark(paper, bwRedFill(abs(plate) - px, aa) * 0.8), c);
  } else if (all > 0.5) {
    float e = (length(p / vec2(0.96, 0.43)) - 1.0) * 0.43;
    c = mark(paper, bwRedFill(e, aa) * 0.95);
  }
  for (int i = 0; i < 3; i++) {
    float fi = float(i);
    float has = fi < 0.5 ? step(1.0, mod(kinds, 2.0)) : (fi < 1.5 ? step(2.0, mod(kinds, 4.0)) : step(4.0, kinds));
    float s = 1.0 + 0.28 * (1.0 - step(0.5, abs(pop - fi)));
    vec2 q = (p - vec2((fi - 1.0) * 0.6, 0.0)) / s;
    float sd = bwRedSign(fi, q) * s;
    float disc = (length(q) - 0.27) * s;
    if (has > 0.5) {
      vec3 field_ = onMe > 0.5 ? paper : red;
      vec3 sign_ = onMe > 0.5 ? dark : paper;
      c = over(mark(field_, bwRedFill(disc, aa)), c);
      c = over(mark(FX_INK, bwRedFill(abs(disc) - 0.8 * px, aa)), c);
      c = over(mark(sign_, bwRedFill(sd, aa)), c);
    } else {
      float dash = step(0.38, fract(atan(q.y, q.x) * 1.2732 + 0.19));
      vec3 faint = onMe > 0.5 ? vec3(0.86, 0.68, 0.64) : graphite;
      c = over(mark(onMe > 0.5 ? dark : paper, bwRedFill(disc, aa) * 0.62), c);
      c = over(mark(faint, bwRedFill(abs(disc) - 0.9 * px, aa) * dash), c);
      c = over(mark(faint, bwRedFill(sd + 0.012, aa) * 0.62), c);
    }
  }
  if (all > 0.5) {
    float pulse = 1.0 + 0.035 * sin(uTime * 7.0);
    float a = atan(p.y, p.x);
    float e = (length(p / (vec2(0.95, 0.44) * pulse)) - 1.0) * 0.44;
    float second = (length((p - vec2(0.015, 0.01)) / (vec2(0.93, 0.47) * pulse)) - 1.0) * 0.45;
    float line_ = max(bwRedFill(abs(e) - 1.4 * px, aa), bwRedFill(abs(second) - 0.6 * px, aa) * step(0.2, sin(a + 1.0)));
    c = over(mark(onMe > 0.5 ? paper : red, line_), c);
  }
  float flicker = 1.0 - fading * 0.45 * step(0.5, fract(uTime * 4.0));
  return c * flicker * min(col.a, 1.0);
}`,
);

// The stamp of one correction landing on a foe: its red disc and white sign. `vParams.y` is the sign (0 to 2).
registerFx(
  'corstamp',
  `
vec4 fx_corstamp(vec2 uv, float life, float seed, vec4 col) {
  float k = floor(vParams.y + 0.5);
  float aa = 0.25 * gPx;
  vec2 p = uv * 0.34;
  float sd = bwRedSign(k, p) / 0.34;
  float disc = length(uv) - 0.8;
  vec4 c = mark(vec3(0.86, 0.11, 0.07), bwRedFill(disc, gPx) * 0.92);
  c = over(mark(FX_INK, pen(disc)), c);
  c = over(mark(FX_INK, pen(abs(length(uv) - 0.92) - 0.02) * 0.6), c);
  c = over(mark(vec3(0.98, 0.95, 0.89), bwRedFill(sd, aa)), c);
  return c * min(col.a, 1.0);
}`,
);

// The teacher's verdict over a foe struck through: as many heavy red strokes as corrections spent, drawn one after the
// other, and with all three a grade circle round them. 4 is a last strike of The Red Pen: a cross in a circle.
// `vParams.y` is that number plus 0.9 times how far the verdict has run (0 to 1).
registerFx(
  'redverdict',
  `
vec4 fx_redverdict(vec2 uv, float life, float seed, vec4 col) {
  float n = floor(vParams.y + 0.001);
  float t = fract(vParams.y) / 0.9;
  float aa = 0.6 * max(gPx2.x, gPx2.y);
  vec3 red = vec3(0.86, 0.11, 0.07);
  float d = 10.0;
  for (int i = 0; i < 3; i++) {
    float fi = float(i);
    if (fi >= min(n, 3.0)) break;
    float drawn = saturate(t * 6.0 - fi * 0.8);
    vec2 a = vec2(-0.74, -0.18 + (fi - (min(n, 3.0) - 1.0) * 0.5) * 0.34);
    vec2 b = a + vec2(1.48, 0.36);
    if (n > 3.5) {
      if (i > 1) break;
      drawn = saturate(t * 6.0 - fi);
      a = vec2(-0.5, i == 0 ? -0.5 : 0.5);
      b = vec2(0.5, -a.y);
    }
    if (drawn <= 0.0) continue;
    vec2 e = mix(a, b, drawn);
    vec2 pa = uv - a, ba = e - a;
    float h = saturate(dot(pa, ba) / max(dot(ba, ba), 1e-4));
    d = min(d, length(pa - ba * h) - (0.085 - 0.045 * h));
  }
  if (n > 2.5) {
    float ang = atan(uv.y, uv.x);
    float round_ = abs(length(uv * vec2(1.0, 1.08)) - 0.86 - 0.04 * sin(ang * 2.0 + seed * 9.0)) - 0.045;
    float swept = step(fract((1.9 - ang) / 6.2832), saturate(t * 3.5 - 0.5));
    d = min(d, round_ + (1.0 - swept) * 10.0);
  }
  vec4 c = mark(vec3(0.98, 0.95, 0.89), 1.0 - smoothstep(0.05 - aa, 0.05 + aa, d));
  c = over(mark(red, 1.0 - smoothstep(-aa, aa, d)), c);
  return c * (1.0 - smoothstep(0.72, 1.0, t)) * min(col.a, 1.0);
}`,
);

// The Blotch's wet puddle on the ground, with the red drop in it. `vParams.y` is whose it is (LINE_* 0 own, 1 other, 2 foe)
// plus 0.9 times how much of it is still wet (0 to 1): the cells go out as it dries. A foe's is heavy with danger tape.
registerFx(
  'redpool',
  `
vec4 fx_redpool(vec2 uv, float life, float seed, vec4 col) {
  float whose = floor(vParams.y + 0.001);
  float dry = min(1.0, fract(vParams.y) / 0.9);
  float ang = atan(uv.y, uv.x), r = length(uv);
  float edgeR = 0.84 + 0.05 * sin(ang * 5.0 + seed * 9.0) + 0.03 * sin(ang * 11.0 + seed * 3.0);
  float d = r - edgeR;
  float alive = step(hash12(floor(uv * 6.0) + seed * 5.0), dry);
  float inside = body(d) * alive;
  float fade = mix(1.0, 0.6, step(0.5, whose) * (1.0 - step(1.5, whose)));
  vec4 c = mark(vec3(0.62, 0.07, 0.05), inside * (0.8 + 0.2 * hatch(uv, seed)) * fade);
  if (whose > 1.5) {
    float band = step(0.7, r) * step(r, 1.05);
    float tape = step(0.5, fract((uv.x + uv.y) * 3.0)) * step(0.5, fract((uv.x - uv.y) * 3.0));
    c = over(mark(vec3(0.16, 0.02, 0.02), max(body(abs(d) - 0.1), band * tape) * alive), c);
  } else if (whose > 0.5) {
    c = over(mark(vec3(0.75, 0.66, 0.60), pen(d) * 0.5 * alive), c);
  } else {
    c = over(mark(vec3(0.98, 0.25, 0.18), pen(d) * alive), c);
  }
  float sd = bwRedSign(1.0, uv * 0.62) / 0.62;
  c = over(mark(vec3(0.95, 0.70, 0.62), body(sd) * 0.8), c);
  c = over(mark(FX_INK, pen(sd) * 0.8), c);
  return c * min(col.a, 1.0);
}`,
);
