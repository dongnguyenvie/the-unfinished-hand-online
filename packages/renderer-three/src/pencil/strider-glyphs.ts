// The marks of the Strider's branches (docs/content/skill-effects.md §4.10). Each branch has a shape and a colour family
// of its own, so they are told apart without reading a word: needle, thread and stitches for the Needle, folded paper and
// long open strokes for the Wind-Bow, thorned vines, cords and drops for the Bramble. They are shapes of the effect pass
// (vendor/gfx/passes/fx.js), on the page `strider` where the pass has pages (§6.5); nothing here is a program of its own.
//
// A held quad (`put`, `upright`) has no life to run, so `vParams.y` carries what its shape needs to know. `life` does not:
// the pass rounds it.
import { registerFx } from './vendor/gfx/passes/fx.js';
import type { Vec3 } from './pencil-types';

export const STRIDER_FX = ['ndlneedle', 'ndlthread', 'ndlstitch'] as const;

/** Registers one of these shapes. A pass without pages takes no third argument and leaves it. */
export const striderShape = (id: (typeof STRIDER_FX)[number], glsl: string): void => {
  (registerFx as unknown as (id: string, glsl: string, page: string) => void)(id, glsl, 'strider');
};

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
striderShape(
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
);

// A length of thread along uv.y, twisted and inked down its sides, sewn out from its tail. Pieces laid end to end make
// one line: its ends are not drawn shut. The size is half the width of its paper edge.
striderShape(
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
);

// Stitches. On the ground: a ring of running stitch at the quad's size, sewn round as it begins, a needle hole at both
// ends of each. Standing: a row of crossed stitches on one line of thread, sewn one after the other; the whole part of
// `vParams.y` is how many (1 to 4, and 3 for none), and it is drawn at an aspect of 0.5.
striderShape(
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
);
