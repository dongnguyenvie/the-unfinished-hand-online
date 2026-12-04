// The marks every Tamer branch shares (docs/content/skill-effects.md §4.11): who is Pointed, a Tandem blow landing, and
// the ring of an enemy Tamer's blow. All on the effect page `tamer` (vendor/gfx/passes/fx.js, skill-effects.md §6.5).
//
// A held quad (`put`) carries what its shape needs in `vParams.y`; a particle's shape reads `life`.
import { registerFx } from './vendor/gfx/passes/fx.js';

export const TAMER_SHARED_FX = ['pointmark', 'tandemhit', 'foering'] as const;

// Who is Pointed: a mark over the foe's head that points down at it. Each branch's is a silhouette of its own: the Pack's a
// small paw over a quick open chevron, the Great Beast's one heavy filled wedge, the Lead-Lash's a hook on a loop. A
// stranger's of no known branch is a thin pencil chevron. `vParams.y` is the style (0 to 3), plus 4 for the player's own,
// plus 0.9 times the pop of a mark just made (1 at once, 0 settled). A put billboard, never turned.
registerFx(
  'pointmark',
  `
float tmSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  return length(pa - ba * saturate(dot(pa, ba) / dot(ba, ba)));
}
float tmPaw(vec2 p) {
  float d = length((p - vec2(0.0, -0.07)) * vec2(1.0, 1.15)) - 0.15;
  d = min(d, length(p - vec2(-0.17, 0.12)) - 0.065);
  d = min(d, length(p - vec2(-0.06, 0.2)) - 0.068);
  d = min(d, length(p - vec2(0.07, 0.2)) - 0.068);
  return min(d, length(p - vec2(0.18, 0.12)) - 0.065);
}
vec4 fx_pointmark(vec2 uv, float life, float seed, vec4 col) {
  float code = floor(vParams.y + 0.001);
  float pop = min(1.0, fract(vParams.y) / 0.9);
  float style = mod(code, 4.0);
  float own = step(4.0, code);
  float beat = floor(uTime * 8.0);
  vec2 p = uv * (1.0 - 0.35 * pop);
  p.y += 0.05 * sin(uTime * 5.0) * own;
  p += (vec2(hash12(vec2(beat, seed * 7.0)), hash12(vec2(beat, seed * 13.0))) - 0.5) * 0.025;
  float d;
  float line_ = 1000.0;
  if (style < 0.5) {
    d = tmPaw((p - vec2(0.0, 0.3)) / 1.35) * 1.35;
    line_ = min(tmSeg(p, vec2(-0.5, -0.12), vec2(0.03, -0.72)), tmSeg(p, vec2(0.5, -0.06), vec2(-0.02, -0.74))) - 0.075;
    d = min(d, line_);
  } else if (style < 1.5) {
    vec2 q = vec2(abs(p.x), p.y);
    float side = dot(q - vec2(0.0, -0.8), normalize(vec2(1.25, -0.7)));
    d = max(max(side, p.y - 0.6), -(p.y - 0.18 - 0.55 * q.x));
    d -= 0.03 + 0.025 * sin(p.y * 23.0 + seed * 9.0);
  } else if (style < 2.5) {
    float r = length(p - vec2(0.0, 0.4)) - 0.26;
    float stem = tmSeg(p, vec2(0.0, 0.16), vec2(0.0, -0.46));
    float a = atan(p.y + 0.46, p.x - 0.2);
    float hook = max(abs(length(p - vec2(0.2, -0.46)) - 0.2), step(0.25, a) * 10.0);
    d = min(min(abs(r), stem), hook) - 0.085;
  } else {
    d = min(tmSeg(p, vec2(-0.42, 0.2), vec2(0.0, -0.4)), tmSeg(p, vec2(0.42, 0.2), vec2(0.0, -0.4))) - 0.045;
  }
  vec3 fill = mix(col.rgb, FX_PAPER, 0.18 * hatch(uv, seed));
  if (style > 0.5 && style < 1.5) fill = mix(col.rgb, FX_INK * 0.7, step(0.62, fract((p.x * 0.6 + p.y) * 4.5 + seed)));
  vec4 c = mark(FX_PAPER, body(d - 0.12) * (0.55 + 0.4 * own));
  c = over(mark(fill, body(d)), c);
  c = over(mark(FX_INK * 0.6, pen(d) * (0.65 + 0.35 * own)), c);
  if (own > 0.5) {
    float ang = atan(p.y - 0.1, p.x);
    float rays = step(0.8, fract(ang * 1.2732 + 0.5 + beat * 0.5)) * step(0.86, length(p - vec2(0.0, 0.1)));
    c = over(c, mark(col.rgb, rays * step(length(p - vec2(0.0, 0.1)), 1.0) * pop));
  }
  return c * min(col.a, 1.0);
}`,
  'tamer',
);

// A Tandem blow landing: two hands on one foe at once. Two heavy tapered strokes cross from the two lower corners, the
// second a beat after the first, over a flash of paper with a ring of rays. The strokes are the particle's colour and
// paper-edged, so it reads on any ground.
registerFx(
  'tandemhit',
  `
float tmStroke(vec2 p, vec2 a, vec2 b, float run) {
  vec2 e = mix(a, b, run);
  vec2 pa = p - a, ba = e - a;
  float h = saturate(dot(pa, ba) / max(dot(ba, ba), 1e-4));
  return length(pa - ba * h) - 0.15 * sin(3.1416 * (0.12 + 0.8 * h)) - 0.012 * sin(h * 40.0);
}
vec4 fx_tandemhit(vec2 uv, float life, float seed, vec4 col) {
  float first = saturate(life * 6.0);
  float second = saturate(life * 6.0 - 0.7);
  float d = tmStroke(uv, vec2(-0.78, -0.7), vec2(0.78, 0.72), first);
  if (second > 0.0) d = min(d, tmStroke(uv, vec2(0.8, -0.66), vec2(-0.76, 0.7), second));
  float r = length(uv), ang = atan(uv.y, uv.x);
  float met = step(0.7, second);
  float spike = abs(fract(ang * 1.2732 + seed) - 0.5) * 2.0;
  float star = r - mix(0.22, 0.52, spike) * (0.7 + 0.5 * saturate(life * 3.0));
  float reach = 0.56 + 0.4 * saturate((life - 0.18) * 3.0);
  float rays = step(0.84, fract(ang * 2.5465 + seed * 3.0)) * step(reach, r) * step(r, reach + 0.14 - 0.1 * life);
  vec4 c = mark(FX_PAPER, body(star) * met * (1.0 - saturate((life - 0.2) * 3.0)));
  c = over(mark(FX_INK, pen(star) * met * step(life, 0.4)), c);
  c = over(mark(FX_PAPER, body(d - 0.075)), c);
  c = over(mark(mix(col.rgb, FX_INK, 0.3 * hatch(uv, seed)), body(d)), c);
  c = over(mark(FX_INK * 0.5, pen(d)), c);
  c = over(c, mark(col.rgb, rays * met));
  return c * (1.0 - smoothstep(0.6, 0.95, life)) * min(col.a, 1.0);
}`,
  'tamer',
);

// An enemy Tamer's blow, on the ground where it lands: a broken ring with barbs pointing in, closing a little. Always the
// dark red, whatever the branch.
registerFx(
  'foering',
  `
vec4 fx_foering(vec2 uv, float life, float seed, vec4 col) {
  float r = length(uv), ang = atan(uv.y, uv.x);
  float turn = ang / 6.2832 * 10.0 + seed;
  float rim = 0.9 - 0.08 * saturate(life * 2.5);
  float ring = abs(r - rim) - 0.032;
  float broken = step(0.16, fract(turn));
  float tooth = abs(fract(turn * 1.0) - 0.5) * 2.0;
  float barb = max(rim - 0.2 * (1.0 - tooth * 2.4) - r, r - rim);
  float d = min(ring + (1.0 - broken) * 10.0, barb);
  vec4 c = mark(FX_PAPER, body(d - 0.045) * 0.6);
  c = over(mark(col.rgb, body(d)), c);
  c = over(mark(FX_INK * 0.4, pen(d) * 0.7), c);
  return c * (1.0 - smoothstep(0.7, 0.97, life)) * min(col.a, 1.0);
}`,
  'tamer',
);
