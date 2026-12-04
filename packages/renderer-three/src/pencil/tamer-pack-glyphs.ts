// The Pack's own shapes (docs/content/skill-effects.md §4.12), on the effect page `tamer` (§6.5): a paw print, the marks
// of the pack's stance on the ground and the ink arrows of its whistle. Out is loose and open, with paws that point away;
// in is tight and closed, with all that points inward: the two are told apart by shape, not by colour.
//
// `packpaw` is a particle. `packmark` and `packarrow` are held quads put again every frame, their code in `vParams.y`
// (tamer-pack.ts keeps the same numbers).
import { registerFx } from './vendor/gfx/passes/fx.js';

export const TAMER_PACK_FX = ['packpaw', 'packmark', 'packarrow'] as const;

// One paw print, +y forward: a pad and four toes. It is pressed down large, settles and fades, with two quick strokes
// behind it at first. On the ground or facing the camera.
registerFx(
  'packpaw',
  `
float tmPackSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
float tmPackPaw(vec2 p) {
  vec2 q = vec2(abs(p.x), p.y);
  float pad = min(length((p - vec2(0.0, -0.22)) * vec2(1.15, 1.0)) - 0.3, length(q - vec2(0.18, -0.4)) - 0.25);
  float inner = length((q - vec2(0.2, 0.43)) * vec2(1.15, 0.9)) - 0.17;
  float outer = length((q - vec2(0.57, 0.1)) * vec2(1.1, 0.95)) - 0.155;
  return min(pad, min(inner, outer));
}
vec4 fx_packpaw(vec2 uv, float life, float seed, vec4 col) {
  float pop = 1.0 - saturate(life * 7.0);
  vec2 p = uv * (1.0 - 0.22 * pop);
  p.x += (seed - 0.5) * 0.16 * p.y;
  float d = tmPackPaw((p - vec2(0.0, 0.08)) / 1.12) * 1.12;
  float s = min(tmPackSeg(p, vec2(-0.3, -0.72), vec2(-0.4, -0.97)), tmPackSeg(p, vec2(0.15, -0.75), vec2(0.12, -0.99)));
  vec4 c = mark(FX_PAPER, body(d - 0.1) * 0.75);
  c = over(mark(mix(col.rgb, FX_PAPER, 0.32 * hatch(uv, seed)), body(d)), c);
  c = over(mark(FX_INK * 0.5, pen(d) * 0.9), c);
  c = over(c, mark(col.rgb * 0.75, body(s - 0.025) * step(life, 0.55)));
  return c * (1.0 - smoothstep(0.62, 0.97, life)) * min(col.a, 1.0);
}`,
  'tamer',
);

// The pack's stance on the ground. `vParams.y`: the mark (0 under a companion of a pack fanned out, 1 under one of a
// pack closed in, 2 round the prey of a closed pack), plus 4 for the player's own, 8 for an enemy's (its rim is barbed)
// and 16 while the own Rapport runs dry (the closing mark flickers and breaks), plus 0.9 times the pop of a stance just
// taken.
//   0: three loose arcs with wide gaps and a small paw walking away in each gap, turning slowly.
//   1: a thin closed ring with three small wedges pointing in.
//   2: paws round the prey, toes inward, stepping in again and again, tied by short strokes of a hoop.
registerFx(
  'packmark',
  `
vec4 fx_packmark(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001);
  float pop = min(1.0, fract(vParams.y) / 0.9);
  float kind = mod(code, 4.0);
  float own = step(4.0, mod(code, 8.0));
  float foe = step(8.0, mod(code, 16.0));
  float warn = step(16.0, code);
  float r = length(uv);
  if (r > 1.05 || r < 0.27) return vec4(0.0);
  float ang = atan(uv.y, uv.x);
  float barb = foe * 0.2 * (abs(fract(ang * 1.9099) - 0.5) - 0.25);
  float flick = warn * step(0.5, fract(uTime * 5.5));
  vec3 dark = mix(col.rgb, FX_INK * 0.35, 0.25);
  vec3 fill = dark;
  float d;
  if (kind < 0.5) {
    float t = ang * 0.4775 - uTime * 0.14 + seed * 3.0;
    float f = fract(t);
    float swell = sin(saturate(f / 0.5) * 3.1416);
    float arc = abs(r - 0.74 - barb - 0.03 * sin(ang * 5.0 + seed * 9.0)) - (0.022 + 0.026 * own) * swell;
    arc += step(0.5, f) * 10.0;
    vec2 q = vec2((f - 0.75) * 2.0944 * 0.76, r - 0.76);
    d = min(arc, tmPackPaw(q / 0.25) * 0.25);
    fill = col.rgb;
  } else if (kind < 1.5) {
    float rad = r * (1.0 - 0.28 * pop);
    float ring = abs(rad - 0.74 - barb) - 0.016 - 0.016 * own;
    ring += warn * step(0.55, fract(ang * 1.2732)) * 10.0;
    float g = abs(fract(ang * 0.4775 + seed) - 0.5) * 2.0944 * rad;
    float wedge = max(g - (rad - 0.44) * 0.62, max(0.44 - rad, rad - 0.74));
    d = min(ring, wedge);
  } else {
    float n = mix(3.0, 5.0, max(own, foe));
    float beat = smoothstep(0.0, 0.75, fract(uTime * 1.4 + seed));
    float rad = 0.75 - 0.09 * beat + 0.13 * pop;
    float t = ang / 6.2832 * n + seed;
    float f = fract(t) - 0.5;
    vec2 q = vec2(f * 6.2832 / n * rad, rad - r);
    float hoop = abs(r - rad - barb) - 0.022 - 0.016 * own;
    hoop += step(abs(f), 0.29) * 10.0 + warn * step(0.5, fract(t * 7.0)) * 10.0;
    d = min(hoop, tmPackPaw(q / 0.25) * 0.25);
  }
  fill = mix(fill, FX_PAPER, 0.8 * flick);
  vec4 c = mark(FX_PAPER, body(d - 0.045) * (0.35 + 0.4 * own + 0.3 * foe));
  c = over(mark(fill, body(d)), c);
  c = over(mark(FX_INK * 0.5, pen(d) * (0.4 + 0.5 * max(own, step(0.5, kind)))), c);
  return c * (1.0 - 0.3 * flick) * min(col.a, 1.0);
}`,
  'tamer',
);

// One ink arrow of the whistle, a quad along its own axis (`along`), its head at +y. `vParams.y`: 0 running out from the
// Tamer (a loose curving shaft, an open head and a second quick stroke), 1 folding onto the prey (a creased shaft and a
// solid head), plus 2 for an enemy's (a second barb behind the head).
registerFx(
  'packarrow',
  `
vec4 fx_packarrow(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.5);
  float closing = mod(code, 2.0);
  float foe = step(2.0, code);
  float h = vMore.y;
  vec2 p = vec2(uv.x, uv.y * h);
  float calm = saturate((h - 1.1 - p.y) * 0.8);
  float loose = 0.17 * sin(p.y * 1.4 + seed * 17.0 + floor(uTime * 10.0) * 1.9);
  float crease = 0.5 * (abs(fract(p.y * 0.42 + seed) - 0.5) - 0.25);
  float x = p.x - mix(loose, crease, closing) * calm;
  float run = saturate((p.y + h) / (2.0 * h));
  float shaft = length(vec2(x, p.y - clamp(p.y, 0.15 - h, h - 0.65))) - mix(0.055, 0.2, run);
  vec2 q = vec2(abs(p.x), p.y - (h - 0.14));
  float head = closing > 0.5
    ? max(dot(q, vec2(0.866, 0.5)), -1.12 - q.y)
    : tmPackSeg(q, vec2(0.0, 0.0), vec2(0.66, -1.0)) - 0.16;
  if (foe > 0.5) head = min(head, tmPackSeg(q, vec2(0.0, -1.05), vec2(0.66, -1.45)) - 0.1);
  float d = min(shaft, head);
  float quick = tmPackSeg(p, vec2(0.58, 0.2 - h), vec2(0.42, -0.1 * h)) - 0.045 + closing * 10.0;
  vec4 c = mark(FX_PAPER, body(d - 0.13) * 0.8);
  c = over(mark(mix(col.rgb, FX_INK * 0.4, 0.15 + 0.35 * closing), body(d)), c);
  c = over(mark(FX_INK * 0.45, pen(d)), c);
  c = over(c, mark(col.rgb * 0.75, body(quick)));
  return c * min(col.a, 1.0);
}`,
  'tamer',
);
