// The Ink-Horned Warden's marks on the ground (docs/content/skill-effects.md §4.7): the rake of its claw, the ring its
// wings and claws crack in a slam, the burning ink, the lane its horns score and the line it was drawn with, which stays
// a while. All lie on the ground, uv.y along the body's front. Flat pencil and ink: no glow. The ground's warnings stay
// `warnring` and `warnlane`.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const HORNED_WARDEN_FX = ['rake', 'wingring', 'inkburn', 'hornlane', 'ghostline'] as const;

// Four furrows of the claw, torn from its side across the front: thin where they begin and end, ink with a raw sanguine
// lip, then dry scratches. The size is the reach.
registerFx(
  'rake',
  `
const vec3 HW_INK = vec3(0.15, 0.13, 0.19);
vec4 fx_rake(vec2 uv, float life, float seed, vec4 col) {
  float t = life * vMore.z, r = length(uv), ang = atan(uv.x, uv.y);
  float head = mix(-0.9, 1.25, saturate(t / 0.15));
  float b = (r - 0.5) / 0.48 * 4.0, id = floor(b);
  float h = hash12(vec2(id + 3.0, floor(seed * 61.0)));
  float from = -1.25 + 0.35 * h, to = 1.25 - 0.4 * fract(h * 7.0);
  float k = saturate((ang - from) / (to - from));
  float on = step(from, ang) * step(ang, min(to, head)) * step(0.0, b) * step(b, 4.0);
  // Deepest a third of the way, then it runs out to a point.
  float wide = 0.40 * smoothstep(0.0, 0.3, k) * (1.0 - smoothstep(0.35, 1.0, k));
  float off = abs(fract(b) - 0.5 + 0.06 * sin(ang * 23.0 + id * 2.0));
  float aa = max(gPx * 10.0, 0.05);
  float cut = (1.0 - smoothstep(wide, wide + aa, off)) * on;
  float deep = 1.0 - smoothstep(wide * 0.55, wide * 0.55 + aa, off);
  float dry = step(0.1 + 0.6 * k, hash12(vec2(floor(ang * 30.0 + id * 5.0), floor(b * 11.0)) + seed * 17.0));
  float fresh = 1.0 - smoothstep(0.25, 0.5, t);
  vec3 c = mix(mix(col.rgb, HW_INK, 0.35), HW_INK, deep);
  c = mix(c, mix(col.rgb, HW_INK, deep), fresh);
  return mark(c, cut * mix(dry, 1.0, 0.35) * mix(0.6 * (1.0 - smoothstep(0.5, 1.0, life)), 0.95, fresh) * min(col.a, 1.0));
}`,
  'monsters',
);

// The slam: its two wings print their ribs and webs to the sides and its claws strike ahead, as the front runs out to
// the edge of the hit. What stays is the cracked ring. The size is the hit's radius.
registerFx(
  'wingring',
  `
vec4 fx_wingring(vec2 uv, float life, float seed, vec4 col) {
  float t = life * vMore.z, r = length(uv);
  float front = mix(0.3, 0.97, saturate(t / 0.16));
  float fresh = 1.0 - smoothstep(0.35, 0.7, t);
  float inside = step(r, front);
  // A wing to each side: four ribs a fan, the web between them hatched and scalloped at its end.
  float side = atan(uv.y - 0.05, abs(uv.x));
  float f = (side + 0.75) / 1.5 * 3.0;
  float fan = step(0.0, f) * step(f, 3.0);
  float cell = fract(f) - 0.5;
  float web = 0.93 - 0.16 * (1.0 - 4.0 * cell * cell);
  float rib = step((0.5 - abs(cell)) / 3.0 * 1.5 * r, 0.016 + 0.014 * (1.0 - r) + gPx * 0.5) * step(0.12, r) * step(-0.05, f) * step(f, 3.05);
  float skin = fan * step(0.2, r) * step(r, web) * hatch(uv * 0.5, seed);
  vec4 hit = mark(mix(col.rgb, HW_INK, 0.25 + 0.3 * step(0.5, hash12(floor(uv * 28.0) + seed))), skin * 0.8);
  hit = over(mark(HW_INK, saturate(rib + step(abs(r - front + 0.014), 0.014))), hit) * inside * fresh;
  // The claws ahead: three nails a hand.
  vec2 hand = vec2(abs(uv.x) - 0.25, uv.y - 0.34);
  float nail = abs(fract((hand.x - hand.y * 0.25) / 0.07 + 0.5) - 0.5) * 0.07;
  float claw = step(nail, 0.016 * (1.0 - smoothstep(-0.12, 0.16, hand.y)) + gPx * 0.3) * step(abs(hand.x - hand.y * 0.25), 0.105) * step(abs(hand.y), 0.16);
  // The ground gives: two broken rings joined by cracks that stop short of the edge.
  float ang = atan(uv.y, uv.x);
  float a13 = (ang + 0.10 * sin(r * 15.0 + seed * 30.0) + 0.05 * sin(r * 43.0)) * 13.0 / 6.2832;
  float h = hash12(vec2(mod(floor(a13), 13.0) + 20.0, floor(seed * 47.0)));
  float crack = step(abs(fract(a13) - 0.5) / 13.0 * 6.2832 * r, 0.013 * (1.2 - r) + gPx * 0.6) * step(0.25 + 0.35 * h, r) * step(r, 0.95);
  float jag = r + 0.012 * sin(ang * 31.0 + seed * 9.0) + 0.03 * (h - 0.5);
  float rings = step(abs(jag - 0.66), 0.009 + gPx * 0.4) * step(0.35, h) + step(abs(r - 0.955), 0.013) * step(0.2, hash12(vec2(floor(ang * 7.0), floor(seed * 31.0))));
  float grain = step(0.45, hash12(floor(uv * 90.0) + seed * 7.0));
  float dust = smoothstep(0.62, 0.84, r) * step(r, 0.955) * grain * 0.3;
  vec4 left = over(mark(HW_INK, saturate(crack + rings + claw) * 0.8), mark(mix(col.rgb, HW_INK, 0.55), dust));
  left *= inside * (1.0 - smoothstep(0.45, 1.0, life));
  return over(hit, left) * min(col.a, 1.0);
}`,
  'monsters',
);

// The burning ink while it burns: tongues that lick in from the edge and loose ends of ink, in two drawn frames turned
// every 0.4 s, inside a plain rim: the rim is where it hurts. After `BURN_SHARE` of its life a smudge is left. The size
// is the hazard's radius.
export const BURN_SHARE = 0.8;
registerFx(
  'inkburn',
  `
vec4 fx_inkburn(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv);
  float burn = ${BURN_SHARE.toFixed(2)};
  if (life >= burn) {
    float grain = 0.6 + 0.4 * step(0.4, hash12(floor(uv * 30.0) + seed));
    return mark(vec3(0.42, 0.38, 0.42), (1.0 - smoothstep(0.7, 0.96, wobbly(uv, seed))) * grain * 0.4 * (1.0 - smoothstep(burn, 1.0, life)) * min(col.a, 1.0));
  }
  float f = mod(floor(uTime / 0.4), 2.0), ang = atan(uv.y, uv.x);
  float inside = step(r, 0.94);
  // Two rows of tongues, each leaning its own way: the outer in sanguine, the inner in ink.
  float a = (ang + 0.5 * (0.94 - r)) * 17.0 / 6.2832 + f * 0.37;
  float h = hash12(vec2(mod(floor(a), 17.0), f + floor(seed * 37.0)));
  float tip = 0.94 - 0.16 - 0.34 * h;
  float flame = step(abs(fract(a) - 0.5), 0.5 * smoothstep(tip, 0.94, r)) * inside;
  float a2 = (ang - 0.8 * (0.94 - r)) * 11.0 / 6.2832 + f * 0.61;
  float h2 = hash12(vec2(mod(floor(a2), 11.0) + 40.0, f + floor(seed * 53.0)));
  float tip2 = 0.94 - 0.12 - 0.22 * h2;
  float dark = step(abs(fract(a2) - 0.5), 0.34 * smoothstep(tip2, 0.94, r)) * inside;
  // Loose ends: curls of ink that came off the line.
  float w = max(0.011, 1.2 * gPx), curl = 0.0;
  for (int i = 0; i < 5; i++) {
    vec2 k = vec2(float(i) + 1.0, f + floor(seed * 37.0));
    float at = (float(i) + hash12(k)) * 1.2566;
    vec2 q = uv - vec2(cos(at), sin(at)) * (0.3 + 0.3 * hash12(k.yx + 5.0));
    float turn = atan(q.y, q.x) + at;
    curl = max(curl, (1.0 - smoothstep(w, w * 1.7, abs(length(q) - 0.1 - 0.022 * turn))) * step(abs(turn - at), 2.3));
  }
  float ground = 0.16 + 0.34 * hatch(uv * 0.6, seed + f) * smoothstep(0.1, 0.8, r);
  vec4 c = mark(col.rgb, ground * inside);
  c = over(mark(col.rgb, flame * 0.85), c);
  c = over(mark(HW_INK, max(dark, curl * inside) * 0.9), c);
  float rim = step(0.94, r) * step(r, 0.995);
  return over(over(mark(HW_INK, step(0.92, r) * step(r, 0.94)), mark(col.rgb * 0.9, rim)), c) * min(col.a, 1.0);
}`,
  'monsters',
);

// The lane its horns score, over its `warnlane`: a furrow of solid ink and one of pencil, as its two horns, and barbs
// off both that run the way it will. The size is the half width, the aspect length over width.
registerFx(
  'hornlane',
  `
vec4 fx_hornlane(vec2 uv, float life, float seed, vec4 col) {
  float len = max(vMore.y, 0.05), y = uv.y * len, x = uv.x;
  float px = max(gPx2.x, 0.004), side = step(0.0, x);
  float wob = 0.018 * sin(y * 2.3 + seed * 20.0) + 0.010 * sin(y * 7.1 + seed * 50.0);
  float off = abs(abs(x) - 0.5 + wob);
  float ink = 1.0 - smoothstep(0.055, 0.055 + px * 1.5, off);
  float wire = (1.0 - smoothstep(0.014 + px * 0.6, 0.014 + px * 1.8, abs(off - 0.045))) * step(0.12, fract(y * 0.9 + 0.2 * step(wob, abs(x) - 0.5)));
  float furrow = mix(wire, ink, side);
  // Barbs: short strokes that lean forward off the furrows, stepping on six times a second.
  float v = fract((y + abs(abs(x) - 0.5) * 1.6) / 1.4 - floor(uTime * 6.0) / 6.0);
  float aa = min(length(gPx2 * vec2(1.0, len)) * 0.7, 0.2);
  float reach = abs(abs(x) - 0.5) / 0.24;
  float barb = smoothstep(0.0, aa, v) * (1.0 - smoothstep(0.30 * (1.0 - reach), 0.30 * (1.0 - reach) + aa, v)) * step(reach, 1.0);
  float lane = step(abs(x), 0.74) * step(abs(y), len - 0.3) * min(col.a, 1.0);
  return over(mark(HW_INK, furrow * 0.9), mark(col.rgb * 0.85, barb)) * lane;
}`,
  'monsters',
);

// What is left of it: the line it was drawn with, wings out and horns ahead, which is rubbed out bit by bit.
registerFx(
  'ghostline',
  `
float hwArc(vec2 p, vec2 c, float r, float from, float to) {
  vec2 q = p - c;
  float a = clamp(atan(q.y, q.x), from, to);
  return length(q - r * vec2(cos(a), sin(a)));
}
float hwSeg(vec2 p, vec2 a, vec2 b) {
  vec2 ab = b - a;
  return length(p - a - ab * clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0));
}
vec4 fx_ghostline(vec2 uv, float life, float seed, vec4 col) {
  vec2 p = vec2(uv.x, uv.y * vMore.y), m = vec2(abs(p.x), p.y);
  p += 0.012 * vec2(sin(p.y * 19.0 + seed * 9.0), sin(p.x * 17.0 + seed * 7.0));
  m = vec2(abs(p.x), p.y);
  // Horns, skull, flanks, then a wing: its arm, two ribs and the scallops between them; and the tail.
  float horn = hwArc(m, vec2(0.16, 0.74), 0.24, -1.57, 1.75);
  float d = min(hwSeg(m, vec2(0.0, 0.34), vec2(0.13, 0.50)), hwArc(m, vec2(0.0, 0.50), 0.13, 0.0, 1.5708));
  d = min(d, hwSeg(m, vec2(0.15, 0.36), vec2(0.24, 0.16)));
  d = min(d, hwSeg(m, vec2(0.24, 0.16), vec2(0.13, -0.42)));
  float wing = min(hwSeg(m, vec2(0.24, 0.16), vec2(0.58, 0.40)), hwSeg(m, vec2(0.58, 0.40), vec2(0.95, 0.10)));
  wing = min(wing, min(hwSeg(m, vec2(0.58, 0.40), vec2(0.80, -0.26)), hwSeg(m, vec2(0.58, 0.40), vec2(0.46, -0.40))));
  wing = min(wing, min(hwSeg(m, vec2(0.95, 0.10), vec2(0.78, 0.0)), hwSeg(m, vec2(0.78, 0.0), vec2(0.80, -0.26))));
  wing = min(wing, min(hwSeg(m, vec2(0.80, -0.26), vec2(0.60, -0.20)), hwSeg(m, vec2(0.60, -0.20), vec2(0.46, -0.40))));
  wing = min(wing, hwSeg(m, vec2(0.46, -0.40), vec2(0.17, -0.22)));
  float tail = abs(p.x - 0.10 * sin((p.y + 0.42) * 5.0)) - 0.12 * saturate((p.y + 1.0) / 0.58);
  tail = max(abs(tail), max(p.y + 0.42, -1.0 - p.y));
  float w = max(0.013, 1.2 * gPx);
  float line = 1.0 - smoothstep(w, w * 1.7, min(min(d, wing), tail));
  // The inked horn is heavy and red at its edge, the other as thin as the rest.
  float heavy = step(0.0, p.x);
  float hornLine = 1.0 - smoothstep(w * mix(1.0, 2.6, heavy), w * mix(1.7, 3.4, heavy), horn);
  // Rubbed out: what is left breaks up into shorter and shorter bits.
  float gone = smoothstep(0.25, 1.0, life);
  float kept = step(gone * 1.05, hash12(floor(p * 13.0) + floor(seed * 91.0)));
  float smear = (1.0 - smoothstep(0.0, 0.09, min(min(d, wing), horn))) * hatch(uv, seed) * 0.25;
  vec4 c = mark(vec3(0.45, 0.42, 0.48), smear);
  c = over(mark(HW_INK, line * kept * 0.85), c);
  c = over(mark(mix(HW_INK, col.rgb, 0.5 * heavy), hornLine * kept * 0.9), c);
  return c * (1.0 - smoothstep(0.7, 1.0, life)) * min(col.a, 1.0);
}`,
  'monsters',
);
