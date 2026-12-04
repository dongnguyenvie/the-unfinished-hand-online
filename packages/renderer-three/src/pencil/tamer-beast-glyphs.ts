// The Great Beast's own shapes (docs/content/skill-effects.md §4.12), on the effect page `tamer` (§6.5): one heavy hand
// with thick charcoal, dark brown and amber. A ram's skid mark, the ink splash under what it knocks down (and what the
// beast bursts into when it falls in its Tamer's place), the half-ring on each end of Back to Back, the pale line that
// runs from the fallen beast into the hero, and the mark under a hero whose beast is gone.
//
// `tmbskid` and `tmbsplat` are particles and read `life`; the others are held quads and carry what they need in
// `vParams.y`.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const TAMER_BEAST_FX = ['tmbskid', 'tmbsplat', 'tmbback', 'tmbthread', 'tmbgone'] as const;

// A piece of a ram's skid, along uv.y toward where it ran: two deep gouges, and across them heavy hatching in chevrons
// that point the way of the charge. Laid at once from the back to the front, then it dries away.
registerFx(
  'tmbskid',
  `
vec4 fx_tmbskid(vec2 uv, float life, float seed, vec4 col) {
  if (uv.y > mix(-0.6, 1.1, saturate(life * 9.0))) return vec4(0.0);
  float side = uv.x < 0.0 ? -1.0 : 1.0;
  float ax = abs(uv.x);
  float wob = 0.05 * sin(uv.y * 7.0 + seed * 20.0 + side * 2.0) + 0.028 * sin(uv.y * 19.0 + seed * 7.0 * side);
  float t = uv.y / 0.95;
  float gouge = max(abs(ax - 0.4 + wob) - 0.15 * max(1.0 - t * t, 0.0) - 0.02, abs(uv.y) - 0.94);
  float k = (uv.y + ax * 0.8 + wob) * 2.1 + seed;
  float tip = 0.74 + 0.12 * sin(floor(k) * 3.7 + seed * 11.0);
  float hatched = max((abs(fract(k) - 0.5) - 0.16) / 2.3, max(ax - tip, abs(uv.y) - 0.84));
  float d = min(gouge, hatched);
  vec3 dark = mix(vec3(0.13, 0.085, 0.055), col.rgb, 0.28);
  float grain = step(0.2, hash12(floor(uv * vec2(34.0, 13.0)) + seed));
  vec4 c = mark(FX_PAPER, body(d - 0.05) * 0.28);
  c = over(mark(col.rgb, body(hatched) * (0.8 + 0.2 * grain)), c);
  c = over(mark(dark, body(gouge) * (0.78 + 0.22 * grain)), c);
  c = over(mark(FX_INK * 0.45, pen(d) * 0.6), c);
  return c * (1.0 - smoothstep(0.6, 0.98, life)) * min(col.a, 1.0);
}`,
  'tamer',
);

// A splash of ink: a heavy blot with sharp tongues and drops flung round it, dark, with a band of the particle's colour
// inside its edge. Under what a ram knocks down, and large, on the ground and standing, for a beast that bursts.
registerFx(
  'tmbsplat',
  `
vec4 fx_tmbsplat(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv);
  if (r > 1.0) return vec4(0.0);
  float grow = smoothstep(0.0, 0.16, life);
  float a = atan(uv.y, uv.x);
  float turn = seed * 6.2832;
  float lobes = 0.07 * sin(a * 5.0 + turn) + 0.045 * sin(a * 9.0 + turn * 3.0);
  float tongue = pow(abs(cos(a * 3.5 + turn * 2.0 + 0.7 * sin(a * 2.0 + turn))), 12.0);
  float blot = r - (0.41 + lobes + 0.28 * tongue) * (0.35 + 0.65 * grow);
  float d = blot;
  for (int i = 0; i < 6; i++) {
    float fi = float(i);
    float at = turn + fi * 1.0472 + 0.7 * (hash12(vec2(fi, seed * 17.0)) - 0.5);
    vec2 dir = vec2(cos(at), sin(at));
    vec2 q = uv - dir * (0.62 + 0.21 * hash12(vec2(seed * 31.0, fi))) * (0.4 + 0.6 * grow);
    q = vec2(dot(q, dir) * 0.55, dot(q, vec2(-dir.y, dir.x)));
    d = min(d, length(q) - 0.038 - 0.05 * hash12(vec2(fi + 7.0, seed)));
  }
  vec3 dark = mix(vec3(0.11, 0.075, 0.055), col.rgb, 0.2);
  vec4 c = mark(FX_PAPER, body(d - 0.055) * 0.75);
  c = over(mark(mix(dark, col.rgb, 0.25 * hatch(uv, seed)), body(d)), c);
  float band = abs(blot + 0.085) - 0.042;
  c = over(mark(col.rgb, body(band) * body(blot)), c);
  float shine = max(abs(r - 0.17) - 0.022, dot(uv, vec2(0.6, -0.8)) + 0.07);
  c = over(mark(FX_PAPER, body(shine) * 0.85), c);
  c = over(mark(FX_INK * 0.4, pen(d) * 0.85), c);
  return c * (1.0 - smoothstep(0.64, 0.98, life)) * min(col.a, 1.0);
}`,
  'tamer',
);

// One end of Back to Back, on the ground under a Tamer or the beast, its +y toward the other: half a ring. While the two
// are near enough to split a blow it is a heavy crescent with a second charcoal line inside; tied but farther apart it is
// thin and broken. A split blow flashes it: it swells, whitens and throws short rays. An enemy's has barbs outward.
// `vParams.y` is 1 while split, plus 2 for an enemy's, plus 0.9 times the flash (1 at once, 0 settled).
registerFx(
  'tmbback',
  `
vec4 fx_tmbback(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001);
  float on = mod(code, 2.0);
  float foe = step(1.5, code);
  float flash = min(1.0, fract(vParams.y) / 0.9);
  float a = atan(uv.x, uv.y);
  if (abs(a) > 1.75) return vec4(0.0);
  float r = length(uv);
  float beat = floor(uTime * 8.0);
  float wob = 0.017 * sin(a * 7.0 + seed * 20.0 + beat * 1.7 * on) + 0.011 * sin(a * 17.0 + seed * 5.0);
  float rim = 0.65 + 0.07 * flash + wob;
  float tipward = a * a / (1.42 * 1.42);
  float thick = on > 0.5 ? (0.15 + 0.05 * flash) * max(1.0 - 0.72 * tipward, 0.1) : 0.042;
  float d = max(abs(r - rim) - thick, (abs(a) - 1.42) * r);
  if (on < 0.5) d = max(d, (abs(fract(a * 2.3 + 0.5) - 0.5) - 0.27) * 0.3);
  if (foe > 0.5) {
    float tooth = abs(fract(a * 3.4) - 0.5) * 2.0;
    float barb = max(r - rim - thick - 0.17 * saturate(1.0 - 2.2 * tooth), rim - r);
    d = min(d, max(barb, (abs(a) - 1.3) * r));
  }
  vec4 c = vec4(0.0);
  if (on > 0.5) {
    float inner = max(abs(r - rim + 0.27) - 0.028, (abs(a) - 0.95) * r);
    float strokes = step(0.6, fract(a * 6.0 + r * 5.0 + seed)) * step(r, rim);
    vec3 fill = mix(col.rgb, vec3(0.2, 0.11, 0.05), 0.75 * strokes * (1.0 - flash));
    fill = mix(fill, FX_PAPER, flash * (1.0 - saturate(abs(r - rim) / 0.11)));
    c = mark(FX_PAPER, body(d - 0.055) * 0.7);
    c = over(mark(fill, body(d)), c);
    c = over(mark(FX_INK * 0.4, pen(d)), c);
    c = over(mark(vec3(0.22, 0.12, 0.05), body(inner)), c);
  } else {
    c = mark(FX_PAPER, body(d - 0.035) * 0.35);
    c = over(mark(mix(FX_INK * 0.8, col.rgb, 0.45), body(d) * 0.8), c);
  }
  if (flash > 0.02) {
    float ray = step(0.72, fract(a * 4.1 + 0.36)) * step(abs(a), 1.5);
    ray *= step(0.9, r) * step(r, 0.9 + 0.1 * flash);
    c = over(mark(mix(col.rgb, FX_INK, 0.35), ray), c);
  }
  return c * min(col.a, 1.0);
}`,
  'tamer',
);

// A piece of the pale line that runs from a beast fallen in its Tamer's place back into them: uv.x across it, uv.y along
// toward the hero, `vMore.y` its half length in half widths. `vParams.y` is 1 on the leading piece, which ends in a bead.
registerFx(
  'tmbthread',
  `
vec4 fx_tmbthread(vec2 uv, float life, float seed, vec4 col) {
  float y = uv.y * vMore.y;
  float x = uv.x - 0.07 * sin(y * 1.9 + seed * 17.0 + floor(uTime * 8.0) * 2.0);
  float end_ = vMore.y - 0.5;
  float past = max(abs(y) - end_, 0.0);
  float d = length(vec2(x, past)) - 0.24;
  float bead = 10.0;
  if (vParams.y > 0.5) bead = length(vec2(uv.x, y - end_)) - 0.47;
  d = min(d, bead);
  float halo = (1.0 - smoothstep(0.24, 0.85, abs(x))) * step(past, 0.0);
  vec4 c = mark(FX_PAPER, 0.4 * halo);
  c = over(mark(mix(FX_PAPER, col.rgb, 0.3), body(d)), c);
  c = over(mark(col.rgb, body(bead + 0.27)), c);
  // Its sides only, and the bead's rim: a cap's rim would show at every joint.
  float rimD = bead < 0.12 ? bead : (past > 0.0 ? 10.0 : abs(x) - 0.24);
  float ink = 1.0 - smoothstep(0.6 * gPx2.x, 1.8 * gPx2.x, abs(rimD));
  c = over(mark(mix(col.rgb, FX_INK * 0.5, 0.6), ink * 0.9), c);
  return c * min(col.a, 1.0);
}`,
  'tamer',
);

// Under a hero whose beast is gone, on the ground with its +y away from the camera: on the near side the beast's paw,
// empty, only its broken outline; on the far side three heavy amber wedges that point outward over a thick arc, for the
// Lash that now hits harder. It breathes slowly. `vParams.y` is 1 as it comes and 0 once settled.
registerFx(
  'tmbgone',
  `
vec4 fx_tmbgone(vec2 uv, float life, float seed, vec4 col) {
  float pop = saturate(vParams.y);
  vec2 p = uv * (1.0 - 0.18 * pop);
  float r = length(p);
  float a = atan(p.x, p.y);
  float d = 10.0;
  float paw = 10.0;
  if (p.y > -0.2) {
    float arc = max(abs(r - 0.53 - 0.014 * sin(a * 11.0 + seed * 9.0)) - 0.05, (abs(a) - 1.65) * r);
    float k = a - clamp(floor(a / 0.9 + 0.5), -1.0, 1.0) * 0.9;
    vec2 q = vec2(sin(k), cos(k)) * r;
    float out_ = saturate((q.y - 0.56) / 0.4);
    float wedge = max(abs(q.x) - 0.145 * (1.0 - out_), max(0.54 - q.y, q.y - 0.96));
    d = min(arc, wedge);
  } else {
    vec2 q = (p - vec2(0.0, -0.69)) / 1.18;
    paw = length(q * vec2(0.85, 1.15)) - 0.15;
    paw = min(paw, length(vec2(abs(q.x) - 0.185, q.y - 0.13)) - 0.068);
    paw = min(paw, length(q - vec2(0.0, 0.205)) - 0.072);
    paw *= 1.18;
  }
  float dash = step(0.24, fract(atan(p.x, p.y + 0.69) * 1.9 + seed));
  float strokes = step(0.62, fract((p.x * 0.7 + p.y) * 7.0 + seed));
  vec4 c = mark(FX_PAPER, max(body(d - 0.05) * 0.5, body(abs(paw) - 0.065) * 0.7));
  c = over(mark(mix(col.rgb, vec3(0.24, 0.13, 0.05), 0.7 * strokes), body(d)), c);
  c = over(mark(FX_INK * 0.4, pen(d) * 0.9), c);
  c = over(mark(FX_INK * 0.55, body(abs(paw) - 0.03) * dash), c);
  float breath = 0.86 + 0.14 * sin(uTime * 2.4);
  return c * breath * min(col.a, 1.0);
}`,
  'tamer',
);
