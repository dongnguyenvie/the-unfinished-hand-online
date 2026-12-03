// The marks of the Warden's branches (docs/content/skill-effects.md §4.9): Debt as tally strokes, the fire lines, the
// barrier of Keep the Door, the waves and the torn page. Each branch has a shape of its own, so they are told apart without
// colour: boards and bricks for the Wall, ruled lines and tally strokes for the Ledger, tongues of flame for the Oath.
// They join the one effect program (vendor/gfx/passes/fx.js); nothing here is a program of its own.
//
// A held quad (`put`, `upright`) has no life to run, so `vParams.y` carries what its shape needs to know. `life` does not:
// the pass rounds it.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const BRANCH_FX = ['tally', 'fireline', 'pyre', 'doorfoot', 'doorboard', 'wavecrest', 'tornpage'] as const;

/** What `fireline` is drawn as: the player's own, an ally's or a stranger's, and one that hurts the player. */
export const LINE_OWN = 0;
export const LINE_OTHER = 1;
export const LINE_FOE = 2;

/** The bits beside the count in a `tally`'s life: it is about to lapse; it is written on the player by who wears it. */
export const TALLY_FADING = 32;
export const TALLY_ON_ME = 64;
/** A `tally`'s height over its width. */
export const TALLY_TALL = 0.52;

// Strokes in fives, the fifth across the four. From 5 on they stand on a slip of paper, at 10 in a red ring of rays.
// `vParams.y` is the count with the bits above. Never turned: `rot` is 0.
registerFx(
  'tally',
  `
float bwSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
vec4 fx_tally(vec2 uv, float life, float seed, vec4 col) {
  int code = int(vParams.y + 0.5);
  bool onMe = code >= 64;
  if (onMe) code -= 64;
  bool fading = code >= 32;
  if (fading) code -= 32;
  float n = float(code);
  float groups = max(ceil(n / 5.0), 1.0);
  vec2 p = vec2(uv.x * 1.923, uv.y);
  float wide = groups > 1.5 ? 1.5 : 0.8;
  // A bite out of the slip while it is about to lapse: its lower edge is torn and it shakes.
  float shake = fading ? floor(uTime * 8.0) : 0.0;
  p += fading ? (vec2(hash12(vec2(shake, 1.0)), hash12(vec2(shake, 2.0))) - 0.5) * 0.08 : vec2(0.0);
  float paper = max(abs(p.x) - wide, abs(p.y) - 0.66);
  if (fading) paper = max(paper, -0.42 - p.y + 0.3 * abs(fract(p.x * 1.7) - 0.5));
  if (onMe) paper = min(paper, max(abs(p.x) * 1.2 + p.y + 0.35, -0.98 - p.y));
  bool slip = n > 4.5 || onMe;
  float d = 1000.0;
  for (int i = 0; i < 4; i++) {
    float g = float(i);
    if (g >= groups) break;
    float x0 = (g - (min(groups, 4.0) - 1.0) * 0.5) * (groups > 2.5 ? 0.78 : 1.42);
    float k = groups > 2.5 ? 0.55 : 1.0;
    float left = min(n - g * 5.0, 5.0);
    for (int j = 0; j < 4; j++) {
      float f = float(j);
      if (f >= left) break;
      float x = x0 + (f - 1.5) * 0.3 * k;
      float lean = (hash12(vec2(f + g * 5.0, 3.0)) - 0.5) * 0.1;
      d = min(d, bwSeg(p, vec2(x + lean, 0.44), vec2(x - lean, -0.44)));
    }
    if (left > 4.5) d = min(d, bwSeg(p, vec2(x0 - 0.62 * k, -0.34), vec2(x0 + 0.62 * k, 0.34)));
  }
  float thick = n > 4.5 ? 0.085 : 0.075;
  float gaps = fading ? step(0.34, fract(p.y * 2.6 + shake * 0.13)) : 1.0;
  vec3 strokeC = onMe ? FX_PAPER : col.rgb;
  vec4 c = vec4(0.0);
  if (slip) c = over(mark(FX_INK, pen(paper)), mark(onMe ? vec3(0.45, 0.10, 0.07) : FX_PAPER, body(paper) * 0.95));
  else c = mark(FX_PAPER, body(d - thick - 0.1) * 0.95);
  // Ten: rays round the slip.
  if (n > 9.5) {
    vec2 q = p / vec2(wide + 0.4, 0.97);
    float r = length(q);
    float ray = step(0.45, fract(atan(q.y, q.x) / 6.2832 * 18.0)) * step(r, 1.0) * step(0.0, paper - 0.06);
    c = over(c, mark(col.rgb, ray * 0.95));
  }
  c = over(mark(strokeC, body(d - thick) * gaps), c);
  if (!onMe) c = over(mark(FX_INK, pen(d - thick) * 0.55 * gaps), c);
  return c * min(col.a, 1.0);
}`,
  'warden',
);

// A line of fire on the ground along uv.y: the size is half its width, the aspect its length over its width. The whole
// part of `vParams.y` says whose it is (LINE_*), the rest how much of it still burns. Own: two drawn edges with ticks of
// flame outwards. Another's: a broken edge on each side. A foe's: heavy edges, and crosses all along as on a danger tape.
registerFx(
  'fireline',
  `
vec4 fx_fireline(vec2 uv, float life, float seed, vec4 col) {
  float kind = floor(vParams.y + 0.001), burns = fract(vParams.y + 0.001);
  // In half metres, so that a wide line has the same strokes farther apart.
  float wide = max(vPosSize.w * 2.0, 0.05);
  float len = max(vMore.y, 0.05) * wide;
  vec2 p = vec2(uv.x * wide, uv.y * len);
  float aa = min(length(gPx2 * vec2(wide, len)) * 0.8, 0.4);
  float flick = floor(uTime * 8.0);
  float ends = smoothstep(0.0, 0.3, len - abs(p.y));
  // What has burned down: cells of it go out one by one.
  float cell = floor(p.y * 1.4 + seed * 7.0);
  float alight = step(hash12(vec2(cell, seed * 31.0)), burns * 1.15);
  float wob = 0.08 * sin(p.y * 2.3 + seed * 20.0) + 0.04 * sin(p.y * 6.1 + flick);
  // 1 at the border of the quad, whatever its width.
  float x = abs(p.x + wob) + 1.0 - wide;
  // Charcoal laid on in long strokes, thinner to the sides.
  float strokes = 0.5 + 0.5 * sin(p.x * 23.0 + 2.2 * sin(p.y * 1.3 + seed * 9.0));
  float soot = (1.0 - smoothstep(0.34, 0.68, x)) * (kind > 0.5 && kind < 1.5 ? 0.5 : 0.8) / max(wide, 1.0);
  vec4 c = mark(vec3(0.17, 0.12, 0.11), soot * mix(0.55, 1.0, strokes) * ends);
  // The glowing seam down the middle, broken where it has burned out; a stranger's is cold to the eye.
  float seam = 1.0 - smoothstep(0.10, 0.10 + aa, abs(p.x + wob * 2.2) - 0.05 * sin(p.y * 4.0 + flick * 1.7));
  float glow = kind > 0.5 && kind < 1.5 ? 0.25 : 1.0;
  c = over(mark(mix(col.rgb, vec3(1.0, 0.86, 0.40), 0.6), seam * alight * glow), c);
  float edge = 0.0;
  vec3 ink = col.rgb * 0.8;
  if (kind > 1.5) {
    ink = vec3(0.42, 0.06, 0.05);
    edge = 1.0 - smoothstep(0.1 - aa, 0.1 + aa, abs(x - 0.84));
    vec2 q = vec2(p.x / wide, (fract(p.y * 0.42 / wide) - 0.5) / 0.42);
    float cross_ = min(abs(q.x - q.y), abs(q.x + q.y)) * 0.7071 * wide;
    edge = max(edge, (1.0 - smoothstep(0.09 - aa, 0.09 + aa, cross_)) * step(max(abs(q.x), abs(q.y)), 0.66));
  } else if (kind > 0.5) {
    edge = (1.0 - smoothstep(0.05 - aa, 0.05 + aa, abs(x - 0.82))) * step(0.5, fract(p.y * 0.45 + seed)) * 0.75;
  } else {
    edge = 1.0 - smoothstep(0.07 - aa, 0.07 + aa, abs(x - 0.74));
    float tick = abs(fract(p.y * 0.9 + 0.2 * p.x + flick * 0.17) - 0.5);
    edge = max(edge, (1.0 - smoothstep(0.1, 0.1 + aa * 2.0, tick)) * step(0.74, x) * step(x, 0.97));
  }
  c = over(mark(ink, edge * mix(0.35, 1.0, alight)), c);
  return c * ends * min(col.a, 1.0);
}`,
  'warden',
);

// One standing flame: a tongue with a lean to it, and a hot heart. The aspect is its height over its width.
registerFx(
  'pyre',
  `
vec4 fx_pyre(vec2 uv, float life, float seed, vec4 col) {
  float flick = floor(uTime * 10.0 + seed * 10.0);
  float lean = 0.28 * sin(flick * 1.9 + seed * 20.0);
  float h = uv.y * 0.5 + 0.5;
  float x = uv.x - lean * h * h - 0.07 * sin(h * 9.0 - flick * 1.3);
  // Broad low down, drawn out to a point, with a smaller tongue at one side.
  float wide = 0.62 * pow(1.0 - h, 0.75) * smoothstep(-0.02, 0.2, h);
  float side = uv.x + (seed < 0.5 ? 0.42 : -0.42) + 0.1 * sin(flick);
  float low = 0.26 * pow(max(1.0 - h * 1.9, 0.0), 0.8) * smoothstep(-0.02, 0.12, h);
  float d = min(abs(x) - wide, low > 0.02 ? abs(side) - low : 1.0);
  float heart = abs(x * 1.2) - 0.55 * wide * step(h, 0.62);
  vec4 c = mark(col.rgb, body(d) * step(0.01, h) * (0.8 + 0.2 * hatch(uv, seed)));
  c = over(mark(vec3(1.0, 0.88, 0.45), body(heart) * step(0.03, wide) * step(h, 0.6)), c);
  c = over(mark(FX_INK, pen(d) * step(0.02, h)), c);
  return c * (1.0 - smoothstep(0.8, 1.0, life)) * min(col.a, 1.0);
}`,
  'warden',
);

// Where the barrier of a brace stands: an arc of chalk bricks on the ground ahead (+uv.y), the size its radius.
// `vParams.y` is how much it has soaked, 0 to 1; above 2 its free time still runs, by the part over 2.
registerFx(
  'doorfoot',
  `
vec4 fx_doorfoot(vec2 uv, float life, float seed, vec4 col) {
  float free_ = vParams.y > 1.5 ? vParams.y - 2.0 : 0.0;
  float soaked = vParams.y > 1.5 ? 0.0 : vParams.y;
  float r = length(uv), ang = atan(uv.x, uv.y);
  float arc = 1.25 - abs(ang);
  float band = min(r - 0.6, 0.8 - r);
  float row = step(0.7, r);
  float brick = abs(fract(ang * 4.2 + row * 0.5) - 0.5);
  float joints = max(1.0 - smoothstep(0.02, 0.06, brick), pen(r - 0.7));
  float inside = step(0.0, arc) * step(0.0, band);
  vec4 c = mark(col.rgb, inside * (0.55 + 0.4 * hatch(uv, seed)));
  c = over(mark(FX_INK, inside * max(joints, soaked * step(0.5, hatch(uv * 1.7, seed + 0.4)) * 0.9)), c);
  c = over(mark(FX_INK, max(pen(r - 0.6), pen(r - 0.8)) * step(0.0, arc)), c);
  // The free time: rays ahead of it, fewer as it runs out.
  if (free_ > 0.0) {
    float ray = step(0.5, fract(ang * 5.0)) * step(abs(ang), 1.25 * free_ + 0.05) * step(0.85, r) * step(r, 0.99);
    c = over(c, mark(vec3(0.98, 0.80, 0.30), ray));
  }
  return c * min(col.a, 1.0);
}`,
  'warden',
);

// One board of the barrier, standing: planks with a brace across. `vParams.y` as in `doorfoot`.
registerFx(
  'doorboard',
  `
vec4 fx_doorboard(vec2 uv, float life, float seed, vec4 col) {
  float free_ = vParams.y > 1.5 ? vParams.y - 2.0 : 0.0;
  float soaked = vParams.y > 1.5 ? 0.0 : vParams.y;
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  float top = vMore.y * 0.9 - 0.16 * abs(sin(p.x * 5.0 + seed * 9.0));
  float px = min(length(gPx2 * vec2(1.0, vMore.y)) * 0.8, 0.12);
  float d = max(abs(p.x) - 0.86, max(p.y - top, -vMore.y * 0.96 - p.y));
  float inside = 1.0 - smoothstep(-px, px, d);
  float grain = step(0.62, fract(p.x * 4.5 + 0.12 * sin(p.y * 3.0 + seed * 30.0)));
  float seam = 1.0 - smoothstep(0.03, 0.03 + px, abs(abs(p.x) - 0.3));
  float bar = min(abs(p.y - p.x * 0.7), abs(abs(p.y) - vMore.y * 0.62)) - 0.13;
  // What it has soaked cracks it.
  float crack = soaked > 0.02 ? (1.0 - smoothstep(0.04, 0.04 + px, abs(p.x - 0.35 * sin(p.y * 4.0 + seed * 11.0)))) * step(hash12(vec2(floor(p.y * 4.0), seed)), soaked) : 0.0;
  vec3 board = free_ > 0.0 ? mix(col.rgb, vec3(1.0, 0.90, 0.55), 0.55) : col.rgb;
  vec4 c = mark(board, inside * (0.72 + 0.2 * grain));
  c = over(mark(FX_INK, inside * max(seam * 0.7, crack)), c);
  c = over(mark(mix(board, vec3(1.0), 0.5), inside * (1.0 - smoothstep(-px, px, bar))), c);
  c = over(mark(FX_INK, inside * (1.0 - smoothstep(0.03, 0.03 + px, abs(bar)))), c);
  c = over(mark(FX_INK, 1.0 - smoothstep(0.05, 0.05 + px, abs(d))), c);
  if (free_ > 0.0) c = over(c, mark(vec3(0.98, 0.80, 0.30), 1.0 - smoothstep(0.1, 0.1 + px, abs(d - 0.06))));
  return c * step(d, 0.14) * min(col.a, 1.0);
}`,
  'warden',
);

// A wave of fire running toward +uv.y: a crescent of tongues with the swept ground behind it.
registerFx(
  'wavecrest',
  `
vec4 fx_wavecrest(vec2 uv, float life, float seed, vec4 col) {
  vec2 p = vec2(uv.x, uv.y + 0.55);
  float r = length(p), ang = atan(p.x, p.y);
  float flick = floor(uTime * 12.0);
  float tongue = 0.2 * pow(abs(sin(ang * 5.5 + seed * 9.0 + 0.7 * sin(flick * 1.3))), 1.5);
  float outer = r - (1.16 + tongue), inner = 0.86 - r - 0.1 * cos(ang * 1.6);
  float d = max(max(outer, inner), abs(ang) - 1.0);
  vec3 hot = mix(col.rgb, vec3(0.98, 0.84, 0.36), smoothstep(1.2, 0.9, r));
  float lines = step(0.55, fract(p.x * 6.0 + seed)) * step(r, 0.86) * step(0.2, p.y) * step(abs(ang), 0.95) * 0.6;
  vec4 c = mark(col.rgb * 0.7, lines);
  c = over(mark(hot, body(d) * (0.75 + 0.25 * hatch(uv, seed))), c);
  c = over(mark(FX_INK, pen(d)), c);
  return c * (1.0 - smoothstep(0.85, 1.0, life)) * min(col.a, 1.0);
}`,
  'warden',
);

// Page-Ripper: a ruled sheet over the cone ahead, struck through in red and torn down the middle as life runs. The size
// is its reach; the aspect is `fanAspect` of its half angle, as a telegraph's sector.
registerFx(
  'tornpage',
  `
vec4 fx_tornpage(vec2 uv, float life, float seed, vec4 col) {
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  float open = (vMore.y - 1.0) * 10.0;
  float drawn = smoothstep(0.0, 0.16, life), tear = smoothstep(0.2, 0.75, life);
  float jag = 0.05 * (abs(fract(p.y * 7.0 + seed) - 0.5) * 2.0 + 0.6 * abs(fract(p.y * 17.0) - 0.5));
  float side = p.x < 0.0 ? -1.0 : 1.0;
  // The two halves part, and turn a little.
  vec2 q = p - vec2(side * tear * 0.16 * p.y, 0.0);
  float gap = side * q.x - jag * step(0.01, tear) - tear * 0.015;
  float r = length(q), ang = atan(q.x, q.y);
  float d = max(r - 0.97 * drawn, (abs(ang) - open) * r);
  if (tear > 0.01) d = max(d, -gap);
  float inside = body(d);
  float rules = pen((fract(r * 9.0) - 0.5) / 9.0) * step(0.1, r);
  float strike_ = 1.0 - smoothstep(0.018, 0.018 + gPx, abs(q.x * 0.9 + (q.y - 0.55) * 0.34 - 0.012 * sin(q.y * 30.0)));
  vec4 c = mark(FX_PAPER, inside * 0.93);
  c = over(mark(vec3(0.42, 0.50, 0.66), inside * rules * 0.75), c);
  c = over(mark(col.rgb, inside * strike_), c);
  c = over(mark(FX_INK, pen(d)), c);
  return c * (1.0 - smoothstep(0.8, 1.0, life)) * min(col.a, 1.0);
}`,
  'warden',
);
