// Draws baked figures (issue 338, phase P1) as instanced rigid part meshes into the entity target, in place of the
// raymarched figure. Debug only: the debug kit loads it (`__debug.meshFigures`), the raymarched path stays the default.
//
// One figure look so far: the humanoid in kit 0 (the warden), face 0, hair 0, no cloak, no worn gear, rank 0 (the
// bake's LOOK, apps/web/src/dev/bake-models.ts); `covers` leaves every other figure to the raymarched pass.
//
// - Placement: the vertex shader runs SKELETON's `basePose()` (the code the raymarched figure and the worn gear pass
//   run, on the same instance floats and the same `uTime` on twos) and puts each part in its joint frame (`partFrame`,
//   parts.ts). The parts are closed (the bake caps each where it meets its neighbour inside the figure), so overlapping
//   parts draw the SDF's union through the depth test; the shoulder and the knee are the centres of the sleeve's and
//   the leg's round ends, so a limb turned about them stays closed with no skinning. A limb stretches along its length
//   as the SDF's taper does; a hand turns with its arm (a sphere, so its look is the SDF's) and so closes the sleeve's
//   end; the body shears between hip and chest as the torso taper does; the boot's shaft follows the leg while its toe
//   stays level. The motion the bake did not see (ponytail, scarf tail, skirt wave) is added where the SDF adds it.
// - Shading: the fragment shader runs `entPose()` and the humanoid's own `entSurf` (HUMANOID_POSE, HUMANOID_SURF) at
//   the posed point, then entities.js's lighting and pencil lays, line for line.
// - Lines: the back faces of a hull pushed out by the raymarched contour's width (entities.js `w`, the ink up to
//   0.75 w) with its pressure noise, drawn where no surface is nearer, as the gear pass does. The inner lines (an arm
//   over the chest, the fringe over the face: entities.js `inner`) are the front faces of a thinner hull set back in
//   depth, so they show only over a surface well behind them. A cap (all three vertices on a part's seam) draws no
//   line, and seam vertices sit a little behind their neighbour so the caps never show.
//
// A frame allocates nothing: the instances go into an array that only grows, uniforms through preallocated arrays.
import { HUMANOID_POSE, HUMANOID_SURF, SKELETON } from '../vendor/gfx/archetypes/humanoid.js';
import { Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import { ARCHETYPES, INSTANCE_FLOATS } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import { VERTEX_FLOATS } from '../gear/mesh';
import type { BakedModel } from './model';
import { PART_FRAME_GLSL, PARTS, partId, type PartName } from './parts';

/** How far a seam vertex sits behind its neighbour's surface, in figure units (its depth only). */
const SEAM_BIAS = 0.004;
/** The share of the raymarched contour width `w` the hull is pushed out by (its ink fades from 0.5 w to w). */
const HULL_SHARE = 0.75;
/**
 * The inner lines (entities.js `inner`: a ray that passed within 0.25 w to 0.6 w of a surface and then hit one behind
 * it): the front of a hull pushed out by INNER_SHARE w, set INNER_GAP w further away, so it shows only over a surface
 * at least that far behind it, never over its own.
 */
const INNER_SHARE = 0.42;
const INNER_GAP = 1.5;
/**
 * The faint second stroke beside the contour (entities.js `again`: from 1.2 w to 1.85 w, faded at both ends, where a
 * noise lets it through): the back of a hull pushed out by AGAIN_OUT w, beyond the back of one pushed out by AGAIN_IN w
 * that writes depth only.
 */
const AGAIN_IN = 1.275;
const AGAIN_OUT = 1.75;
/** The humanoid's bound (humanoid.js), for the sprite cache's level of detail. */
const { boundY: BOUND_Y, boundR: BOUND_R } = ARCHETYPES.get('humanoid') as { boundY: number; boundR: number };

const id = (name: PartName): number => partId(name);
const n = PARTS.length;
/** Each part's two entMap materials (the second repeats the first for a part of one). */
const MATS = PARTS.flatMap((p) => [p.mats[0], p.mats[1] ?? p.mats[0]]);

const VS = glsl`
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec3 aOut;
layout(location = 3) in vec3 aInfo;
layout(location = 4) in vec4 iPosScale;
layout(location = 5) in vec4 iPose;
layout(location = 6) in vec4 iLook;
layout(location = 7) in vec4 iColA;
layout(location = 8) in vec4 iColB;
layout(location = 9) in vec4 iColC;
uniform mat4 uViewProj;
uniform float uHull, uPixel, uFar;
// Each part's joint frame at rest (the bake's), in figure space.
uniform vec3 uRestO[${n}];
uniform mat3 uRestB[${n}];
out vec3 vWorld, vFig, vNormal;
out float vMatW, vSeam;
flat out vec4 vPosScale, vPose, vLook, vColA, vColB, vColC;
flat out ivec2 vMats;
flat out float vLod;

#include <common>
#include <frame>

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${SKELETON}
${PART_FRAME_GLSL}

const int MATS[${MATS.length}] = int[${MATS.length}](${MATS.join(', ')});

invariant gl_Position;

// A limb's local point stretched along y from rest length L0 to L, as the SDF's taper between two joints is; its end
// past L0 (the round end at the far joint) moves with that joint. k: the y scale (1 at the ends), for the normal.
vec3 stretch(vec3 q, float L0, float L, out float k) {
  k = 1.0;
  if (q.y <= 0.0) return q;
  if (q.y >= L0) return q + vec3(0.0, L - L0, 0.0);
  k = L / L0;
  return vec3(q.x, q.y * k, q.z);
}

// The skirt's wave (humanoid.js entMap), for a point sp from the skirt's centre: what the bake drew at rest is taken
// off and the figure's own put on.
float skirtWave(vec3 sp, float hh, float seed, float walk) {
  return 0.011 * sin(atan(sp.x, sp.z) * 5.0 + seed * 6.28 + 2.0 * walk) * smoothstep(hh, -hh, sp.y)
    * smoothstep(0.02, 0.1, length(sp.xz));
}

void main() {
  ePose = vec4(iPose.yzw, iColA.w);
  eLook = iLook;
  eColA = iColA.rgb; eColB = iColB.rgb; eColC = iColC.rgb;
  eMove = iColA.w; eExtra = iColB.w; eSpare = iColC.w;
  basePose();
  int part = int(aInfo.z + 0.5);
  float seam = aInfo.y;
  int mat = int(aInfo.x + 0.5);
  vec3 O0 = uRestO[part];
  mat3 B0 = uRestB[part];
  vec3 q = aPos, nl = aNormal, ol = aOut;
  vec3 P0 = O0 + B0 * q;
  vec3 p;
  // R takes a rest normal (figure space) to the pose.
  mat3 R = mat3(1.0);
  if (part == ${id('armL')} || part == ${id('armR')} || part == ${id('legL')} || part == ${id('legR')}) {
    bool arm = part <= ${id('armR')};
    float side = part == ${id('armL')} || part == ${id('legL')} ? -1.0 : 1.0;
    vec3 o = arm ? shoulderOf(side) : kneeOf(side);
    vec3 end = arm ? (side < 0.0 ? hHandL : hHandR) : (side < 0.0 ? hFootL : hFootR) + vec3(0.0, 0.06, 0.0);
    vec3 end0 = arm ? uRestO[part + 2] : uRestO[part + 2] + vec3(0.0, 0.06, 0.0);
    mat3 B = aimFrame(end - o);
    float k;
    q = stretch(q, length(end0 - O0), length(end - o), k);
    nl.y /= k;
    ol.y /= k;
    p = o + B * q;
    // R B0 = B: the (stretched) local normal goes straight to the limb's frame.
    R = B * transpose(B0);
  } else if (part == ${id('handL')} || part == ${id('handR')}) {
    // The hand turns with its arm about its centre: a sphere, so the SDF's look, and the sleeve's end stays inside it.
    float side = part == ${id('handL')} ? -1.0 : 1.0;
    vec3 hand = side < 0.0 ? hHandL : hHandR;
    R = aimFrame(hand - shoulderOf(side)) * transpose(uRestB[part - 2]);
    p = hand + R * (P0 - O0);
  } else if (part == ${id('footL')} || part == ${id('footR')}) {
    // The boot's shaft follows the shin (sdBoot's up); its toe and sole stay level.
    float side = part == ${id('footL')} ? -1.0 : 1.0;
    vec3 foot = side < 0.0 ? hFootL : hFootR;
    mat3 turn = aimFrame(kneeOf(side) - foot) * transpose(B0);
    float up = smoothstep(0.03, 0.09, P0.y - O0.y);
    p = foot + mix(P0 - O0, turn * (P0 - O0), up);
    R = up > 0.5 ? turn : mat3(1.0);
  } else if (part == ${id('blade')}) {
    R = aimFrame(hBlade) * transpose(B0);
    p = hHandR + R * (P0 - O0);
  } else if (part == ${id('head')}) {
    p = P0 + hHead - O0;
    if (mat == 1) {
      // The ponytail's far end swings back as the figure moves (entMap's capsule to -0.42 - 0.05 move).
      vec3 a = O0 + vec3(0.0, 0.05, -0.3), d = vec3(0.0, -0.25, -0.12);
      p.z -= 0.05 * ePose.w * clamp(dot(P0 - a, d) / dot(d, d), 0.0, 1.0);
    }
  } else {
    // Chest and hip: the torso is a taper from the hip to the chest, so it shears between their moves.
    vec3 hip0 = uRestO[${id('hip')}], chest0 = uRestO[${id('chest')}];
    float a = clamp((P0.y - hip0.y - 0.1) / (chest0.y - hip0.y - 0.06), 0.0, 1.0);
    p = P0 + mix(hHip - hip0, hChest - chest0, a);
    if (part == ${id('chest')} && mat == 5) {
      // The scarf's tail (entMap's taper ta to tb) sways and streams back as the figure moves.
      vec3 ta = chest0 + vec3(0.06, 0.15, -0.13), d = vec3(0.05, -0.14, -0.26);
      float t = clamp(dot(P0 - ta, d) / dot(d, d), 0.0, 1.0);
      float sway = sin(uTime * 3.0 + eLook.x * 9.0);
      p += vec3(0.05 * sway, 0.1 * ePose.w, -0.14 * ePose.w) * (t * t * (3.0 - 2.0 * t));
    } else if (part == ${id('hip')}) {
      float hemBot = hip0.y - 0.11, hh = (hip0.y + 0.06 - hemBot) * 0.5;
      vec3 sp = P0 - vec3(hip0.x, hemBot + hh, hip0.z);
      float wave = skirtWave(sp, hh, eLook.x, ePose.x) - skirtWave(sp, hh, 0.0, 0.0);
      p.xz += normalize(sp.xz + 1e-5) * wave;
    }
  }
  vec3 nFig = normalize(R * (B0 * nl));
  vec3 oFig = normalize(R * (B0 * ol));

  float scale = iPosScale.w;
  float c = cos(iPose.x), s = sin(iPose.x);
  mat2 back = transpose(mat2(c, -s, s, c));
  vec3 world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  float dist = length(world - uCamPos), gap = 0.0;
  if (uHull > 0.5) {
    // The raymarched contour's width (entities.js: w = max(OUTLINE_PX pix t, 0.03) in figure units). uHull 1: the
    // outline's hull, 2: the inner lines', 3 and 4: the second stroke's.
    float w = max(1.6 * uPixel * dist / (scale * scale), 0.03);
    bool inner = uHull > 1.5 && uHull < 2.5;
    p += oFig * w * (uHull < 1.5 ? ${HULL_SHARE.toFixed(2)} : inner ? ${INNER_SHARE.toFixed(2)}
      : uHull < 3.5 ? ${AGAIN_IN.toFixed(3)} : ${AGAIN_OUT.toFixed(2)});
    world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
    // The inner hull keeps the depth of the surface it was pushed out of: where that surface is seen at a grazing
    // angle (a limb or the blade pointing at the camera) the pushed-out point lies far nearer along the ray.
    if (inner) gap = w * ${INNER_GAP.toFixed(2)} * scale;
    else dist = length(world - uCamPos);
  } else {
    // The raymarched figure takes a ray within half a pixel of its surface as a hit (entities.js: d < 0.5 pix t), so
    // its body is half a pixel fatter than the SDF and its contour starts there: a far figure's line is thin.
    p += oFig * 0.5 * uPixel * dist / (scale * scale);
    world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
    dist = length(world - uCamPos);
  }
  vWorld = world;
  vFig = p;
  vNormal = vec3(back * nFig.xz, nFig.y).xzy;
  vMatW = mat == MATS[part * 2] ? 0.0 : 1.0;
  vMats = ivec2(MATS[part * 2], MATS[part * 2 + 1]);
  vSeam = seam;
  vPosScale = iPosScale; vPose = iPose; vLook = iLook; vColA = iColA; vColB = iColB; vColC = iColC;
  // The sprite cache's level of detail (sprite-cache.ts measure): the figure's bound across on the target, in px.
  float bR = ${BOUND_R.toFixed(2)} * scale * 1.1;
  float bD = max(length(iPosScale.xyz + vec3(0.0, ${BOUND_Y.toFixed(2)} * scale, 0.0) - uCamPos), bR * 1.01);
  float across = 2.0 * (bR * bD / sqrt(bD * bD - bR * bR) * 1.0824 * 1.03 + 0.02) / (bD * uPixel) + 2.0;
  vLod = clamp((across - 40.0) / 80.0, 0.0, 1.0);
  gl_Position = uViewProj * vec4(world, 1.0);
  // The depth the raymarched figures write (distance over far), a seam a little behind its neighbour.
  float depth = dist + seam * ${SEAM_BIAS.toFixed(3)} * scale + gap;
  gl_Position.z = (clamp(depth / uFar, 0.0, 0.9999) * 2.0 - 1.0) * gl_Position.w;
}
`;

const FS = glsl`
in vec3 vWorld, vFig, vNormal;
in float vMatW, vSeam;
flat in vec4 vPosScale, vPose, vLook, vColA, vColB, vColC;
flat in ivec2 vMats;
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
${SKELETON}
${HUMANOID_POSE}
${HUMANOID_SURF}

void main() {
  if (uDepthOnly > 0.5) {
    oColor = vec4(0.0);
    oAux = vec4(0.0);
    return;
  }
  float flags = vLook.w;
  vec3 ink = mod(flags, 4.0) >= 2.0 ? P_VERMILION * 0.85 : INK_DARK;
  float dist = length(vWorld - uCamPos);
  if (uHull > 0.5) {
    // A cap is inside the figure: it draws no line.
    if (vSeam > 0.999) discard;
    float press = mix(0.72, 1.0, vnoise(vFig.xy * 5.0 + vLook.x * 31.0));
    // The second stroke: where the noise lets it through, at 0.3 of the ink.
    if (uHull > 3.5) press = step(0.76, vnoise(vFig.xy * 1.6 + vLook.x * 9.0)) * 0.3;
    if (press < 0.02) discard;
    oColor = vec4(ink * press, press);
    oAux = vec4(dist, mod(flags, 2.0), press, 1.0);
    return;
  }
  ePose = vec4(vPose.yzw, vColA.w); eLook = vLook;
  eColA = vColA.rgb; eColB = vColB.rgb; eColC = vColC.rgb;
  eMove = vColA.w; eExtra = vColB.w; eSpare = vColC.w;
  entPose();
  float scale = vPosScale.w;
  Surf s = newSurf();
  gPen = max(uPixel * dist / (scale * scale) * 1.5 * uPencil.w, 0.006);
  entSurf(vFig, float(vMatW > 0.5 ? vMats.y : vMats.x), s);
  vec3 N = normalize(vNormal);
  vec3 rdW = (vWorld - uCamPos) / dist;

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
  float marks = smoothstep(0.25, 0.5, s.ink) * 0.85;
  col = inkOn(col, ink, marks);
  oColor = vec4(col, 1.0);
  oAux = vec4(dist, mod(flags, 2.0), marks * 0.5, 1.0);
}
`;

type Frame = { camera: { viewProj: Float32Array; tan: ArrayLike<number> }; far: number; timeTwos: number };
type ApplyFrame = (program: Program) => void;

/** A mesh path for some figures in place of the raymarched pass (PencilView.useMeshFigures). */
export interface MeshFigures {
  /** Whether this pass draws a figure of `archetype` with kit `extra`, humanoid `spare` bits and monster `rank`. */
  covers(archetype: string, extra: number, spare: number, rank: number): boolean;
  /** Forgets last frame's figures. */
  begin(): void;
  /** Room for one more figure: its instance floats go at the returned offset of `data`. */
  add(): number;
  readonly data: Float32Array;
  readonly count: number;
  draw(gl: WebGL2RenderingContext, frame: Frame, applyFrame: ApplyFrame, targetHeight: number): void;
}

export class MeshFigurePass implements MeshFigures {
  private readonly program: Program;
  private readonly archetype: string;
  private readonly vao: WebGLVertexArrayObject;
  private readonly vertices: WebGLBuffer;
  private readonly elements: WebGLBuffer;
  private readonly indexType: number;
  private readonly indices: number;
  private readonly instances: WebGLBuffer;
  private capacity = 0;
  private readonly restO = new Float32Array(n * 3);
  private readonly restB = new Float32Array(n * 9);
  private readonly far = new Float32Array(1);
  private readonly pixel = new Float32Array(1);
  private readonly time = new Float32Array(1);
  private linked = false;
  data = new Float32Array(INSTANCE_FLOATS * 16);
  count = 0;
  /** The level-0 mesh: vertices and triangles, and the seam vertices found. */
  readonly stats: { vertices: number; triangles: number; seam: number };

  /** Uploads `model`'s level-0 parts merged into one mesh, and starts compiling the program. */
  constructor(gl: WebGL2RenderingContext, model: BakedModel) {
    this.archetype = model.archetype;
    const parts = model.parts.filter((p) => p.lod === 0);
    let vertexCount = 0;
    let indexCount = 0;
    for (const p of parts) {
      vertexCount += p.vertices.length / VERTEX_FLOATS;
      indexCount += p.indices.length;
    }
    const vertices = new Float32Array(vertexCount * VERTEX_FLOATS);
    const wide = vertexCount > 0xffff;
    const indices = wide ? new Uint32Array(indexCount) : new Uint16Array(indexCount);
    let v = 0;
    let at = 0;
    let seam = 0;
    for (const p of parts) {
      const part = PARTS.findIndex((x) => x.name === p.name);
      if (part < 0) throw new Error(`baked part ${p.name} is not a humanoid part`);
      this.restO.set(p.origin, part * 3);
      this.restB.set(p.basis, part * 9);
      vertices.set(p.vertices, v * VERTEX_FLOATS);
      const count = p.vertices.length / VERTEX_FLOATS;
      for (let i = 0; i < count; i++) {
        const o = (v + i) * VERTEX_FLOATS;
        // A seam (cap) vertex was given its mesh normal as its normal (the bake): normal and outline are the same
        // numbers. The bake's limb is not needed here; its float holds the seam, the cord float the part.
        const isSeam =
          vertices[o + 3] === vertices[o + 6] &&
          vertices[o + 4] === vertices[o + 7] &&
          vertices[o + 5] === vertices[o + 8];
        vertices[o + 10] = isSeam ? 1 : 0;
        vertices[o + 11] = part;
        seam += isSeam ? 1 : 0;
      }
      for (let i = 0; i < p.indices.length; i++) indices[at + i] = p.indices[i]! + v;
      v += count;
      at += p.indices.length;
    }
    this.stats = { vertices: vertexCount, triangles: indexCount / 3, seam };
    this.indices = indexCount;
    this.indexType = wide ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT;

    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    this.vertices = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vertices);
    gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
    for (let i = 0; i < 4; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, VERTEX_FLOATS * 4, i * 12);
    }
    this.instances = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    for (let i = 0; i < INSTANCE_FLOATS / 4; i++) {
      gl.enableVertexAttribArray(4 + i);
      gl.vertexAttribPointer(4 + i, 4, gl.FLOAT, false, INSTANCE_FLOATS * 4, i * 16);
      gl.vertexAttribDivisor(4 + i, 1);
    }
    this.elements = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.elements);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    this.vao = vao;
    this.program = new Program(gl, 'mesh-figure:' + model.archetype, VS, FS);
  }

  /** The program, for its first draw ahead of time (renderer.js warmExtra, issue 168). */
  warm(): Program {
    return this.program;
  }

  covers(archetype: string, extra: number, spare: number, rank: number): boolean {
    return this.linked && archetype === this.archetype && extra === 0 && spare === 0 && rank === 0;
  }

  begin(): void {
    this.count = 0;
    this.ready();
  }

  /** Whether the program has linked (in the background); until then every figure stays raymarched. */
  ready(): boolean {
    return (this.linked ||= this.program.poll());
  }

  add(): number {
    if ((this.count + 1) * INSTANCE_FLOATS > this.data.length) {
      const bigger = new Float32Array(this.data.length * 2);
      bigger.set(this.data);
      this.data = bigger;
    }
    return this.count++ * INSTANCE_FLOATS;
  }

  /** Called by the entity pass with its target bound, depth test and blending on. */
  draw(gl: WebGL2RenderingContext, frame: Frame, applyFrame: ApplyFrame, targetHeight: number): void {
    if (!this.count) return;
    const p = this.program.use();
    applyFrame(p);
    this.far[0] = frame.far;
    this.pixel[0] = (2 * (frame.camera.tan[1] as number)) / targetHeight;
    // The figures' time on twos (EntityPass.drawInstances), not the frame's.
    this.time[0] = frame.timeTwos;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    p.set('uRestO', this.restO).set('uRestB', this.restB);
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    const used = this.count * INSTANCE_FLOATS;
    if (used > this.capacity) {
      this.capacity = this.data.length;
      gl.bufferData(gl.ARRAY_BUFFER, this.capacity * 4, gl.DYNAMIC_DRAW);
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.data, 0, used);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    // Depth first, so the pencil shading runs once a pixel (gear/pass.ts).
    gl.colorMask(false, false, false, false);
    p.set('uHull', 0).set('uDepthOnly', 1);
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, this.indexType, 0, this.count);
    gl.colorMask(true, true, true, true);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    p.set('uDepthOnly', 0);
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, this.indexType, 0, this.count);
    // The inner lines: the front of a thinner hull, set back, where a surface lies well behind it. It writes depth, so
    // the outline below does not ink its band beside the figure twice.
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    p.set('uHull', 2);
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, this.indexType, 0, this.count);
    // The outline: the back of the pushed-out hull, in ink, where no surface is nearer.
    gl.cullFace(gl.FRONT);
    p.set('uHull', 1);
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, this.indexType, 0, this.count);
    // The second stroke: a band beyond the outline, held off it by a hull that only writes depth.
    gl.colorMask(false, false, false, false);
    p.set('uHull', 3);
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, this.indexType, 0, this.count);
    gl.colorMask(true, true, true, true);
    p.set('uHull', 4);
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, this.indexType, 0, this.count);
    gl.disable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.bindVertexArray(null);
  }
}
