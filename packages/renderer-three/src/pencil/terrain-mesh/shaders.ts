// Ported from procedural-rpg src/gfx/passes/world.js (MIT, Copyright (c) 2026 kevintngo, THIRD_PARTY_NOTICES.md):
// the ground branch of its main(), its sky and sea, lightSurf and casterContact are its code; what it raymarched is
// rasterised here (issue 338 P4a).
//
// The shaders of the mesh terrain (pass.ts). They write the world target's four outputs:
//   - GROUND: the terrain as chunked grid patches (lod.ts). The fragment walks the ray on from the raster hit to the
//     contour a march would stop at (a few steps, then bisection), then shades it with groundSurf. Its depth is the
//     distance along the ray, linear: the props' meshes (mesh-props/pass.ts) are tested against it.
//   - SKY: the sky and the sea where no ground was drawn (the depth test finds them).
//   - The sun's shadow is read from shadow-map.ts.
import '../vendor/gfx/glsl/lighting.js';
import '../vendor/gfx/glsl/terrain.js';
import { glsl, registerChunk } from '../vendor/gfx/shaderlib.js';
import '../mesh-props/pass';
import './shadow-chunk';

/** Quads along a patch's side, and its grid's vertices (17 × 17) before the skirt's (4 × 17). */
export const PATCH_QUADS = 16;
export const GRID_VERTS = (PATCH_QUADS + 1) * (PATCH_QUADS + 1);
/** Patches a draw may have (a draw with more is split). */
export const DRAW_PATCHES = 64;
export const SKIRT_VERTS = 4 * (PATCH_QUADS + 1);
/** The ground's projection reaches this far (the fragment writes its depth: the distance over the frame's far). */
export const DEPTH_FAR = 1000;
// A patch's vertex: uPatch[] = (origin x, origin z, spacing, level) an instance, a uniform and not a vertex buffer
// (mesh-props/pass.ts says why). gl_VertexID picks the grid vertex, or a skirt one
// (the patch's edge again, dropped) that hides any crack between levels. CDLOD morph: past 75 % of its level's range a
// vertex slides onto the next level's grid, all the way at the range, so a patch meets its coarser neighbour exactly.
// `lift` 1 raises each vertex to the highest of the height field around it, so the mesh is over the ground and a ray
// that reaches the ground meets a patch first (the fragment walks the rest of the way, GROUND_FS).
registerChunk(
  'mesh-patch',
  glsl`
uniform vec4 uPatch[${DRAW_PATCHES}];
uniform vec4 uRanges;
uniform float uLift;
vec3 patchVertex(vec3 eye, out float skirt) {
  vec4 aPatch = uPatch[int(gl_InstanceID)];
  int id = int(gl_VertexID);
  ivec2 gi;
  skirt = 0.0;
  if (id < ${GRID_VERTS}) gi = ivec2(id % ${PATCH_QUADS + 1}, id / ${PATCH_QUADS + 1});
  else {
    int k = id - ${GRID_VERTS};
    int side = k / ${PATCH_QUADS + 1}, i = k - side * ${PATCH_QUADS + 1};
    gi = side == 0 ? ivec2(i, 0) : side == 1 ? ivec2(${PATCH_QUADS}, i) : side == 2 ? ivec2(i, ${PATCH_QUADS}) : ivec2(0, i);
    skirt = 1.0;
  }
  vec2 g = vec2(gi);
  float s = aPatch.z;
  int level = int(aPatch.w + 0.5);
  float range = level == 0 ? uRanges.x : level == 1 ? uRanges.y : uRanges.z;
  vec2 xz = aPatch.xy + g * s;
  float d = distance(vec3(xz.x, hAt(xz), xz.y), eye);
  float k = clamp((d - 0.75 * range) / (0.25 * range), 0.0, 1.0);
  g -= fract(g * 0.5) * 2.0 * k;
  xz = aPatch.xy + g * s;
  float h = hAt(xz);
  if (uLift > 0.5) {
    float r = s * (1.0 + k);
    vec4 a = vec4(hAt(xz + vec2(r, 0.0)), hAt(xz - vec2(r, 0.0)), hAt(xz + vec2(0.0, r)), hAt(xz - vec2(0.0, r)));
    vec4 b = vec4(hAt(xz + vec2(r, r)), hAt(xz - vec2(r, r)), hAt(xz + vec2(r, -r)), hAt(xz - vec2(r, -r)));
    vec4 m = max(a, b);
    h = max(h, max(max(m.x, m.y), max(m.z, m.w))) + 0.02 + 0.04 * r;
  }
  h -= skirt * (0.6 + 2.0 * s);
  return vec3(xz.x, h, xz.y);
}
`,
);

// The sea's surface at wp, tw along the ray rd, over s (the colour under it, as it was). Needs
// terrain-tex (hAt, cloudShadow), pencil and frame.
registerChunk(
  'mesh-sea',
  glsl`
void seaSurf(vec3 rd, float tw, vec3 wp, inout Surf s, out float shade, out vec2 sheet, out float kind) {
  float depthV = max(SEA - hAt(wp.xz), 0.0);
  float k = saturate(depthV / 3.0);
  float wob = vnoise(wp.xz * 1.3 + uTime * 0.2);
  float lip = 1.0 - smoothstep(0.04, 0.14 + 0.1 * wob, depthV);
  float band = smoothstep(0.72, 0.9, sin(depthV * 11.0 - uTime * 1.6 + wob * 4.0));
  band *= (1.0 - smoothstep(0.3, 1.0, depthV)) * step(0.35, wob + 0.15);
  float foam = saturate(lip + band * 0.7);
  vec3 water = mix(P_SKY, mix(P_TEAL, P_SLATE, 0.45), k);
  s.albedo = mix(mix(s.albedo, water, saturate(0.45 + depthV * 0.9)), nightPencil(water), uNight);
  s.cover = mix(0.32, 0.72, k) * (1.0 - foam) * mix(1.0, 1.15, uNight);
  s.ink = 0.0;
  shade = (1.0 - cloudShadow(wp.xz)) * 0.6 * (1.0 - foam);
  sheet = vec2(dot(rd, uPaperFwd), dot(rd, uPaperFwdB)) * tw;
  kind = 2.0 - foam;
}
`,
);

/** The ground's vertex shader: a patch (mesh-patch) in the camera's view, built from the frame's camera uniforms. */
export const GROUND_VS = glsl`
#include <common>
#include <frame>
#include <terrain-tex>
#include <mesh-patch>
out vec3 vWorld;
void main() {
  float skirt;
  vec3 w = patchVertex(uCamPos, skirt);
  vWorld = w;
  vec3 v = w - uCamPos;
  float z = dot(v, uCamFwd);
  const float n = 0.05, f = ${DEPTH_FAR.toFixed(1)};
  gl_Position = vec4(dot(v, uCamRight) / uTanFov.x, dot(v, uCamUp) / uTanFov.y, z * (f + n) / (f - n) - 2.0 * f * n / (f - n), z);
}
`;

/** Ground fragment: the ground's paint and light at the refined hit (see the file's header). */
export const GROUND_FS = glsl`
in vec3 vWorld;
layout(location = 0) out vec4 oSheet;
layout(location = 1) out vec4 oGbuf;
layout(location = 2) out vec4 oMark;
layout(location = 3) out vec4 oLay;

uniform vec3 uRockCol;
uniform vec4 uCasters[MAX_CASTERS];
uniform int uCasterCount;
uniform float uPen;
uniform sampler2D uShadowMap;
uniform vec4 uShO, uShX, uShY, uShZ;
uniform float uShTexel;
uniform float uFar;
// A held frame's dirty tiles (held-frame.js): a bit a column for each row, and tiles a pixel. All set for a whole frame.
uniform int uTiles[12];
uniform vec2 uTileOf;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
#include <terrain-tex>
#include <ground>
#include <mesh-shadow>
#include <mesh-sea>

#ifdef LOW_PENCIL
// casterShadow and casterContact in one loop, from the same point.
void casters(vec3 p, inout float sh, inout float ao) {
  float o = 0.0;
  for (int i = 0; i < MAX_CASTERS; i++) {
    if (i >= uCasterCount) break;
    vec4 c = uCasters[i];
    vec3 oc = p - c.xyz;
    float b = dot(oc, uSunDir), r2 = c.w * c.w;
    if (b < 0.0) sh = min(sh, smoothstep(0.0, 1.0, (r2 + b * b - dot(oc, oc)) * 4.0 / b));
    float flat_ = 1.0 - smoothstep(0.35 * c.w, 1.15 * c.w, length(oc.xz));
    o = max(o, flat_ * (1.0 - smoothstep(0.0, 1.3 * c.w, abs(oc.y + c.w))));
  }
  ao *= 1.0 - 0.55 * o;
}
#endif
float casterShadow(vec3 p) {
  float s = 1.0;
  for (int i = 0; i < MAX_CASTERS; i++) {
    if (i >= uCasterCount) break;
    s = min(s, sphereShadow(p, uSunDir, uCasters[i], 4.0));
  }
  return s;
}
float casterContact(vec3 p) {
  float o = 0.0;
  for (int i = 0; i < MAX_CASTERS; i++) {
    if (i >= uCasterCount) break;
    vec4 c = uCasters[i];
    float flat_ = 1.0 - smoothstep(0.35 * c.w, 1.15 * c.w, length(p.xz - c.xz));
    o = max(o, flat_ * (1.0 - smoothstep(0.0, 1.3 * c.w, abs(p.y - (c.y - c.w)))));
  }
  return o;
}

void lightSurf(inout Surf s, vec3 p, vec3 N, float shadow, float ao, out float shade) {
  shade = shadeAmount(s, N, shadow, ao * s.occ);
  float facing = smoothstep(0.55, 0.95, dot(N, uSunDir)) * (1.0 - shade);
  s.cover *= 1.0 - 0.28 * facing;
  float pool = lightPool(p, N);
  s.cover *= (1.0 - 0.88 * max(pool, s.glow));
  shade *= (1.0 - max(pool, s.glow));
  s.albedo = mix(s.albedo, nightPencil(s.albedo), uNight * (1.0 - pool));
  s.cover = mix(s.cover, min(1.0, s.cover * 1.22 + 0.08 * step(0.02, s.cover)), uNight * (1.0 - pool) * (1.0 - s.glow));
}

void main() {
  // A little past the pixel's centre: a centre right on a tile's edge is the next tile's, as edge() in pass.ts has it.
  ivec2 tile = ivec2((gl_FragCoord.xy + 0.01) * uTileOf);
  if (((uTiles[tile.y] >> tile.x) & 1) == 0) discard;
  vec3 ro = uCamPos;
  vec3 v = vWorld - ro;
  float t = length(v);
  vec3 rd = v / t;
  // The raster hit is on the lifted mesh, over the ground (or on a skirt, under it). From there a march's steps
  // (half the height over the ground) and bisection find where it stops: the height field raised by its eps
  // (0.0016 t + 0.003). That contour, not the surface, is what is shaded (the paper's grain and the
  // pavers' joints follow the hit point, and the eps is centimetres at the view's middle); a last secant step lands on
  // it. The march's steps also take a crypt's walls, where the height jumps a few metres within a texel.
  float f = 1.0, a = t, fa = 0.0;
  bool below = false;
  for (int i = 0; i < 40; i++) {
    vec3 p = ro + rd * t;
    float eps = 0.0016 * t + 0.003;
    f = p.y - hAt(p.xz) - eps;
    if (f < 0.0) { below = true; break; }
    a = t; fa = f;
    t += max((f + eps) * 0.5, 0.02);
  }
  // On a flat bed seen at a slant the steps run out before the ground: where the sea lies over it, its colour at the water's
  // surface will do (without it the sky pass drew its stand-in for the bed, in patches along the shore).
  float tw = (rd.y < -1e-4 && ro.y > SEA) ? (SEA - ro.y) / rd.y : 1e9;
  bool bed = !below && tw < 420.0 && hAt(ro.xz + rd.xz * tw) < SEA;
  if (bed) t = max(t, tw + 0.01);
  if (!below && !bed) discard;
  if (a == t && !bed) {
    // Under the ground already (a skirt): back along the ray.
    a = max(t - 2.0, 0.05);
    vec3 q = ro + rd * a;
    fa = q.y - hAt(q.xz) - (0.0016 * a + 0.003);
  }
  float b = t, fb = f;
#ifdef LOW_PENCIL
  const int HALVES = 3;
#else
  const int HALVES = 5;
#endif
  for (int k = 0; k < HALVES; k++) {
    if (bed) break;
    float m = 0.5 * (a + b);
    vec3 q = ro + rd * m;
    float fm = q.y - hAt(q.xz) - (0.0016 * m + 0.003);
    if (fm < 0.0) { b = m; fb = fm; } else { a = m; fa = fm; }
  }
  if (!bed) t = clamp(a + (b - a) * fa / max(fa - fb, 1e-6), a, b);
  if (t < 0.05) discard;
  vec3 p = ro + rd * t;
  if (t > 420.0 || length(p.xz - uFocus.xz) > VIEW_DIST) discard;

  bool wet = tw < t;
  // The distance over the frame's far, to the water's surface where there is any: the props' meshes are tested against it.
  gl_FragDepth = min((wet ? tw : t) / uFar, 0.9999);
  Surf s;
  float depth = t, shade = 0.0;
  gPen = max(t * uPen, 0.004);
  bool faded = length(p.xz - uFocus.xz) >= VIEW_DIST * 0.97;
  vec3 N = terrainNormal(p.xz);
  vec3 Nd = N;
  float canopy;
  groundSurf(p, t, Nd, s, canopy);
  float ao = 1.0 - 0.3 * canopy;
  float grass = gGrass, kind = s.soft, id = 0.02;
  vec2 sheet = vec2(dot(rd, uPaperFwd), dot(rd, uPaperFwdB)) * t;
  float sh = 1.0;
  if (!faded) {
    if (!wet) sh = mapShadow(uShadowMap, uShO, uShX, uShY, uShZ, p + N * 0.05, N, uShTexel, vec2(0.15, 0.45), 14.0);
    gSun = cloudShadow(p.xz);
#ifdef LOW_PENCIL
    casters(p, sh, ao);
#else
    sh = min(sh, casterShadow(p + N * 0.03));
    ao *= 1.0 - 0.55 * casterContact(p);
#endif
  }
  lightSurf(s, p, Nd, sh, ao, shade);
  if (wet) {
    vec3 wp = ro + rd * tw;
    seaSurf(rd, tw, wp, s, shade, sheet, kind);
    Nd = vec3(0.0, 1.0, 0.0);
    depth = tw; p = wp; id = 0.05; grass = 0.0;
  }
  float thin = 1.0 - 0.42 * smoothstep(26.0, 100.0, depth);
  float edge = 1.0 - smoothstep(VIEW_DIST * 0.66, VIEW_DIST * 0.97, length(p.xz - uFocus.xz));
  s.cover *= thin * edge;
  shade *= thin * edge;
  s.ink *= mix(1.0, 0.55, smoothstep(26.0, 100.0, depth)) * edge;
  grass *= edge;
  id = edge < 0.03 ? -1.0 : id;
  // The terrain's normal (N) for the ground, not the one groundSurf bent (Nd); under water, up.
  oLay = vec4(s.albedo, s.cover);
  oGbuf = vec4(octEncode(wet ? Nd : N), depth, id);
  oMark = vec4(shade, s.ink, grass, kind * KIND_OUT);
  oSheet = vec4(sheet, 0.0, 1.0);
}
`;

/** The whole picture at the far end of the depth, so that the depth test leaves only where nothing was drawn (SKY_FS). */
export const SKY_VS = glsl`
out vec2 vUv;
void main() {
  int id = int(gl_VertexID);
  vUv = vec2(float((id << 1) & 2), float(id & 2));
  gl_Position = vec4(vUv * 2.0 - 1.0, 1.0, 1.0);
}
`;

/**
 * Sky and sea, where no ground is (the ground pass draws the sea over its bed itself). It writes no depth, so the GPU skips what the ground hides before it is shaded; no prop
 * stands past the ground's edge, where this sea lies.
 */
export const SKY_FS = glsl`
in vec2 vUv;
layout(location = 0) out vec4 oSheet;
layout(location = 1) out vec4 oGbuf;
layout(location = 2) out vec4 oMark;
layout(location = 3) out vec4 oLay;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
#include <terrain-tex>
#include <sky>
#include <mesh-sea>

void main() {
  vec2 ndc = vUv * 2.0 - 1.0;
  vec3 ro = uCamPos;
  vec3 rd = normalize(uCamFwd + uCamRight * (ndc.x * uTanFov.x) + uCamUp * (ndc.y * uTanFov.y));
  vec2 oc = ro.xz - uFocus.xz;
  float qa = dot(rd.xz, rd.xz), qb = dot(oc, rd.xz), qc = dot(oc, oc) - VIEW_DIST * VIEW_DIST;
  float disc = qb * qb - qa * qc;
  float tMax = (qa > 1e-6 && disc > 0.0) ? min((-qb + sqrt(disc)) / qa, 420.0) : 420.0;
  float tw = (rd.y < -1e-4 && ro.y > SEA) ? (SEA - ro.y) / rd.y : 1e9;

  Surf s = newSurf();
  float depth, id, shade = 0.0, kind;
  vec2 sheet = vec2(8.0);
  if (tw >= tMax) {
    float skyInk;
    s.albedo = skyLay(rd, s.cover, skyInk);
    s.ink = skyInk;
    kind = 1.0;
    depth = 9000.0;
    id = -1.0;
  } else {
    vec3 p = ro + rd * tw;
    s.albedo = P_SLATE; s.cover = 0.7;
    seaSurf(rd, tw, p, s, shade, sheet, kind);
    depth = tw; id = 0.05;
    float thin = 1.0 - 0.42 * smoothstep(26.0, 100.0, depth);
    float edge = 1.0 - smoothstep(VIEW_DIST * 0.66, VIEW_DIST * 0.97, length(p.xz - uFocus.xz));
    s.cover *= thin * edge;
    shade *= thin * edge;
    id = edge < 0.03 ? -1.0 : id;
  }
  oLay = vec4(s.albedo, s.cover);
  oGbuf = vec4(octEncode(vec3(0.0, 1.0, 0.0)), depth, id);
  oMark = vec4(shade, s.ink, 0.0, kind * KIND_OUT);
  oSheet = vec4(sheet, 0.0, 1.0);
}
`;

/**
 * The shadow layer's props as meshes (P4b): the baked props' instances (mesh-props/pass.ts drawCasters) seen along the
 * sun, at rest, thickened by `uGrow` m so that a thin one (a frond, a rail) still covers a texel. Depth only.
 */
export const SHADOW_PROP_MESH_VS = glsl`
uniform vec4 uBO, uBX, uBY, uBZ;
uniform float uGrow;
#include <common>
#include <mesh-shadow>
#include <prop-vertex>
void main() {
  propInstance();
  vec3 q = propAt() + octDecode(aPush) * uGrow / iPosScale.w;
  gl_Position = lightClip(iPosScale.xyz + propTurn(q) * iPosScale.w, uBO, uBX, uBY, uBZ);
}
`;

/** The shadow layer's terrain: patches (unlifted) seen along the sun. Depth only. */
export const SHADOW_TERRAIN_VS = glsl`
#include <common>
#include <frame>
#include <terrain-tex>
#include <mesh-patch>
#include <mesh-shadow>
uniform vec4 uBO, uBX, uBY, uBZ;
void main() {
  float skirt;
  vec3 w = patchVertex(uCamPos, skirt);
  gl_Position = lightClip(w, uBO, uBX, uBY, uBZ);
}
`;

export const DEPTH_ONLY_FS = glsl`
void main() {}
`;
