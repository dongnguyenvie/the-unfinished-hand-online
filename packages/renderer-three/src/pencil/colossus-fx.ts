// The Overdrawn Colossus' marks on the ground (docs/content/skill-effects.md §4.7): its arm's swing, the stamp of its
// slam, the hot chalk ring, the chevrons of its charge and the sheet it folds into. All lie on the ground, uv.y along
// the body's front. Flat pencil, chalk and ink: no glow. The ground's warnings stay `warnring` and `warnlane`.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const COLOSSUS_FX = ['hook', 'stamp', 'kiln', 'chevrons', 'scroll'] as const;

// Four dry strokes of the fist's swing, from its side across the front, then their smear. The size is the reach.
registerFx(
  'hook',
  `
const vec3 CO_CHAR = vec3(0.20, 0.17, 0.17);
vec4 fx_hook(vec2 uv, float life, float seed, vec4 col) {
  float t = life * vMore.z, r = length(uv), ang = atan(uv.x, uv.y);
  float head = mix(-0.7, 1.25, saturate(t / 0.15));
  float b = (r - 0.6) / 0.38 * 4.0, id = floor(b);
  float h = hash12(vec2(id + 3.0, floor(seed * 61.0)));
  float at = ang + 0.25 * (h - 0.5);
  float swept = step(-1.25, at) * step(at, head) * step(0.0, b) * step(b, 4.0);
  float wide = 0.44 * (1.0 - 0.75 * (at / 1.3) * (at / 1.3));
  float aa = max(gPx * 10.0, 0.05);
  float ink = (1.0 - smoothstep(wide, wide + aa, abs(fract(b) - 0.5))) * swept;
  float dry = step(0.14 + 0.5 * smoothstep(-0.2, 1.25, at), hash12(vec2(floor(at * 24.0 + id * 5.0), floor(b * 11.0)) + seed * 17.0));
  float fresh = 1.0 - smoothstep(0.2, 0.45, t);
  vec3 c = mix(col.rgb, CO_CHAR, step(0.5, fract(id * 0.5)));
  c = mix(mix(c, vec3(0.6, 0.55, 0.54), 0.45), c, fresh);
  float show = mix(0.45 * (1.0 - smoothstep(0.5, 1.0, life)), 0.95, fresh);
  return mark(c, ink * mix(dry, 1.0, 0.2) * show * min(col.a, 1.0));
}`,
);

// The slam: crosshatching and eight ticks snap out to the edge of the hit, and leave a scorched ring with cracked ribs.
// The size is the hit's radius.
registerFx(
  'stamp',
  `
vec4 fx_stamp(vec2 uv, float life, float seed, vec4 col) {
  float t = life * vMore.z, r = length(uv), ang = atan(uv.y, uv.x);
  float front = mix(0.3, 0.97, saturate(t / 0.16));
  float fresh = 1.0 - smoothstep(0.3, 0.55, t);
  float band = step(front - 0.34, r) * step(r, front);
  float cross_ = max(hatch(uv * 0.5, seed) , hatch(vec2(-uv.x, uv.y) * 0.5, seed + 0.3));
  float a8 = ang * 8.0 / 6.2832 + seed;
  float tick = step(abs(fract(a8) - 0.5) / 8.0 * 6.2832 * r, 0.022 * (1.15 - r)  * 4.0) * step(front * 0.55, r) * step(r, front);
  float edge = step(abs(r - front + 0.012), 0.012);
  vec4 hit = mark(mix(col.rgb, CO_CHAR, step(0.5, hash12(floor(uv * 28.0) + seed))), band * cross_ * 0.85);
  hit = over(mark(CO_CHAR, saturate(tick + edge)), hit) * fresh;
  float grain = 0.5 + 0.5 * step(0.4, hash12(floor(uv * 96.0) + seed * 7.0));
  float worn = wobbly(uv, seed);
  float scorch = smoothstep(0.70, 0.78, worn) * (1.0 - smoothstep(0.88, 0.94, worn)) * grain * 0.55;
  float a11 = (ang + 0.09 * sin(r * 17.0 + seed * 30.0) + 0.05 * sin(r * 41.0)) * 11.0 / 6.2832;
  float rib = step(abs(fract(a11) - 0.5) / 11.0 * 6.2832 * r, 0.010 + gPx * 0.6);
  float h = hash12(vec2(floor(a11) + 20.0, floor(seed * 47.0)));
  rib *= step(0.22 + 0.3 * h, r) * step(r, 0.7 + 0.22 * h);
  vec4 left = over(mark(CO_CHAR, rib * 0.75), mark(vec3(0.33, 0.21, 0.15), scorch)) * (1.0 - smoothstep(0.45, 1.0, life));
  return over(hit, left * step(0.1, t)) * min(col.a, 1.0);
}`,
);

// The hot chalk ring while it burns: scribbled loops and crosshatching in two drawn frames, turned every 0.4 s, inside a
// plain rim. After \`KILN_BURN\` of its life a pale smudge is left. The size is the hazard's radius.
export const KILN_BURN = 0.8;
registerFx(
  'kiln',
  `
vec4 fx_kiln(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv);
  float grain = 0.6 + 0.4 * step(0.4, hash12(floor(uv * 30.0) + seed));
  float burn = ${KILN_BURN.toFixed(2)};
  if (life >= burn) {
    float out_ = 1.0 - smoothstep(burn, 1.0, life);
    return mark(vec3(0.74, 0.62, 0.60), (1.0 - smoothstep(0.7, 0.96, wobbly(uv, seed))) * grain * 0.5 * out_ * min(col.a, 1.0));
  }
  float f = mod(floor(uTime / 0.4), 2.0);
  float red = 0.0, dark = 0.0;
  float w = max(0.012, 1.2 * gPx);
  for (int i = 0; i < 7; i++) {
    vec2 k = vec2(float(i) + 1.0, f + floor(seed * 37.0));
    vec2 off = (hash22(k) - 0.5) * 0.95;
    float rad = 0.2 + 0.24 * hash12(k.yx + 5.0);
    float loop_ = 1.0 - smoothstep(w, w * 1.7, abs(wobbly(uv - off, seed + float(i) * 0.3 + f * 0.17) - rad));
    if ((i & 1) == 0) red = max(red, loop_); else dark = max(dark, loop_);
  }
  vec2 q = f < 0.5 ? uv : vec2(-uv.x, uv.y);
  float cross_ = max(hatch(uv * 0.6, seed + f), hatch(vec2(-uv.x, uv.y) * 0.6, seed + 0.3 + f));
  float inside = step(r, 0.95);
  float rim = step(0.94, r) * step(r, 0.995);
  float line = step(0.92, r) * step(r, 0.94);
  vec4 c = mark(col.rgb, (0.22 + 0.4 * cross_ * step(0.25, hash12(floor(q * 5.0) + seed))) * inside);
  c = over(mark(col.rgb * 0.8, red * inside), c);
  c = over(mark(CO_CHAR, dark * inside * 0.85), c);
  return over(over(mark(CO_CHAR, line), mark(col.rgb * 0.9, rim)), c) * min(col.a, 1.0);
}`,
);

// Bold chevrons down a lane, over its \`warnlane\`. The size is the half width, the aspect length over width.
registerFx(
  'chevrons',
  `
vec4 fx_chevrons(vec2 uv, float life, float seed, vec4 col) {
  float len = max(vMore.y, 0.05), y = uv.y * len;
  float v = fract((y + abs(uv.x) * 0.8) / 1.7 - floor(uTime * 6.0) / 6.0);
  float aa = min(length(gPx2 * vec2(1.0, len)) * 0.7, 0.2);
  float on = smoothstep(0.0, aa, v) * (1.0 - smoothstep(0.34, 0.34 + aa, v));
  return mark(col.rgb * 0.85, on * step(abs(uv.x), 0.74) * step(abs(y), len - 0.3) * min(col.a, 1.0));
}`,
);

// What is left of it: a sheet rolled up from both ends, with one dark crease. The aspect is its length over its width.
registerFx(
  'scroll',
  `
vec4 fx_scroll(vec2 uv, float life, float seed, vec4 col) {
  float asp = vMore.y;
  vec2 p = vec2(uv.x, uv.y * asp), a = abs(p);
  float drawn = saturate(life * vMore.z / 0.3);
  a.y /= mix(1.6, 1.0, drawn);
  float sheet = max(a.x - 0.72, a.y - asp * 0.72);
  float roll = max(a.x - 0.82, abs(a.y - asp * 0.76) - asp * 0.13);
  float w = max(0.018, 1.3 * gPx);
  float rim = 1.0 - smoothstep(w, w * 1.7, min(abs(roll), max(abs(sheet), -roll)));
  float curl = step(abs(a.y - asp * 0.76), w * 0.6) * step(a.x, 0.6) * 0.7;
  float crease = step(abs(p.x + 0.02 * sin(p.y * 9.0 + seed * 20.0)), w * 1.6) * step(a.y, asp * 0.63);
  float in_ = body(min(sheet, roll));
  vec4 c = mark(mix(FX_PAPER, col.rgb, 0.45 * hatch(uv, seed) * step(0.0, roll)), in_ * 0.8);
  return over(mark(CO_CHAR, saturate(rim + curl + crease)), c) * (1.0 - smoothstep(0.55, 1.0, life)) * min(col.a, 1.0);
}`,
);
