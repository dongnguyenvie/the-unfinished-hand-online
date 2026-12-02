// Draws baked figures (issue 338) as instanced rigid part meshes into the entity target, in place of the raymarched
// figure. Debug only: the debug kit loads it (`__debug.meshFigures`), the raymarched path stays the default.
//
// The pass is the same for every archetype. A `FigureRig` (humanoid-rig.ts for the humanoid) says which parts a figure
// wears and where each one goes in the pose drawn; `covers` leaves every figure its rig refuses to the raymarched pass.
//
// - Placement: the vertex shader runs the rig's pose (the code the raymarched figure and the worn gear run, on the
//   same instance floats and the same `uTime` on twos) and its `placePart`. The parts are closed (the bake caps each
//   where it meets its neighbour inside the figure), so overlapping parts draw the SDF's union through the depth test.
//   The vertices are kept in figure space at rest; the parts' rest frames are constants of the program.
// - Shading: the fragment shader runs the rig's `entPose()` and `entSurf` at the posed point, then entities.js's
//   lighting, pencil lays, rank ink and rank rim, line for line.
// - Lines: entities.js draws its contour, second stroke and inner lines from how close a ray passes the figure
//   (`minD`). Here each vertex knows its surface's radius of curvature, the axis it bends least about and how round it
//   is (measured on the mesh at load), so a fragment of a hull pushed out of the surface knows how close its ray passes
//   that surface: the ray's distance from a short capsule round the centre of curvature, less the radius (a ball where
//   the surface is round, drawn out along its axis where it is a limb, a blade or a cord). The contour and the second stroke are the back of a hull pushed out by
//   1.85 w where no figure is drawn (stencil 0). The inner lines are the front of a hull pushed out by 0.6 w over a
//   figure (stencil 1), kept back in depth by the way entities.js's ray goes before it counts a line (it must leave
//   the near surface by 0.5 w more), so a surface just behind another draws none.
// - Four draws a run of parts: depth (marks the stencil), colour, inner lines, outline. The parts every figure wears
//   are one run; a look's own parts are runs of the figures that wear them.
// - Two levels of each part: a figure less than `level1Across` px across on the target draws the bake's level 1 (a
//   fifth of the triangles), and goes back to level 0 past a tenth more. Its curvature is level 0's, nearest vertex.
//   The cost of a crowd is its triangles, four times a frame (docs/performance.md).
//
// A frame allocates nothing: the instance floats and the part bins go into arrays that only grow, and up to the GPU
// through two float textures.
import { Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import { ARCHETYPES, BOSS_PENCIL, ELITE_PENCIL, INSTANCE_FLOATS, RANK_FLAG } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import { VERTEX_FLOATS } from '../gear/mesh';
import type { BakedModel } from './model';

/**
 * An archetype's parts and how to pose them, for `MeshFigurePass`. Its GLSL comes after the pass's declarations: the
 * instance's `ePose, eLook, eColA, eColB, eColC, eMove, eExtra, eSpare` (entities.js), `P_<part>` (each part's id),
 * `restO(part)` and `restB(part)` (the part's joint frame at rest: origin and basis, in figure space).
 */
export interface FigureRig {
  archetype: string;
  /** The part names, in id order. Parts every figure wears first: adjacent parts worn by the same figures share a draw. */
  parts: readonly string[];
  /**
   * Vertex GLSL: `void rigPose()` (the joints from the e* floats) and
   * `vec3 placePart(int part, vec3 p, inout vec3 n, inout vec3 o, float cord)`, which takes a vertex at rest (figure
   * space: position, normal, outline direction, the bake's cord float) to the pose.
   */
  vertexGlsl: string;
  /** Fragment GLSL: `void entPose()` and `void entSurf(vec3 p, float mat, inout Surf s)` (the archetype's own). */
  fragmentGlsl: string;
  /**
   * The ids of the parts a figure wears, or null to leave it to the raymarched pass. Called for every figure every
   * frame: return a cached array, so a look seen once allocates nothing.
   */
  partsOf(extra: number, spare: number, rank: number): readonly number[] | null;
}

/** How far a seam vertex sits behind its neighbour's surface, in figure units (its depth only). */
const SEAM_BIAS = 0.004;
/** The hulls, in raymarched contour widths `w`: the outline's reaches the second stroke's far end, the inner one's its ink. */
const OUTLINE_HULL = 1.85;
const INNER_HULL = 0.6;
/** The radius of curvature measured is kept in this range (figure units). */
const RHO_MIN = 0.006;
const RHO_MAX = 0.5;
/**
 * The pass's own vertex: position, normal, outline (figure space at rest), material slot, seam, part, the axis of the
 * surface's least curvature, radius, cord, and how round the surface is (least over largest curvature).
 */
const FLOATS = 18;
/** Texels of a figure in the instance texture, and the width of the bins' texture. */
const ROW = INSTANCE_FLOATS / 4;
const WHO_WIDTH = 1024;

const num = (v: number): string => v.toFixed(6);
const vec3At = (a: readonly number[], at: number): string =>
  `vec3(${num(a[at]!)}, ${num(a[at + 1]!)}, ${num(a[at + 2]!)})`;
const vec3Of = (c: readonly number[]): string => `vec3(${c.map((v) => v.toFixed(3)).join(', ')})`;

function vertexShader(rig: FigureRig, header: string, boundY: number, boundR: number): string {
  return glsl`
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec3 aOut;
layout(location = 3) in vec3 aInfo;
layout(location = 4) in vec3 aAxis;
layout(location = 5) in vec3 aRho;
uniform highp sampler2D uInst;
uniform highp sampler2D uWho;
uniform int uWhoBase;
uniform mat4 uViewProj;
uniform float uHull, uPixel, uFar;
out vec3 vWorld, vFig, vNormal, vCentre;
out float vSeam, vRho, vRound;
out vec4 vMatW;
flat out ivec4 vMats;
flat out vec4 vPosScale, vPose, vLook, vColA, vColB, vColC;
flat out float vLod;

#include <common>
#include <frame>

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${header}
${rig.vertexGlsl}

invariant gl_Position;

void main() {
  int k = uWhoBase + int(gl_InstanceID);
  int who = int(texelFetch(uWho, ivec2(k & ${WHO_WIDTH - 1}, k >> ${Math.log2(WHO_WIDTH)}), 0).r);
  vec4 iPosScale = texelFetch(uInst, ivec2(0, who), 0);
  vec4 iPose = texelFetch(uInst, ivec2(1, who), 0);
  vec4 iLook = texelFetch(uInst, ivec2(2, who), 0);
  vec4 iColA = texelFetch(uInst, ivec2(3, who), 0);
  vec4 iColB = texelFetch(uInst, ivec2(4, who), 0);
  vec4 iColC = texelFetch(uInst, ivec2(5, who), 0);
  ePose = vec4(iPose.yzw, iColA.w);
  eLook = iLook;
  eColA = iColA.rgb; eColB = iColB.rgb; eColC = iColC.rgb;
  eMove = iColA.w; eExtra = iColB.w; eSpare = iColC.w;
  rigPose();
  int slot = int(aInfo.x + 0.5);
  float seam = aInfo.y;
  int part = int(aInfo.z + 0.5);
  // A hull has no shading: its normal's place carries the axis of least curvature, which the part turns as a normal.
  vec3 nFig = uHull > 0.5 ? aAxis : aNormal, oFig = aOut;
  vec3 p = placePart(part, aPos, nFig, oFig, aRho.y);
  nFig = normalize(nFig);
  oFig = normalize(oFig);
  float rho = aRho.x;
  // The centre of the surface's curvature, for the fragment's distance of its ray from the surface.
  vCentre = p - oFig * rho;

  float scale = iPosScale.w;
  float c = cos(iPose.x), s = sin(iPose.x);
  mat2 back = transpose(mat2(c, -s, s, c));
  vec3 world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  float dist = length(world - uCamPos), gap = 0.0;
  if (uHull > 0.5) {
    // The raymarched contour's width (entities.js: w = max(OUTLINE_PX pix t, 0.03) in figure units, 1.35 times on a
    // boss). uHull 1: the outline's hull, 2: the inner lines'.
    float w = max(1.6 * uPixel * dist / (scale * scale), 0.03) * (floor(iLook.w / ${RANK_FLAG.toFixed(1)}) > 1.5 ? 1.35 : 1.0);
    bool inner = uHull > 1.5;
    p += oFig * w * (inner ? ${INNER_HULL.toFixed(2)} : ${OUTLINE_HULL.toFixed(2)});
    world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
    // The inner hull keeps the depth of the surface it was pushed out of (a surface seen at a grazing angle, a limb
    // pointing at the camera, puts the pushed-out point far nearer along the ray), and lies behind it by the way a ray
    // that passed the surface at its line goes before it is 0.5 w further from it, where entities.js counts the line:
    // about sqrt(rho w) beside a surface of radius rho, then 0.5 w.
    if (inner) gap = (sqrt(rho * w) + 0.5 * w) * scale;
    else dist = length(world - uCamPos);
  } else {
    // The raymarched figure takes a ray within half a pixel of its surface as a hit (entities.js: d < 0.5 pix t), so
    // its body is half a pixel fatter than the SDF: a far figure's line is thin.
    p += oFig * 0.5 * uPixel * dist / (scale * scale);
    world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
    dist = length(world - uCamPos);
  }
  vWorld = world;
  vFig = p;
  vRho = rho;
  vRound = aRho.z;
  vNormal = vec3(back * nFig.xz, nFig.y).xzy;
  vMatW = vec4(equal(ivec4(slot), ivec4(0, 1, 2, 3)));
  vMats = PART_MATS[part];
  vSeam = seam;
  vPosScale = iPosScale; vPose = iPose; vLook = iLook; vColA = iColA; vColB = iColB; vColC = iColC;
  // The sprite cache's level of detail (sprite-cache.ts measure): the figure's bound across on the target, in px.
  float bR = ${boundR.toFixed(2)} * scale * 1.1;
  float bD = max(length(iPosScale.xyz + vec3(0.0, ${boundY.toFixed(2)} * scale, 0.0) - uCamPos), bR * 1.01);
  float across = 2.0 * (bR * bD / sqrt(bD * bD - bR * bR) * 1.0824 * 1.03 + 0.02) / (bD * uPixel) + 2.0;
  vLod = clamp((across - 40.0) / 80.0, 0.0, 1.0);
  gl_Position = uViewProj * vec4(world, 1.0);
  // The depth the raymarched figures write (distance over far), a seam a little behind its neighbour.
  float depth = dist + seam * ${SEAM_BIAS.toFixed(3)} * scale + gap;
  gl_Position.z = (clamp(depth / uFar, 0.0, 0.9999) * 2.0 - 1.0) * gl_Position.w;
}
`;
}

function fragmentShader(rig: FigureRig, outline: number, again: number): string {
  return glsl`
in vec3 vWorld, vFig, vNormal, vCentre;
in float vSeam, vRho, vRound;
in vec4 vMatW;
flat in ivec4 vMats;
flat in vec4 vPosScale, vPose, vLook, vColA, vColB, vColC;
flat in float vLod;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
uniform float uPixel, uHull, uDepthOnly;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${rig.fragmentGlsl}

void main() {
  if (uDepthOnly > 0.5) {
    oColor = vec4(0.0);
    oAux = vec4(0.0);
    return;
  }
  // entities.js: the rank's pencil and the ink (a ranked monster keeps its own, hovered too).
  float flags = vLook.w;
  float rank = floor(flags / ${RANK_FLAG.toFixed(1)});
  bool boss = rank > 1.5;
  vec3 rankPencil = boss ? ${vec3Of(BOSS_PENCIL)} : ${vec3Of(ELITE_PENCIL)};
  bool hover = mod(flags, 4.0) >= 2.0;
  vec3 ink = hover ? P_VERMILION * 0.85 : INK_DARK;
  if (rank > 0.5) ink = mix(boss ? rankPencil * 0.8 : rankPencil * 0.62, ink, hover ? 0.5 : 0.0);
  float dist = length(vWorld - uCamPos);
  vec3 rdW = (vWorld - uCamPos) / dist;
  float scale = vPosScale.w;
  if (uHull > 0.5) {
    // A cap is inside the figure: it draws no line.
    if (vSeam > 0.999) discard;
    // How close the ray passes the surface (entities.js minD), in figure space.
    vec3 rd = rdW;
    rd.xz = rot2(vPose.x) * rd.xz;
    // The surface is a ball of radius rho round vCentre, drawn out along its axis (a limb, a blade, a cord) by how
    // little it bends that way: a short capsule, since a grazing ray passes a thin limb nearest well along it, but the
    // surface does not go on for ever.
    float w = max(1.6 * uPixel * dist / (scale * scale), 0.03) * (boss ? 1.35 : 1.0);
    vec3 axis = vNormal / max(length(vNormal), 1e-4);
    axis.xz = rot2(vPose.x) * axis.xz;
    float flat_ = 1.0 - vRound;
    vec3 toC = vCentre - vFig;
    vec3 mr = rd - axis * (dot(rd, axis) * flat_);
    // The ray's point nearest the axis (entities.js pe, which gives the pencil's pressure).
    vec3 pe = vFig + rd * (dot(toC - axis * (dot(toC, axis) * flat_), mr) / max(dot(mr, mr), 1e-6));
    vec3 q = pe - vCentre;
    float along = dot(q, axis);
    float past = max(abs(along) - flat_ * (vRho + 2.0 * w), 0.0);
    float minD = sqrt(max(dot(q, q) - along * along, 0.0) + past * past) - vRho;
    float press = mix(0.72, 1.0, vnoise(pe.xy * 5.0 + vLook.x * 31.0));
    float edge;
    if (uHull < 1.5) {
      float contour = smoothstep(w, w * 0.5, minD) * ${outline.toFixed(2)};
      float again = smoothstep(1.85 * w, 1.65 * w, minD) * smoothstep(1.2 * w, 1.35 * w, minD)
        * step(0.76, vnoise(pe.xy * 1.6 + vLook.x * 9.0)) * ${again.toFixed(2)};
      edge = max(contour * press, again);
    } else {
      edge = smoothstep(w * 0.6, w * 0.25, minD) * ${outline.toFixed(2)} * press;
    }
    if (edge < 0.004) discard;
    oColor = vec4(ink * edge, edge);
    oAux = vec4(dist, mod(flags, 2.0), edge, 1.0);
    return;
  }
  ePose = vec4(vPose.yzw, vColA.w); eLook = vLook;
  eColA = vColA.rgb; eColB = vColB.rgb; eColC = vColC.rgb;
  eMove = vColA.w; eExtra = vColB.w; eSpare = vColC.w;
  entPose();
  Surf s = newSurf();
  gPen = max(uPixel * dist / (scale * scale) * 1.5 * uPencil.w, 0.006);
  // The material: the slot of the largest weight (a triangle across two materials splits between them).
  vec4 mw = vMatW;
  int slot = mw.x >= max(mw.y, max(mw.z, mw.w)) ? 0 : mw.y >= max(mw.z, mw.w) ? 1 : mw.z >= mw.w ? 2 : 3;
  entSurf(vFig, float(vMats[slot]), s);
  vec3 N = normalize(vNormal);

  // entities.js, from here to the marks.
  float shade = max(smoothstep(0.2, -0.45, N.y) * 0.85, (1.0 - eLook.z) * 0.75) * s.occ;
  float pool = lightPool(vWorld, N);
  float lift = max(s.glow, eLook.y);
  vec3 pig = mix(s.albedo, nightPencil(s.albedo), uNight * (1.0 - max(pool, s.glow)) * 0.8);
  float cover = s.cover * (1.0 - 0.9 * lift);
  shade *= (1.0 - lift) * (1.0 - 0.5 * pool);
  float sheet = max(dot(vPosScale.xyz - uCamPos, uCamFwd), 0.5);
  vec3 rel = uCamPos + rdW * (sheet / dot(rdW, uCamFwd)) - vPosScale.xyz;
  vec2 boil = (hash22(vec2(uPencil.z, eLook.x * 91.0)) - 0.5) * 0.01;
  vec2 uv = vec2(dot(rel, uCamRight), dot(rel, uCamUp)) + vec2(eLook.x * 7.3, eLook.x * 3.1) + boil;
  vec2 lod = pencilLod(sheet);
  vec3 page = paperSheet(gl_FragCoord.xy);
  float m1 = mix(pencilLay(uv, lod, cover, s.soft, SLANT, eLook.x), step(0.02, cover), s.solid);
  vec3 col = layOn(page, pig, m1);
  // A small figure (vLod < 0.25) has only the hard shade lay of the two, as the raymarched one.
  float m2 = pencilLay(uv, lod, shade * 0.8, 0.0, SLANT - 0.105, eLook.x + 5.0);
  if (vLod >= 0.25) m2 = mix(m2, pencilLay(uv, lod, shade * 0.8, 1.0, SLANT - 0.105, eLook.x + 5.0), 0.5);
  m2 *= 1.0 - s.solid;
  col = shadeOn(col, shadowPencil(pig), m2);
  if (rank > 0.5) {
    float rim = 1.0 - smoothstep(0.25, boss ? 0.65 : 0.5, abs(dot(N, rdW)));
    col = mix(col, rankPencil, rim * (boss ? 0.7 : 0.5));
  }
  float marks = smoothstep(0.25, 0.5, s.ink) * 0.85;
  col = inkOn(col, ink, marks);
  oColor = vec4(col, 1.0);
  oAux = vec4(dist, mod(flags, 2.0), marks * 0.5, 1.0);
}
`;
}

/**
 * Level 1's curvature (floats 12 to 15 and 17) from level 0's: each vertex takes its nearest level 0 vertex's. Fitted
 * on level 1's own coarse rings the radii came out larger, and the outline drew heavier (docs/decisions.md). Seam
 * vertices keep what `curvature` gave them. Runs once at load.
 */
function curvatureFrom(v: Float32Array, from: number, fromEnd: number, to: number, toEnd: number): void {
  // Level 0's surface vertices sorted by x: the search walks out from the query's x until x alone is farther.
  const order: number[] = [];
  for (let j = from; j < fromEnd; j++) if (v[j * FLOATS + 10]! <= 0.5) order.push(j);
  if (!order.length) return;
  order.sort((p, q) => v[p * FLOATS]! - v[q * FLOATS]!);
  const xs = Float64Array.from(order, (j) => v[j * FLOATS]!);
  for (let i = to; i < toEnd; i++) {
    const o = i * FLOATS;
    if (v[o + 10]! > 0.5) continue;
    const x = v[o]!;
    let lo = 0;
    let hi = xs.length;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (xs[mid]! < x) lo = mid + 1;
      else hi = mid;
    }
    let best = -1;
    let bestD = Infinity;
    for (let step = -1; step <= 1; step += 2) {
      for (let k = step < 0 ? lo - 1 : lo; k >= 0 && k < xs.length; k += step) {
        const dx = xs[k]! - x;
        if (dx * dx >= bestD) break;
        const p = order[k]! * FLOATS;
        const dy = v[p + 1]! - v[o + 1]!;
        const dz = v[p + 2]! - v[o + 2]!;
        const d = dx * dx + dy * dy + dz * dz;
        if (d < bestD) {
          bestD = d;
          best = p;
        }
      }
    }
    for (const k of [12, 13, 14, 15, 17]) v[o + k] = v[best + k]!;
  }
}

/**
 * Each vertex's radius of curvature, into float 15 of the vertices `first` to `first + count` (its least curvature's
 * axis into 12 to 14, its least over its largest curvature into 17; see the comments below): the surface's largest
 * curvature, from a quadric fitted to the vertex's neighbours two edges away (height over its tangent plane against
 * x², xy, y², x, y; the linear terms take up the error of the bake's outline direction, which is noisy at this scale and
 * made the edge-wise estimates read radii a quarter too small). Caps are left out: they are inside the figure and fold
 * sharply where they meet the surface. Runs once at load.
 */
function curvature(v: Float32Array, first: number, count: number, indices: ArrayLike<number>): void {
  const isCap = (i: number): boolean => v[(first + i) * FLOATS + 10]! > 0.5;
  // The neighbours of each vertex, as a compressed list.
  const deg = new Int32Array(count + 1);
  for (let t = 0; t < indices.length; t++) deg[indices[t]! + 1] = deg[indices[t]! + 1]! + 2;
  for (let i = 0; i < count; i++) deg[i + 1] = deg[i + 1]! + deg[i]!;
  const fill = deg.slice(0, count);
  const nb = new Int32Array(deg[count]!);
  for (let t = 0; t < indices.length; t += 3) {
    for (let k = 0; k < 3; k++) {
      const a = indices[t + k]!;
      const b = indices[t + ((k + 1) % 3)]!;
      nb[fill[a]!] = b;
      fill[a] = fill[a]! + 1;
      nb[fill[b]!] = a;
      fill[b] = fill[b]! + 1;
    }
  }
  const stamp = new Int32Array(count).fill(-1);
  const grid = triGrid(v, first, count, indices);
  // The part's long direction (power iteration on its spread): the axes are turned to agree with it, since the
  // rasterizer blends them across a triangle and an axis and its reverse would cancel.
  let cx = 0;
  let cy = 0;
  let cz = 0;
  for (let i = 0; i < count; i++) {
    const o = (first + i) * FLOATS;
    cx += v[o]!;
    cy += v[o + 1]!;
    cz += v[o + 2]!;
  }
  cx /= count;
  cy /= count;
  cz /= count;
  let sxx = 0;
  let sxy = 0;
  let sxz = 0;
  let syy = 0;
  let syz = 0;
  let szz = 0;
  for (let i = 0; i < count; i++) {
    const o = (first + i) * FLOATS;
    const x = v[o]! - cx;
    const y = v[o + 1]! - cy;
    const z = v[o + 2]! - cz;
    sxx += x * x;
    sxy += x * y;
    sxz += x * z;
    syy += y * y;
    syz += y * z;
    szz += z * z;
  }
  let lx = 0.3;
  let ly = 0.9;
  let lz = 0.2;
  for (let it = 0; it < 24; it++) {
    const px = sxx * lx + sxy * ly + sxz * lz;
    const py = sxy * lx + syy * ly + syz * lz;
    const pz = sxz * lx + syz * ly + szz * lz;
    const pl = Math.hypot(px, py, pz) || 1;
    lx = px / pl;
    ly = py / pl;
    lz = pz / pl;
  }
  const ring: number[] = [];
  const m = new Float64Array(30);
  const f = new Float64Array(5);
  for (let i = 0; i < count; i++) {
    const at = (first + i) * FLOATS;
    // Unmeasured: a ball (no axis).
    v[at + 13] = 1;
    v[at + 15] = RHO_MAX;
    v[at + 17] = 1;
    if (isCap(i)) continue;
    ring.length = 0;
    ring.push(i);
    stamp[i] = i;
    for (let r = 0, from = 0; r < 2; r++) {
      const to = ring.length;
      for (let q = from; q < to; q++) {
        const c = ring[q]!;
        for (let e = deg[c]!; e < deg[c + 1]!; e++) {
          const j = nb[e]!;
          if (stamp[j] === i || isCap(j)) continue;
          stamp[j] = i;
          ring.push(j);
        }
      }
      from = to;
    }
    if (ring.length < 6) continue;
    const nx = v[at + 6]!;
    const ny = v[at + 7]!;
    const nz = v[at + 8]!;
    let ux = nz;
    let uy = 0;
    let uz = -nx;
    if (Math.abs(nx) < 0.6) {
      ux = 0;
      uy = -nz;
      uz = ny;
    }
    const ul = Math.hypot(ux, uy, uz);
    ux /= ul;
    uy /= ul;
    uz /= ul;
    const vx = ny * uz - nz * uy;
    const vy = nz * ux - nx * uz;
    const vz = nx * uy - ny * ux;
    m.fill(0);
    for (let q = 1; q < ring.length; q++) {
      const o = (first + ring[q]!) * FLOATS;
      const dx = v[o]! - v[at]!;
      const dy = v[o + 1]! - v[at + 1]!;
      const dz = v[o + 2]! - v[at + 2]!;
      const x = dx * ux + dy * uy + dz * uz;
      const y = dx * vx + dy * vy + dz * vz;
      const h = dx * nx + dy * ny + dz * nz;
      f[0] = x * x;
      f[1] = x * y;
      f[2] = y * y;
      f[3] = x;
      f[4] = y;
      for (let r = 0; r < 5; r++) {
        for (let c = 0; c < 5; c++) m[r * 6 + c] = m[r * 6 + c]! + f[r]! * f[c]!;
        m[r * 6 + 5] = m[r * 6 + 5]! + f[r]! * h;
      }
    }
    if (!solve5(m)) continue;
    // The curvature of the convex side: the height falls away from the tangent plane.
    const a = (-2 * m[5]!) / m[0]!;
    const b = -m[11]! / m[7]!;
    const c = (-2 * m[17]!) / m[14]!;
    const k = (a + c) / 2 + Math.hypot((a - c) / 2, b);
    // No more than half the part's depth under the vertex (the medial ball): a flat or hollow side is not a large
    // ball, which would put a ray well clear of the figure on its line. The depth is along the fitted normal.
    let gx = nx - (m[23]! / m[21]!) * ux - (m[29]! / m[28]!) * vx;
    let gy = ny - (m[23]! / m[21]!) * uy - (m[29]! / m[28]!) * vy;
    let gz = nz - (m[23]! / m[21]!) * uz - (m[29]! / m[28]!) * vz;
    const gl = Math.hypot(gx, gy, gz);
    gx /= gl;
    gy /= gl;
    gz /= gl;
    const bend = Math.min(1 / Math.max(k, 1e-6), RHO_MAX);
    const half = depthUnder(v, first, i, -gx, -gy, -gz, 2 * bend, indices, grid) * 0.5;
    v[at + 15] = Math.max(Math.min(bend, half), RHO_MIN);
    // The axis of least curvature (across the largest's eigenvector, in the tangent plane), and how round: a ball
    // where the depth, well under the curvature's radius, sets it (a flat side; a thin blade's depth is about its
    // radius and keeps its axis).
    const k2 = a + c - k;
    let ex = b;
    let ey = k - a;
    if (Math.abs(ex) + Math.abs(ey) < 1e-9) {
      ex = k - c;
      ey = b;
    }
    if (Math.abs(ex) + Math.abs(ey) < 1e-9) {
      ex = 1;
      ey = 0;
    }
    const ax = -ey * ux + ex * vx;
    const ay = -ey * uy + ex * vy;
    const az = -ey * uz + ex * vz;
    const al = (ax * lx + ay * ly + az * lz < 0 ? -1 : 1) / Math.hypot(ax, ay, az);
    v[at + 12] = ax * al;
    v[at + 13] = ay * al;
    v[at + 14] = az * al;
    v[at + 17] = half < 0.7 * bend ? 1 : Math.min(Math.max(k2 / Math.max(k, 1e-6), 0), 1);
  }
}

/** A part's triangles in a uniform grid, for `depthUnder`. */
interface TriGrid {
  lo: Float64Array;
  cell: number;
  dims: Int32Array;
  start: Int32Array;
  list: Int32Array;
  cellSeen: Int32Array;
  triSeen: Int32Array;
}

function triGrid(v: Float32Array, first: number, count: number, indices: ArrayLike<number>): TriGrid {
  const lo = new Float64Array([Infinity, Infinity, Infinity]);
  const hi = new Float64Array([-Infinity, -Infinity, -Infinity]);
  for (let i = 0; i < count; i++) {
    for (let k = 0; k < 3; k++) {
      const x = v[(first + i) * FLOATS + k]!;
      if (x < lo[k]!) lo[k] = x;
      if (x > hi[k]!) hi[k] = x;
    }
  }
  const cell = Math.max(Math.max(hi[0]! - lo[0]!, hi[1]! - lo[1]!, hi[2]! - lo[2]!) / 24, 0.01);
  const dims = new Int32Array(3);
  for (let k = 0; k < 3; k++) dims[k] = Math.floor((hi[k]! - lo[k]!) / cell) + 1;
  const cells = dims[0]! * dims[1]! * dims[2]!;
  const start = new Int32Array(cells + 1);
  const tris = indices.length / 3;
  // Each triangle in every cell its bounds touch: counted, then placed.
  const each = (t: number, put: (c: number) => void): void => {
    const b0 = new Int32Array(3);
    const b1 = new Int32Array(3);
    for (let k = 0; k < 3; k++) {
      let mn = Infinity;
      let mx = -Infinity;
      for (let j = 0; j < 3; j++) {
        const x = v[(first + indices[t * 3 + j]!) * FLOATS + k]!;
        mn = Math.min(mn, x);
        mx = Math.max(mx, x);
      }
      b0[k] = Math.floor((mn - lo[k]!) / cell);
      b1[k] = Math.floor((mx - lo[k]!) / cell);
    }
    for (let z = b0[2]!; z <= b1[2]!; z++)
      for (let y = b0[1]!; y <= b1[1]!; y++)
        for (let x = b0[0]!; x <= b1[0]!; x++) put((z * dims[1]! + y) * dims[0]! + x);
  };
  for (let t = 0; t < tris; t++) each(t, (c) => (start[c + 1] = start[c + 1]! + 1));
  for (let c = 0; c < cells; c++) start[c + 1] = start[c + 1]! + start[c]!;
  const fill = start.slice(0, cells);
  const list = new Int32Array(start[cells]!);
  for (let t = 0; t < tris; t++)
    each(t, (c) => {
      list[fill[c]!] = t;
      fill[c] = fill[c]! + 1;
    });
  return {
    lo,
    cell,
    dims,
    start,
    list,
    cellSeen: new Int32Array(cells).fill(-1),
    triSeen: new Int32Array(tris).fill(-1),
  };
}

/**
 * How far a ray from vertex `i` along `(dx, dy, dz)` goes before it meets its part's surface again, looked for up to
 * `reach` (Infinity: not within it). The ray is sampled at half cells, so a triangle it only grazes at a cell's corner
 * can be missed: the depth is then too large, which leaves the radius to the curvature.
 */
function depthUnder(
  v: Float32Array,
  first: number,
  i: number,
  dx: number,
  dy: number,
  dz: number,
  reach: number,
  indices: ArrayLike<number>,
  g: TriGrid,
): number {
  const o = (first + i) * FLOATS;
  const ox = v[o]!;
  const oy = v[o + 1]!;
  const oz = v[o + 2]!;
  let best = Infinity;
  const step = g.cell * 0.5;
  for (let s = 0; s <= reach + step && s < best + g.cell; s += step) {
    const cx = Math.floor((ox + dx * s - g.lo[0]!) / g.cell);
    const cy = Math.floor((oy + dy * s - g.lo[1]!) / g.cell);
    const cz = Math.floor((oz + dz * s - g.lo[2]!) / g.cell);
    if (cx < 0 || cy < 0 || cz < 0 || cx >= g.dims[0]! || cy >= g.dims[1]! || cz >= g.dims[2]!) break;
    const c = (cz * g.dims[1]! + cy) * g.dims[0]! + cx;
    if (g.cellSeen[c] === i) continue;
    g.cellSeen[c] = i;
    for (let e = g.start[c]!; e < g.start[c + 1]!; e++) {
      const t = g.list[e]!;
      if (g.triSeen[t] === i) continue;
      g.triSeen[t] = i;
      const a = indices[t * 3]!;
      const b = indices[t * 3 + 1]!;
      const cc = indices[t * 3 + 2]!;
      if (a === i || b === i || cc === i) continue;
      const pa = (first + a) * FLOATS;
      const pb = (first + b) * FLOATS;
      const pc = (first + cc) * FLOATS;
      const e1x = v[pb]! - v[pa]!;
      const e1y = v[pb + 1]! - v[pa + 1]!;
      const e1z = v[pb + 2]! - v[pa + 2]!;
      const e2x = v[pc]! - v[pa]!;
      const e2y = v[pc + 1]! - v[pa + 1]!;
      const e2z = v[pc + 2]! - v[pa + 2]!;
      const px = dy * e2z - dz * e2y;
      const py = dz * e2x - dx * e2z;
      const pz = dx * e2y - dy * e2x;
      const det = e1x * px + e1y * py + e1z * pz;
      if (Math.abs(det) < 1e-12) continue;
      const inv = 1 / det;
      const sx = ox - v[pa]!;
      const sy = oy - v[pa + 1]!;
      const sz = oz - v[pa + 2]!;
      const u = (sx * px + sy * py + sz * pz) * inv;
      if (u < 0 || u > 1) continue;
      const qx = sy * e1z - sz * e1y;
      const qy = sz * e1x - sx * e1z;
      const qz = sx * e1y - sy * e1x;
      const w = (dx * qx + dy * qy + dz * qz) * inv;
      if (w < 0 || u + w > 1) continue;
      const d = (e2x * qx + e2y * qy + e2z * qz) * inv;
      if (d > 1e-3 && d < best) best = d;
    }
  }
  return best;
}

/** Gauss-Jordan on a 5 x 6 augmented matrix, in place: false if it is singular. */
function solve5(m: Float64Array): boolean {
  for (let c = 0; c < 5; c++) {
    let p = c;
    for (let r = c + 1; r < 5; r++) if (Math.abs(m[r * 6 + c]!) > Math.abs(m[p * 6 + c]!)) p = r;
    if (Math.abs(m[p * 6 + c]!) < 1e-14) return false;
    if (p !== c) {
      for (let k = 0; k < 6; k++) {
        const t = m[c * 6 + k]!;
        m[c * 6 + k] = m[p * 6 + k]!;
        m[p * 6 + k] = t;
      }
    }
    for (let r = 0; r < 5; r++) {
      if (r === c) continue;
      const g = m[r * 6 + c]! / m[c * 6 + c]!;
      for (let k = c; k < 6; k++) m[r * 6 + k] = m[r * 6 + k]! - g * m[c * 6 + k]!;
    }
  }
  return true;
}

type Frame = {
  camera: { viewProj: Float32Array; tan: ArrayLike<number>; pos: ArrayLike<number> };
  far: number;
  timeTwos: number;
};
type ApplyFrame = (program: Program) => void;

/** A mesh path for some figures in place of the raymarched pass (PencilView.useMeshFigures). */
export interface MeshFigures {
  /**
   * Whether this pass draws a figure of `archetype` with kit `extra`, humanoid `spare` bits and monster `rank`. The
   * next `add()` is that figure's.
   */
  covers(archetype: string, extra: number, spare: number, rank: number): boolean;
  /** Forgets last frame's figures. */
  begin(): void;
  /**
   * Room for the figure `covers` last said yes to: its instance floats go at the returned offset of `data`. `owner`
   * (the PencilEntity) keeps the figure's level between frames.
   */
  add(owner: { meshLevel: number }): number;
  readonly data: Float32Array;
  readonly count: number;
  draw(gl: WebGL2RenderingContext, frame: Frame, applyFrame: ApplyFrame, targetHeight: number): void;
}

export class MeshFigurePass implements MeshFigures {
  private readonly program: Program;
  private readonly rig: FigureRig;
  private readonly vao: WebGLVertexArrayObject;
  private readonly indexType: number;
  private readonly indexBytes: number;
  /** Each part's first index and index count in the merged mesh. */
  private readonly partFirst: Int32Array;
  private readonly partCount: Int32Array;
  private readonly instTex: WebGLTexture;
  private readonly whoTex: WebGLTexture;
  private instRows = 0;
  private whoRows = 0;
  /** The parts each figure of the frame wears; the bins: per part, the figures wearing it (in `who` from `binAt`). */
  private readonly wears: (readonly number[])[] = [];
  /** Each figure of the frame's own record of its level (PencilEntity.meshLevel), for the hysteresis. */
  private readonly owners: { meshLevel: number }[] = [];
  private last: readonly number[] | null = null;
  private who = new Float32Array(WHO_WIDTH);
  private readonly binAt: Int32Array;
  private readonly binCount: Int32Array;
  /** The frame's runs of parts: index byte offset, index count, first bin entry, figures. */
  private readonly runOffset: Int32Array;
  private readonly runCount: Int32Array;
  private readonly runBase: Int32Array;
  private readonly runFigures: Int32Array;
  private runs = 0;
  private readonly far = new Float32Array(1);
  private readonly pixel = new Float32Array(1);
  private readonly time = new Float32Array(1);
  private linked = false;
  data = new Float32Array(INSTANCE_FLOATS * 16);
  count = 0;
  /**
   * A figure whose bound is less than this many px across on the target draws level 1. Level 1's p99 error is about
   * 8 mm of a bound 2.4 across, so 300 px keeps it within a pixel. 0: level 0 always. A figure at level 1 goes back to
   * level 0 only past a tenth more (the hysteresis), so a camera shake at the limit does not flicker.
   */
  level1Across = 300;
  private level = new Uint8Array(16);
  private readonly boundR: number;
  private readonly boundY: number;
  /**
   * Level 0's mesh (vertices, triangles, seam vertices, parts) and level 1's, and of the last frame: the draw calls, the
   * figures at level 1 and the triangles drawn (each of the four draws).
   */
  readonly stats: {
    vertices: number;
    triangles: number;
    vertices1: number;
    triangles1: number;
    seam: number;
    parts: number;
    draws: number;
    level1: number;
    drawn: number;
  };

  /** Uploads the rig's parts at levels 0 and 1 from `models` as one mesh and starts compiling the program. */
  constructor(gl: WebGL2RenderingContext, rig: FigureRig, models: readonly BakedModel[]) {
    this.rig = rig;
    const n = rig.parts.length;
    // Level 0's parts in rig order, then level 1's: part q of level l is mesh part q + l n.
    const parts = [0, 1].flatMap((level) => {
      const byName = new Map(
        models.flatMap((m) => m.parts.filter((p) => p.lod === level).map((p) => [p.name, p] as const)),
      );
      return rig.parts.map((name) => {
        const p = byName.get(name);
        if (!p) throw new Error(`no baked part ${name} level ${level} for the ${rig.archetype} rig`);
        return p;
      });
    });
    let vertexCount = 0;
    let indexCount = 0;
    for (const p of parts) {
      vertexCount += p.vertices.length / VERTEX_FLOATS;
      indexCount += p.indices.length;
    }
    const v = new Float32Array(vertexCount * FLOATS);
    const wide = vertexCount > 0xffff;
    const indices = wide ? new Uint32Array(indexCount) : new Uint16Array(indexCount);
    this.partFirst = new Int32Array(2 * n);
    this.partCount = new Int32Array(2 * n);
    // The rest frames (one for the parts on one joint), and each part's materials (up to four slots, both levels').
    const frames: number[][] = [];
    const partFrame: number[] = [];
    const partMats: number[][] = rig.parts.map(() => []);
    let vertices0 = 0;
    let indices0 = 0;
    let base = 0;
    let at = 0;
    let seam = 0;
    const partBase = new Int32Array(2 * n + 1);
    parts.forEach((p, at2) => {
      const part = at2 % n;
      if (at2 === n) {
        vertices0 = base;
        indices0 = at;
      }
      const frame = [...p.origin, ...p.basis];
      let f = frames.findIndex((x) => x.every((y, i) => Math.abs(y - frame[i]!) < 1e-6));
      if (f < 0) f = frames.push(frame) - 1;
      if (at2 < n) partFrame.push(f);
      else if (f !== partFrame[part]) throw new Error(`baked part ${p.name}: level 1 has another rest frame`);
      const mats = partMats[part]!;
      const o = p.origin;
      const b = p.basis;
      const count = p.vertices.length / VERTEX_FLOATS;
      for (let i = 0; i < count; i++) {
        const src = i * VERTEX_FLOATS;
        const dst = (base + i) * FLOATS;
        // To figure space at rest: origin + basis local (the basis is column-major) for the position; basis local
        // for the normal and the outline direction.
        for (let a = 0; a < 3; a++) {
          const x = p.vertices[src + a * 3]!;
          const y = p.vertices[src + a * 3 + 1]!;
          const z = p.vertices[src + a * 3 + 2]!;
          for (let r = 0; r < 3; r++) {
            v[dst + a * 3 + r] = (a === 0 ? o[r]! : 0) + b[r]! * x + b[3 + r]! * y + b[6 + r]! * z;
          }
        }
        const mat = p.vertices[src + 9]!;
        let slot = mats.indexOf(mat);
        if (slot < 0) slot = mats.push(mat) - 1;
        if (slot > 3) throw new Error(`baked part ${p.name} has more than four materials`);
        // A seam (cap) vertex was given its mesh normal as its outline direction (the bake): the two are equal.
        const isSeam =
          p.vertices[src + 3] === p.vertices[src + 6] &&
          p.vertices[src + 4] === p.vertices[src + 7] &&
          p.vertices[src + 5] === p.vertices[src + 8];
        v[dst + 9] = slot;
        v[dst + 10] = isSeam ? 1 : 0;
        v[dst + 11] = part;
        v[dst + 16] = p.vertices[src + 11]!;
        seam += isSeam ? 1 : 0;
      }
      for (let i = 0; i < p.indices.length; i++) indices[at + i] = p.indices[i]! + base;
      curvature(v, base, count, p.indices);
      partBase[at2] = base;
      this.partFirst[at2] = at;
      this.partCount[at2] = p.indices.length;
      base += count;
      at += p.indices.length;
    });
    partBase[2 * n] = base;
    for (let q = 0; q < n; q++)
      curvatureFrom(v, partBase[q]!, partBase[q + 1]!, partBase[n + q]!, partBase[n + q + 1]!);
    for (const mats of partMats) while (mats.length < 4) mats.push(mats[0] ?? 0);
    this.stats = {
      vertices: vertices0,
      triangles: indices0 / 3,
      vertices1: vertexCount - vertices0,
      triangles1: (indexCount - indices0) / 3,
      seam,
      parts: n,
      draws: 0,
      level1: 0,
      drawn: 0,
    };
    this.indexType = wide ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT;
    this.indexBytes = wide ? 4 : 2;
    this.binAt = new Int32Array(2 * n);
    this.binCount = new Int32Array(2 * n);
    this.runOffset = new Int32Array(2 * n);
    this.runCount = new Int32Array(2 * n);
    this.runBase = new Int32Array(2 * n);
    this.runFigures = new Int32Array(2 * n);

    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, v, gl.STATIC_DRAW);
    for (let i = 0; i < 6; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, FLOATS * 4, i * 12);
    }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    this.vao = vao;
    const texture = (): WebGLTexture => {
      const t = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      return t;
    };
    this.instTex = texture();
    this.whoTex = texture();

    const header = [
      ...rig.parts.map((name, i) => `const int P_${name} = ${i};`),
      `const vec3 REST_O[${frames.length}] = vec3[${frames.length}](${frames.map((f) => vec3At(f, 0)).join(', ')});`,
      `const mat3 REST_B[${frames.length}] = mat3[${frames.length}](${frames
        .map((f) => `mat3(${vec3At(f, 3)}, ${vec3At(f, 6)}, ${vec3At(f, 9)})`)
        .join(', ')});`,
      `const int PART_FRAME[${n}] = int[${n}](${partFrame.join(', ')});`,
      `const ivec4 PART_MATS[${n}] = ivec4[${n}](${partMats.map((m) => `ivec4(${m.join(', ')})`).join(', ')});`,
      'vec3 restO(int part) { return REST_O[PART_FRAME[part]]; }',
      'mat3 restB(int part) { return REST_B[PART_FRAME[part]]; }',
    ].join('\n');
    const def = ARCHETYPES.get(rig.archetype) as { boundY: number; boundR: number; outline?: number; again?: number };
    this.boundR = def.boundR;
    this.boundY = def.boundY;
    this.program = new Program(
      gl,
      'mesh-figure:' + rig.archetype,
      vertexShader(rig, header, def.boundY, def.boundR),
      fragmentShader(rig, def.outline ?? 1, def.again ?? 0.3),
    );
  }

  /** The program, for its first draw ahead of time (renderer.js warmExtra, issue 168). */
  warm(): Program {
    return this.program;
  }

  covers(archetype: string, extra: number, spare: number, rank: number): boolean {
    if (!this.linked || archetype !== this.rig.archetype) return false;
    this.last = this.rig.partsOf(extra, spare, rank);
    return this.last !== null;
  }

  begin(): void {
    this.count = 0;
    this.ready();
  }

  /** Whether the program has linked (in the background); until then every figure stays raymarched. */
  ready(): boolean {
    return (this.linked ||= this.program.poll());
  }

  add(owner: { meshLevel: number }): number {
    if ((this.count + 1) * INSTANCE_FLOATS > this.data.length) {
      const bigger = new Float32Array(this.data.length * 2);
      bigger.set(this.data);
      this.data = bigger;
    }
    if (this.count >= this.level.length) this.level = new Uint8Array(this.level.length * 2);
    this.wears[this.count] = this.last!;
    this.owners[this.count] = owner;
    return this.count++ * INSTANCE_FLOATS;
  }

  /**
   * Sorts the frame's figures into per-part bins (a part at level 1 is its own bin), and the parts into runs: adjacent
   * parts worn by the same figures.
   */
  private bin(): number {
    const n = this.rig.parts.length;
    const n2 = 2 * n;
    const counts = this.binCount;
    const at = this.binAt;
    const level = this.level;
    counts.fill(0);
    let total = 0;
    for (let f = 0; f < this.count; f++) {
      const parts = this.wears[f]!;
      const off = level[f]! * n;
      for (let i = 0; i < parts.length; i++) {
        const q = parts[i]! + off;
        counts[q] = counts[q]! + 1;
      }
      total += parts.length;
    }
    if (total > this.who.length) this.who = new Float32Array(Math.ceil((total * 2) / WHO_WIDTH) * WHO_WIDTH);
    let sum = 0;
    for (let q = 0; q < n2; q++) {
      at[q] = sum;
      sum += counts[q]!;
    }
    // Each bin in figure order: binAt walks each bin to its end, then goes back to its start.
    for (let f = 0; f < this.count; f++) {
      const parts = this.wears[f]!;
      const off = level[f]! * n;
      for (let i = 0; i < parts.length; i++) {
        const q = parts[i]! + off;
        this.who[at[q]!] = f;
        at[q] = at[q]! + 1;
      }
    }
    for (let q = 0; q < n2; q++) at[q] = at[q]! - counts[q]!;
    let runs = 0;
    let drawn = 0;
    for (let q = 0; q < n2;) {
      const c = counts[q]!;
      if (!c) {
        q++;
        continue;
      }
      let e = q + 1;
      while (e < n2 && counts[e] === c && this.sameBin(at[q]!, at[e]!, c)) e++;
      this.runOffset[runs] = this.partFirst[q]! * this.indexBytes;
      this.runCount[runs] = this.partFirst[e - 1]! + this.partCount[e - 1]! - this.partFirst[q]!;
      this.runBase[runs] = at[q]!;
      this.runFigures[runs] = c;
      drawn += (this.runCount[runs]! / 3) * c;
      runs++;
      q = e;
    }
    this.runs = runs;
    this.stats.drawn = drawn;
    return total;
  }

  private sameBin(a: number, b: number, count: number): boolean {
    for (let i = 0; i < count; i++) if (this.who[a + i] !== this.who[b + i]) return false;
    return true;
  }

  private upload(gl: WebGL2RenderingContext, total: number): void {
    gl.bindTexture(gl.TEXTURE_2D, this.instTex);
    if (this.count > this.instRows) {
      this.instRows = this.data.length / INSTANCE_FLOATS;
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, ROW, this.instRows, 0, gl.RGBA, gl.FLOAT, null);
    }
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, ROW, this.count, gl.RGBA, gl.FLOAT, this.data);
    gl.bindTexture(gl.TEXTURE_2D, this.whoTex);
    const rows = Math.ceil(total / WHO_WIDTH);
    if (rows > this.whoRows) {
      this.whoRows = this.who.length / WHO_WIDTH;
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.R32F, WHO_WIDTH, this.whoRows, 0, gl.RED, gl.FLOAT, null);
    }
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, WHO_WIDTH, rows, gl.RED, gl.FLOAT, this.who);
  }

  private drawRuns(gl: WebGL2RenderingContext, p: Program): void {
    for (let r = 0; r < this.runs; r++) {
      p.set('uWhoBase', this.runBase[r]!);
      gl.drawElementsInstanced(
        gl.TRIANGLES,
        this.runCount[r]!,
        this.indexType,
        this.runOffset[r]!,
        this.runFigures[r]!,
      );
    }
  }

  /**
   * Each figure's level: its bound across on the target in px, as the vertex shader's `vLod` and the sprite cache
   * measure it, against `level1Across` (and a tenth more for one at level 1 already).
   */
  private levels(cam: ArrayLike<number>, pixel: number): void {
    const data = this.data;
    const limit = this.level1Across;
    let ones = 0;
    for (let f = 0; f < this.count; f++) {
      const o = f * INSTANCE_FLOATS;
      const scale = data[o + 3]!;
      const bR = this.boundR * scale * 1.1;
      const dx = data[o]! - cam[0]!;
      const dy = data[o + 1]! + this.boundY * scale - cam[1]!;
      const dz = data[o + 2]! - cam[2]!;
      const bD = Math.max(Math.sqrt(dx * dx + dy * dy + dz * dz), bR * 1.01);
      const across = (2 * (((bR * bD) / Math.sqrt(bD * bD - bR * bR)) * 1.0824 * 1.03 + 0.02)) / (bD * pixel) + 2;
      // Hysteresis: back to level 0 only past a tenth more, so a figure at the limit (a camera shake) does not flicker.
      const owner = this.owners[f]!;
      const one = across < (owner.meshLevel ? limit * 1.1 : limit) ? 1 : 0;
      owner.meshLevel = one;
      this.level[f] = one;
      ones += one;
    }
    this.stats.level1 = ones;
  }

  /** Called by the entity pass with its target bound (depth and stencil cleared), depth test and blending on. */
  draw(gl: WebGL2RenderingContext, frame: Frame, applyFrame: ApplyFrame, targetHeight: number): void {
    if (!this.count) return;
    this.pixel[0] = (2 * (frame.camera.tan[1] as number)) / targetHeight;
    this.levels(frame.camera.pos, this.pixel[0]);
    const total = this.bin();
    this.upload(gl, total);
    this.stats.draws = this.runs * 4;
    const p = this.program.use();
    applyFrame(p);
    this.far[0] = frame.far;
    // The figures' time on twos (EntityPass.drawInstances), not the frame's.
    this.time[0] = frame.timeTwos;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    p.tex('uInst', this.instTex).tex('uWho', this.whoTex);
    gl.bindVertexArray(this.vao);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.enable(gl.STENCIL_TEST);
    gl.stencilMask(0xff);
    // Depth first, so the pencil shading runs once a pixel (gear/pass.ts); it marks the figures' pixels (stencil 1).
    gl.colorMask(false, false, false, false);
    gl.stencilFunc(gl.ALWAYS, 1, 0xff);
    gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE);
    p.set('uHull', 0).set('uDepthOnly', 1);
    this.drawRuns(gl, p);
    gl.colorMask(true, true, true, true);
    gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    p.set('uDepthOnly', 0);
    this.drawRuns(gl, p);
    // The inner lines: the front of the thin hull over a figure, where a surface lies far enough behind it. It writes
    // depth, so two parts' lines at one pixel ink it once.
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.stencilFunc(gl.EQUAL, 1, 0xff);
    p.set('uHull', 2);
    this.drawRuns(gl, p);
    // The outline and its second stroke: the back of the wide hull, where no mesh figure is (a raymarched figure in
    // front hides it by depth).
    gl.cullFace(gl.FRONT);
    gl.stencilFunc(gl.EQUAL, 0, 0xff);
    p.set('uHull', 1);
    this.drawRuns(gl, p);
    gl.disable(gl.STENCIL_TEST);
    gl.disable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.bindVertexArray(null);
  }
}
