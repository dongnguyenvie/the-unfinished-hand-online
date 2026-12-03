// The strokes the skill recipes add (docs/content/skill-effects.md §2): a ground crack, guide rings and aim dots, the
// Glossator's letters, the taunt mark, a pawprint, graph paper and the three telegraph shapes. pencil-glyphs.ts takes
// them into the one effect program, so the loading screen's warm-up compiles them with the rest.
//
// A held quad (`vMore.z` 0: `put()`, or a particle on hold) has no life to run: it is drawn complete and does not fade.
// The helpers (`sk...`) live in the first shape, so it stays the first one registered here.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const SKILL_GLYPH_FX = [
  'crack',
  'dashring',
  'word',
  'bang',
  'dots',
  'paw',
  'grid',
  'warnring',
  'warnlane',
  'warnfan',
  'shockfan',
  'allylane',
] as const;

// Three to five faults branching from the centre, by seed; stretched (aspect over 1) it is one fault along uv.y.
registerFx(
  'crack',
  `
float skSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
float skDrawn(float life, float part) { return vMore.z > 0.0 ? smoothstep(0.0, part, life) : 1.0; }
float skFade(float life, float from) { return 1.0 - smoothstep(from, 1.0, life); }
vec4 fx_crack(vec2 uv, float life, float seed, vec4 col) {
  float d = 1000.0;
  float reach;
  if (vMore.y > 1.05) {
    vec2 p = vec2(uv.x, uv.y * vMore.y);
    float k = floor(p.y / 0.7);
    for (int i = -1; i <= 1; i++) {
      float j = k + float(i);
      vec2 a = vec2((hash12(vec2(j, seed * 13.0)) - 0.5) * 0.7, j * 0.7);
      vec2 b = vec2((hash12(vec2(j + 1.0, seed * 13.0)) - 0.5) * 0.7, (j + 1.0) * 0.7);
      d = min(d, skSeg(p, a, b) - 0.09);
      if (mod(j, 2.0) < 0.5) {
        float side = hash12(vec2(seed * 7.0, j)) < 0.5 ? -1.0 : 1.0;
        d = min(d, skSeg(p, a, a + vec2(side * 0.55, 0.35)) - 0.04);
      }
    }
    d = max(d, abs(p.y) - vMore.y * 0.97);
    reach = uv.y * 0.5 + 0.5;
  } else {
    float n = 3.0 + floor(hash12(vec2(seed * 29.0, 3.0)) * 3.0);
    for (int i = 0; i < 5; i++) {
      float fi = float(i);
      if (fi >= n) break;
      float a = (fi + 0.6 * hash12(vec2(fi, seed * 11.0))) / n * 6.2832 + seed * 6.2832;
      vec2 u = vec2(cos(a), sin(a)), v = vec2(-u.y, u.x);
      float j1 = hash12(vec2(seed * 5.0, fi)) - 0.5, j2 = hash12(vec2(fi + 9.0, seed * 3.0)) - 0.5;
      vec2 p1 = u * 0.34 + v * (j1 * 0.28);
      vec2 p2 = u * 0.64 + v * (j2 * 0.32);
      vec2 p3 = u * 0.92 + v * (j1 * 0.16);
      d = min(d, skSeg(uv, vec2(0.0), p1) - 0.04);
      d = min(d, skSeg(uv, p1, p2) - 0.026);
      d = min(d, skSeg(uv, p2, p3) - 0.01);
      d = min(d, skSeg(uv, p2, p2 + (u + v * (j2 < 0.0 ? -1.0 : 1.0)) * 0.17) - 0.006);
    }
    reach = length(uv);
  }
  float show = step(reach, skDrawn(life, 0.25) * 1.05);
  vec4 c = over(mark(col.rgb * 0.7, body(d)), mark(FX_INK, pen(d) * 0.45));
  return c * (show * skFade(life, 0.72) * min(col.a, 1.0));
}`,
  'signs',
);

// Where it lands: a dashed circle, drawn on round as life runs.
registerFx(
  'dashring',
  `
vec4 fx_dashring(vec2 uv, float life, float seed, vec4 col) {
  float turn = fract(atan(uv.x, uv.y) / 6.2832 + 0.5);
  float dash = step(fract(turn * 14.0 + seed), 0.62);
  float d = wobbly(uv, seed) - 0.9;
  float a = saturate(pen(d) + body(abs(d) - 0.022)) * dash * step(turn, skDrawn(life, 0.7));
  return mark(col.rgb * 0.82, a * skFade(life, 0.82) * min(col.a, 1.0));
}`,
  'signs',
);

// A letter on the ground, in the hand \`rot\` names: 0 a bold loop, 1 a sharp caret, 2 a square block.
registerFx(
  'word',
  `
vec4 fx_word(vec2 uv, float life, float seed, vec4 col) {
  // The ground quad was turned by \`rot\`, which here names the hand: the turn is taken back, then the letter is laid
  // upright for the camera's starting yaw (camera.js, a quarter of pi).
  vec2 w = rot2(vParams.w) * uv;
  vec2 q = vec2(w.x - w.y, -w.x - w.y) * 0.7071;
  q += 0.014 * vec2(sin(q.y * 11.0 + seed * 20.0), sin(q.x * 9.0 + seed * 33.0));
  int hand = int(vParams.w + 0.5);
  float d;
  if (hand == 1) {
    d = min(skSeg(q, vec2(-0.56, -0.46), vec2(0.02, 0.62)), skSeg(q, vec2(0.02, 0.62), vec2(0.56, -0.46))) - 0.1;
    d = min(d, skSeg(q, vec2(0.56, -0.46), vec2(0.72, -0.34)) - 0.05);
  } else if (hand == 2) {
    vec2 b = abs(q) - vec2(0.5);
    d = abs(max(b.x, b.y)) - 0.1;
    d = min(d, skSeg(q, vec2(-0.5, 0.02), vec2(0.5, -0.02)) - 0.07);
  } else {
    d = abs(length(q - vec2(0.0, 0.2)) - 0.4) - 0.12;
    d = min(d, skSeg(q, vec2(-0.68, -0.56), vec2(0.22, -0.12)) - 0.09);
    d = min(d, skSeg(q, vec2(-0.22, -0.12), vec2(0.68, -0.56)) - 0.09);
  }
  float show = step(q.x * 0.5 + 0.5, skDrawn(life, 0.2) * 1.1);
  vec4 c = over(mark(FX_INK, pen(d) * 0.9), mark(col.rgb, body(d) * (0.72 + 0.28 * hatch(uv, seed))));
  return c * (show * skFade(life, 0.8) * min(col.a, 1.0));
}`,
  'signs',
);

// A bold "!" over its short underline.
registerFx(
  'bang',
  `
vec4 fx_bang(vec2 uv, float life, float seed, vec4 col) {
  // It stands upright: the billboard's turn by \`rot\` is taken back.
  vec2 q = rot2(vParams.w) * uv / mix(0.5, 1.0, skDrawn(life, 0.14));
  vec2 p = vec2(q.x - 0.06 * q.y, q.y);
  vec2 top = vec2(0.0, 0.66), foot = vec2(0.0, -0.14);
  float h = saturate(dot(p - top, foot - top) / dot(foot - top, foot - top));
  float d = length(p - mix(top, foot, h)) - mix(0.2, 0.085, h);
  d = min(d, length(p - vec2(0.0, -0.46)) - 0.15);
  d = min(d, skSeg(q, vec2(-0.5, -0.82), vec2(0.52, -0.75)) - 0.035);
  vec4 c = over(mark(FX_INK, pen(d)), mark(mix(FX_PAPER, col.rgb, 0.65 + 0.35 * hatch(uv, seed)), body(d)));
  return c * (skFade(life, 0.8) * min(col.a, 1.0));
}`,
  'signs',
);

// Aim dots: round dots along uv.y, drawn from the near end. The size is the half width, the aspect length over width.
registerFx(
  'dots',
  `
vec4 fx_dots(vec2 uv, float life, float seed, vec4 col) {
  float len = max(vMore.y, 1.0);
  vec2 p = vec2(uv.x, uv.y * len);
  float k = floor((p.y + len) / 3.0);
  float at = (k + 0.5) * 3.0 - len;
  float d = length(p - vec2((hash12(vec2(k, seed * 17.0)) - 0.5) * 0.3, at)) - 0.75;
  float aa = min(length(gPx2 * vec2(1.0, len)) * 0.7, 0.5);
  float within = step(at + 0.75, len) * step(at, mix(-len, len, skDrawn(life, 0.6)));
  float a = (1.0 - smoothstep(-aa, aa, d)) * within;
  return mark(col.rgb * 0.82, a * skFade(life, 0.8) * min(col.a, 1.0));
}`,
  'signs',
);

// A pad and four toes.
registerFx(
  'paw',
  `
vec4 fx_paw(vec2 uv, float life, float seed, vec4 col) {
  vec2 q = uv / mix(0.7, 1.0, skDrawn(life, 0.15));
  float d = length((q - vec2(0.0, -0.28)) * vec2(1.0, 1.2)) - 0.4;
  d = min(d, length(q - vec2(-0.24, -0.46)) - 0.22);
  d = min(d, length(q - vec2(0.24, -0.46)) - 0.22);
  for (int i = 0; i < 4; i++) {
    float a = (float(i) - 1.5) * 0.66 + (hash12(vec2(float(i), seed * 13.0)) - 0.5) * 0.1;
    vec2 u = vec2(sin(a), cos(a));
    vec2 r = q - vec2(u.x * 0.68, u.y * 0.64 - 0.05);
    d = min(d, length(vec2(dot(r, vec2(u.y, -u.x)) * 1.25, dot(r, u) * 0.9)) - 0.18);
  }
  vec4 c = over(mark(FX_INK, pen(d) * 0.8), mark(col.rgb * 0.85, body(d) * (0.5 + 0.5 * hatch(uv, seed))));
  return c * (skFade(life, 0.75) * min(col.a, 1.0));
}`,
  'signs',
);

// Graph paper: a square grid with half-cell ticks on its two axes, fading toward the edge.
registerFx(
  'grid',
  `
vec4 fx_grid(vec2 uv, float life, float seed, vec4 col) {
  vec2 g = abs(fract(uv * 4.0 + 0.5) - 0.5) * 0.25;
  vec2 lines = vec2(1.0) - smoothstep(0.6 * gPx2, 1.5 * gPx2, g);
  vec2 t = abs(fract(uv * 8.0 + 0.5) - 0.5) * 0.125;
  vec2 ticks = (vec2(1.0) - smoothstep(0.6 * gPx2, 1.5 * gPx2, t)) * step(abs(uv.yx), vec2(0.055));
  float r = length(uv);
  float a = max(max(lines.x, lines.y) * 0.6, max(ticks.x, ticks.y));
  a *= (1.0 - smoothstep(0.5, 0.98, r)) * step(r, mix(0.2, 1.0, skDrawn(life, 0.3)));
  return mark(col.rgb * 0.82, a * skFade(life, 0.65) * min(col.a, 1.0));
}`,
  'signs',
);

// A telegraph's circle (§4.5). Life is the countdown: hatching fills from the rim to the centre, and the last 150 ms
// the border doubles and the hatch goes solid. The size is the true radius.
registerFx(
  'warnring',
  `
const vec3 SK_WARN_INK = vec3(0.290, 0.302, 0.369);
// A hatch line is at least 1.5 screen pixels wide, and one pixel of the entity target where that is coarser.
float skHatch(float s, float spacing, float px) {
  float off = abs(fract(s / spacing + 0.5) - 0.5) * spacing;
  float half_ = max(0.16 * spacing, px * max(0.75, 0.5 / uDpr));
  return 1.0 - smoothstep(half_ - 0.5 * px, half_ + 0.5 * px, off);
}
bool skLast() { return vMore.z > 0.0 && (1.0 - vParams.y) * vMore.z <= 0.15; }
vec4 fx_warnring(vec2 uv, float life, float seed, vec4 col) {
  bool last = skLast();
  float bw = min(max(0.07, 0.25 / vPosSize.w) * (last ? 2.0 : 1.0), 0.6);
  float r = length(uv) * (1.0 - 0.008 * sin(atan(uv.y, uv.x) * 5.0 + seed * 20.0));
  float edge = 0.985 - bw;
  float border = body(max(r - 0.985, edge - r));
  float inside = 1.0 - smoothstep(edge - gPx, edge + gPx, r);
  float filled = smoothstep(-gPx, gPx, r - edge * (1.0 - life));
  float spacing = mix(0.5, 0.2, life) / vPosSize.w;
  float lines = skHatch((uv.x - uv.y) * 0.7071, spacing, max(gPx2.x, gPx2.y)) * filled;
  float fill = inside * (last ? 0.55 : lines * 0.78);
  return over(mark(SK_WARN_INK, border), mark(col.rgb * 0.9, fill)) * min(col.a, 1.0);
}`,
  'signs',
);

// A telegraph's lane: the same, for a rectangle. The size is the half width, the aspect length over width.
registerFx(
  'warnlane',
  `
vec4 fx_warnlane(vec2 uv, float life, float seed, vec4 col) {
  bool last = skLast();
  float len = max(vMore.y, 0.05);
  vec2 p = vec2(uv.x, uv.y * len);
  float aa = min(length(gPx2 * vec2(1.0, len)) * 0.7, 0.2);
  float bw = min(max(0.07, 0.25 / vPosSize.w) * (last ? 2.0 : 1.0), 0.6);
  // How far inside the rectangle's rim the point is.
  float rim = min(0.985 - abs(p.x), len - 0.015 - abs(p.y));
  float drawn = smoothstep(-aa, aa, rim);
  float inside = smoothstep(-aa, aa, rim - bw);
  float filled = 1.0 - smoothstep(-aa, aa, rim - bw - life * (1.0 - bw));
  float spacing = mix(0.5, 0.2, life) / vPosSize.w;
  float lines = skHatch((p.x - p.y) * 0.7071, spacing, max(gPx2.x, gPx2.y * len)) * filled;
  float fill = inside * (last ? 0.55 : lines * 0.78);
  return over(mark(SK_WARN_INK, drawn * (1.0 - inside)), mark(col.rgb * 0.9, fill)) * min(col.a, 1.0);
}`,
  'signs',
);

// A friendly charge's lane (a companion's ram, mmo.md §15.17): a telegraph's rectangle with nothing to fear in it.
// A dashed rim instead of the thick warning ink, and chevrons that fill from the near end toward where it goes. The
// size is the half width, the aspect length over width.
registerFx(
  'allylane',
  `
vec4 fx_allylane(vec2 uv, float life, float seed, vec4 col) {
  float len = max(vMore.y, 0.05);
  vec2 p = vec2(uv.x, uv.y * len);
  float aa = min(length(gPx2 * vec2(1.0, len)) * 0.7, 0.2);
  float bw = min(max(0.05, 0.16 / vPosSize.w), 0.4);
  float side = 0.985 - abs(p.x), cap = len - 0.015 - abs(p.y);
  float rim = min(side, cap);
  float drawn = smoothstep(-aa, aa, rim);
  float inside = smoothstep(-aa, aa, rim - bw);
  float along = (side < cap ? p.y : p.x) * vPosSize.w;
  float dash = step(fract(along * 1.7 + seed), 0.62);
  float filled = 1.0 - step(mix(-len, len, saturate(life * 1.25)), p.y);
  float spacing = 0.7 / vPosSize.w;
  float chevrons = skHatch(p.y + abs(p.x) * 0.7, spacing, max(gPx2.x, gPx2.y * len)) * filled;
  float fill = inside * (0.14 + 0.55 * chevrons);
  return over(mark(col.rgb * 0.5, drawn * (1.0 - inside) * dash), mark(col.rgb * 0.85, fill)) * min(col.a, 1.0);
}`,
  'signs',
);

// A telegraph's sector: the same, for the part of a circle along uv.y from its middle. The size is the true radius, and
// the aspect is 1 plus a tenth of the radians it opens to each side (`fanAspect`): the quad is a little longer for it.
registerFx(
  'warnfan',
  `
// How far inside the rim of a sector of radius 0.985 the point is, and the most that can be.
float skFan(vec2 p, float open) {
  float r = length(p), off = open - abs(atan(p.x, p.y));
  return min(0.985 - r, off > 1.5708 ? r : r * sin(max(off, -1.5708)));
}
float skFanDeep(float open) { float s = sin(min(open, 1.5708)); return 0.985 * s / (1.0 + s); }
vec4 fx_warnfan(vec2 uv, float life, float seed, vec4 col) {
  bool last = skLast();
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  float open = (vMore.y - 1.0) * 10.0;
  float aa = min(length(gPx2) * 0.7, 0.2);
  float bw = min(max(0.07, 0.25 / vPosSize.w) * (last ? 2.0 : 1.0), 0.3);
  float rim = skFan(p, open);
  float drawn = smoothstep(-aa, aa, rim);
  float inside = smoothstep(-aa, aa, rim - bw);
  float filled = 1.0 - smoothstep(-aa, aa, rim - bw - life * max(skFanDeep(open) - bw, 0.05));
  float spacing = mix(0.5, 0.2, life) / vPosSize.w;
  float lines = skHatch((p.x - p.y) * 0.7071, spacing, max(gPx2.x, gPx2.y)) * filled;
  float fill = inside * (last ? 0.55 : lines * 0.78);
  return over(mark(SK_WARN_INK, drawn * (1.0 - inside)), mark(col.rgb * 0.9, fill)) * min(col.a, 1.0);
}`,
  'signs',
);

// The same sector as it lands: a front runs out from the middle, ink strokes behind it.
registerFx(
  'shockfan',
  `
vec4 fx_shockfan(vec2 uv, float life, float seed, vec4 col) {
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  float r = length(p), inside = step(0.0, skFan(p, (vMore.y - 1.0) * 10.0));
  float front = mix(0.25, 0.95, 1.0 - pow(1.0 - life, 3.0));
  float d = abs(r - front) - (0.12 * (1.0 - life) + 0.02);
  float streaks = step(0.6, fract(atan(p.x, p.y) * 5.0 + seed)) * step(r, front) * step(front * 0.45, r) * (1.0 - life) * 0.8;
  vec4 c = mark(mix(col.rgb, vec3(1.0), 0.3), body(d) * (0.4 + 0.5 * hatch(p, seed)));
  c = over(mark(FX_INK, pen(d) * 0.85), c);
  c = over(mark(col.rgb * 0.8, streaks), c);
  return c * inside * step(life, 0.95) * min(col.a, 1.0);
}`,
  'signs',
);
