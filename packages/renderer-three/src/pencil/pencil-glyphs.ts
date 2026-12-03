// brushwild-online's own pencil effect shapes: the marks a margin hand makes, and what the new skills leave on the
// ground. They join the vendored effect table (vendor/gfx/passes/fx.js) and use its pen and hatch helpers. The effect
// shader is assembled when it first draws, so registering on import is early enough.
import { SKILL_GLYPH_FX } from './skill-glyphs';
import { FX_CORE, registerFx } from './vendor/gfx/passes/fx.js';

export const GLYPH_FX = [
  'strike',
  'inkblot',
  'loop',
  'underline',
  'asterisk',
  'caret',
  'spikes',
  'flames',
  'snowflake',
  'sheet',
  'links',
  'scrawl',
  'dash',
  'pin',
  'quest',
  ...SKILL_GLYPH_FX,
] as const;

// A thick pencil stroke along uv.y, drawn from the near end to the far one: the line through a word.
registerFx(
  'strike',
  `
float gsSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
vec4 fx_strike(vec2 uv, float life, float seed, vec4 col) {
  float drawn = step(uv.y, mix(-1.0, 1.05, smoothstep(0.0, 0.35, life))) * step(-0.98, uv.y);
  float x = uv.x + 0.09 * sin(uv.y * 4.0 + seed * 11.0);
  float fill = body(abs(x) - 0.34) * (0.45 + 0.55 * hatch(uv * vec2(1.0, 3.0), seed));
  float edge = 1.0 - smoothstep(1.1 * gPx2.x, 2.1 * gPx2.x, abs(abs(x) - 0.34));
  float second = 1.0 - smoothstep(1.1 * gPx2.x, 2.1 * gPx2.x, abs(x - 0.58 - 0.05 * sin(uv.y * 7.0)));
  vec4 c = over(mark(FX_INK, edge * 0.85), mark(col.rgb, fill * 0.85));
  c = over(c, mark(col.rgb * 0.8, second * 0.7));
  return c * drawn * (1.0 - smoothstep(0.75, 1.0, life)) * min(col.a, 1.0);
}`,
  FX_CORE,
);

registerFx(
  'inkblot',
  `
vec4 fx_inkblot(vec2 uv, float life, float seed, vec4 col) {
  float grow = mix(0.45, 1.0, smoothstep(0.0, 0.2, life));
  float ang = atan(uv.y, uv.x);
  float edge = (0.6 + 0.09 * sin(ang * 3.0 + seed * 20.0) + 0.07 * sin(ang * 8.0 + seed * 7.0)) * grow;
  float d = length(uv) - edge;
  for (int i = 0; i < 7; i++) {
    float a = float(i) * 0.898 + seed * 6.2832;
    vec2 at = vec2(cos(a), sin(a)) * (0.72 + 0.16 * hash12(vec2(float(i), seed * 31.0))) * grow;
    d = min(d, length(uv - at) - (0.05 + 0.07 * hash12(vec2(seed * 17.0, float(i)))) * grow);
  }
  vec4 c = over(mark(FX_INK, pen(d) * 0.9), mark(col.rgb * 0.72, body(d) * (0.45 + 0.4 * hatch(uv * 1.4, seed))));
  return c * (1.0 - smoothstep(0.72, 1.0, life)) * min(col.a, 1.0);
}`,
  FX_CORE,
);

// A circle drawn by hand around something, overshooting where it started.
registerFx(
  'loop',
  `
vec4 fx_loop(vec2 uv, float life, float seed, vec4 col) {
  float turn = 7.3 * smoothstep(0.0, 0.4, life);
  float a = mod(atan(uv.y, uv.x) - seed * 6.2832, 6.2832);
  float r = length(uv);
  float first = pen(r - (0.8 + 0.018 * a + 0.025 * sin(a * 3.0))) * step(a, turn);
  float again = pen(r - (0.93 - 0.05 * a)) * step(a + 6.2832, turn);
  float thick = body(abs(r - (0.8 + 0.018 * a + 0.025 * sin(a * 3.0))) - 0.045) * step(a, turn) * 0.55;
  vec4 c = over(mark(FX_INK, saturate(first + again) * 0.7), mark(col.rgb * 0.85, saturate(thick + again)));
  return c * (1.0 - smoothstep(0.8, 1.0, life)) * min(col.a, 1.0);
}`,
  'signs',
);

registerFx(
  'underline',
  `
vec4 fx_underline(vec2 uv, float life, float seed, vec4 col) {
  float reach = mix(-1.0, 1.0, smoothstep(0.0, 0.3, life));
  float one = abs(uv.y + 0.12 + 0.07 * sin(uv.x * 4.0 + seed * 9.0));
  float two = abs(uv.y + 0.42 + 0.05 * sin(uv.x * 5.0 + seed * 4.0) - 0.06 * uv.x);
  float ink = pen(one - 0.07) + pen(two - 0.04) * 0.7;
  float wax = max(body(one - 0.07), body(two - 0.04)) * (0.5 + 0.5 * hatch(uv, seed));
  vec4 c = over(mark(FX_INK, saturate(ink) * 0.8), mark(col.rgb, wax));
  return c * step(uv.x, reach) * step(abs(uv.x), 0.95) * (1.0 - smoothstep(0.75, 1.0, life)) * min(col.a, 1.0);
}`,
  'signs',
);

registerFx(
  'asterisk',
  `
vec4 fx_asterisk(vec2 uv, float life, float seed, vec4 col) {
  float grow = smoothstep(0.0, 0.22, life);
  float d = 1e3;
  for (int i = 0; i < 3; i++) {
    float a = float(i) * 1.0472 + 0.26 + seed * 0.4;
    vec2 arm = vec2(cos(a), sin(a)) * 0.82 * grow;
    d = min(d, gsSeg(uv, -arm, arm) - 0.1);
  }
  vec4 c = over(mark(FX_INK, pen(d) * 0.85), mark(mix(FX_PAPER, col.rgb, 0.45 + 0.5 * hatch(uv, seed)), body(d)));
  return c * (1.0 - smoothstep(0.78, 1.0, life)) * min(col.a, 1.0);
}`,
  FX_CORE,
);

// The proofreader's caret: something is inserted here.
registerFx(
  'caret',
  `
vec4 fx_caret(vec2 uv, float life, float seed, vec4 col) {
  float grow = smoothstep(0.0, 0.25, life);
  float d = gsSeg(uv, vec2(-0.6, -0.65), mix(vec2(-0.6, -0.65), vec2(0.0, 0.35), grow));
  d = min(d, gsSeg(uv, vec2(0.0, 0.35), mix(vec2(0.0, 0.35), vec2(0.6, -0.65), grow))) - 0.11;
  d = min(d, min(gsSeg(uv, vec2(-0.2, 0.68), vec2(0.2, 0.68)), gsSeg(uv, vec2(0.0, 0.48), vec2(0.0, 0.88))) - 0.05);
  vec4 c = over(mark(FX_INK, pen(d) * 0.8), mark(mix(FX_PAPER, col.rgb, 0.8), body(d)));
  return c * (1.0 - smoothstep(0.72, 1.0, life)) * min(col.a, 1.0);
}`,
  'signs',
);

registerFx(
  'spikes',
  `
vec4 fx_spikes(vec2 uv, float life, float seed, vec4 col) {
  vec2 g = uv * 3.6;
  vec2 cell = floor(g);
  vec2 q = fract(g) - 0.5 - (hash22(cell + seed * 7.0) - 0.5) * 0.34;
  q = rot2(hash12(cell + seed) * 6.2832) * q;
  float up = smoothstep(0.0, 0.18, life);
  float d = max(abs(q.x) * 2.4 + q.y - 0.3 * up, -q.y - 0.14);
  float inside = body(length((cell + 0.5) / 3.6) - 0.92);
  float line = 1.0 - smoothstep(1.1 * gPx * 3.6, 2.1 * gPx * 3.6, abs(d));
  vec4 c = over(mark(FX_INK, line * 0.9), mark(mix(FX_PAPER, col.rgb, 0.85), body(d)));
  float rim = pen(wobbly(uv, seed) - 0.95) * 0.5;
  c = over(c * inside, mark(col.rgb * 0.8, rim));
  return c * (1.0 - smoothstep(0.82, 1.0, life)) * min(col.a, 1.0);
}`,
  FX_CORE,
);

registerFx(
  'flames',
  `
vec4 fx_flames(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv), ang = atan(uv.y, uv.x);
  float flick = floor(uTime * 10.0) * 0.9;
  float front = mix(0.35, 1.0, smoothstep(0.0, 0.3, life));
  float tongue = pow(abs(sin(ang * 5.0 + seed * 9.0 + sin(ang * 3.0 + flick))), 2.0);
  float d = max(r - front * (0.68 + 0.28 * tongue), front * 0.56 - r);
  vec3 hot = mix(col.rgb, vec3(0.96, 0.78, 0.28), smoothstep(0.82, 0.6, r / max(front, 0.01)));
  vec4 c = over(mark(FX_INK, pen(d) * 0.8), mark(hot, body(d) * (0.45 + 0.45 * hatch(uv * 1.3, seed + flick))));
  return c * (1.0 - smoothstep(0.76, 1.0, life)) * min(col.a, 1.0);
}`,
  FX_CORE,
);

registerFx(
  'snowflake',
  `
vec4 fx_snowflake(vec2 uv, float life, float seed, vec4 col) {
  float grow = smoothstep(0.0, 0.28, life);
  float r = length(uv);
  float a = atan(uv.y, uv.x) + seed;
  float slice = 1.0472;
  a = abs(mod(a, slice) - slice * 0.5);
  vec2 p = vec2(cos(a), sin(a)) * r;
  float d = gsSeg(p, vec2(0.0), vec2(0.9 * grow, 0.0));
  d = min(d, gsSeg(p, vec2(0.42 * grow, 0.0), vec2(0.62 * grow, 0.2 * grow)));
  d = min(d, gsSeg(p, vec2(0.66 * grow, 0.0), vec2(0.8 * grow, 0.13 * grow))) - 0.025;
  float rim = pen(wobbly(uv, seed) - 0.95 * grow);
  float frost = body(r - 0.95 * grow) * hatch(uv, seed) * 0.22;
  vec4 c = over(mark(FX_INK, pen(d) * 0.55), mark(mix(FX_PAPER, col.rgb, 0.6), body(d)));
  c = over(c, mark(col.rgb * 0.82, saturate(rim + frost)));
  return c * (1.0 - smoothstep(0.78, 1.0, life)) * min(col.a, 1.0);
}`,
  FX_CORE,
);

// A loose leaf of the book, turning over as it fades.
registerFx(
  'sheet',
  `
vec4 fx_sheet(vec2 uv, float life, float seed, vec4 col) {
  float flip = cos(life * 9.0 + seed * 6.0);
  vec2 q = vec2(uv.x / max(abs(flip), 0.18), uv.y + 0.08 * uv.x * uv.x);
  vec2 a = abs(q) - vec2(0.62, 0.82);
  float d = max(a.x, a.y);
  float ruled = step(abs(fract(q.y * 3.2) - 0.5), 0.08) * step(abs(q.x), 0.46) * step(abs(q.y), 0.62) * step(0.0, flip);
  vec4 c = mark(mix(FX_PAPER, col.rgb, 0.12 + 0.25 * step(flip, 0.0)), body(d));
  c = over(mark(col.rgb * 0.8, ruled * 0.8), c);
  c = over(mark(FX_INK, pen(d) * 0.85), c);
  return c * (1.0 - smoothstep(0.75, 1.0, life)) * min(col.a, 1.0);
}`,
  'signs',
);

// A chain along uv.y, running out from the near end.
registerFx(
  'links',
  `
vec4 fx_links(vec2 uv, float life, float seed, vec4 col) {
  float drawn = step(uv.y, mix(-1.0, 1.05, smoothstep(0.0, 0.3, life))) * step(-0.98, uv.y);
  float k = uv.y * 6.0;
  float i = floor(k);
  vec2 q = vec2(uv.x, (fract(k) - 0.5) * 2.0);
  float wide = mod(i, 2.0) < 0.5 ? 0.62 : 0.22;
  float d = abs(length(q / vec2(wide, 0.92)) - 1.0) * wide;
  float line = 1.0 - smoothstep(1.1 * gPx2.x, 2.1 * gPx2.x, d - 0.09);
  float core = 1.0 - smoothstep(1.1 * gPx2.x, 2.1 * gPx2.x, d - 0.04);
  vec4 c = over(mark(mix(FX_PAPER, col.rgb, 0.7), core), mark(FX_INK, line * 0.85));
  return c * drawn * (1.0 - smoothstep(0.75, 1.0, life)) * min(col.a, 1.0);
}`,
  'signs',
);

registerFx(
  'scrawl',
  `
vec4 fx_scrawl(vec2 uv, float life, float seed, vec4 col) {
  float drawn = smoothstep(0.0, 0.45, life);
  float ink = 0.0;
  for (int i = 0; i < 7; i++) {
    vec2 off = (hash22(vec2(float(i), seed * 13.0)) - 0.5) * 0.46;
    float radius = 0.28 + 0.38 * hash12(vec2(seed * 29.0, float(i)));
    ink += pen(wobbly(uv - off, seed + float(i) * 0.3) - radius) * step(float(i), drawn * 7.0);
  }
  vec4 c = mark(mix(FX_INK, col.rgb, 0.65), saturate(ink) * 0.9);
  return c * (1.0 - smoothstep(0.78, 1.0, life)) * min(col.a, 1.0);
}`,
  'signs',
);

// One dash of the auto-walk trail (docs/specs/client.md §9.6): a short pencil stroke along uv.y, laid on the ground.
// Held (life 0): it is placed again each frame, so nothing here animates by life.
registerFx(
  'dash',
  `
vec4 fx_dash(vec2 uv, float life, float seed, vec4 col) {
  float x = uv.x + 0.12 * sin(uv.y * 3.0 + seed * 17.0);
  float d = max(abs(x) - 0.3, abs(uv.y) - 0.82);
  float fill = body(d) * (0.55 + 0.45 * hatch(uv * vec2(1.0, 2.5), seed));
  vec4 c = over(mark(FX_INK, pen(d) * 0.75), mark(col.rgb, fill * 0.9));
  return c * min(col.a, 1.0);
}`,
  'signs',
);

// The map pin a player drops: a teardrop head with a hole on a short stem, standing up (a billboard).
registerFx(
  'pin',
  `
vec4 fx_pin(vec2 uv, float life, float seed, vec4 col) {
  vec2 q = uv - vec2(0.0, 0.32);
  float head = length(q) - 0.5;
  float stem = max(abs(uv.x) * 1.6 + (uv.y + 0.2) * 0.62 - 0.36, -uv.y - 0.95);
  float d = min(head, max(stem, uv.y - 0.2));
  float hole = length(q) - 0.18;
  float shape = max(d, -hole);
  vec4 c = over(mark(FX_INK, pen(shape) * 0.9), mark(col.rgb, body(shape) * (0.6 + 0.4 * hatch(uv, seed))));
  return c * min(col.a, 1.0);
}`,
  'signs',
);

// The gold star over what an active quest asks for (apps/web/src/features/mmo/quest-glow.ts): a four-point twinkle in
// an ink outline. It ignores `life`, so it can be held for as long as the objective is open.
registerFx(
  'quest',
  `
vec4 fx_quest(vec2 uv, float life, float seed, vec4 col) {
  float beat = 0.86 + 0.14 * sin(uTime * 4.0 + seed * 6.2832);
  vec2 a = abs(uv) / beat;
  float d = min(a.x * 3.4 + a.y, a.y * 3.4 + a.x) - 0.92;
  float glint = pen(length(uv) - 0.98 * beat) * step(0.6, fract(atan(uv.y, uv.x) / 6.2832 * 8.0 + uTime * 0.4)) * 0.6;
  vec4 c = over(mark(FX_INK, pen(d) * 0.9), mark(mix(FX_PAPER, col.rgb, 0.7 + 0.3 * hatch(uv, seed)), body(d)));
  return over(c, mark(col.rgb * 0.85, glint)) * min(col.a, 1.0);
}`,
  'reference',
);
