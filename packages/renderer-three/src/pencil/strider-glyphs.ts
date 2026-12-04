// The marks of the Strider's branches (docs/content/skill-effects.md §4.13). Each branch has a shape and a colour family
// of its own, so they are told apart without reading a word: needle, thread and stitches for the Needle, folded paper and
// long open strokes for the Wind-Bow, thorned vines, cords and drops for the Bramble. They are shapes of the effect pass
// (vendor/gfx/passes/fx.js), on its page `strider` (§6.5); nothing here is a program of its own.
//
// A held quad (`put`, `upright`) has no life to run, so `vParams.y` carries what its shape needs to know. `life` does not:
// the pass rounds it.
import { registerFx } from './vendor/gfx/passes/fx.js';
import type { Vec3 } from './pencil-types';

export const STRIDER_FX = [
  'ndlneedle',
  'ndlthread',
  'ndlstitch',
  'wndfold',
  'wnddash',
  'wndstroke',
  'wndeye',
  'brdose',
  'brsplash',
  'brcord',
  'brthorn',
  'brloop',
  'brbed',
  'brbramble',
] as const;

/** The branches' pencils: dark steel and mustard thread; pale teal and paper; dark green and violet venom. */
export const STRIDER_COLORS = {
  STEEL: [0.29, 0.33, 0.41],
  THREAD: [0.85, 0.63, 0.13],
  TEAL: [0.55, 0.82, 0.77],
  PAPER: [0.95, 0.92, 0.85],
  VINE: [0.2, 0.39, 0.24],
  VENOM: [0.54, 0.31, 0.68],
} as const satisfies Record<string, Vec3>;

// The Needle. A held quad of these three carries its progress, 0 to 1, in `vParams.y`; a particle has its life there.

// One needle along uv.y, the point at +y: dark steel with a light along it, an eye at the tail and a little paper round
// it. It slides in, lies, and thins away. The size is half its width, the aspect its length over its width. Over 1.5
// `vParams.y` is a fish hook (the rest over 2 its progress), drawn at an aspect of 1.4.
registerFx(
  'ndlneedle',
  `
float ndlSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
vec4 fx_ndlneedle(vec2 uv, float life, float seed, vec4 col) {
  float t = vParams.y;
  bool hook = t > 1.5;
  if (hook) t -= 2.0;
  float tall = max(vMore.y, 1.0);
  float px = clamp(gPx2.x, 0.02, 0.16);
  float d, eye;
  vec2 p;
  if (hook) {
    p = vec2(uv.x, uv.y * tall);
    vec2 q = p - vec2(0.1, 0.55);
    float bend = q.y > 0.0 ? abs(length(q) - 0.42) : 10.0;
    float shank = ndlSeg(p, vec2(-0.32, -0.8), vec2(-0.32, 0.55));
    float back = min(ndlSeg(p, vec2(0.52, 0.55), vec2(0.52, -0.05)), ndlSeg(p, vec2(0.52, -0.05), vec2(0.16, 0.32)));
    float ring_ = abs(length(p - vec2(-0.32, -1.02)) - 0.22);
    d = min(min(shank, bend), min(back, ring_)) - 0.13;
    eye = 1.0;
  } else {
    float u = uv.y + 0.9 * (1.0 - smoothstep(0.0, 0.16, t));
    p = vec2(uv.x, u * tall);
    float wide = 0.5 * saturate((0.98 - u) / 0.8) * smoothstep(-1.02, -0.9, u) * (1.0 - 0.75 * smoothstep(0.62, 1.0, t));
    d = max(abs(p.x) - wide, (abs(u) - 0.98) * tall);
    // The eye: a slot through the tail.
    eye = length(vec2(p.x / 0.15, (u + 0.74) / 0.12)) - 1.0;
  }
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.22, 0.22 + px * 2.0, d)) * 0.6);
  float inside = 1.0 - smoothstep(-px, px, d);
  c = over(mark(col.rgb, inside), c);
  c = over(mark(mix(col.rgb, FX_PAPER, 0.75), inside * (1.0 - smoothstep(0.06, 0.06 + px, abs(p.x + 0.14))) * step(0.0, 0.2 - d)), c);
  c = over(mark(FX_PAPER, (1.0 - smoothstep(-0.2, 0.2, eye)) * inside), c);
  c = over(mark(FX_INK * 0.45, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  return c * (1.0 - smoothstep(0.82, 1.0, t)) * min(col.a, 1.0);
}`,
  'strider',
);

// A length of thread along uv.y, twisted and inked down its sides, sewn out from its tail. Pieces laid end to end make
// one line: its ends are not drawn shut. The size is half the width of its paper edge.
registerFx(
  'ndlthread',
  `
vec4 fx_ndlthread(vec2 uv, float life, float seed, vec4 col) {
  float t = vParams.y;
  float tall = max(vMore.y, 1.0);
  float px = clamp(gPx2.x, 0.02, 0.2);
  float d = abs(uv.x) - 0.46;
  float twist = step(0.66, fract(uv.y * tall * 0.42 + uv.x * 0.55 + seed * 7.0));
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.78 - px, 0.78 + px, abs(uv.x))) * 0.45);
  c = over(mark(mix(col.rgb, FX_INK, 0.5 * twist), 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(FX_INK * 0.55, (1.0 - smoothstep(px, 2.0 * px, abs(d))) * 0.85), c);
  float sewn = step(uv.y, mix(-1.0, 1.02, smoothstep(0.0, 0.22, t)));
  return c * sewn * (1.0 - smoothstep(0.74, 1.0, t)) * min(col.a, 1.0);
}`,
  'strider',
);

// Stitches. On the ground: a ring of running stitch at the quad's size, sewn round as it begins, a needle hole at both
// ends of each. Standing: a row of crossed stitches on one line of thread, sewn one after the other; the whole part of
// `vParams.y` is how many (1 to 4, and 3 for none), and it is drawn at an aspect of 0.5.
registerFx(
  'ndlstitch',
  `
vec4 fx_ndlstitch(vec2 uv, float life, float seed, vec4 col) {
  float t = fract(vParams.y);
  float fade = (1.0 - smoothstep(0.76, 1.0, t)) * min(col.a, 1.0);
  vec3 hole = vec3(0.16, 0.18, 0.24);
  if (vMore.x > 0.5) {
    // In metres, so that a wide ring has more stitches of the same size.
    float m = max(vPosSize.w, 0.3);
    float px = clamp(gPx * m, 0.008, 0.07);
    float turn = fract(atan(uv.x, uv.y) / 6.2832 + seed);
    float n = floor(clamp(m * 4.2, 7.0, 28.0));
    float cell = 5.72 * m / n;
    float k = fract(turn * n) - 0.45;
    vec2 q = vec2(k * cell, (length(uv) - 0.91) * m - k * 0.2);
    float half_ = cell * 0.3;
    float d = max(abs(q.y) - 0.085, abs(q.x) - half_);
    float ends = length(vec2(abs(q.x) - half_ - 0.03, q.y)) - 0.085;
    vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.07, 0.07 + px * 2.0, min(d, ends))) * 0.55);
    c = over(mark(col.rgb, 1.0 - smoothstep(-px, px, d)), c);
    c = over(mark(FX_INK * 0.55, (1.0 - smoothstep(px, 2.0 * px, abs(d))) * 0.9), c);
    c = over(mark(hole, 1.0 - smoothstep(-px, px, ends)), c);
    return c * step(turn, smoothstep(0.0, 0.26, t) * 1.01) * fade;
  }
  float count = floor(vParams.y);
  if (count < 0.5) count = 3.0;
  vec2 p = vec2(uv.x, uv.y * 0.5);
  float px = clamp(gPx2.x * 0.8, 0.012, 0.06);
  float cross_ = 10.0, ends = 10.0;
  float first = -(count - 1.0) * 0.24;
  for (int i = 0; i < 4; i++) {
    float f = float(i);
    if (f >= count || t < f * 0.07) break;
    vec2 q = p - vec2(first + f * 0.48, 0.045 * sin(f * 2.4 + seed * 20.0));
    vec2 a = abs(q);
    // Both strokes of the cross at once, by symmetry.
    vec2 ba = vec2(0.16, 0.25);
    float one = length(q - ba * clamp(dot(q, ba) / dot(ba, ba), -1.0, 1.0));
    vec2 r = vec2(-q.x, q.y);
    float two = length(r - ba * clamp(dot(r, ba) / dot(ba, ba), -1.0, 1.0));
    cross_ = min(cross_, min(one, two));
    ends = min(ends, length(a - ba));
  }
  float line_ = max(abs(p.y - 0.025 * sin(p.x * 9.0 + seed * 9.0)) - 0.018, abs(p.x) - count * 0.24 - 0.04);
  float d = cross_ - 0.058;
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.065, 0.065 + px * 2.0, d)) * 0.7);
  c = over(mark(col.rgb * 0.8, 1.0 - smoothstep(-px, px, line_)), c);
  c = over(mark(col.rgb, 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(FX_INK * 0.55, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  c = over(mark(hole, 1.0 - smoothstep(-px, px, ends - 0.05)), c);
  return c * fade;
}`,
  'strider',
);

// The Wind-Bow: folded paper and moving air, in pale teal and paper, each edged in a darker ink of its own colour so that
// it stands out on a pale road. `vColor` is that colour: an enemy's is red.

// A folded paper arrow along uv.y, the point at +y: a head of two faces round a centre crease, a shaft creased like a fan
// and two swept flights. The size is half the width of its flights, the aspect its length over that width. `vParams.y`
// is how far it is folded up, 0 (straight) to 1 (a tight zigzag).
registerFx(
  'wndfold',
  `
vec4 fx_wndfold(vec2 uv, float life, float seed, vec4 col) {
  float fold = saturate(vParams.y);
  float tall = max(vMore.y, 3.0);
  float px = clamp(gPx2.x, 0.025, 0.16);
  vec2 p = vec2(uv.x, uv.y * tall);
  float neck = tall - 2.1;
  // The shaft: creases every 0.75, thrown out to a zigzag as it folds.
  float swing = (0.05 + 0.38 * fold) * saturate((neck - p.y) / 0.7) * saturate((p.y + tall - 1.3) / 0.7);
  float xc = swing * (abs(fract(p.y / 1.5 + 0.25) - 0.5) * 4.0 - 1.0);
  float shaft = max((abs(p.x - xc) - 0.31 - 0.08 * fold) * (1.0 - 0.35 * fold), max(p.y - neck - 0.4, 0.2 - tall - p.y));
  vec2 q = vec2(abs(p.x), p.y - neck);
  float head = max(dot(q - vec2(0.95, -0.25), vec2(0.925, 0.38)), dot(q - vec2(0.0, 0.42), vec2(-0.577, -0.816)));
  vec2 f = vec2(abs(p.x), p.y + tall);
  float swept = f.y + f.x * 1.1;
  float flight = max(f.x - 0.9 + 0.22 * fold, max(1.0 - swept, swept - 2.25) * 0.67);
  float d = min(shaft, min(head, flight));
  float crease = p.y / 0.75 + 0.5;
  vec3 paper = vec3(0.97, 0.95, 0.89);
  vec3 ink = col.rgb * 0.38;
  vec3 face;
  float fine;
  if (head <= min(shaft, flight)) {
    face = p.x > 0.0 ? col.rgb : paper;
    fine = abs(p.x);
  } else if (flight <= shaft) {
    face = p.x > 0.0 ? mix(col.rgb, paper, 0.55) : col.rgb;
    fine = abs(swept - 1.62) * 0.7;
  } else {
    face = mod(floor(crease), 2.0) < 0.5 ? paper : mix(col.rgb, paper, 0.12 + 0.2 * (1.0 - fold));
    fine = (0.5 - abs(fract(crease) - 0.5)) * 0.75;
  }
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.2, 0.2 + px * 2.0, d)) * 0.65);
  float inside = 1.0 - smoothstep(-px, px, d);
  c = over(mark(face, inside), c);
  c = over(mark(ink, inside * (1.0 - smoothstep(px * 0.4, px * 1.2, fine)) * 0.6), c);
  c = over(mark(ink, 1.0 - smoothstep(px * 0.7, px * 1.7, abs(d))), c);
  return c * min(col.a, 1.0);
}`,
  'strider',
);

// A dotted line of air along uv.y: short dashes that march toward +y. The size is half its width, the aspect its length
// over its width; `vParams.y` is how far into a dash the march is.
registerFx(
  'wnddash',
  `
vec4 fx_wnddash(vec2 uv, float life, float seed, vec4 col) {
  float tall = max(vMore.y, 1.0);
  float px = clamp(gPx2.x, 0.04, 0.3);
  vec2 p = vec2(uv.x, uv.y * tall);
  float k = (fract(p.y / 5.0 - vParams.y) - 0.5) * 5.0;
  float d = length(vec2(p.x, max(abs(k) - 1.0, 0.0))) - 0.46;
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.34, 0.34 + px * 2.0, d)) * 0.7);
  c = over(mark(col.rgb, 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(col.rgb * 0.36, (1.0 - smoothstep(px, 2.0 * px, abs(d))) * 0.9), c);
  return c * saturate((tall - abs(p.y)) * 0.6) * min(col.a, 1.0);
}`,
  'strider',
);

// One long open stroke of air along uv.y: its head at +y, its tail curled over to one side (`seed` under a half: to -x),
// a thin second line beside it. `vParams.y` is its life, 0 to 1: it is drawn from the head back and then leaves the head,
// and is whole from 0.4 to 0.55. The size is half its width, the aspect its length over its width (3 at the least).
registerFx(
  'wndstroke',
  `
vec4 fx_wndstroke(vec2 uv, float life, float seed, vec4 col) {
  float t = vParams.y;
  float tall = max(vMore.y, 3.0);
  float px = clamp(gPx2.x, 0.03, 0.2);
  vec2 p = vec2(seed < 0.5 ? -uv.x : uv.x, uv.y * tall);
  vec2 at = vec2(0.43, 1.0 - tall);
  float away = smoothstep(at.y, at.y + 2.5, p.y);
  float x = 0.17 * sin(p.y * 0.5 + seed * 17.0) * away;
  // A pen's stroke: broadest a third of the way from the head, thin into the curl.
  float wide = 0.06 + 0.26 * saturate(1.0 - abs((tall - p.y) / (2.0 * tall) - 0.33) * 1.7);
  float d = max(abs(p.x - x) - wide, max(at.y - p.y, p.y - tall + 0.1));
  vec2 v = p - at;
  float u = fract(atan(v.y, v.x) / 6.2832 + 0.5);
  if (u < 0.8) d = min(d, abs(length(v) - 0.43 * (1.0 - 0.45 * u)) - 0.1 * (1.0 - 0.6 * u));
  // The second line, shorter and thin.
  float two = max(abs(p.x - x + 0.62) - 0.06, abs(p.y - tall * 0.05) - tall * 0.45);
  float g = 0.5 - 0.5 * uv.y;
  float show = step(g, smoothstep(0.0, 0.4, t) * 1.02) * step(smoothstep(0.55, 1.0, t) * 1.05 - 0.02, g);
  vec3 ink = col.rgb * 0.5;
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.14, 0.14 + px * 2.0, d)) * 0.6);
  // Paper at its heart, the colour out at its edges: air, not a rail.
  vec3 air = mix(vec3(0.97, 0.95, 0.89), col.rgb, smoothstep(0.15, 0.9, abs(p.x - x) / wide));
  c = over(mark(air, (1.0 - smoothstep(-px, px, d)) * 0.92), c);
  c = over(mark(ink, (1.0 - smoothstep(px * 0.6, px * 1.6, abs(d))) * (p.x - x < 0.12 ? 0.95 : 0.35)), c);
  c = over(mark(mix(col.rgb, ink, 0.55), (1.0 - smoothstep(-px, px, two)) * 0.85), c);
  return c * show * min(col.a, 1.0);
}`,
  'strider',
);

// A hawk's eye in a few long strokes: two lids that sweep past their corners, a brow, the stripe under it and a round
// iris. Upright at an aspect of 0.62. `vParams.y` is its life: it opens as it comes and shuts as it goes.
registerFx(
  'wndeye',
  `
vec4 fx_wndeye(vec2 uv, float life, float seed, vec4 col) {
  float t = vParams.y;
  float open_ = smoothstep(0.0, 0.07, t) * (1.0 - smoothstep(0.93, 1.0, t));
  vec2 p = vec2(uv.x, uv.y * 0.62);
  float px = clamp(gPx * 0.8, 0.015, 0.07);
  float s = p.x / 0.72;
  float bowl = 1.0 - s * s;
  float flick = max(-bowl, 0.0) * 0.22;
  float top = bowl > 0.0 ? 0.3 * open_ * bowl : flick;
  float bot = bowl > 0.0 ? -0.23 * open_ * bowl : flick;
  float slope = 1.0 + abs(s) * 0.5;
  float ends = abs(p.x) - 0.94;
  float lids = max(min(abs(p.y - top), abs(p.y - bot)) / slope - 0.052 * saturate((0.98 - abs(p.x)) * 2.4), ends);
  float arch = 0.5 - 0.22 * (p.x + 0.1) * (p.x + 0.1);
  float brow = max(abs(p.y - arch) - 0.06 * saturate(0.5 - p.x * 0.6), abs(p.x + 0.02) - 0.84);
  vec2 a = vec2(0.14, -0.2), ba = vec2(-0.16, -0.34);
  float stripe = length(p - a - ba * saturate(dot(p - a, ba) / dot(ba, ba))) - 0.05;
  float strokes = min(lids, min(brow, stripe));
  float almond = max(max(p.y - top, bot - p.y), abs(p.x) - 0.72);
  float iris = max(length(p - vec2(0.05, 0.03)) - 0.2, almond);
  float pupil = max(length(p - vec2(0.07, 0.03)) - 0.085, almond);
  vec3 ink = col.rgb * 0.36;
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.07, 0.07 + px * 2.0, min(strokes, almond))) * 0.75);
  c = over(mark(vec3(0.97, 0.95, 0.89), 1.0 - smoothstep(-px, px, almond)), c);
  c = over(mark(col.rgb, 1.0 - smoothstep(-px, px, iris)), c);
  c = over(mark(ink, max(1.0 - smoothstep(px, 2.0 * px, abs(iris)), 1.0 - smoothstep(-px, px, pupil))), c);
  c = over(mark(mix(col.rgb, ink, 0.6), 1.0 - smoothstep(-px, px, strokes)), c);
  c = over(mark(ink, (1.0 - smoothstep(px, 2.0 * px, abs(strokes))) * 0.8), c);
  return c * smoothstep(0.0, 0.03, t) * min(col.a, 1.0);
}`,
  'strider',
);

// The Bramble: thorned ink vines and cords on the ground, in dark green, and violet venom. `vColor` is the vine or the
// venom; whose a ground mark is (LINE_*) is in `vParams.y` too, as an enemy's has a shape of its own: a red broken ring
// of danger outside it, so it is told from one's own without colour.

// Venom doses waiting on a foe: drops in rows of five on a slip of paper, from 5 on edged in violet, at 10 in a ring of
// splashes. `vParams.y` is the count, 16 more when they are about to lapse, 32 more when they are on the player (a dark
// plate with a red edge and a point down). Standing, at an aspect of 0.62, never turned.
registerFx(
  'brdose',
  `
float brDrop(vec2 p) {
  p.x = abs(p.x);
  const float low = 0.135, tip = 0.01, tall = 0.27;
  float b = (low - tip) / tall, a = sqrt(1.0 - b * b);
  float k = dot(p, vec2(-b, a));
  if (k < 0.0) return length(p) - low;
  if (k > a * tall) return length(p - vec2(0.0, tall)) - tip;
  return dot(p, vec2(a, b)) - low;
}
vec4 fx_brdose(vec2 uv, float life, float seed, vec4 col) {
  int code = int(vParams.y + 0.5);
  bool onMe = code >= 32;
  if (onMe) code -= 32;
  bool fading = code >= 16;
  if (fading) code -= 16;
  float n = clamp(float(code), 1.0, 10.0);
  // Room round the slip for the splashes of ten.
  vec2 p = vec2(uv.x, uv.y * 0.62) * 1.3;
  float px = clamp(gPx2.x * 1.3, 0.015, 0.1);
  float beat = fading ? floor(uTime * 8.0) : 0.0;
  p += fading ? (vec2(hash12(vec2(beat, 1.0)), hash12(vec2(beat, 2.0))) - 0.5) * 0.07 : vec2(0.0);
  float first = min(n, 5.0);
  bool two = n > 5.5;
  float x0 = -(first - 1.0) * 0.17;
  bool low = two && p.y < -0.01;
  float here = low ? n - 5.0 : first;
  float rowY = two ? (low ? -0.31 : 0.15) : -0.08;
  float at = clamp(floor((p.x - x0) / 0.34 + 0.5), 0.0, here - 1.0);
  vec2 q = p - vec2(x0 + at * 0.34, rowY);
  float d = brDrop(q);
  float wide = (first - 1.0) * 0.17 + 0.23;
  float high = two ? 0.54 : 0.31;
  vec2 box = abs(p) - vec2(wide, high) + 0.12;
  float plate = length(max(box, vec2(0.0))) + min(max(box.x, box.y), 0.0) - 0.12;
  plate += 0.012 * sin(atan(p.y, p.x) * 9.0 + seed * 20.0);
  // A drip off the lower edge while they are about to lapse.
  if (fading) plate = max(plate, -high * 0.62 - p.y + 0.5 * abs(fract(p.x * 2.3) - 0.5) - 0.12);
  vec4 c = vec4(0.0);
  vec3 ink = vec3(0.17, 0.08, 0.22);
  vec3 fill = col.rgb;
  if (onMe) {
    plate = min(plate, max(abs(p.x) * 0.9 - p.y - high - 0.17, p.y + high - 0.04));
    vec3 red = vec3(0.84, 0.22, 0.17);
    c = mark(red, 1.0 - smoothstep(0.075, 0.075 + px, plate));
    c = over(mark(vec3(0.2, 0.07, 0.15), body(plate + 0.01)), c);
    fill = vec3(0.86, 0.68, 0.96);
    ink = vec3(0.98, 0.93, 1.0);
  } else {
    c = mark(FX_PAPER, body(plate) * 0.93);
    c = over(mark(n > 4.5 ? col.rgb * 0.75 : ink, pen(plate) * (n > 4.5 ? 1.0 : 0.55)), c);
    if (n > 4.5) c = over(mark(col.rgb, (1.0 - smoothstep(px, 2.0 * px, abs(plate - 0.06) - 0.012))), c);
    // Ten: splashes all round the slip.
    if (n > 9.5) {
      vec2 v = p / vec2(wide + 0.2, high + 0.2);
      float r = length(v);
      float turn = atan(v.y, v.x) / 6.2832 * 16.0 + floor(uTime * 5.0) * 0.5;
      float ray = 1.0 - smoothstep(0.1, 0.22, abs(fract(turn) - 0.5));
      c = over(c, mark(col.rgb, ray * step(0.92, r) * step(r, 1.17) * step(0.09, plate)));
    }
  }
  float inside = body(d);
  c = over(mark(mix(fill, ink, 0.28 * saturate(-q.x * 5.0 - q.y * 4.0)), inside), c);
  c = over(mark(vec3(0.97, 0.93, 1.0), (1.0 - smoothstep(0.03, 0.03 + px, length(q - vec2(-0.05, 0.0)))) * inside), c);
  c = over(mark(ink, pen(d) * (onMe ? 0.35 : 0.95)), c);
  float gone = fading ? step(0.3, fract(p.y * 4.0 + beat * 0.2)) * 0.5 + 0.5 : 1.0;
  return c * gone * min(col.a, 1.0);
}`,
  'strider',
);

// Venom or sap thrown out of a point: a blot, fingers with a drop at the end of each, and a ring that runs out. A
// particle: its life carries it. Upright over a foe, or on the ground at the radius of what burst: there it has no blot
// and is washed thin, as a mark on the ground is laid over whoever stands in it.
registerFx(
  'brsplash',
  `
vec4 fx_brsplash(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv), ang = atan(uv.y, uv.x);
  float px = clamp(gPx * 1.2, 0.012, 0.08);
  float grow = 1.0 - (1.0 - life) * (1.0 - life);
  bool ground = vMore.x > 0.5 && vMore.x < 1.5;
  float turn = ang * 1.4324 + seed * 7.0 + 0.25 * sin(ang * 3.0 + seed * 11.0);
  float id = mod(floor(turn), 9.0);
  float side = (fract(turn) - 0.5) / 1.4324 * r;
  float h = hash12(vec2(id, floor(seed * 91.0)));
  float reach = 0.3 + 0.58 * grow * (0.45 + 0.55 * h);
  float shrink = 1.0 - smoothstep(0.45, 1.0, life);
  float blot = ground ? 1.0 : r - (0.15 + 0.2 * grow) * shrink * (1.0 + 0.3 * sin(ang * 7.0 + seed * 30.0));
  float drop = length(vec2(side, (r - reach) * 0.55)) - (0.035 + 0.05 * fract(h * 7.0)) * (1.0 - 0.5 * life);
  float stem = max(abs(side) - 0.028 * shrink * saturate(r / reach), max(r - reach, (ground ? reach * 0.62 : 0.08) - r));
  float d = min(blot, min(drop, stem));
  float ring_ = abs(wobbly(uv, seed) - (0.35 + 0.6 * grow)) - 0.028 * (1.0 - life);
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.045, 0.045 + px * 2.0, d)) * 0.6);
  c = over(mark(col.rgb, (1.0 - smoothstep(-px, px, ring_)) * 0.85), c);
  c = over(mark(mix(col.rgb, vec3(0.9, 0.8, 0.96), 0.35 * hatch(uv, seed)), 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(col.rgb * 0.35, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  return c * (ground ? 0.8 : 1.0) * (1.0 - smoothstep(0.7, 1.0, life)) * min(col.a, 1.0);
}`,
  'strider',
);

// A ruled cord along uv.y: taut, hatched across its twist, a thorn every so far on one side and the other. `vParams.y`
// is whose (LINE_*), 4 more when brambles are twisting round it (Dead End), 8 more for the ground under it: its two
// ruled edges at the width that trips, hatched between (crosses for an enemy's). The size is half the width, the aspect
// the length over it. Pieces laid end to end make one line: the ends are not drawn shut.
registerFx(
  'brcord',
  `
vec4 fx_brcord(vec2 uv, float life, float seed, vec4 col) {
  int code = int(vParams.y + 0.5);
  bool ground = code >= 8;
  if (ground) code -= 8;
  bool tangled = code >= 4;
  if (tangled) code -= 4;
  bool foe = code == 2;
  float tall = max(vMore.y, 1.0);
  vec2 p = vec2(uv.x, uv.y * tall);
  float px = clamp(gPx2.x, 0.02, 0.2);
  vec3 ink = col.rgb * 0.34;
  if (ground) {
    float edge = 1.0 - smoothstep(px, 2.0 * px, abs(abs(p.x) - 0.86) - 0.02);
    float lines;
    if (foe) {
      vec2 q = vec2(p.x, (fract(p.y * 0.4) - 0.5) * 2.5);
      float cross_ = min(abs(q.x - q.y), abs(q.x + q.y)) * 0.7071;
      lines = (1.0 - smoothstep(0.06, 0.06 + px * 2.0, cross_)) * step(max(abs(q.x), abs(q.y)), 0.7);
    } else {
      lines = (1.0 - smoothstep(0.07, 0.07 + px * 2.0, abs(fract((p.y + p.x) * 0.6) - 0.5) * 1.1)) * step(abs(p.x), 0.82) * 0.55;
    }
    float ends = saturate((tall - abs(p.y)) * 2.0);
    return mark(col.rgb * 0.8, max(edge, lines) * ends) * min(col.a, 1.0);
  }
  float s = p.y / 1.7 + seed * 5.0;
  float f = (fract(s) - 0.5) * 1.7;
  float x = p.x * (mod(floor(s), 2.0) < 0.5 ? 1.0 : -1.0);
  float t = saturate((x - 0.12) / 0.8);
  float thorn = max(abs(f - 0.5 * t) - 0.3 * (1.0 - t), max(-x, x - 0.92));
  float line_ = abs(p.x) - 0.25;
  float d = min(line_, thorn);
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.13, 0.13 + px * 2.0, d)) * 0.62);
  float twist = step(0.62, fract(p.y * 1.15 - p.x * 1.7)) * step(line_, 0.0);
  c = over(mark(mix(col.rgb, ink, 0.9 * twist), 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  if (tangled) {
    float vx = 0.6 * sin(p.y * 1.25 + seed * 30.0);
    float vine = abs(p.x - vx) - 0.12;
    float bud = length(vec2(p.x - vx * 1.25, (fract(p.y * 0.4 + 0.37) - 0.5) * 2.5)) - 0.2;
    c = over(mark(col.rgb * 0.75, 1.0 - smoothstep(-px, px, vine)), c);
    c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(vine))), c);
    c = over(mark(foe ? vec3(0.45, 0.06, 0.08) : vec3(0.54, 0.31, 0.68), 1.0 - smoothstep(-px, px, bud)), c);
  }
  return c * min(col.a, 1.0);
}`,
  'strider',
);

// A great thorn along uv.y, its point at +y: a tapered stem with two barbs swept back, a violet tip and two leaves at
// the tail. The arrow of Thorn Shot in flight, a stake driven in (point down), a thorn of a trap or of the rain. The size
// is half its width, the aspect its length over its width (2 at the least).
registerFx(
  'brthorn',
  `
float brBarb(vec2 p, float y, float side) {
  float x = p.x * side;
  float t = saturate((x - 0.05) / 0.82);
  return max(abs(p.y - y + 0.75 * t) - 0.27 * (1.0 - t), max(-x, x - 0.87));
}
vec4 fx_brthorn(vec2 uv, float life, float seed, vec4 col) {
  float tall = max(vMore.y, 2.0);
  vec2 p = vec2(uv.x, uv.y * tall);
  float px = clamp(gPx2.x, 0.03, 0.2);
  float stem = max(abs(p.x - 0.05 * sin(p.y * 1.6 + seed * 9.0)) - 0.27 * saturate((tall - 0.05 - p.y) / 1.7), max(0.2 - tall - p.y, p.y - tall + 0.05));
  float barbs = min(brBarb(p, tall * 0.22, 1.0), brBarb(p, -tall * 0.24, -1.0));
  vec2 q = vec2(abs(p.x) - 0.34, p.y + tall - 0.62);
  float leaf = (length(vec2(dot(q, vec2(0.62, -0.785)), dot(q, vec2(0.785, 0.62)) * 2.1)) - 0.46) * 0.6;
  float d = min(stem, min(barbs, leaf));
  vec3 ink = col.rgb * 0.34;
  vec3 tip = mix(col.rgb, vec3(0.62, 0.36, 0.78), smoothstep(tall - 2.0, tall - 1.1, p.y));
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.17, 0.17 + px * 2.0, d)) * 0.68);
  c = over(mark(tip, 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(ink, (1.0 - smoothstep(px * 0.5, px * 1.2, abs(p.x))) * step(stem, 0.0) * 0.7), c);
  c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  return c * min(col.a, 1.0);
}`,
  'strider',
);

// A trap: a loop of thorn vine on the ground, the size its reach: two strands twisted, thorns out and in all round, a
// noose knot, and two crossed thorns at its heart once it is armed. `vParams.y` is a code and, in its fraction, how far
// it is inked round (0.98 and over: armed). The code is whose (LINE_*), 4 more for a Venom Snare (violet drops on it).
registerFx(
  'brloop',
  `
vec4 fx_brloop(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y);
  float inked = saturate((vParams.y - code) / 0.98);
  bool venom = code > 3.5;
  if (venom) code -= 4.0;
  bool foe = code > 1.5;
  float m = max(vPosSize.w, 0.4);
  float px = clamp(gPx * m, 0.012, 0.09);
  vec2 q = uv * m;
  float r = length(q);
  float a = atan(uv.x, uv.y);
  float turn = fract(a / 6.2832 + seed);
  float big = foe ? 1.15 : 1.0;
  float R = m * 0.8;
  float wob = sin(a * 7.0 + seed * 20.0);
  float strand = min(abs(r - R - 0.08 * wob) - 0.07 * big, abs(r - R + 0.11 * wob) - 0.038 * big);
  float n = floor(clamp(m * 7.0, 8.0, 18.0));
  float id = floor(turn * n);
  float way = mod(id, 2.0) < 0.5 ? 1.0 : -1.0;
  float k = (fract(turn * n) - 0.5) * 6.2832 * R / n;
  float h = (r - R) * way;
  float len = 0.27 * big;
  float t = saturate(h / len);
  float thorn = max(abs(k - 0.14 * t) - 0.1 * (1.0 - t), max(-h, h - len));
  float knotAt = seed * -6.2832;
  vec2 knot = q - vec2(sin(knotAt), cos(knotAt)) * R;
  float d = min(strand, min(thorn, abs(length(knot) - 0.2) - 0.055));
  bool armed = inked > 0.995;
  if (armed) {
    vec2 c = abs(rot2(seed * 6.0) * q);
    c = vec2(max(c.x, c.y), min(c.x, c.y));
    d = min(d, max(c.y - 0.085 * saturate(1.0 - c.x / 0.42), c.x - 0.42));
  }
  vec3 ink = col.rgb * 0.34;
  vec3 sap = foe ? vec3(0.42, 0.05, 0.07) : vec3(0.54, 0.31, 0.68);
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.09, 0.09 + px * 2.0, d)) * 0.62);
  // The ground it takes, washed in: faint, so a trap never hides what stands in it.
  c = over(mark(col.rgb, (1.0 - smoothstep(0.0, R, abs(r - R) * 1.9)) * step(r, R) * 0.2), c);
  c = over(mark(mix(col.rgb, sap, venom ? t * step(0.0, -thorn) : 0.0), 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  if (venom) {
    float drop = length(vec2((fract(turn * 6.0 + 0.5) - 0.5) * 6.2832 * R / 6.0, r - R * 0.64)) - 0.12;
    c = over(mark(sap, 1.0 - smoothstep(-px, px, drop)), c);
    c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(drop))), c);
  }
  // An enemy's: a broken ring of red outside it, at the edge of what it takes.
  if (foe) {
    float danger = max(abs(r - m * 0.985) - 0.045, 0.0);
    float dash = step(0.42, fract(turn * floor(m * 9.0)));
    c = over(c, mark(col.rgb, (1.0 - smoothstep(0.0, px * 2.0, danger)) * dash));
  }
  float sweep = step(fract(a / 6.2832 + 0.5), inked * 1.01);
  return c * (armed ? 1.0 : sweep * 0.8) * min(col.a, 1.0);
}`,
  'strider',
);

// A bed of caltrops, the size its radius: a ragged thorn runner round it, and iron burrs strewn inside, one to a patch
// of ground. `vParams.y` as in `brloop`: whose, and how far it has been strewn from the middle.
registerFx(
  'brbed',
  `
vec4 fx_brbed(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y);
  float strewn = saturate((vParams.y - code) / 0.98);
  bool foe = code > 1.5;
  float m = max(vPosSize.w, 0.5);
  float px = clamp(gPx * m, 0.012, 0.09);
  vec2 q = uv * m;
  float r = length(q);
  float a = atan(uv.x, uv.y);
  float R = m * 0.88 + 0.1 * sin(a * 6.0 + seed * 20.0) + 0.06 * sin(a * 13.0 + seed * 7.0);
  float runner = abs(r - R) - 0.045;
  float n = floor(m * 8.0);
  float turn = fract(a / 6.2832 + seed);
  float way = mod(floor(turn * n), 2.0) < 0.5 ? 1.0 : -1.0;
  float h = (r - R) * way;
  float t = saturate(h / 0.22);
  float thorn = max(abs((fract(turn * n) - 0.5) * 6.2832 * R / n - 0.12 * t) - 0.075 * (1.0 - t), max(-h, h - 0.22));
  float edge = min(runner, thorn);
  // A burr in each patch: three points, turned as the patch says.
  vec2 cell = floor(q / 0.72 + seed * 5.0);
  vec2 jit = vec2(hash12(cell), hash12(cell + 17.0));
  vec2 v = (fract(q / 0.72 + seed * 5.0) - 0.5) * 0.72 - (jit - 0.5) * 0.26;
  v = rot2(jit.x * 6.2832) * v;
  float sector = floor((atan(v.y, v.x) + 3.1416) / 2.0944);
  v = rot2((sector + 0.5) * 2.0944 - 3.1416) * v;
  float burr = max(abs(v.y) - 0.07 * saturate(1.0 - v.x / 0.23), v.x - 0.23);
  // Only whole burrs, inside the runner.
  if (length((cell + 0.5 - seed * 5.0) * 0.72) > R - 0.42 || jit.y < 0.16) burr = 1.0;
  float d = min(edge, burr);
  vec3 ink = col.rgb * 0.3;
  vec4 c = mark(col.rgb, step(r, R) * (0.1 + 0.07 * hatch(uv, seed)));
  c = over(mark(FX_PAPER, (1.0 - smoothstep(0.065, 0.065 + px * 2.0, d)) * 0.6), c);
  vec3 iron = foe ? col.rgb : mix(col.rgb, vec3(0.36, 0.38, 0.44), burr < edge ? 0.7 : 0.0);
  c = over(mark(iron, 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  if (foe) {
    float danger = max(abs(r - m * 0.99) - 0.045, 0.0);
    c = over(c, mark(col.rgb, (1.0 - smoothstep(0.0, px * 2.0, danger)) * step(0.42, fract(turn * floor(m * 9.0)))));
  }
  return c * step(r, strewn * m * 1.2) * min(col.a, 1.0);
}`,
  'strider',
);

// Brambles inking themselves shut round something (Dead End): three tangled canes with long thorns and violet buds, drawn
// from one side by two ends that meet at the other. `vParams.y` as in `brloop`: whose, and how far they are closed. As a
// particle (no code) its life closes it.
registerFx(
  'brbramble',
  `
vec4 fx_brbramble(vec2 uv, float life, float seed, vec4 col) {
  bool held = vMore.z < 0.0001;
  float y = held ? vParams.y : min(life * 1.7, 0.98);
  float code = floor(y);
  float shut = saturate((y - code) / 0.98);
  bool foe = code > 1.5;
  float m = max(vPosSize.w, 0.4);
  float px = clamp(gPx * m, 0.012, 0.09);
  float r = length(uv) * m;
  float a = atan(uv.x, uv.y);
  float cane = 10.0;
  for (int i = 0; i < 3; i++) {
    float f = float(i);
    float rad = m * (0.76 + 0.1 * sin(a * (4.0 + f) + seed * 30.0 + f * 2.1) + 0.04 * sin(a * (9.0 + f * 2.0) + f));
    cane = min(cane, abs(r - rad) - (0.062 - 0.013 * f));
  }
  float turn = fract(a / 6.2832 + seed * 3.0);
  float n = floor(clamp(m * 7.0, 9.0, 22.0));
  float id = floor(turn * n);
  float way = hash12(vec2(id, 3.0)) < 0.62 ? 1.0 : -1.0;
  float R = m * (0.76 + 0.09 * way);
  float h = (r - R) * way;
  float len = m * 0.13 + 0.1;
  float t = saturate(h / len);
  float k = (fract(turn * n) - 0.5) * 6.2832 * R / n;
  float thorn = max(abs(k - 0.2 * t) - 0.09 * (1.0 - t), max(-h - 0.08, h - len));
  float d = min(cane, thorn);
  float bud = length(vec2((fract(turn * 5.0 + 0.5) - 0.5) * 6.2832 * m * 0.76 / 5.0, r - m * 0.76)) - 0.13;
  vec3 ink = col.rgb * 0.3;
  vec3 sap = foe ? vec3(0.42, 0.05, 0.07) : vec3(0.54, 0.31, 0.68);
  vec4 c = mark(FX_PAPER, (1.0 - smoothstep(0.08, 0.08 + px * 2.0, d)) * 0.55);
  c = over(mark(col.rgb, 1.0 - smoothstep(-px, px, d)), c);
  c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(d))), c);
  c = over(mark(sap, 1.0 - smoothstep(-px, px, bud)), c);
  c = over(mark(ink, 1.0 - smoothstep(px, 2.0 * px, abs(bud))), c);
  float from = abs(fract(a / 6.2832 + seed + 0.5) - 0.5) * 2.0;
  c *= step(from, shut * 1.02);
  if (!held) c *= 1.0 - smoothstep(0.72, 1.0, life);
  return c * min(col.a, 1.0);
}`,
  'strider',
);
