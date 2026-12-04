// The shapes of the Emberwright's branches (docs/content/skill-effects.md §4.11): the Kiln is fired clay and crackled
// glaze, Frost-Ink chalk lines and cold ink, the Storm-Nib iron pen nibs with lightning between them. All of them are in
// this file, on two effect pages (vendor/gfx/passes/fx.js, skill-effects.md §6.5): the Kiln and the Storm-Nib on
// `emberwright`, Frost-Ink on `emberwright-2`.
//
// A held quad (`put`, `upright`) has no life to run, so `vParams.y` carries what its shape needs to know. `life` does not:
// the pass rounds it.

import { registerFx } from './vendor/gfx/passes/fx.js';

export const EMBER_FX = [
  'nibpin',
  'nibfoot',
  'nibwire',
  'nibrule',
  'nibbeam',
  'nibfly',
  'frostring',
  'frostline',
  'frostpips',
  'frostsweep',
  'frosthammer',
  'frostchime',
  'frostshatter',
  'frostcrack',
  'frostbloom',
  'frostshell',
  'kilnring',
  'kilnshell',
  'kilnreach',
  'kilnburst',
  'kilnshard',
  'kilnbrick',
  'kilnshut',
  'kilnchimney',
] as const;

// -- the Storm-Nib ------------------------------------------------------------------------------
// All of them take whose they are (`LINE_*`) or a mode in the whole part of `vParams.y`, and an amount in its fraction.

/** Beside `LINE_*` in a `nibpin`: lightning is in it. */
export const NIB_STRUCK = 4;
/** Beside `LINE_*` in a `nibrule` or a `nibbeam`: the charge is Overcharge's. */
export const NIB_OVER = 4;

/** What a `nibwire` along the ground is: a joined pair, the Living Storm's armed or nearly full sides, a stranger's, an
 * enemy's, a pair too far apart (a stub from one end), and lightning that strikes along it. */
export const WIRE_JOINED = 0;
export const WIRE_ARMED = 1;
export const WIRE_HOT = 2;
export const WIRE_OTHER = 3;
export const WIRE_FOE = 4;
export const WIRE_BROKEN = 5;
export const WIRE_STRIKE = 6;
export const WIRE_SPARK = 7;

// An iron pen nib, its point at uv.y -1 and its collar at the top, stabbed into the page and a little askew. A gauge of
// violet ink in it falls with the time it has left; it blinks in its last seconds.
registerFx(
  'nibpin',
  `
float ebnNib(vec2 p) {
  float w = p.y < 0.1 ? 0.7 * saturate((p.y + 1.0) / 1.1) : mix(0.7, 0.42, saturate((p.y - 0.1) / 0.38));
  if (p.y > 0.48) w = 0.55;
  return max(abs(p.x) - w, max(-1.0 - p.y, p.y - 0.94));
}
vec4 ebnIron(vec2 q, float d, vec3 charge, float gauge, float seed) {
  float inside = body(d);
  vec3 iron = mix(vec3(0.17, 0.17, 0.23), vec3(0.47, 0.48, 0.58), step(q.x, -0.14) * (0.55 + 0.45 * hatch(q, seed)));
  vec4 c = mark(iron, inside);
  float bands = step(abs(q.y - 0.6), 0.035) + step(abs(q.y - 0.82), 0.035);
  c = over(mark(vec3(0.62, 0.62, 0.70), inside * saturate(bands)), c);
  // The slit and the breather hole, and the ink in them.
  float slit = max(abs(q.x) - 0.05, max(-0.98 - q.y, q.y - 0.06));
  float hole = length(q - vec2(0.0, 0.14)) - 0.17;
  float ink = step(q.y, mix(-0.8, 0.94, gauge));
  c = over(mark(charge, inside * ink * body(abs(q.x) - 0.2) * step(-0.72, q.y) * 0.95), c);
  c = over(mark(mix(charge, vec3(1.0), 0.45), body(min(slit, hole)) * inside * max(ink, 0.15)), c);
  c = over(mark(FX_INK * 0.35, pen(hole) * inside), c);
  return over(mark(FX_INK * 0.35, 1.0 - smoothstep(0.045, 0.045 + 2.0 * gPx, abs(d))), c);
}
vec4 fx_nibpin(vec2 uv, float life, float seed, vec4 col) {
  float k = floor(vParams.y + 0.001), left = fract(vParams.y + 0.001);
  bool struck = k > 3.5;
  if (struck) k -= 4.0;
  float lean = (seed - 0.5) * 0.3;
  // Drawn a little small about the point, so the halo has room over the collar.
  vec2 q = vec2((uv.x - lean * (uv.y + 0.8)) * 1.15, (uv.y + 0.8) * 1.1 - 0.8);
  float d = max(ebnNib(q), -0.8 - q.y);
  vec3 charge = k > 1.5 ? vec3(0.84, 0.27, 0.20) : col.rgb;
  vec4 c = vec4(0.0);
  float halo = body(d - 0.2) * (1.0 - body(d));
  if (struck) {
    float flick = floor(uTime * 20.0);
    float jag = step(0.35, hash12(floor(q * vec2(7.0, 9.0)) + flick + seed));
    c = mark(mix(col.rgb, vec3(1.0), 0.55), halo * jag);
  } else if (k > 1.5) {
    c = mark(vec3(0.80, 0.16, 0.12), halo * 0.9);
  } else if (k < 0.5) {
    c = mark(FX_PAPER, halo * 0.75);
  }
  c = over(ebnIron(q, d, charge, left, seed), c);
  // The page torn where it went in.
  float tear = abs(q.y + 0.82 - 0.05 * sin(q.x * 17.0 + seed * 30.0)) - 0.035;
  c = over(mark(FX_INK * 0.45, body(tear) * step(abs(q.x), 0.82)), c);
  float blink = left < 0.22 && k < 0.5 ? 0.45 + 0.55 * step(0.5, fract(uTime * 4.0)) : 1.0;
  return c * blink * min(col.a, 1.0);
}`,
  'emberwright',
);

// The ground round a nib, the size its radius: a ring that is eaten away with the time left, and the page cracked where
// the point went in. Own: a solid ring. A stranger's: thin and broken. An enemy's: red, with teeth outward.
registerFx(
  'nibfoot',
  `
vec4 fx_nibfoot(vec2 uv, float life, float seed, vec4 col) {
  float k = floor(vParams.y + 0.001), left = fract(vParams.y + 0.001);
  float r = length(uv), turn = fract(atan(uv.x, uv.y) / 6.2832 + 1.0);
  float aa = min(length(gPx2) * 0.8, 0.1);
  float on = step(turn, left);
  // Splits of uneven length, each zigzag about its own spoke.
  float spoke = floor(turn * 5.0 + seed * 3.0), h = hash12(vec2(spoke, seed * 7.0));
  float zig = (abs(fract(r * 4.5 + h) - 0.5) - 0.25) * 0.24;
  float off = abs(fract(turn * 5.0 + seed * 3.0) - 0.5 - (h - 0.5) * 0.4 - zig) * r * 1.2566;
  float cracks = (1.0 - smoothstep(0.018, 0.018 + aa, off)) * step(0.1, r) * step(r, 0.3 + 0.28 * h);
  vec4 c = mark(FX_INK * 0.5, cracks * 0.85);
  if (k > 1.5) {
    vec3 red = vec3(0.74, 0.13, 0.10);
    float ring = 1.0 - smoothstep(0.065, 0.065 + aa, abs(r - 0.7));
    float tooth = abs(fract(turn * 10.0) - 0.5) * 2.0;
    float teeth = step(0.76, r) * step(r, 0.98 - 0.22 * tooth);
    c = over(mark(red, max(ring * mix(0.35, 1.0, on), teeth)), c);
    c = over(mark(FX_INK, pen(r - 0.78)), c);
  } else if (k > 0.5) {
    float dash = step(0.45, fract(turn * 14.0));
    c = over(mark(col.rgb, (1.0 - smoothstep(0.035, 0.035 + aa, abs(r - 0.76))) * on * dash * 0.8), c);
  } else {
    float ring = 1.0 - smoothstep(0.075, 0.075 + aa, abs(r - 0.76));
    c = over(mark(FX_INK, pen(r - 0.66) * 0.55 + pen(r - 0.87) * on), c);
    c = over(mark(col.rgb, ring * on), c);
    c = over(c, mark(FX_PAPER, ring * 0.55));
  }
  return c * min(col.a, 1.0);
}`,
  'emberwright',
);

// Lightning along the ground on uv.y: the size is half the strip's width in metres, the aspect its half length over it.
// The whole part of `vParams.y` is a WIRE_*; the fraction is how strong a strike still is, or the heat of a hot side.
registerFx(
  'nibwire',
  `
float ebnJag(float s, float key) {
  float u = s / 0.55, i = floor(u), f = fract(u);
  return mix(hash12(vec2(i, key)), hash12(vec2(i + 1.0, key)), f) * 2.0 - 1.0;
}
float ebnRule(float d, float w, float aa) { return 1.0 - smoothstep(w - aa, w + aa, d); }
vec4 fx_nibwire(vec2 uv, float life, float seed, vec4 col) {
  float mode = floor(vParams.y + 0.001), amount = fract(vParams.y + 0.001);
  float wide = vPosSize.w, hl = vMore.y * wide;
  vec2 p = vec2(uv.x * wide, uv.y * hl);
  float s = p.y + hl, len = 2.0 * hl;
  float aa = min(length(gPx2 * vec2(wide, hl)) * 0.8, 0.1);
  float pinned = smoothstep(0.0, 0.45, s) * smoothstep(0.0, 0.45, len - s);
  vec3 lit = mix(col.rgb, vec3(1.0), 0.75);
  vec3 dark = mix(col.rgb, FX_INK * 0.4, 0.55);
  vec4 c = vec4(0.0);
  if (mode < 0.5) {
    float x = abs(p.x - 0.13 * pinned * ebnJag(s, seed * 53.0 + floor(uTime * 3.0)));
    float dash = step(0.28, fract(s * 0.8 - uTime * 0.7));
    float run = step(0.9, fract(s * 0.13 - uTime * 0.9));
    c = mark(dark, ebnRule(x, 0.065, aa) * dash * 0.75);
    c = over(mark(mix(col.rgb, vec3(1.0), run * 0.8), ebnRule(x, 0.032 + 0.03 * run, aa) * max(dash, run)), c);
  } else if (mode < 1.5) {
    float dot_ = length(vec2(p.x, (fract(s * 2.2) - 0.5) / 2.2));
    c = over(mark(col.rgb, ebnRule(dot_, 0.065, aa)), mark(FX_PAPER, ebnRule(dot_, 0.11, aa) * 0.7));
  } else if (mode < 2.5) {
    float flick = floor(uTime * 14.0);
    float x = abs(p.x - 0.22 * pinned * ebnJag(s, seed * 53.0 + flick));
    float y = abs(p.x - 0.30 * pinned * ebnJag(s * 1.7 + 3.0, seed * 19.0 + flick));
    c = mark(col.rgb, ebnRule(x, 0.13, aa) * (0.45 + 0.35 * amount));
    c = over(mark(dark, ebnRule(y, 0.022, aa)), c);
    c = over(mark(lit, ebnRule(x, 0.045, aa)), c);
  } else if (mode < 3.5) {
    float x = abs(p.x - 0.1 * pinned * ebnJag(s, seed * 53.0 + floor(uTime * 2.0)));
    c = mark(col.rgb, ebnRule(x, 0.038, aa) * step(0.45, fract(s * 0.7)) * 0.85);
  } else if (mode < 4.5) {
    vec3 red = vec3(0.66, 0.10, 0.09);
    float x = abs(p.x - 0.18 * pinned * ebnJag(s, seed * 53.0 + floor(uTime * 8.0)));
    vec2 q = vec2(p.x, (fract(s * 0.8) - 0.5) / 0.8);
    float cross_ = ebnRule(min(abs(q.x - q.y), abs(q.x + q.y)) * 0.7071, 0.035, aa) * step(max(abs(q.x), abs(q.y)), 0.25);
    c = mark(red, max(ebnRule(x, 0.1, aa), cross_));
    c = over(mark(lit, ebnRule(x, 0.035, aa)), c);
  } else if (mode < 5.5) {
    float fade = 1.0 - smoothstep(0.35, 1.0, s / len);
    float x = abs(p.x - 0.06 * ebnJag(s, seed * 53.0));
    c = mark(dark, ebnRule(x, 0.04, aa) * step(0.5, fract(s * 2.0)) * fade);
    vec2 e = vec2(p.x, s - len + 0.22);
    float end_ = ebnRule(min(abs(e.x - e.y), abs(e.x + e.y)) * 0.7071, 0.04, aa) * step(max(abs(e.x), abs(e.y)), 0.17);
    c = over(mark(vec3(0.66, 0.16, 0.12), end_), c);
  } else {
    bool small = mode > 6.5;
    float flick = floor(uTime * 24.0);
    float x = abs(p.x - (small ? 0.18 : 0.28) * pinned * ebnJag(s, seed * 53.0 + flick));
    float side = abs(p.x - 0.4 * pinned * ebnJag(s * 1.9 + 7.0, seed * 29.0 + flick));
    float w = (small ? 0.55 : 1.0) * (0.35 + 0.65 * amount);
    c = mark(col.rgb, ebnRule(x, 0.2 * w, aa) * (small ? 0.6 : 0.85));
    c = over(mark(dark, ebnRule(side, 0.025 * w, aa) * step(0.4, fract(s * 0.9 + flick * 0.3))), c);
    c = over(mark(FX_INK * 0.35, ebnRule(abs(x - 0.085 * w), 0.016, aa)), c);
    c = over(mark(vec3(1.0), ebnRule(x, 0.07 * w, aa)), c);
    c *= smoothstep(0.0, 0.25, amount);
  }
  return c * min(col.a, 1.0);
}`,
  'emberwright',
);

// Ruled Bolt's wind-up on the ground along uv.y, from the near end: the size is a little over the beam's half width,
// the aspect its half length over that. The fraction of `vParams.y` is how far the charge has come. Own and a
// stranger's: a ruler's two edges drawn as far as the charge, with its marks. An enemy's: the whole reach in heavy red
// edges and crosses at once, filling red.
registerFx(
  'nibrule',
  `
vec4 fx_nibrule(vec2 uv, float life, float seed, vec4 col) {
  float k = floor(vParams.y + 0.001), prog = fract(vParams.y + 0.001);
  bool big = k > 3.5;
  if (big) k -= 4.0;
  float wide = vPosSize.w, hl = vMore.y * wide;
  vec2 p = vec2(uv.x * wide, uv.y * hl);
  float s = p.y + hl, len = 2.0 * hl, ax = abs(p.x);
  float aa = min(length(gPx2 * vec2(wide, hl)) * 0.8, 0.14);
  float drawn = prog * len;
  float done = step(s, drawn);
  float ends = smoothstep(0.0, 0.2, s) * smoothstep(0.0, 0.2, len - s);
  float late = step(0.82, prog) * step(0.5, fract(uTime * 9.0));
  float hatched = 0.5 + 0.5 * sin((p.x + s) * 11.0);
  vec4 c = vec4(0.0);
  if (k > 1.5) {
    vec3 red = vec3(0.72, 0.11, 0.09);
    float edge = ebnRule(abs(ax - 0.74), big ? 0.12 : 0.09, aa);
    vec2 q = vec2(p.x, (fract(s * 0.55) - 0.5) / 0.55);
    float cross_ = ebnRule(min(abs(q.x - q.y), abs(q.x + q.y)) * 0.7071, 0.06, aa) * step(max(abs(q.x), abs(q.y)), 0.46);
    c = mark(red, step(ax, 0.72) * (0.14 + done * (0.3 + 0.3 * hatched)));
    c = over(mark(red * 0.75, max(edge, cross_ * (1.0 - done * 0.6))), c);
    c = over(mark(mix(red, vec3(1.0), 0.8), ebnRule(abs(s - drawn), 0.1, aa) * step(ax, 0.72)), c);
    c = over(c, mark(FX_INK, ebnRule(abs(ax - 0.88), 0.03, aa)));
    c = over(mark(vec3(1.0, 0.72, 0.66), late * ebnRule(abs(ax - 0.74), 0.05, aa)), c);
  } else {
    vec3 ink = mix(col.rgb, FX_INK * 0.4, 0.6);
    float ahead = (1.0 - done) * step(0.55, fract(s * 2.4)) * 0.5;
    float edge = ebnRule(abs(ax - 0.7), 0.045, aa) * (done + ahead);
    float rail = big ? ebnRule(abs(ax - 0.93), 0.035, aa) * done : 0.0;
    float major = step(abs(fract(s * 0.25 + 0.5) - 0.5), 0.06);
    float tick = ebnRule(abs(fract(s + 0.5) - 0.5), 0.035, aa) * step(0.52 - 0.3 * major, p.x) * step(p.x, 0.7) * done;
    float fill = done * step(ax, 0.68) * (0.12 + (big ? 0.42 : 0.3) * prog) * hatched;
    c = mark(col.rgb, fill);
    c = over(mark(FX_PAPER, ebnRule(abs(ax - 0.7), 0.11, aa) * done * 0.75), c);
    c = over(mark(ink, max(edge, max(rail, tick))), c);
    c = over(mark(mix(col.rgb, vec3(1.0), prog * 0.6 + late * 0.4), ebnRule(ax, 0.022 + 0.07 * prog * prog + 0.03 * late, aa) * done), c);
    // The nib that draws it: a point at the front.
    float head = ebnRule(abs(s - drawn + ax * 0.75), 0.085, aa) * step(ax, 0.72);
    c = over(mark(ink, head), c);
  }
  return c * ends * min(col.a, 1.0);
}`,
  'emberwright',
);

// A thin hard beam standing in the air along its axis (PencilFx `along`), or a spark between nib heads: the size is half
// its width, the aspect its half length over that. The fraction of `vParams.y` is what is left of it.
registerFx(
  'nibbeam',
  `
vec4 fx_nibbeam(vec2 uv, float life, float seed, vec4 col) {
  float k = floor(vParams.y + 0.001), left = fract(vParams.y + 0.001);
  bool big = k > 3.5;
  if (big) k -= 4.0;
  float wide = vPosSize.w, hl = vMore.y * wide;
  vec2 p = vec2(uv.x * wide, uv.y * hl);
  float aa = min(length(gPx2 * vec2(wide, hl)) * 0.8, 0.1);
  float ends = smoothstep(0.0, 0.35, hl - abs(p.y));
  float flick = floor(uTime * 30.0);
  float thin = (0.35 + 0.65 * left) * (big ? 1.0 : 0.7) * wide;
  float x = abs(p.x + 0.05 * wide * ebnJag(p.y * 0.7, seed * 31.0 + flick));
  float fork = abs(p.x - 0.75 * wide * ebnJag(p.y * 1.3 + 5.0, seed * 13.0 + flick));
  vec3 sheath = k > 1.5 ? vec3(0.80, 0.14, 0.11) : col.rgb;
  vec4 c = mark(sheath, ebnRule(x, 0.52 * thin, aa) * 0.85);
  c = over(mark(FX_INK * 0.35, ebnRule(abs(x - 0.55 * thin), 0.02, aa)), c);
  c = over(mark(vec3(1.0), ebnRule(x, 0.24 * thin, aa)), c);
  c = over(c, mark(sheath, ebnRule(fork, 0.025, aa) * step(0.5, fract(p.y * 0.55 + flick * 0.21)) * left));
  return c * ends * smoothstep(0.0, 0.2, left) * min(col.a, 1.0);
}`,
  'emberwright',
);

// A nib in the air: dropped to be stabbed in, pulled out, or dragged. Its turn is the particle's.
registerFx(
  'nibfly',
  `
vec4 fx_nibfly(vec2 uv, float life, float seed, vec4 col) {
  vec2 q = uv * vec2(1.15, 1.0);
  float d = ebnNib(q);
  vec4 c = mark(FX_PAPER, body(d - 0.17) * (1.0 - body(d)) * 0.8);
  c = over(ebnIron(q, d, col.rgb, 1.0, seed), c);
  return c * (1.0 - smoothstep(0.75, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright',
);

// -- Frost-Ink ----------------------------------------------------------------------------------
// Pale blue chalk, ruled, over cold blue ink; thin ice. Nothing zigzags in violet: that is the Storm-Nib's.

/** Beside `LINE_*` in a `frostline`: it goes off once (Snap Frost), it is one arm of a Crossbar, and it Freezes. */
export const FROST_SNAP = 4;
export const FROST_PAIR = 8;
export const FROST_ICE = 16;
/** In a `frostpips`: `count + FROST_PIPS_TARGET * target + FROST_PIPS_STATE * state`, the state 0 counting, 1 the next
 * change Freezes, 2 it would be lost to the lockout. */
export const FROST_PIPS_TARGET = 16;
export const FROST_PIPS_STATE = 256;

// What the frost shapes share: a stroke, a distance to a segment, chalk grain, and the cold ink under the chalk.
registerFx(
  'frostring',
  `
float efrRule(float d, float w, float aa) { return 1.0 - smoothstep(w - aa, w + aa, d); }
float efrSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
float efrGrain(vec2 p, float seed) { return 0.62 + 0.38 * step(0.24, hash12(floor(p) + seed * 37.0)); }
const vec3 EFR_COLD = vec3(0.15, 0.29, 0.46);
const vec3 EFR_RED = vec3(0.70, 0.12, 0.10);
// Six ruled arms with a pair of barbs each, from the middle out to the given reach: the distance to them.
float efrCrystal(vec2 p, float reach) {
  float a = atan(p.x, p.y), r = length(p);
  float seg_ = 1.0472;
  a = abs(mod(a + seg_ * 0.5, seg_) - seg_ * 0.5);
  vec2 q = vec2(sin(a), cos(a)) * r;
  float d = efrSeg(q, vec2(0.0), vec2(0.0, reach));
  d = min(d, efrSeg(q, vec2(0.0, reach * 0.52), vec2(reach * 0.2, reach * 0.72)));
  return min(d, efrSeg(q, vec2(0.0, reach * 0.76), vec2(reach * 0.13, reach * 0.9)));
}
vec4 fx_frostring(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv);
  float front = mix(0.25, 0.92, sqrt(life));
  float d = min(abs(r - front), abs(r - front * 0.66));
  float cut = step(0.22, fract(atan(uv.x, uv.y) * 1.9 + seed * 5.0));
  vec4 c = mark(EFR_COLD, efrRule(d, 0.05, gPx) * cut);
  c = over(mark(mix(col.rgb, vec3(1.0), 0.7), efrRule(d, 0.022, gPx) * cut), c);
  return c * (1.0 - smoothstep(0.6, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// A cold line on the ground along uv.y, from its first end: the size is half its width, the aspect its length over its
// width. The whole part of `vParams.y` is `LINE_*` with the FROST_* bits, the fraction the share of its time left. Own:
// a broad chalk stroke between two faint ruled rims, ticked as by a ruler, thin ice growing in from the rims; the
// stroke is rubbed out from its far end as the time goes. A stranger's: a thin broken stroke. An enemy's: red rims with
// crosses.
registerFx(
  'frostline',
  `
vec4 fx_frostline(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001), left = fract(vParams.y + 0.001);
  float kind = mod(code, 4.0);
  bool snap = mod(floor(code / 4.0), 2.0) > 0.5, pair = mod(floor(code / 8.0), 2.0) > 0.5, ice = code > 15.5;
  float wide = vPosSize.w, hl = vMore.y * wide;
  vec2 p = vec2(uv.x * wide, uv.y * hl);
  float s = p.y + hl, len = 2.0 * hl;
  float aa = min(length(gPx2 * vec2(wide, hl)) * 0.8, 0.1);
  float ends = smoothstep(0.0, 0.2, s) * smoothstep(0.0, 0.2, len - s);
  float x = p.x + 0.018 * sin(s * 3.1 + seed * 20.0) + 0.008 * sin(s * 11.0 + seed * 7.0);
  float ax = abs(x), rim = wide * 0.82;
  float grain = efrGrain(vec2(p.x * 24.0, s * 15.0), seed);
  float on = step(s, left * len + 0.2);
  vec3 chalk = mix(col.rgb, vec3(1.0), ice ? 0.8 : 0.45);
  // The stroke: one broad one, or a Crossbar's two hairlines.
  float core = pair ? abs(ax - 0.085) : ax;
  float thick = pair ? 0.024 : ice ? 0.16 : 0.115;
  vec4 c = vec4(0.0);
  if (kind > 0.5 && kind < 1.5) {
    float dash = step(0.4, fract(s * 1.3 + seed));
    float thin = pair ? core : ax;
    c = mark(EFR_COLD, efrRule(thin, 0.06, aa) * dash * mix(0.25, 0.7, on));
    c = over(mark(chalk, efrRule(thin, 0.032, aa) * dash * grain * on), c);
    c = over(c, mark(col.rgb, efrRule(abs(ax - rim), 0.02, aa) * step(0.55, fract(s * 0.9)) * 0.75));
    return c * ends * min(col.a, 1.0);
  }
  bool foe = kind > 1.5;
  // The wash between the rims, and thin ice growing in from them.
  c = mark(mix(col.rgb, vec3(1.0), 0.2), step(ax, rim) * (foe ? 0.1 : ice ? 0.34 : 0.17) * grain);
  float row = s * (ice ? 2.1 : 1.15) + seed + step(0.0, p.x) * 0.5;
  float h = hash12(vec2(floor(row), step(0.0, p.x) + seed * 9.0));
  vec2 q = vec2(ax - rim, (fract(row) - 0.5) / (ice ? 2.1 : 1.15));
  float needle = min(efrSeg(q, vec2(0.0), vec2(-0.16 - 0.14 * h, 0.15)), efrSeg(q, vec2(-0.09, 0.08), vec2(-0.2, 0.03)));
  c = over(mark(EFR_COLD, efrRule(needle, 0.026, aa) * 0.55), c);
  c = over(mark(vec3(1.0), efrRule(needle, 0.011, aa)), c);
  // The stroke itself, full as far as its time goes; past it only the groove it was drawn in.
  c = over(mark(EFR_COLD, efrRule(abs(core - thick), 0.022, aa) * mix(0.28, 0.95, on) * (on > 0.5 ? 1.0 : step(0.5, fract(s * 2.4)))), c);
  c = over(mark(chalk, efrRule(core, thick - 0.01, aa) * grain * on), c);
  // A ruler's ticks beside it.
  float major = step(abs(fract(s * 0.5 + 0.5) - 0.5), 0.12);
  float tick = efrRule(abs(fract(s * 2.0 + 0.5) - 0.5) * 0.5, 0.016, aa) * step(0.17, p.x) * step(p.x, 0.27 + 0.13 * major);
  c = over(mark(EFR_COLD, tick * 0.85), c);
  if (snap) {
    // Cracked already: it breaks once. A star where it will go off.
    float zig = x - 0.075 * (abs(fract(s * 2.7 + seed) - 0.5) * 4.0 - 1.0);
    c = over(mark(EFR_COLD, efrRule(abs(zig), 0.028, aa)), c);
    float star = efrCrystal(vec2(p.x, s - hl), min(rim, 0.55));
    c = over(mark(EFR_COLD, efrRule(star, 0.065, aa)), c);
    c = over(mark(vec3(1.0), efrRule(star, 0.026, aa)), c);
  }
  if (foe) {
    float edge = efrRule(abs(ax - rim), 0.075, aa);
    vec2 m = vec2(ax - rim * 0.52, (fract(s * 0.9) - 0.5) / 0.9);
    float cross_ = efrRule(min(abs(m.x - m.y), abs(m.x + m.y)) * 0.7071, 0.032, aa) * step(max(abs(m.x), abs(m.y)), 0.17);
    c = over(mark(EFR_RED, max(edge, cross_)), c);
    c = over(c, mark(FX_INK * 0.4, efrRule(abs(ax - rim - 0.09), 0.02, aa)));
  } else {
    float broken = 0.5 + 0.5 * step(0.2, fract(s * 1.7 + hash12(vec2(step(0.0, p.x), seed))));
    c = over(mark(EFR_COLD, efrRule(abs(ax - rim), 0.024, aa) * broken * 0.6), c);
    c = over(mark(chalk, efrRule(abs(ax - rim + 0.045), 0.022, aa) * broken * grain), c);
  }
  float blink = left < 0.25 && !foe ? 0.55 + 0.45 * step(0.45, fract(uTime * 4.0)) : 1.0;
  return c * ends * blink * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// The Temper on the ground round the hero's own feet, +uv.y toward the camera: a chalk ring for each change it takes,
// filled as they are counted, and an arc under them that is rubbed out from both ends with the window. When the next
// change Freezes, the empty ring beats and rays stand round; while that change would be lost, it is struck through.
registerFx(
  'frostpips',
  `
vec4 fx_frostpips(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001), left = fract(vParams.y + 0.001);
  float state = floor(code / 256.0);
  float target = floor(mod(code, 256.0) / 16.0), count = mod(code, 16.0);
  float r = length(uv), ang = atan(uv.x, uv.y);
  float step_ = min(0.46, 2.4 / max(target, 1.0));
  float first = -step_ * (target - 1.0) * 0.5;
  float i = clamp(floor((ang - first) / step_ + 0.5), 0.0, max(target - 1.0, 0.0));
  float at = first + i * step_;
  vec2 q = uv - vec2(sin(at), cos(at)) * 0.73;
  float d = length(q);
  bool full = i < count;
  bool next = state > 0.5 && !full;
  float beat = next && state < 1.5 ? 0.5 + 0.5 * sin(uTime * 11.0) : 0.0;
  float size = 0.12 + 0.025 * beat;
  float grain = efrGrain(uv * 38.0, seed);
  vec4 c = mark(FX_PAPER, body(d - size - 0.05) * 0.85);
  if (full) c = over(mark(mix(col.rgb, vec3(1.0), 0.2), body(d - size) * grain), c);
  else if (next && state < 1.5) c = over(mark(vec3(1.0), body(d - size) * beat), c);
  c = over(mark(EFR_COLD, efrRule(abs(d - size), 0.028, gPx)), c);
  if (full) c = over(mark(EFR_COLD, efrRule(efrCrystal(q, size * 0.8), 0.014, gPx)), c);
  if (next && state > 1.5) {
    float x_ = efrRule(min(abs(q.x - q.y), abs(q.x + q.y)) * 0.7071, 0.025, gPx) * step(d, 0.15);
    c = over(mark(EFR_RED, x_), c);
  }
  float span = 0.5 * step_ * target + 0.12;
  float arc = efrRule(abs(r - 0.92), 0.025, gPx) * step(abs(ang), span * left);
  c = over(c, over(mark(mix(col.rgb, vec3(1.0), 0.3), arc * grain), mark(EFR_COLD, efrRule(abs(r - 0.92), 0.048, gPx) * step(abs(ang), span * left) * 0.8)));
  if (state > 0.5 && state < 1.5) {
    // Rays all round the feet, clear of the rings themselves, turning slowly.
    float turn_ = fract((ang - uTime * 0.5) * 2.2282) - 0.5;
    float ray = length(vec2(turn_ * r / 2.2282, max(abs(r - 0.84) - 0.11, 0.0)));
    float clear_ = step(span + 0.12, abs(ang));
    c = over(c, mark(EFR_COLD, efrRule(ray, 0.045, gPx) * clear_ * 0.9));
    c = over(mark(vec3(1.0), efrRule(ray, 0.018, gPx) * clear_), c);
    float inner = efrRule(abs(r - 0.52), 0.022, gPx) * step(abs(ang), span) * step(0.45, fract(ang * 8.0 + uTime));
    c = over(c, mark(EFR_COLD, inner * 0.9));
  }
  return c * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// Hammer-Tap's sweep on the ground, toward +uv.y: a hammer head of ice running most of the way round, and the ruled
// chalk arcs it leaves. The size is its reach.
registerFx(
  'frostsweep',
  `
vec4 fx_frostsweep(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv), ang = atan(uv.x, uv.y);
  float head = mix(-2.5, 2.5, smoothstep(0.0, 0.5, life));
  float behind = head - ang;
  float swept = step(0.0, behind) * step(abs(ang), 2.56) * saturate(1.0 - behind / 2.8);
  float grain = efrGrain(uv * 34.0, seed);
  float arcs = min(abs(r - 0.88), min(abs(r - 0.7), abs(r - 0.52) + 0.012));
  vec4 c = mark(col.rgb, step(0.48, r) * step(r, 0.9) * swept * swept * 0.35 * grain);
  c = over(mark(EFR_COLD, efrRule(arcs, 0.024, gPx) * swept), c);
  c = over(mark(mix(col.rgb, vec3(1.0), 0.65), efrRule(arcs, 0.01, gPx) * swept * grain), c);
  float ticks = efrRule(abs(fract(ang * 5.0) - 0.5) * 0.2, 0.008, gPx) * step(0.88, r) * step(r, 0.97) * swept;
  c = over(mark(EFR_COLD, ticks), c);
  // The head: a square of ice across the arc.
  vec2 q = rot2(head) * uv - vec2(0.0, 0.76);
  float d = max(abs(q.x) - 0.1, abs(q.y) - 0.19);
  float shown = step(life, 0.56);
  c = over(mark(mix(col.rgb, vec3(1.0), 0.55), body(d) * shown), c);
  c = over(mark(EFR_COLD, pen(d) * shown), c);
  c = over(mark(vec3(1.0), efrRule(efrSeg(q, vec2(-0.05, -0.13), vec2(0.04, 0.12)), 0.012, gPx) * shown), c);
  return c * (1.0 - smoothstep(0.66, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// The hammer raised and brought down: a wooden haft and a head capped with ice.
registerFx(
  'frosthammer',
  `
vec4 fx_frosthammer(vec2 uv, float life, float seed, vec4 col) {
  float swing = mix(0.7, -0.25, smoothstep(0.0, 0.65, life)) + mix(0.0, -1.5, smoothstep(0.72, 1.0, life));
  vec2 q = rot2(swing) * (uv + vec2(0.0, 0.45)) - vec2(0.0, 0.45);
  float haft = efrSeg(q, vec2(0.0, -0.65), vec2(0.0, 0.32)) - 0.065;
  float head = max(abs(q.x) - 0.46, abs(q.y - 0.42) - 0.2);
  float cap = max(abs(abs(q.x) - 0.52) - 0.085, abs(q.y - 0.42) - 0.25 + 0.07 * abs(fract(q.y * 6.0) - 0.5));
  float drip = efrSeg(q, vec2(-0.5, 0.18), vec2(-0.53, -0.02)) - 0.03;
  vec4 c = mark(vec3(0.62, 0.45, 0.26), body(haft));
  c = over(mark(FX_INK * 0.6, pen(haft)), c);
  float inside = body(head);
  c = over(mark(mix(EFR_COLD, col.rgb, 0.35 + 0.35 * hatch(q, seed)), inside), c);
  c = over(mark(FX_INK * 0.4, pen(head)), c);
  float frost = min(cap, drip);
  c = over(mark(mix(col.rgb, vec3(1.0), 0.65), body(frost)), c);
  c = over(mark(EFR_COLD, pen(frost)), c);
  return c * (1.0 - smoothstep(0.88, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// A high note: a four-pointed glint and two thin rings. A foe crossing a line.
registerFx(
  'frostchime',
  `
vec4 fx_frostchime(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv);
  float k = mix(1.0, 0.45, life);
  vec2 a = abs(uv) / k;
  float star = (min(a.x * 6.0 + a.y, a.y * 6.0 + a.x) - 0.9) * k * 0.3;
  float front = mix(0.3, 0.9, sqrt(life));
  float rings = efrRule(abs(r - front), 0.022, gPx) * step(0.3, fract(atan(uv.x, uv.y) * 1.6 + seed * 4.0));
  vec4 c = mark(EFR_COLD, efrRule(abs(r - front), 0.048, gPx) * 0.55 * step(0.3, fract(atan(uv.x, uv.y) * 1.6 + seed * 4.0)));
  c = over(mark(mix(col.rgb, vec3(1.0), 0.6), rings), c);
  c = over(mark(vec3(1.0), body(star)), c);
  c = over(mark(EFR_COLD, pen(star)), c);
  return c * (1.0 - smoothstep(0.65, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// Brittle: plates of thin ice flying apart from where a Chill or a Freeze was eaten.
registerFx(
  'frostshatter',
  `
vec4 fx_frostshatter(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv), ang = atan(uv.x, uv.y) + seed * 6.0;
  float sector = floor(ang * 1.11408);
  float mid = (sector + 0.5) / 1.11408;
  float h = hash12(vec2(sector, seed * 17.0));
  float far = mix(0.12, 0.55 + 0.28 * h, sqrt(life));
  float off = ang - mid;
  vec2 q = vec2(sin(off), cos(off)) * r - vec2(0.0, far);
  float turn = (h - 0.5) * 5.0 * life;
  q = rot2(turn) * q;
  // A sliver: a long thin triangle.
  float d = max(-q.y - 0.1, abs(q.x) * 1.9 + q.y * 0.62 - 0.12);
  vec4 c = mark(mix(col.rgb, vec3(1.0), 0.45), body(d) * 0.85);
  c = over(mark(vec3(1.0), efrRule(efrSeg(q, vec2(-0.015, -0.07), vec2(0.0, 0.12)), 0.012, gPx) * body(d)), c);
  c = over(mark(EFR_COLD, pen(d)), c);
  float flash = body(efrCrystal(uv, 0.42) - 0.028) * (1.0 - smoothstep(0.1, 0.35, life));
  c = over(mark(vec3(1.0), flash), c);
  return c * (1.0 - smoothstep(0.6, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// Snap Frost going off: the ice of the ground cracked in ruled forks as far as its radius.
registerFx(
  'frostcrack',
  `
vec4 fx_frostcrack(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv), ang = atan(uv.x, uv.y);
  float grow = smoothstep(0.0, 0.14, life);
  float spoke = floor(ang * 1.2732 + seed * 3.0);
  float mid = (spoke + 0.5 - seed * 3.0) / 1.2732;
  float h = hash12(vec2(spoke, seed * 11.0));
  float off = ang - mid;
  vec2 q = vec2(sin(off), cos(off)) * r;
  q.x += 0.05 * (abs(fract(r * 4.5 + h) - 0.5) * 4.0 - 1.0) * smoothstep(0.05, 0.25, r);
  float d = efrSeg(q, vec2(0.0), vec2(0.0, 0.95 * grow));
  d = min(d, efrSeg(q, vec2(0.0, 0.42), vec2(0.2 + 0.08 * h, 0.66)));
  d = min(d, efrSeg(q, vec2(0.0, 0.6), vec2(-0.18, 0.78)));
  d = max(d, r - 0.96 * grow);
  vec4 c = mark(col.rgb, step(r, 0.95 * grow) * 0.24 * efrGrain(uv * 30.0, seed));
  // An enemy's cracks and rim are red.
  vec3 rim = col.r > col.b ? EFR_RED : EFR_COLD;
  c = over(mark(rim, efrRule(d, 0.038, gPx)), c);
  c = over(mark(vec3(1.0), efrRule(d, 0.015, gPx)), c);
  float edge = efrRule(abs(r - 0.95 * grow), 0.02, gPx) * step(0.35, fract(ang * 5.1));
  c = over(mark(rim, edge), c);
  return c * (1.0 - smoothstep(0.62, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// The Freeze falls: one great ruled crystal drawn out over the ground about the hero.
registerFx(
  'frostbloom',
  `
vec4 fx_frostbloom(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv), ang = atan(uv.x, uv.y);
  float grow = smoothstep(0.0, 0.3, life);
  float d = efrCrystal(uv, 0.9 * grow);
  float hex = abs(max(abs(uv.x) * 0.866 + abs(uv.y) * 0.5, abs(uv.y)) - 0.5 * grow);
  vec4 c = mark(col.rgb, step(r, 0.95 * grow) * 0.22 * (1.0 - life) * efrGrain(uv * 30.0, seed));
  c = over(mark(EFR_COLD, efrRule(min(d, hex), 0.04, gPx)), c);
  c = over(mark(vec3(1.0), efrRule(min(d, hex), 0.018, gPx)), c);
  float front = mix(0.3, 0.98, sqrt(life));
  c = over(mark(mix(col.rgb, vec3(1.0), 0.5), efrRule(abs(r - front), 0.025, gPx) * step(0.25, fract(ang * 7.6))), c);
  return c * (1.0 - smoothstep(0.7, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// A foe caught by the Freeze: a pane of ice shut round it, glinting once.
registerFx(
  'frostshell',
  `
vec4 fx_frostshell(vec2 uv, float life, float seed, vec4 col) {
  float shut = smoothstep(0.0, 0.14, life);
  vec2 p = uv / mix(1.35, 1.0, shut);
  vec2 a = abs(p);
  float d = max(a.x * 1.15 + a.y * 0.34 - 0.9, a.y - 0.94);
  float glint = efrRule(abs(p.x + p.y * 0.7 - mix(-1.2, 1.2, saturate(life * 2.2))), 0.07, gPx);
  vec4 c = mark(col.rgb, body(d) * 0.2);
  c = over(mark(vec3(1.0), body(d) * glint * 0.65), c);
  float facet = min(efrSeg(p, vec2(-0.66, 0.5), vec2(-0.3, -0.62)), efrSeg(p, vec2(0.32, 0.86), vec2(0.62, 0.2)));
  c = over(mark(vec3(1.0), efrRule(facet, 0.018, gPx)), c);
  c = over(mark(mix(col.rgb, vec3(1.0), 0.55), efrRule(abs(d + 0.075), 0.022, gPx)), c);
  c = over(mark(EFR_COLD, pen(d)), c);
  return c * (1.0 - smoothstep(0.72, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright-2',
);

// -- the Kiln -----------------------------------------------------------------------------------
// Fired clay: bricks, crackled glaze, seams that glow. Terracotta and pale orange. No tongue of flame and no charcoal
// line: those are fire's and the Warden's.

/** In a `kilnring`: `casts + KILN_FLAGS * flags + KILN_FROM * from`, the flags the sum of the four below and `from` the
 * casts a Vent needs before they add anything. Its fraction is the life above the floor. */
export const KILN_FLAGS = 16;
export const KILN_FROM = 256;
/** A Vent adds the most it can; life is near the floor; White-Hot; casts burn nothing for now. */
export const KILN_FULL = 1;
export const KILN_LOW = 2;
export const KILN_WHITE = 4;
export const KILN_SAFE = 8;
/** Beside `LINE_*` in a `kilnshell`, times how cracked it is (0 to 3). Its fraction is the share of its time left. */
export const KILN_CRACK = 4;

// The shut door round the hero's own feet, +uv.y toward the camera: ten places for bricks, one fired for each cast that
// burned (pale and raw while a Vent would add nothing for them), and inside them an arc as long as the life that stands
// above the floor. At the most a Vent adds, a notched ring outside; near the floor, red and beating twice.
registerFx(
  'kilnring',
  `
float eknRule(float d, float w, float aa) { return 1.0 - smoothstep(w - aa, w + aa, d); }
// Crackle: how far a point is from the edge between the two nearest of a jittered grid of points.
float eknCraze(vec2 p, float key) {
  vec2 i = floor(p), f = fract(p);
  float a = 8.0, b = 8.0;
  for (int y = -1; y <= 1; y++) {
    for (int x = -1; x <= 1; x++) {
      vec2 g = vec2(float(x), float(y));
      vec2 o = vec2(hash12(i + g + key * 17.0), hash12(i + g + key * 41.0 + 7.0));
      vec2 r = g + 0.15 + 0.7 * o - f;
      float d = dot(r, r);
      if (d < a) {
        b = a;
        a = d;
      } else if (d < b) b = d;
    }
  }
  return sqrt(b) - sqrt(a);
}
float eknBox(vec2 q, vec2 h, float round_) {
  vec2 e = abs(q) - h + round_;
  return length(max(e, vec2(0.0))) + min(max(e.x, e.y), 0.0) - round_;
}
const vec3 EKN_CLAY = vec3(0.80, 0.40, 0.21);
const vec3 EKN_PALE = vec3(0.97, 0.73, 0.49);
const vec3 EKN_FIRED = vec3(0.38, 0.16, 0.09);
const vec3 EKN_GLOW = vec3(1.0, 0.83, 0.40);
const vec3 EKN_RED = vec3(0.72, 0.11, 0.09);
vec4 fx_kilnring(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001), room = fract(vParams.y + 0.001);
  float n = mod(code, 16.0), flags = mod(floor(code / 16.0), 16.0), from = floor(code / 256.0);
  bool full = mod(flags, 2.0) > 0.5, low = mod(floor(flags / 2.0), 2.0) > 0.5;
  bool white = mod(floor(flags / 4.0), 2.0) > 0.5, safe = flags > 7.5;
  float r = length(uv);
  if (r > 1.0 || r < 0.42) return vec4(0.0);
  float ang = atan(uv.x, uv.y);
  float turn = fract(ang / 6.2832 + 1.0);
  float i = floor(turn * 10.0);
  vec2 q = vec2((fract(turn * 10.0) - 0.5) * 0.62832 * r, r - 0.78);
  bool fired = i < n;
  bool newest = fired && i > n - 1.5;
  float d = eknBox(q, vec2(0.205, newest ? 0.135 : 0.11), 0.035);
  vec4 c = vec4(0.0);
  if (fired) {
    bool raw = n < from;
    vec3 clay = raw ? mix(EKN_PALE, FX_PAPER, 0.35) : mix(col.rgb, EKN_FIRED, 0.38 * hatch(uv, seed + i));
    c = mark(clay, body(d));
    if (!raw) {
      float seam = eknCraze(q * 12.0 + vec2(i * 3.1, 0.0), seed);
      float hot = 0.7 + 0.3 * sin(uTime * 4.0 + i * 1.7);
      c = over(mark(white ? vec3(1.0) : EKN_GLOW, eknRule(seam, white ? 0.1 : 0.065, 0.07) * body(d + 0.02) * hot), c);
    }
    c = over(mark(EKN_FIRED, pen(d)), c);
    if (newest) c = over(mark(EKN_GLOW, eknRule(abs(d - 0.03), 0.016, gPx) * (0.5 + 0.5 * sin(uTime * 9.0))), c);
  } else {
    c = mark(FX_PAPER, body(d) * 0.4);
    c = over(mark(EKN_FIRED, pen(d) * step(0.4, fract((q.x + q.y) * 11.0)) * 0.85), c);
  }
  // The life above the floor, drawn from the camera's side both ways.
  float on = step(abs(ang) / 3.1416, room);
  vec3 lifeC = low ? EKN_RED : safe ? vec3(0.96, 0.75, 0.22) : col.rgb;
  float arc = eknRule(abs(r - 0.54), low ? 0.042 : 0.028, gPx);
  c = over(c, mark(FX_PAPER, eknRule(abs(r - 0.54), 0.062, gPx) * on * 0.75));
  c = over(mark(lifeC, arc * on), c);
  c = over(mark(EKN_FIRED, eknRule(abs(r - 0.47), 0.011, gPx) * (on > 0.5 ? 1.0 : step(0.55, fract(turn * 36.0)) * 0.6)), c);
  if (low) {
    float t = fract(uTime * 1.5);
    float beat = exp(-90.0 * (t - 0.12) * (t - 0.12)) + exp(-90.0 * (t - 0.36) * (t - 0.36));
    c = over(mark(EKN_RED, eknRule(abs(r - 0.955), 0.04, gPx) * (0.35 + 0.65 * saturate(beat))), c);
    c = over(c, mark(EKN_RED, step(0.57, r) * step(r, 0.9) * saturate(beat) * 0.28));
  }
  if (full) {
    float notch = step(0.5, fract(turn * 30.0 - uTime * 0.8));
    float ring = eknRule(abs(r - 0.955), 0.016 + 0.024 * notch, gPx);
    c = over(c, mark(EKN_FIRED, eknRule(abs(r - 0.955), 0.052, gPx) * notch * 0.8));
    c = over(mark(EKN_GLOW, ring), c);
  }
  return c * min(col.a, 1.0);
}`,
  'emberwright',
);

// A shell of glaze about a figure, upright: a pale orange rim crazed all over, a shine on its shoulder, and an outline
// that stays thick as far round as its time goes. Struck, its seams light from within. Own: full. A stranger's: faint.
// An enemy's: a red outline with shards standing out of it.
registerFx(
  'kilnshell',
  `
vec4 fx_kilnshell(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001), left = fract(vParams.y + 0.001);
  float kind = mod(code, 4.0), crack = floor(code / 4.0);
  bool other = kind > 0.5 && kind < 1.5, foe = kind > 1.5;
  vec2 p = vec2(uv.x / (0.85 - 0.09 * uv.y), uv.y / 0.91);
  float r = length(p);
  float d = (r - 1.0) * 0.84;
  if (d > 0.15 || (d < -0.36 && crack < 0.5)) return vec4(0.0);
  float turn = fract(atan(p.x, p.y) / 6.2832 + 1.0);
  float on = step(turn, left);
  float inner = body(d);
  float rim = smoothstep(-0.34, -0.03, d) * inner;
  vec2 g = uv * vec2(3.4, 4.2) + vec2(seed * 9.0, 0.0);
  float cr = eknCraze(g, seed);
  float struck = step(hash12(floor(g * 0.55) + seed * 3.0), crack * 0.27);
  vec3 line = foe ? EKN_RED : EKN_FIRED;
  vec4 c = mark(mix(col.rgb, EKN_PALE, 0.4), rim * (other ? 0.26 : 0.46));
  float web = eknRule(cr, 0.045, 0.06) * max(smoothstep(-0.34, -0.12, d) * inner, struck * inner);
  c = over(mark(line, web * (other ? 0.45 : 0.85)), c);
  c = over(mark(EKN_FIRED, eknRule(cr, 0.105, 0.05) * struck * inner), c);
  c = over(mark(vec3(1.0, 0.60, 0.16), eknRule(cr, 0.065, 0.04) * struck * inner), c);
  c = over(mark(EKN_GLOW, eknRule(cr, 0.028, 0.03) * struck * inner * (0.6 + 0.4 * sin(uTime * 6.0))), c);
  // The shine of the glaze.
  float shine = eknRule(abs(d + 0.115), 0.022, gPx) * step(0.79, turn) * step(turn, 0.93);
  c = over(mark(vec3(1.0, 0.97, 0.90), shine * (other ? 0.6 : 1.0)), c);
  float thick = other ? 0.024 : 0.045;
  float blink = left < 0.25 && !other ? 0.5 + 0.5 * step(0.45, fract(uTime * 4.0)) : 1.0;
  c = over(mark(foe ? EKN_RED : col.rgb, eknRule(abs(d), thick, gPx) * on * blink), c);
  c = over(mark(line, (pen(d - thick) * on + pen(d + thick * 0.9) * on * 0.7) * (other ? 0.6 : 1.0)), c);
  c = over(mark(line, pen(d) * (1.0 - on) * step(0.5, fract(turn * 28.0)) * 0.8), c);
  if (foe) {
    float tooth = abs(fract(turn * 14.0) - 0.5) * 2.0;
    c = over(mark(EKN_RED, step(0.035, d) * step(d, 0.14 - 0.12 * tooth)), c);
  }
  return c * min(col.a, 1.0);
}`,
  'emberwright',
);

// How far a shell bursts, on the ground, the size that radius: a ring of small curved plates. An enemy's: red, with
// teeth inward. The fraction of `vParams.y` makes the own one beat as the burst comes.
registerFx(
  'kilnreach',
  `
vec4 fx_kilnreach(vec2 uv, float life, float seed, vec4 col) {
  float kind = floor(vParams.y + 0.001), near = fract(vParams.y + 0.001);
  float r = length(uv);
  if (r < 0.8 || r > 1.0) return vec4(0.0);
  float turn = fract(atan(uv.x, uv.y) / 6.2832 + 1.0 + uTime * 0.012);
  float aa = min(length(gPx2) * 0.8, 0.05);
  float plate = step(0.26, abs(fract(turn * 28.0) - 0.5) * 2.0);
  float beat = 1.0 - near * 0.5 * step(0.5, fract(uTime * 6.0));
  vec4 c = vec4(0.0);
  if (kind > 1.5) {
    float tooth = abs(fract(turn * 28.0) - 0.5) * 2.0;
    c = mark(EKN_RED, step(0.89 + 0.07 * tooth, r) * step(r, 0.965));
    c = over(mark(EKN_RED, eknRule(abs(r - 0.96), 0.011, aa)), c);
    c = over(c, mark(FX_INK, eknRule(abs(r - 0.98), 0.006, aa)));
  } else {
    c = mark(col.rgb, eknRule(abs(r - 0.945), 0.017, aa) * plate);
    c = over(mark(EKN_FIRED, (eknRule(abs(r - 0.965), 0.005, aa) + eknRule(abs(r - 0.925), 0.004, aa)) * plate), c);
  }
  return c * beat * min(col.a, 1.0);
}`,
  'emberwright',
);

// The shell breaks, or the door is thrown open: the ground crazed with glowing seams and a ring of fired plates and
// coals thrown out to the size. In grey it is the fire gone out.
registerFx(
  'kilnburst',
  `
vec4 fx_kilnburst(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv);
  if (r > 1.0) return vec4(0.0);
  float turn = fract(atan(uv.x, uv.y) / 6.2832 + 1.0 + seed);
  float front = mix(0.2, 0.86, sqrt(saturate(life * 1.5)));
  float aa = min(length(gPx2) * 0.8, 0.05);
  vec3 glow = mix(col.rgb, vec3(1.0, 0.93, 0.62), 0.65);
  vec4 c = vec4(0.0);
  if (r < front) {
    float cr = eknCraze(uv * 4.6, seed);
    float gone = 1.0 - smoothstep(0.35, 0.95, life);
    c = mark(FX_INK * 0.55, eknRule(cr, 0.075, 0.07) * 0.75 * gone);
    c = over(mark(glow, eknRule(cr, 0.028, 0.04) * gone * smoothstep(0.05, 0.3, r)), c);
  }
  float s = floor(turn * 13.0), h = hash12(vec2(s, seed * 13.0));
  float at = front + (h - 0.5) * 0.14;
  float side = (fract(turn * 13.0) - 0.5) * 0.4833 * r;
  vec2 q = rot2((h - 0.5) * 2.4 * life) * vec2(side, r - at + 1.4 * side * side);
  float plate = eknBox(q, vec2(0.12 + 0.04 * h, 0.065), 0.02);
  c = over(mark(mix(col.rgb, FX_INK * 0.55, 0.5 * hatch(uv, seed + s)), body(plate)), c);
  c = over(mark(glow, eknRule(abs(q.y + 0.045), 0.012, aa) * body(plate)), c);
  c = over(mark(FX_INK * 0.4, pen(plate)), c);
  // Coals past the plates.
  float k = floor(turn * 23.0), h2 = hash12(vec2(k, seed * 29.0));
  vec2 e = vec2((fract(turn * 23.0) - 0.5) * 0.2732 * r, r - mix(0.25, 0.8 + 0.18 * h2, sqrt(life)));
  float coal = length(e) - 0.03 * (1.0 - life * 0.6);
  c = over(mark(glow, body(coal)), over(mark(col.rgb, body(coal - 0.018)), c));
  return c * (1.0 - smoothstep(0.65, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright',
);

// A shard of glaze thrown off: a curved sliver of fired clay with its bright face and one crack. Its turn is the
// particle's.
registerFx(
  'kilnshard',
  `
vec4 fx_kilnshard(vec2 uv, float life, float seed, vec4 col) {
  vec2 q = uv;
  q.y += 0.55 * q.x * q.x - 0.15;
  float d = max(abs(q.y) - 0.34 * (1.0 - abs(q.x) * 0.85), abs(q.x + 0.12 * q.y) - 0.82);
  float face = step(0.02, q.y);
  vec4 c = mark(mix(mix(col.rgb, EKN_FIRED, 0.4 * hatch(uv, seed)), mix(col.rgb, vec3(1.0), 0.5), face), body(d));
  float zig = abs(q.x - 0.2 * (seed - 0.5) - 0.12 * (abs(fract(q.y * 3.0) - 0.5) * 4.0 - 1.0)) - 0.025;
  c = over(mark(EKN_FIRED, body(zig) * body(d)), c);
  c = over(mark(FX_INK * 0.5, pen(d)), c);
  return c * (1.0 - smoothstep(0.7, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright',
);

// One brick of the door set in its place: it falls, and flashes as it seats.
registerFx(
  'kilnbrick',
  `
vec4 fx_kilnbrick(vec2 uv, float life, float seed, vec4 col) {
  float seated = smoothstep(0.45, 0.55, life);
  vec2 q = uv * vec2(1.0, 1.0 + 0.35 * seated * (1.0 - smoothstep(0.55, 0.75, life)));
  float d = eknBox(q, vec2(0.62, 0.34), 0.08);
  vec4 c = mark(mix(col.rgb, EKN_FIRED, 0.4 * hatch(uv, seed)), body(d));
  c = over(mark(EKN_GLOW, eknRule(abs(q.y - 0.02 - 0.08 * sin(q.x * 9.0 + seed * 20.0)), 0.04, gPx) * body(d + 0.05)), c);
  c = over(mark(FX_INK * 0.5, pen(d)), c);
  float flash = seated * (1.0 - smoothstep(0.55, 0.9, life));
  c = over(c, mark(EKN_GLOW, body(d - 0.2) * flash * 0.9));
  return c * (1.0 - smoothstep(0.8, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright',
);

// The kiln's mouth over the hero's head: an arch of bricks, and the door that drops and shuts it. Light is left only in
// the slit under it.
registerFx(
  'kilnshut',
  `
vec4 fx_kilnshut(vec2 uv, float life, float seed, vec4 col) {
  vec2 p = uv * 1.12;
  float hole = p.y > 0.0 ? length(p) - 0.58 : max(abs(p.x) - 0.58, -p.y - 0.66);
  float stone = max(hole - 0.28, -hole);
  stone = max(stone, -p.y - 0.66);
  vec4 c = mark(mix(col.rgb, EKN_FIRED, 0.45 * hatch(uv, seed)), body(stone));
  float joint = p.y > 0.0 ? abs(fract(atan(p.x, p.y) * 2.55 + 0.5) - 0.5) * 0.39 : abs(fract(p.y * 3.4) - 0.5) * 0.29;
  c = over(mark(FX_PAPER, eknRule(joint, 0.016, gPx) * body(stone)), c);
  c = over(mark(FX_INK * 0.45, pen(stone)), c);
  float drop = smoothstep(0.05, 0.3, life);
  float bounce = 0.07 * sin(saturate((life - 0.3) * 8.0) * 3.1416);
  float low = mix(0.7, -0.52, drop) + bounce;
  float door = max(hole, low - p.y);
  float heat = body(hole) * (1.0 - body(door));
  c = over(mark(mix(EKN_GLOW, EKN_CLAY, saturate(p.y + 0.5)), heat), c);
  vec4 slab = mark(mix(vec3(0.55, 0.28, 0.17), EKN_FIRED, 0.5 * hatch(uv, seed + 2.0)), body(door));
  float band = min(abs(p.y - low - 0.25), abs(p.y - low - 0.72)) - 0.06;
  slab = over(mark(FX_INK * 0.35, body(band) * body(door)), slab);
  slab = over(mark(EKN_GLOW, eknRule(eknCraze(p * 3.6, seed), 0.025, 0.04) * body(door + 0.06)), slab);
  slab = over(mark(FX_INK * 0.35, pen(door)), slab);
  c = over(slab * step(0.5, body(hole)), c);
  return c * smoothstep(0.0, 0.06, life) * (1.0 - smoothstep(0.75, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright',
);

// Heat let out of the open door: a column of fired plates thrown straight up about a glowing seam.
registerFx(
  'kilnchimney',
  `
vec4 fx_kilnchimney(vec2 uv, float life, float seed, vec4 col) {
  float top = mix(-0.7, 1.0, sqrt(saturate(life * 2.2)));
  float h = uv.y * 0.5 + 0.5;
  if (uv.y > top) return vec4(0.0);
  float flare = 0.36 + 0.34 * h;
  float core = abs(uv.x - 0.09 * sin(uv.y * 8.0 - uTime * 14.0 + seed * 20.0)) - flare * 0.6 * (1.0 - 0.8 * life);
  vec4 c = mark(col.rgb, body(core - 0.16) * 0.75);
  c = over(mark(vec3(1.0, 0.90, 0.56), body(core)), c);
  c = over(mark(FX_INK * 0.5, pen(core - 0.16) * 0.7), c);
  // Plates on both sides, the two columns out of step.
  float side = uv.x < 0.0 ? -1.0 : 1.0;
  float rise = uv.y * 4.2 - life * 10.0 + (side > 0.0 ? 0.5 : 0.0);
  float row = floor(rise);
  float k = hash12(vec2(row, seed * 19.0 + side));
  vec2 q = vec2(uv.x - side * flare * (0.65 + 0.4 * k), (fract(rise) - 0.5) / 4.2);
  float plate = eknBox(rot2((k - 0.5) * 1.5) * q, vec2(0.2, 0.08), 0.025);
  c = over(mark(mix(col.rgb, EKN_FIRED, 0.5 * hatch(uv, seed + row)), body(plate)), c);
  c = over(mark(FX_INK * 0.45, pen(plate)), c);
  float ends = smoothstep(-1.0, -0.8, uv.y) * (1.0 - smoothstep(top - 0.25, top, uv.y));
  return c * ends * (1.0 - smoothstep(0.6, 1.0, life)) * min(col.a, 1.0);
}`,
  'emberwright',
);
