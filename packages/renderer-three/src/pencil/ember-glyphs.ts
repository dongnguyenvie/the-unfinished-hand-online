// The shapes of the Emberwright's branches (docs/content/skill-effects.md §4.10): the Kiln is fired clay and crackled
// glaze, Frost-Ink chalk lines and cold ink, the Storm-Nib iron pen nibs with lightning between them. They join the one
// effect program (vendor/gfx/passes/fx.js); nothing here is a program of its own. All of them are in this file.
//
// A held quad (`put`, `upright`) has no life to run, so `vParams.y` carries what its shape needs to know. `life` does not:
// the pass rounds it.

import { registerFx } from './vendor/gfx/passes/fx.js';

export const EMBER_FX = ['nibpin', 'nibfoot', 'nibwire', 'nibrule', 'nibbeam', 'nibfly'] as const;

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
);
