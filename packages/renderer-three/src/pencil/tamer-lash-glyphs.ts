// The Lead-Lash's own shapes (docs/content/skill-effects.md §4.12), on the effect page `tamer` (§6.5): the knot a lead
// ends in, the chevrons along a cord, the scribbled eyes of a turned foe, the jagged stroke to the one it goes for and
// the ring of whip strokes. The cords themselves are tether-lines.ts's. Rope, hooks and hard points, so they are told
// apart without colour.
//
// A held quad (`put`, `along`) carries what its shape needs in `vParams.y`; a particle's shape reads `life`.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const TAMER_LASH_FX = ['leadknot', 'lashchev', 'lasheyes', 'lashjag', 'lashring'] as const;

// The end of a lead, a billboard, never turned. A slip knot: a loop of twisted rope, the knot under it and a loose tail.
// While it closes on the foe the loop is wide and thin with strokes drawing in round it. The hand knot of a holder of
// several lines is a wound ball with five rope ends. An enemy's wears barbs. `vParams.y` is whose (0 the player's, 1
// another's, 2 an enemy's), plus 4 for the hand knot, plus 0.9 times how far the loop still stands open (0 to 1).
registerFx(
  'leadknot',
  `
float tmLashSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
vec4 fx_leadknot(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001);
  float open = saturate(fract(vParams.y + 0.001) / 0.9);
  float kind = mod(code, 4.0);
  float own = 1.0 - step(0.5, kind);
  float foe = step(1.5, kind);
  float beat = floor(uTime * 8.0);
  vec2 p = uv + (vec2(hash12(vec2(beat, seed * 7.0)), hash12(vec2(beat, seed * 13.0))) - 0.5) * 0.03;
  float d;
  float wraps;
  float twist;
  float ticks = 0.0;
  if (code < 3.5) {
    vec2 rad = vec2(0.6, 0.46);
    vec2 q = p - vec2(0.0, 0.15);
    float el = (length(q / rad) - 1.0) * 0.5;
    float th = mix(0.115, 0.055, open);
    float knot = tmLashSeg(p, vec2(-0.13, -0.33), vec2(0.13, -0.4)) - 0.17 * (1.0 - 0.45 * open);
    float rope = min(abs(el) - th, tmLashSeg(p, vec2(0.07, -0.46), vec2(0.36, -0.84)) - th * 0.8);
    if (own > 0.5) rope = min(rope, tmLashSeg(p, vec2(0.0, -0.5), vec2(-0.12, -0.86)) - th * 0.5);
    float ang = atan(q.y / rad.y, q.x / rad.x);
    if (foe > 0.5) {
      float across = abs(fract(ang * 1.2732 + seed) - 0.5) * 0.43;
      rope = min(rope, max(across - 0.13 * (1.0 - el / 0.34), max(-el, el - 0.34)));
    }
    d = min(rope, knot);
    twist = step(0.62, fract(ang * 2.5465 + seed)) * step(abs(el), th) * step(0.0, knot);
    wraps = min(tmLashSeg(p, vec2(-0.12, -0.21), vec2(-0.03, -0.52)), tmLashSeg(p, vec2(0.05, -0.22), vec2(0.14, -0.53)));
    wraps = max(wraps, knot + 0.025);
    float r = length(q);
    ticks = step(0.06, open) * (1.0 - foe) * step(0.86, fract(ang * 1.2732 + 0.3)) * step(0.74, r) * step(r, 0.97);
  } else {
    float ball = wobbly(p, seed) - 0.34;
    float ends = 1000.0;
    for (int i = 0; i < 5; i++) {
      float a = 0.32 + float(i) * 1.2566;
      vec2 dir = vec2(cos(a), sin(a));
      float along = saturate((dot(p, dir) - 0.2) / 0.68);
      float thick = mix(0.085, mix(0.06, 0.004, foe), along) + foe * 0.04 * (1.0 - along);
      ends = min(ends, tmLashSeg(p, dir * 0.2, dir * 0.88) - thick);
    }
    d = min(ball, ends);
    if (own > 0.5) d = min(d, abs(wobbly(p, seed + 0.4) - 0.52) - 0.035);
    twist = step(0.68, fract((p.x + p.y) * 4.2 + seed)) * step(ball, 0.0);
    wraps = min(abs(p.y - 0.45 * p.x - 0.09), abs(p.y + 0.8 * p.x + 0.1));
    wraps = max(wraps, ball + 0.03);
  }
  vec3 ink = mix(FX_INK * 0.55, FX_INK * 0.25, foe);
  vec4 c = mark(FX_PAPER, body(d - 0.085) * (0.65 + 0.3 * max(own, foe)));
  c = over(mark(mix(col.rgb, ink, twist * 0.75), body(d)), c);
  c = over(mark(ink, max(pen(d), pen(wraps))), c);
  c = over(mark(FX_PAPER, body(length(p - vec2(-0.1, code < 3.5 ? -0.29 : 0.13)) - 0.045) * 0.9), c);
  c = over(c, mark(col.rgb * 0.85, ticks));
  return c * min(col.a, 1.0);
}`,
  'tamer',
);

// Chevrons along a cord, an axis quad whose +y is the way they point. `vParams.y` is 0 for the broad ones that march
// slowly back toward the hand (the line can be reeled in), 1 for the quick strokes of a leap along it, with speed lines.
registerFx(
  'lashchev',
  `
float tmLashLine(float d) { return 1.0 - smoothstep(1.0 * gPx2.x, 2.2 * gPx2.x, abs(d)); }
float tmLashFill(float d) { return 1.0 - smoothstep(-gPx2.x, gPx2.x, d); }
vec4 fx_lashchev(vec2 uv, float life, float seed, vec4 col) {
  float hurry = step(0.5, vParams.y);
  float y = uv.y * vMore.y;
  float period = mix(1.15, 1.7, hurry);
  float t = fract((y - uTime * mix(2.0, 12.0, hurry)) / period + seed);
  float x = abs(uv.x);
  float v = (t - 0.5) * period + x * mix(0.75, 1.15, hurry);
  float d = max(abs(v) * 0.75 - mix(0.15, 0.085, hurry), x - mix(0.82, 0.56, hurry));
  float lines = hurry * tmLashFill(abs(x - 0.82) - 0.045) * step(0.55, fract((y - uTime * 15.0) * 0.31 + uv.x + seed));
  vec4 c = mark(FX_PAPER, tmLashFill(d - 0.13) * 0.9);
  c = over(mark(col.rgb, tmLashFill(d)), c);
  c = over(mark(FX_INK * 0.45, tmLashLine(d)), c);
  c = over(c, mark(col.rgb * 0.75, lines));
  float ends = 1.0 - smoothstep(0.7, 0.99, abs(uv.y));
  float pulse = 0.82 + 0.18 * sin(uTime * 9.0 - uv.y * 2.0);
  return c * ends * mix(pulse, 1.0, hurry) * min(col.a, 1.0);
}`,
  'tamer',
);

// The eyes of a turned foe, a billboard wider than high: two almonds scribbled round and round under slanting brows.
// `vParams.y` is whose (0 the player's, 1 another's, 2 an enemy's) plus 0.9 times the last second it has left (1 while it
// has a second or more): near the end they flicker.
registerFx(
  'lasheyes',
  `
vec4 fx_lasheyes(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001);
  float left = saturate(fract(vParams.y + 0.001) / 0.9);
  float other = step(0.5, code) * step(code, 1.5);
  float foe = step(1.5, code);
  float beat = floor(uTime * 8.0);
  vec2 p = vec2(uv.x, uv.y * vMore.y);
  float px = max(gPx2.x, gPx2.y * vMore.y);
  p += (vec2(hash12(vec2(beat, seed * 7.0)), hash12(vec2(beat, seed * 13.0))) - 0.5) * 0.035;
  float side = p.x < 0.0 ? -1.0 : 1.0;
  vec2 q = vec2(p.x * side - 0.49, p.y + 0.07);
  float almond = (length(q / vec2(0.4, 0.31)) - 1.0) * 0.33;
  float r = length(q * vec2(1.0, 1.22));
  float turn = atan(q.y, q.x * side) / 6.2832;
  float ring = r * mix(8.5, 6.5, other) - turn - beat * 0.37 + 0.12 * sin(turn * 18.85 + seed * 30.0);
  float scribble = max(abs(fract(ring) - 0.5) / 8.0 - 0.024 - 0.008 * foe, r - 0.27);
  scribble = min(scribble, r - 0.065);
  float brow = tmLashSeg(q, vec2(-0.38, 0.19), vec2(0.38, 0.45)) - 0.065 - 0.04 * foe;
  if (foe > 0.5) brow = min(brow, tmLashSeg(q, vec2(0.38, 0.45), vec2(0.46, 0.2)) - 0.045);
  float aa = 0.8 * px;
  vec4 c = mark(FX_PAPER, 1.0 - smoothstep(-aa, aa, min(almond, brow) - 0.085));
  c = over(mark(col.rgb, 1.0 - smoothstep(-aa, aa, scribble)), c);
  c = over(mark(FX_INK * 0.45, 1.0 - smoothstep(0.7 * px, 1.7 * px, abs(almond))), c);
  c = over(mark(mix(col.rgb, FX_INK * 0.4, 0.35), 1.0 - smoothstep(-aa, aa, brow)), c);
  c = over(mark(FX_INK * 0.35, 1.0 - smoothstep(0.6 * px, 1.6 * px, abs(brow))), c);
  float flicker = 1.0 - step(left, 0.98) * 0.6 * step(0.5, fract(uTime * 5.0));
  return c * flicker * min(col.a, 1.0);
}`,
  'tamer',
);

// The jagged stroke from a turned foe to the one it goes for, an axis quad whose +y is toward that one: teeth crawling
// along it and a barbed head. `vParams.y` is whose (0 the player's, 1 another's, 2 an enemy's).
registerFx(
  'lashjag',
  `
vec4 fx_lashjag(vec2 uv, float life, float seed, vec4 col) {
  float other = step(0.5, vParams.y) * step(vParams.y, 1.5);
  float foe = step(1.5, vParams.y);
  float len = vMore.y;
  float y = uv.y * len;
  float tip = len - 0.1;
  float neck = tip - 1.55;
  float wild = saturate((neck - y) * 0.9) * saturate((y + len) * 0.9);
  float t = (y - uTime * 3.2) / 1.7 + seed;
  float tri = abs(fract(t) - 0.5) * 4.0 - 1.0;
  float x = uv.x - 0.5 * tri * wild - 0.05 * sin(y * 7.0 + floor(uTime * 8.0) * 2.3);
  float thick = (0.19 - 0.07 * other + 0.06 * foe) * (0.35 + 0.65 * saturate((y + len) / 3.0));
  float zig = max(abs(x) * mix(1.0, 0.65, wild) - thick, max(y - neck - 0.7, -len + 0.1 - y));
  float head = max(abs(uv.x) * 0.85 - (tip - y) * 0.56, neck - y + 0.55 * (0.9 - abs(uv.x)));
  float d = min(zig, head);
  if (foe > 0.5) {
    float barb = max(abs(fract(y / 1.7) - 0.5) * 1.7 - 0.2 * (1.0 - abs(x) / 0.8), max(abs(x) - 0.8, y - neck));
    d = min(d, barb);
  }
  vec4 c = mark(FX_PAPER, tmLashFill(d - 0.14) * (0.9 - 0.3 * other));
  c = over(mark(col.rgb, tmLashFill(d)), c);
  c = over(mark(FX_INK * 0.4, tmLashLine(d) * (1.0 - 0.3 * other)), c);
  return c * min(col.a, 1.0);
}`,
  'tamer',
);

// A ring of whip strokes on the ground, a particle: five lashes laid round a circle, each thick at the hand and thin at
// the end, swinging outward, with a crack of short points where it ends.
registerFx(
  'lashring',
  `
vec4 fx_lashring(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv);
  if (r > 1.0) return vec4(0.0);
  float s = fract(atan(uv.x, uv.y) * 0.7958 + seed);
  float head = saturate(life * 3.4);
  float swing = s * s;
  float rim = 0.5 + 0.29 * swing + 0.07 * sin(s * 9.4 + seed * 20.0) * (1.0 - s);
  float thick = 0.082 * (1.0 - 0.82 * s) + 0.012;
  float shown = step(0.05, s) * step(s, min(head, 0.9));
  float d = abs(r - rim) - thick + (1.0 - shown) * 10.0;
  vec2 v = vec2((s - 0.9) * 1.2566 * r, r - 0.752);
  float spike = abs(fract(atan(v.y, v.x) * 0.955) - 0.5) * 2.0;
  float crack = length(v) - mix(0.035, 0.22, spike * spike) + (1.0 - step(0.9, head) * step(life, 0.65)) * 10.0;
  vec4 c = mark(FX_PAPER, body(min(d, crack) - 0.035) * 0.75);
  c = over(mark(mix(col.rgb, FX_INK, 0.35 * hatch(uv, seed)), body(d)), c);
  c = over(mark(FX_INK * 0.55, pen(d)), c);
  c = over(mark(mix(FX_PAPER, col.rgb, 0.35), body(crack)), c);
  c = over(mark(FX_INK * 0.55, pen(crack)), c);
  return c * (1.0 - smoothstep(0.68, 1.0, life)) * min(col.a, 1.0);
}`,
  'tamer',
);
