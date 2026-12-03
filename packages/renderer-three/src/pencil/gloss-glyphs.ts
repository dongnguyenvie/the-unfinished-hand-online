// The marks of the Glossator's branches (docs/content/skill-effects.md §4.10), each branch with shapes and a colour
// family of its own. Red-Pen, bright red: the corrections over a foe (three signs in a row), one sign's stamp, the
// finisher's verdict and the Blotch's puddle. Sketch-Guard, graphite and blueprint blue: the ruled line, a soldier's
// foot, the volley's bracket, the erase tag and the eraser's sweep. Blank Page, green-ochre on paper white: a mending
// Word and the ring of Stand By You. A held quad is put again every frame and carries what its shape needs in
// `vParams.y`. All of them are on the effect page `glossator` (vendor/gfx/passes/fx.js, skill-effects.md §6.5).
import { registerFx } from './vendor/gfx/passes/fx.js';

export const GLOSS_FX = [
  'corrections',
  'corstamp',
  'redverdict',
  'redpool',
  'ruleline',
  'soldierfoot',
  'volleymark',
  'erasetag',
  'rubbed',
  'pageword',
  'stetring',
] as const;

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
  'glossator',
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
  'glossator',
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
  'glossator',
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
  'glossator',
);

// The Sketch-Guard's shapes (docs/content/skill-effects.md §4.10). Its colours come in as `col` (blueprint blue, or red
// for a foe's line), graphite is fixed. Helpers are defined once, here, and the shapes below use them: every effect
// program holds every shape's source, so a helper name may be defined only once.
//
// Ground quads (`ruleline`, `soldierfoot`): one unit is the size the caller gave, in metres, and `vMore.y` the aspect, so
// `p` runs over the same metres both ways. Billboards: one unit is the size. Strokes are in CSS pixels (`px`), never `pen`,
// which would eat these small lines.
registerFx(
  'ruleline',
  `
float bwGuardSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
float bwGuardFill(float d, float aa) { return 1.0 - smoothstep(-aa, aa, d); }
float bwGuardStroke(float d, float w, float aa) { return 1.0 - smoothstep(w - aa, w + aa, abs(d)); }
vec4 fx_ruleline(vec2 uv, float life, float seed, vec4 col) {
  float thick = floor(vParams.y + 0.5);
  float aspect = vMore.y;
  vec2 p = vec2(uv.x, uv.y * aspect);
  float px = max(gPx2.x, gPx2.y * aspect);
  float aa = 0.7 * px;
  // Metres per unit: a tick each quarter metre, a long one each metre.
  float metres = max(vPosSize.w, 0.05);
  float wl = (2.0 + 1.4 * thick) * px;
  vec3 graphite = vec3(0.36, 0.34, 0.33);
  float ln = bwGuardStroke(p.x, wl, aa);
  float stepP = 0.25 / metres;
  float k = floor(p.y / stepP + 0.5);
  float dq = p.y - k * stepP;
  float longT = 1.0 - step(0.5, fract(k * 0.25));
  float reach = mix(0.4, 0.85, longT);
  float tickD = length(vec2(max(abs(p.x) - reach, 0.0), dq));
  float ticks = bwGuardStroke(tickD, 1.2 * px, aa);
  float endD = abs(abs(p.y) - (aspect - 0.1));
  float bar = max(endD - 1.4 * px, abs(p.x) - 0.85);
  float bars = bwGuardFill(bar, aa);
  // A paper margin under the line, so that it reads on grass and on a pale floor alike.
  vec4 c = mark(vec3(0.96, 0.94, 0.88), bwGuardStroke(p.x, wl + 1.6 * px, aa) * 0.9);
  c = over(mark(graphite, ticks), c);
  c = over(mark(col.rgb, ln), c);
  c = over(mark(col.rgb, bars), c);
  return c * min(col.a, 1.0);
}`,
  'glossator',
);

// A soldier's foot: four drafting corner brackets, a square with its corners only (blueprint blue, quiet).
registerFx(
  'soldierfoot',
  `
vec4 fx_soldierfoot(vec2 uv, float life, float seed, vec4 col) {
  float px = max(gPx2.x, gPx2.y * vMore.y);
  float aa = 0.7 * px;
  vec2 a = abs(vec2(uv.x, uv.y * vMore.y));
  float d = min(bwGuardSeg(a, vec2(0.8, 0.8), vec2(0.34, 0.8)), bwGuardSeg(a, vec2(0.8, 0.8), vec2(0.8, 0.34)));
  float br = bwGuardStroke(d, 1.4 * px, aa);
  vec4 c = over(mark(col.rgb, br), mark(vec3(0.96, 0.94, 0.88), bwGuardStroke(d, 2.6 * px, aa) * 0.7));
  return c * min(col.a, 1.0);
}`,
  'glossator',
);

// The Volley's bracket over an archer: a paper square with its corners drawn in blueprint blue and three arrows falling
// from it. `vParams.y` is 1 while the volley flashes: the strokes are heavier.
registerFx(
  'volleymark',
  `
vec4 fx_volleymark(vec2 uv, float life, float seed, vec4 col) {
  float flash = floor(vParams.y + 0.5);
  float px = max(gPx2.x, gPx2.y * vMore.y);
  float aa = 0.7 * px;
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  vec3 paper = vec3(0.93, 0.90, 0.84);
  float sq = max(abs(p.x), abs(p.y)) - 0.86;
  float fill = bwGuardFill(sq, aa);
  vec2 a = abs(p);
  float br = min(bwGuardSeg(a, vec2(0.86, 0.86), vec2(0.42, 0.86)), bwGuardSeg(a, vec2(0.86, 0.86), vec2(0.86, 0.42)));
  float bracket = bwGuardStroke(br, (1.2 + 0.9 * flash) * px, aa);
  float ad = 10.0;
  for (int i = 0; i < 3; i++) {
    float x = float(i - 1) * 0.42;
    float shaft = bwGuardSeg(p, vec2(x, 0.5), vec2(x, -0.32));
    float head = min(bwGuardSeg(p, vec2(x, -0.32), vec2(x - 0.15, -0.14)), bwGuardSeg(p, vec2(x, -0.32), vec2(x + 0.15, -0.14)));
    ad = min(ad, min(shaft, head));
  }
  float arrows = bwGuardStroke(ad, (0.9 + 0.5 * flash) * px, aa);
  vec4 c = mark(paper, fill * 0.92);
  c = over(mark(col.rgb, bracket), c);
  c = over(mark(col.rgb, arrows), c);
  return c * min(col.a, 1.0);
}`,
  'glossator',
);

// The erase tag over a weak soldier: a small eraser (pink-grey, its sleeve blue) in a dashed blue circle.
registerFx(
  'erasetag',
  `
vec4 fx_erasetag(vec2 uv, float life, float seed, vec4 col) {
  float px = max(gPx2.x, gPx2.y * vMore.y);
  float aa = 0.7 * px;
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  float r = length(p);
  float ang = atan(p.y, p.x);
  float dash = step(0.42, fract(ang * 1.5915 + 0.1));
  float ring = bwGuardStroke(r - 0.84, 0.9 * px, aa) * dash;
  vec2 q = abs(p - vec2(0.0, -0.02)) - vec2(0.33, 0.2);
  float eb = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - 0.1;
  vec3 pink = vec3(0.80, 0.68, 0.68);
  vec3 ink = vec3(0.384, 0.235, 0.118);
  float box = bwGuardFill(eb, aa);
  vec4 c = mark(col.rgb, ring * 0.95);
  c = over(mark(pink, box), c);
  c = over(mark(col.rgb, box * step(0.12, p.x)), c);
  c = over(mark(ink, bwGuardStroke(eb, 0.9 * px, aa) * 0.8), c);
  return c * min(col.a, 1.0);
}`,
  'glossator',
);

// The eraser's sweep over a soldier that is rubbed out: `life` is the progress 0 to 1. A tilted block, pink with its blue
// sleeve, sweeps across twice and leaves a graphite smear that thins; the whole mark goes out at the end.
registerFx(
  'rubbed',
  `
vec4 fx_rubbed(vec2 uv, float life, float seed, vec4 col) {
  float prog = saturate(life);
  float aa = 0.7 * max(gPx2.x, gPx2.y);
  float fade = 1.0 - smoothstep(0.82, 1.0, prog);
  float swing = sin(prog * 12.566);
  vec2 at = vec2(0.52 * swing, -0.08 + 0.1 * abs(swing));
  vec2 e = rot2(-0.55 + 0.12 * swing) * (uv - at);
  vec2 q = abs(e) - vec2(0.31, 0.15);
  float eb = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - 0.05;
  float streak = abs(uv.y + 0.28 + 0.07 * sin(uv.x * 9.0 + seed * 20.0)) - 0.2 * (1.0 - 0.6 * prog);
  float smear = bwGuardFill(streak, 3.0 * aa) * (1.0 - smoothstep(0.6, 0.95, abs(uv.x)));
  smear *= step(0.35, fract(uv.x * 5.0 + uv.y * 9.0 + seed * 7.0));
  vec4 c = mark(vec3(0.36, 0.34, 0.33), smear * (1.0 - 0.7 * prog) * 0.85);
  c = over(mark(vec3(0.96, 0.94, 0.88), bwGuardFill(eb - 0.045, aa)), c);
  c = over(mark(vec3(0.90, 0.56, 0.58), bwGuardFill(eb, aa)), c);
  c = over(mark(col.rgb, bwGuardFill(eb, aa) * step(0.02, e.x)), c);
  c = over(mark(vec3(0.96, 0.94, 0.88), bwGuardFill(eb, aa) * bwGuardStroke(e.x - 0.07, 0.025, aa)), c);
  c = over(mark(FX_INK, bwGuardStroke(eb, 1.3 * aa, aa)), c);
  return c * fade * min(col.a, 1.0);
}`,
  'glossator',
);

// The Blank Page's Words (docs/content/skill-effects.md §4.10): a mending Word, a Word of the party's, a stranger's or a
// foe's, drawn as a ground quad whose unit (its size) is the radius. A torn paper patch in the middle with handwritten lines in the ink (green-ochre; a foe's red), and a soft
// double ring at the full radius. `vParams.y` is whose it is (0 own, 1 party, 2 stranger, 3 foe) plus 0.9 times how far
// its reading has swelled (0 to 1). A foe's ring is heavy and dashed, with crosses; a stranger's is thin and its patch small.
registerFx(
  'pageword',
  `
float bwPageFill(float d, float aa) { return 1.0 - smoothstep(-aa, aa, d); }
float bwPageStroke(float d, float w, float aa) { return 1.0 - smoothstep(w - aa, w + aa, abs(d)); }
vec4 fx_pageword(vec2 uv, float life, float seed, vec4 col) {
  float code = vParams.y + 0.001;
  float whose = floor(code);
  float flare = min(1.0, fract(code) / 0.9);
  float px = max(gPx2.x, gPx2.y);
  float aa = 0.7 * px;
  float r = length(uv);
  float ang = atan(uv.y, uv.x);
  float foe = step(2.5, whose);
  float stranger = step(1.5, whose) * (1.0 - foe);
  vec3 paper = vec3(0.96, 0.95, 0.90);
  vec3 red = vec3(0.78, 0.16, 0.10);
  vec3 ink = mix(col.rgb, red, foe);
  // The patch stays small and thin: a foe's telegraph under the Word must still be read.
  float patchR = mix(0.36, 0.25, stranger) * (1.0 + 0.25 * flare);
  float edge = patchR + 0.03 * sin(ang * 7.0 + seed * 9.0) + 0.02 * sin(ang * 13.0 + seed * 3.0);
  float dPatch = r - edge;
  vec4 c = mark(paper, body(dPatch) * (0.82 - 0.22 * stranger));
  // Three or four lines of handwriting, each broken into words, and a little wobble.
  float lines = 0.0;
  for (int i = 0; i < 4; i++) {
    float fi = float(i);
    float y0 = -0.19 + fi * 0.125;
    float wob = 0.014 * sin(uv.x * 17.0 + fi * 2.1 + seed * 6.0);
    float span = step(abs(uv.x), 0.27 - 0.03 * fi);
    float gaps = step(0.22, fract(uv.x * 4.7 + fi * 0.53 + seed * 4.0));
    lines = max(lines, bwPageStroke(uv.y - y0 - wob, 1.2 * px, aa) * span * gaps);
  }
  c = over(mark(ink, lines * body(dPatch) * mix(1.0, 0.6, stranger)), c);
  // The soft double ring at the full radius; a foe's is heavy and dashed, a stranger's thin.
  float dash = step(0.42, fract(ang * 1.5915 + 0.1));
  float w1 = (1.7 + 0.9 * foe - 0.9 * stranger + 0.8 * flare) * px;
  // A paper edge outside the line of the hero's and the party's, so that it reads on grass.
  c = over(mark(paper, bwPageStroke(r - 0.97, w1 + 1.5 * px, aa) * 0.75 * (1.0 - step(1.5, code))), c);
  float ring = bwPageStroke(r - 0.97, w1, aa) * mix(1.0, dash, foe) * (0.88 + 0.12 * flare);
  ring = max(ring, bwPageStroke(r - 0.9, 0.8 * px, aa) * 0.55 * (1.0 - foe));
  c = over(mark(ink, ring), c);
  // A foe's ring has four crosses on it.
  float xs = 0.0;
  for (int k = 0; k < 4; k++) {
    float a = 0.785 + float(k) * 1.5708;
    vec2 q = uv - 0.97 * vec2(cos(a), sin(a));
    float inside = step(max(abs(q.x), abs(q.y)), 0.07);
    xs = max(xs, bwPageStroke(min(abs(q.x - q.y), abs(q.x + q.y)) * 0.7071, 1.0 * px, aa) * inside);
  }
  c = over(mark(red, xs * foe), c);
  return c * min(col.a, 1.0);
}`,
  'glossator',
);

// The Blank Page's stet ring on the figure it shields (`vParams.y`): while it is wound up, `p` (0 to 0.99) is how far
// four proofreading dots have closed in on the figure; from the release, 2 is the barrier: a double green-ochre ring
// with dots round it on a faint paper fill.
registerFx(
  'stetring',
  `
vec4 fx_stetring(vec2 uv, float life, float seed, vec4 col) {
  float code = vParams.y + 0.001;
  float barrier = step(1.5, code);
  float p = saturate(code) * (1.0 - barrier);
  float px = max(gPx2.x, gPx2.y);
  float aa = 0.7 * px;
  float r = length(uv);
  vec3 paper = vec3(0.96, 0.95, 0.90);
  float dots = 0.0;
  for (int k = 0; k < 4; k++) {
    float a = float(k) * 1.5708 + 0.785;
    vec2 q = uv - mix(0.9, 0.2, p) * vec2(cos(a), sin(a));
    dots = max(dots, bwPageFill(length(q) - 0.09, aa));
  }
  float ring = bwPageStroke(r - 0.82, 1.5 * px, aa) + bwPageStroke(r - 0.92, 1.0 * px, aa) * 0.8;
  float bd = 0.0;
  for (int k = 0; k < 8; k++) {
    float a = float(k) * 0.7854;
    vec2 q = uv - 0.92 * vec2(cos(a), sin(a));
    bd = max(bd, bwPageFill(length(q) - 0.055, aa));
  }
  vec3 green = col.rgb;
  vec4 c = mark(paper, bwPageFill(r - 0.8, aa) * 0.25 * barrier);
  c = over(mark(green, max(ring, bd) * barrier), c);
  c = over(mark(green, dots * (1.0 - barrier)), c);
  return c * min(col.a, 1.0);
}`,
  'glossator',
);
