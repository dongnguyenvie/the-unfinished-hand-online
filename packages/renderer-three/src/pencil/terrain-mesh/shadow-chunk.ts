// The sun's shadow map as a shader chunk, `mesh-shadow` (issue 338 P4a): how a layer is read (mapShadow) and drawn
// (lightClip). Its own module so that the mesh props (mesh-props/pass.ts) read the same map without the terrain's
// shaders. shadow-map.ts builds the layers.
import { glsl, registerChunk } from '../vendor/gfx/shaderlib.js';

// A light-space frame: O = (origin, top of the depth range), X = (axis across the sun, 1 / half width), Y = (axis up
// the sun's plane, 1 / half height), Z = (towards the sun, depth range). Depth = (top - c) / range, c along Z.
registerChunk(
  'mesh-shadow',
  glsl`
const vec2 HEX[6] = vec2[6](vec2(1.0, 0.0), vec2(0.5, 0.866), vec2(-0.5, 0.866), vec2(-1.0, 0.0), vec2(-0.5, -0.866),
                            vec2(0.5, -0.866));
// The light that reaches p (1 lit, 0 dark) through a layer, with p's normal N. The centre texel shades hard; two rings
// of six taps around it soften the edge as the march did (res = min(k * clearance / distance)), clearance being the
// ring's radius and distance how far towards the sun the occluder lies. Each tap's receiver is p's plane carried over
// (g: c's slope along the layer), so a slope does not shadow itself. Past 46 m towards the sun nothing counts, as
// with the march; nor outside the layer.
float mapShadow(sampler2D m, vec4 O, vec4 X, vec4 Y, vec4 Z, vec3 p, vec3 N, float texel, vec2 radii, float k) {
  vec3 q = p - O.xyz;
  vec2 ab = vec2(dot(q, X.xyz), dot(q, Y.xyz));
  vec2 sc = vec2(X.w, Y.w) * 0.5;
  vec2 uv = ab * sc + 0.5;
  if (uv.x <= 0.0 || uv.y <= 0.0 || uv.x >= 1.0 || uv.y >= 1.0) return 1.0;
  float nl = max(dot(N, Z.xyz), 0.1);
  vec2 g = clamp(-vec2(dot(N, X.xyz), dot(N, Y.xyz)) / nl, vec2(-4.0), vec2(4.0));
  // The point moved by up to half a texel, by a grain fixed in the world: an edge is as rough as a pencil's, not a stair.
  vec2 grain = (hash22(floor(p.xz * 24.0) + floor(p.y * 24.0) * 7.0) - 0.5) * texel;
  ab += grain;
  uv = ab * sc + 0.5;
  float c = dot(q, Z.xyz) + dot(g, grain);
  float bias = 0.05 + texel * (abs(g.x) + abs(g.y));
  float up = O.w - textureLod(m, uv, 0.0).r * Z.w - c;
  if (up > bias && up < 46.0) return 0.0;
  float res = 1.0;
#ifdef LOW_PENCIL
  // Six taps of the twelve, near and far in turn.
  for (int i = 0; i < 6; i++) {
    float r = (i & 1) == 0 ? radii.x : radii.y;
    vec2 o = HEX[i] * r;
#else
  for (int i = 0; i < 12; i++) {
    vec2 h = HEX[i < 6 ? i : i - 6];
    float r = i < 6 ? radii.x : radii.y;
    vec2 o = (i < 6 ? h : vec2(h.x * 0.866 - h.y * 0.5, h.x * 0.5 + h.y * 0.866)) * r;
#endif
    float u = O.w - textureLod(m, (ab + o) * sc + 0.5, 0.0).r * Z.w - (c + dot(g, o));
    if (u > bias + 0.05 && u < 46.0) res = min(res, k * r / u);
  }
  return saturate(res);
}
// The layer's clip position of a world point (an orthographic view along the sun).
vec4 lightClip(vec3 p, vec4 O, vec4 X, vec4 Y, vec4 Z) {
  vec3 q = p - O.xyz;
  return vec4(dot(q, X.xyz) * X.w, dot(q, Y.xyz) * Y.w, (O.w - dot(q, Z.xyz)) / Z.w * 2.0 - 1.0, 1.0);
}
`,
);
