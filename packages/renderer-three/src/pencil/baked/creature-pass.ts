// Draws baked creatures, pets, drops and arrows (issue 338, phase P3) as instanced rigid part meshes in place of the
// raymarched figure, the way figure-pass.ts draws the humanoid. Debug only: `__debug.meshFigures(['bristlehog', ...])`.
//
// One pass draws one baked model (apps/web/src/assets/models/<name>.glb, made by `pnpm bake:creatures`) and so one
// archetype (a drop's kind is a model of its own).
// - Placement: the vertex shader runs the archetype's own `entPose()` on the instance floats and the figures' time on
//   twos, then the rig's `partFrame(part, o, b)` (rig.ts: the same GLSL the bake placed the parts with), and puts a
//   vertex at `o + b * local`. A frame may scale or stretch (a squash, a limb's length), so normals take the cofactor
//   matrix. The two texts are cut to what those two functions reach (glsl-prune.ts): a vertex shader has no use for the
//   SDF and its surface paint.
// - Shading: the fragment shader runs `entPose()` and the archetype's own `entSurf` at the posed figure-space point
//   with the vertex's material, then entities.js's lighting and pencil lays, and its rank's rim, line for line.
// - Lines: drawn by the outline (outline.ts) from the figure's silhouette and depth steps, as the humanoid's are, with
//   the contour and the hit tolerance 1 / k further out for an SDF that returns k times its distance (`sdfScale`): the
//   body half a pixel / k fatter, `k` for the outline. Level of detail and depth: figure-pass.ts's.
//
// A frame allocates nothing: the instances go into an array that only grows, uniforms through preallocated arrays.
import { Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import { ARCHETYPES, BOSS_PENCIL, ELITE_PENCIL, INSTANCE_FLOATS, RANK_FLAG } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import { VERTEX_FLOATS } from '../gear/mesh';
import { pruneGlsl } from './glsl-prune';
import type { MeshFigures } from './figure-pass';
import { DIRECT_FS, DIRECT_VS, directState } from './direct';
import { FIG_FLOATS, type OutlinedPass, type OutlineFrame } from './outline';
import type { BakedModel, BakedPart } from './model';
import { partDefines } from './clips';
import { rigSource, type Rig } from './rig';

/** How far a seam vertex sits behind its neighbour's surface, in figure units (its depth only). */
const SEAM_BIAS = 0.004;

const vec3Of = (c: readonly number[]): string => `vec3(${c.map((v) => v.toFixed(3)).join(', ')})`;

interface Def {
  glsl: string;
  boundY: number;
  boundR: number;
  outline?: number;
  again?: number;
  /** The radius the level of detail goes by, when a lunge makes the true sphere (`boundR`) much larger. */
  lodR?: number;
}

/**
 * The factor an SDF returns its distance times (`return d * 0.85;`, the figures' step safety), 1 if none: the raymarched
 * contour and hit tolerance are measured in these scaled distances, so they lie 1 / k further from the surface.
 */
export function sdfScale(source: string): number {
  const head = source.slice(0, Math.max(source.lastIndexOf('void entSurf'), 0) || source.length);
  const all = [...head.matchAll(/return\s+d\s*\*\s*([\d.]+)\s*;/g)];
  return all.length ? Number(all[all.length - 1]![1]) : 1;
}

function sources(rig: Rig): { vs: string; fs: string } {
  const def = ARCHETYPES.get(rig.archetype) as Def | undefined;
  if (!def) throw new Error(`no archetype ${rig.archetype}`);
  const k = sdfScale(def.glsl);
  const vsBody = pruneGlsl(`${def.glsl}\n${rigSource(rig)}`, ['entPose', 'partFrame']);
  // A surface in part space (a figure drawn only as meshes: clips.ts) reads the vertex's place in its part and the part
  // (`eLocal`, `ePart`, declared by the archetype), with the parts' macros.
  const local = /\beLocal\b/.test(def.glsl);
  const fsBody = (local ? partDefines(rig.parts) + '\n' : '') + pruneGlsl(def.glsl, ['entPose', 'entSurf']);
  const vs = glsl`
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
// Where the outline placed the figure (outline.ts FIG_FLOATS): its offset to the scratch target, its distance D, and
// its rectangle there.
layout(location = 10) in vec4 iPlace;
layout(location = 11) in vec4 iRect;
uniform mat4 uViewProj;
uniform vec4 uView;
uniform float uPixel, uFar;
uniform vec2 uBound;
${DIRECT_VS}
out vec3 vWorld, vFig, vNormal;
${local ? 'out vec3 vLocal;\nflat out int vPart;' : ''}
out float vSeam;
flat out float vMat;
flat out vec4 vPosScale, vPose, vLook, vColA, vColB, vColC, vRect;
flat out float vLod, vD;

#include <common>
#include <frame>

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${vsBody}

invariant gl_Position;

void main() {
  ePose = vec4(iPose.yzw, iColA.w);
  eLook = iLook;
  eColA = iColA.rgb; eColB = iColB.rgb; eColC = iColC.rgb;
  eMove = iColA.w; eExtra = iColB.w; eSpare = iColC.w;
  entPose();
  int part = int(aInfo.z + 0.5);
  vec3 o;
  mat3 b;
  partFrame(part, o, b);
  ${local ? 'vLocal = aPos;\n  vPart = part;' : ''}
  vec3 p = o + b * aPos;
  // The rest normal to the pose: the cofactor matrix (the inverse transpose up to a positive factor).
  mat3 cof = mat3(cross(b[1], b[2]), cross(b[2], b[0]), cross(b[0], b[1]));
  cof *= sign(dot(b[0], cof[0]));
  vec3 nFig = normalize(cof * aNormal);
  vec3 oFig = normalize(cof * aOut);

  float scale = iPosScale.w;
  float c = cos(iPose.x), s = sin(iPose.x);
  mat2 back = transpose(mat2(c, -s, s, c));
  vec3 world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  float dist = length(world - uCamPos);
  // Half a pixel fatter, as the raymarched hit (entities.js: d < 0.5 pix t); a hull (direct.ts) out to its line.
  float wLine = lineWidth(uPixel * dist / (scale * scale), iLook.w);
  p += oFig * hullPush(uPixel * dist / (scale * scale), wLine, p.xy, iLook.x) / ${k.toFixed(3)};
  world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  dist = length(world - uCamPos);
  vWorld = world;
  vFig = p;
  vec3 nOut = uMode > 1.5 ? oFig : nFig;
  vNormal = vec3(back * nOut.xz, nOut.y).xzy;
  vMat = aInfo.x;
  vSeam = aInfo.y;
  vPosScale = iPosScale; vPose = iPose; vLook = iLook; vColA = iColA; vColB = iColB; vColC = iColC;
  vRect = iRect;
  vD = iPlace.z;
  // The sprite cache's level of detail (sprite-cache.ts measure): the figure's bound across on the target, in px.
  float bR = uBound.y * scale * 1.1;
  float bD = max(length(iPosScale.xyz + vec3(0.0, uBound.x * scale, 0.0) - uCamPos), bR * 1.01);
  float across = 2.0 * (bR * bD / sqrt(bD * bD - bR * bR) * 1.0824 * 1.03 + 0.02) / (bD * uPixel) + 2.0;
  vLod = clamp((across - 40.0) / 80.0, 0.0, 1.0);
  gl_Position = uViewProj * vec4(world, 1.0);
  // From the entity target (uView.xy) to the scratch target (uView.zw), moved by the figure's offset.
  gl_Position.xy = gl_Position.xy * (uView.xy / uView.zw) + gl_Position.w * ((uView.xy + 2.0 * iPlace.xy) / uView.zw - 1.0);
  float depth = dist + vSeam * ${SEAM_BIAS.toFixed(3)} * scale;
  gl_Position.z = (clamp(hullDepth(depth, iPlace.z, uBound.y * scale, wLine * scale), 0.0, 0.9999) * 2.0 - 1.0) * gl_Position.w;
}
`;
  const fs = glsl`
in vec3 vWorld, vFig, vNormal;
${local ? 'in vec3 vLocal;\nflat in int vPart;' : ''}
in float vSeam;
flat in float vMat;
flat in vec4 vPosScale, vPose, vLook, vColA, vColB, vColC, vRect;
flat in float vLod, vD;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
uniform float uPixel, uDepthOnly;
uniform vec2 uBound;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
${DIRECT_FS}

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${fsBody}

void main() {
  vec2 hullC = hullFacing(vWorld, vNormal);
  // Nothing past the figure's rectangle of the scratch target, nor past the sphere the raymarched figure marches in
  // (figure-pass.ts).
  if (any(lessThan(gl_FragCoord.xy, vRect.xy)) || any(greaterThanEqual(gl_FragCoord.xy, vRect.zw))) discard;
  vec3 fromC = vFig - vec3(0.0, uBound.x, 0.0);
  if (dot(fromC, fromC) > uBound.y * uBound.y * 1.21) discard;
  if (uDepthOnly > 0.5) {
    oColor = vec4(0.0);
    oAux = vec4(0.0);
    return;
  }
  float flags = vLook.w;
  float rank = floor(flags / ${RANK_FLAG.toFixed(1)});
  bool boss = rank > 1.5;
  bool hover = mod(flags, 4.0) >= 2.0;
  vec3 rankPencil = boss ? ${vec3Of(BOSS_PENCIL)} : ${vec3Of(ELITE_PENCIL)};
  vec3 ink = hover ? P_VERMILION * 0.85 : INK_DARK;
  // A ranked monster keeps its own ink, hovered or targeted too (entities.js).
  if (rank > 0.5) ink = mix(boss ? rankPencil * 0.8 : rankPencil * 0.62, ink, hover ? 0.5 : 0.0);
  if (uMode > 1.5) {
    hullInk(hullC, vWorld, vFig, vPosScale.w, vLook, vD, ink, ${k.toFixed(3)}, oColor, oAux);
    return;
  }
  float dist = length(vWorld - uCamPos);
  ePose = vec4(vPose.yzw, vColA.w); eLook = vLook;
  eColA = vColA.rgb; eColB = vColB.rgb; eColC = vColC.rgb;
  eMove = vColA.w; eExtra = vColB.w; eSpare = vColC.w;
  entPose();
  float scale = vPosScale.w;
  ${local ? 'eLocal = vLocal;\n  ePart = vPart;' : ''}
  Surf s = newSurf();
  gPen = max(uPixel * dist / (scale * scale) * 1.5 * uPencil.w, 0.006);
  entSurf(vFig, vMat, s);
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
  // Plain paper, as a sprite cell (the outline puts a live figure's grain back).
  vec3 page = PAPER;
  float m1 = mix(pencilLay(uv, lod, cover, s.soft, SLANT, eLook.x), step(0.02, cover), s.solid);
  vec3 col = layOn(page, pig, m1);
  float m2 = pencilLay(uv, lod, shade * 0.8, 0.0, SLANT - 0.105, eLook.x + 5.0);
  if (vLod >= 0.25) m2 = mix(m2, pencilLay(uv, lod, shade * 0.8, 1.0, SLANT - 0.105, eLook.x + 5.0), 0.5);
  m2 *= 1.0 - s.solid;
  col = shadeOn(col, shadowPencil(pig), m2);
  // The rank's rim: a lay of its pencil where the surface turns from the eye (strong on a boss, light on an elite).
  if (rank > 0.5) {
    float rim = 1.0 - smoothstep(0.25, boss ? 0.65 : 0.5, abs(dot(N, rdW)));
    col = mix(col, rankPencil, rim * (boss ? 0.7 : 0.5));
  }
  float marks = smoothstep(0.25, 0.5, s.ink) * 0.85;
  col = inkOn(col, ink, marks);
  oColor = vec4(col, 1.0);
  // The outline's aux (figure-pass.ts): the depth from the figure's centre, the marks, entities.js's pe.
  oAux = vec4(dist - vD, marks * 0.5, vFig.xy);
  if (uMode > 0.5) bodyOut(dist, vD, vLook.w, marks, oColor, oAux);
}
`;
  return { vs, fs };
}

type ApplyFrame = (program: Program) => void;

interface PartMesh {
  name: string;
  lod: number;
  vertices: Float32Array;
  indices: ArrayLike<number>;
}

/**
 * One material a triangle: the material is read flat in the fragment shader, and a triangle the simplifier left across
 * two materials (a long one from the arrow's head to its nock) took its provoking vertex's whole. The triangle gets the
 * material most of its corners have (the first if all three differ), and a corner with another one is copied with it.
 */
export function uniformMaterials(part: BakedPart): PartMesh {
  const src = part.vertices;
  const n = src.length / VERTEX_FLOATS;
  const extra: number[] = [];
  const copies = new Map<number, number>();
  const indices = new Uint32Array(part.indices.length);
  const mat = (i: number): number => src[i * VERTEX_FLOATS + 9]!;
  for (let f = 0; f < part.indices.length; f += 3) {
    const c = [part.indices[f]!, part.indices[f + 1]!, part.indices[f + 2]!];
    const m = [mat(c[0]!), mat(c[1]!), mat(c[2]!)];
    const win = m[1] === m[2] ? m[1]! : m[0]!;
    for (let k = 0; k < 3; k++) {
      let i = c[k]!;
      if (m[k] !== win) {
        // The corner again with the triangle's material (one copy a vertex and material).
        const key = i * 64 + win;
        let at = copies.get(key);
        if (at === undefined) {
          at = n + extra.length / VERTEX_FLOATS;
          copies.set(key, at);
          const o = i * VERTEX_FLOATS;
          for (let e = 0; e < VERTEX_FLOATS; e++) extra.push(e === 9 ? win : src[o + e]!);
        }
        i = at;
      }
      indices[f + k] = i;
    }
  }
  const vertices = new Float32Array(src.length + extra.length);
  vertices.set(src);
  vertices.set(extra, src.length);
  return { name: part.name, lod: part.lod, vertices, indices };
}

/** Whether a figure is drawn by a pass of `rig`: its archetype, the drop's kind, no guard or burrow state. */
export function rigCovers(rig: Rig, archetype: string, extra: number): boolean {
  if (archetype !== rig.archetype) return false;
  // A drop's `extra` is its kind (a model each); a monster's are state bits (1 guard up, 2 burrowed): not baked.
  return rig.archetype === 'drop' ? extra === rig.extra : (extra & 3) === 0;
}

export class CreatureFigurePass implements MeshFigures, OutlinedPass {
  private readonly program: Program;
  private readonly vao: WebGLVertexArrayObject;
  private readonly vertices: WebGLBuffer;
  private readonly elements: WebGLBuffer;
  private readonly indexType: number;
  private readonly indexBytes: number;
  /** Where each level's triangles start in the element buffer (bytes) and how many indices they are. */
  private readonly levelOffset = [0, 0];
  private readonly levelIndices = [0, 0];
  private readonly instances: WebGLBuffer;
  private capacity = 0;
  /** A round's instances, level 0's first, then level 1's (a growth-only copy of `data`). */
  private sorted = new Float32Array(FIG_FLOATS * 16);
  /** Each figure's level this frame (`setup`). */
  private level = new Uint8Array(16);
  /** The figures of the round `partition` sorted. */
  private roundCount = 0;
  /** Each figure's owner (the PencilEntity), which keeps its level between frames, by instance slot. */
  private readonly owners: { meshLevel: number }[] = [];
  private readonly far = new Float32Array(1);
  private readonly pixel = new Float32Array(1);
  private readonly time = new Float32Array(1);
  private readonly bound = new Float32Array(2);
  private linked = false;
  /** The model's motion (clips.ts: RGBA16F, a row a key), for a rig that reads `uClips`. */
  clips: WebGLTexture | null = null;
  /** The radius the level of detail goes by (the archetype's `lodR`), 0: `boundR`. */
  readonly lodR: number;
  data = new Float32Array(FIG_FLOATS * 16);
  count = 0;
  readonly stride = FIG_FLOATS;
  /** For the outline (outline.ts): the SDF's distance factor, the archetype's bound, contour share and second stroke. */
  readonly k: number;
  readonly boundY: number;
  readonly boundR: number;
  readonly edge: number;
  readonly again: number;
  /**
   * A figure whose bound is less than this many px across on the target draws level 1 (6 mm, about a sixth of the
   * triangles; P2's figure pass has the same rule and its 300). 0: level 0 always; Infinity: level 1 always.
   */
  level1Across = 300;
  /** Level 0's mesh (vertices, triangles, seam vertices found) and level 1's, and of the last frame: figures at level 1. */
  readonly stats: {
    vertices: number;
    triangles: number;
    vertices1: number;
    triangles1: number;
    seam: number;
    level1: number;
    draws: number;
    drawn: number;
  };

  /** Uploads `model`'s parts at both levels merged into one mesh, and starts compiling the program. */
  constructor(
    gl: WebGL2RenderingContext,
    model: BakedModel,
    readonly rig: Rig,
  ) {
    const def = ARCHETYPES.get(rig.archetype) as Def;
    this.bound[0] = this.boundY = def.boundY;
    this.bound[1] = this.boundR = def.boundR;
    this.k = sdfScale(def.glsl);
    this.edge = def.outline ?? 1;
    this.again = def.again ?? 0.3;
    this.lodR = def.lodR ?? 0;
    const levels = [0, 1].map((level) => model.parts.filter((p) => p.lod === level).map(uniformMaterials));
    if (!levels[1]!.length) levels[1] = levels[0]!;
    let vertexCount = 0;
    let indexCount = 0;
    for (const parts of levels)
      for (const p of parts) {
        vertexCount += p.vertices.length / VERTEX_FLOATS;
        indexCount += p.indices.length;
      }
    const vertices = new Float32Array(vertexCount * VERTEX_FLOATS);
    const wide = vertexCount > 0xffff;
    const indices = wide ? new Uint32Array(indexCount) : new Uint16Array(indexCount);
    this.indexType = wide ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT;
    this.indexBytes = wide ? 4 : 2;
    let v = 0;
    let at = 0;
    let seam = 0;
    const vertexLevel = [0, 0];
    levels.forEach((parts, level) => {
      this.levelOffset[level] = at * this.indexBytes;
      const at0 = at;
      for (const p of parts) {
        const part = rig.parts.findIndex((x) => x.name === p.name);
        if (part < 0) throw new Error(`baked part ${p.name} is not a part of ${rig.name}`);
        vertices.set(p.vertices, v * VERTEX_FLOATS);
        const count = p.vertices.length / VERTEX_FLOATS;
        for (let i = 0; i < count; i++) {
          const o = (v + i) * VERTEX_FLOATS;
          // A seam (cap) vertex was given its mesh normal as its normal (the bake): normal and outline are the same
          // numbers. The float of the bake's limb holds the seam, the cord float the part.
          const isSeam =
            vertices[o + 3] === vertices[o + 6] &&
            vertices[o + 4] === vertices[o + 7] &&
            vertices[o + 5] === vertices[o + 8];
          vertices[o + 10] = isSeam ? 1 : 0;
          vertices[o + 11] = part;
          if (level === 0) seam += isSeam ? 1 : 0;
        }
        for (let i = 0; i < p.indices.length; i++) indices[at + i] = p.indices[i]! + v;
        v += count;
        vertexLevel[level]! += count;
        at += p.indices.length;
      }
      this.levelIndices[level] = at - at0;
    });
    this.stats = {
      vertices: vertexLevel[0]!,
      triangles: this.levelIndices[0]! / 3,
      vertices1: vertexLevel[1]!,
      triangles1: this.levelIndices[1]! / 3,
      seam,
      level1: 0,
      draws: 0,
      drawn: 0,
    };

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
    for (let i = 0; i < FIG_FLOATS / 4; i++) {
      gl.enableVertexAttribArray(4 + i);
      gl.vertexAttribPointer(4 + i, 4, gl.FLOAT, false, FIG_FLOATS * 4, i * 16);
      gl.vertexAttribDivisor(4 + i, 1);
    }
    this.elements = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.elements);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, indices, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    this.vao = vao;
    const { vs, fs } = sources(rig);
    this.program = new Program(gl, 'mesh-creature:' + rig.name, vs, fs);
  }

  /** The program, for its first draw ahead of time (renderer.js warmExtra, issue 168). */
  warm(): Program {
    return this.program;
  }

  covers(archetype: string, extra: number): boolean {
    return this.linked && rigCovers(this.rig, archetype, extra);
  }

  begin(): void {
    this.count = 0;
    this.ready();
  }

  /** Whether the program has linked (in the background); until then every figure stays raymarched. */
  ready(): boolean {
    return (this.linked ||= this.program.poll());
  }

  /**
   * Room for one more figure. `owner` (the PencilEntity) keeps the figure's level between frames: one at level 1 goes
   * back to level 0 only past 1.1 x `level1Across`.
   */
  add(owner: { meshLevel: number }): number {
    if ((this.count + 1) * FIG_FLOATS > this.data.length) {
      const bigger = new Float32Array(this.data.length * 2);
      bigger.set(this.data);
      this.data = bigger;
    }
    if (this.count >= this.level.length) this.level = new Uint8Array(this.level.length * 2);
    this.owners[this.count] = owner;
    return this.count++ * FIG_FLOATS;
  }

  /** Each figure's level: its bound across on the target in px (the vertex shader's `vLod`, the sprite cache's) against `level1Across`. */
  private levels(cam: ArrayLike<number>, pixel: number): void {
    const data = this.data;
    const limit = this.level1Across;
    const boundY = this.boundY;
    const boundR = this.lodR || this.boundR;
    let ones = 0;
    for (let f = 0; f < this.count; f++) {
      const o = f * FIG_FLOATS;
      const scale = data[o + 3]!;
      const bR = boundR * scale * 1.1;
      const dx = data[o]! - cam[0]!;
      const dy = data[o + 1]! + boundY * scale - cam[1]!;
      const dz = data[o + 2]! - cam[2]!;
      const bD = Math.max(Math.sqrt(dx * dx + dy * dy + dz * dz), bR * 1.01);
      const across = (2 * (((bR * bD) / Math.sqrt(bD * bD - bR * bR)) * 1.0824 * 1.03 + 0.02)) / (bD * pixel) + 2;
      // Hysteresis: a figure that drew level 1 last frame keeps it until 1.1 x the limit, so a camera shake at the
      // limit does not flicker.
      const owner = this.owners[f]!;
      const one = across < (owner.meshLevel ? limit * 1.1 : limit) ? 1 : 0;
      owner.meshLevel = one;
      this.level[f] = one;
      ones += one;
    }
    this.stats.level1 = ones;
  }

  /** The figures of `round` (outline.ts) into `sorted`, level 0's from the front, level 1's from the end of the round's. */
  private partition(round: number): number {
    const data = this.data;
    if (this.sorted.length < data.length) this.sorted = new Float32Array(data.length);
    const sorted = this.sorted;
    let n = 0;
    for (let f = 0; f < this.count; f++) if (data[f * FIG_FLOATS + INSTANCE_FLOATS + 3] === round) n++;
    let front = 0;
    let back = n;
    for (let f = 0; f < this.count; f++) {
      const o = f * FIG_FLOATS;
      if (data[o + INSTANCE_FLOATS + 3] !== round) continue;
      const dst = (this.level[f] ? --back : front++) * FIG_FLOATS;
      for (let k = 0; k < FIG_FLOATS; k++) sorted[dst + k] = data[o + k]!;
    }
    this.roundCount = n;
    return front;
  }

  /** Points the instance attributes at the figures from `first`. */
  private instancesFrom(gl: WebGL2RenderingContext, first: number): void {
    for (let i = 0; i < FIG_FLOATS / 4; i++)
      gl.vertexAttribPointer(4 + i, 4, gl.FLOAT, false, FIG_FLOATS * 4, (first * FIG_FLOATS + i * 4) * 4);
  }

  /** Depth then colour of `count` figures with the mesh of `level`, so the pencil shading runs once a pixel (gear/pass.ts). */
  private drawLevel(gl: WebGL2RenderingContext, p: Program, level: number, count: number): void {
    const n = this.levelIndices[level]!;
    const o = this.levelOffset[level]!;
    const type = this.indexType;
    const NOPRE = ((globalThis as any).__outlineCut ?? 0) & 16;
    gl.colorMask(false, false, false, false);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    p.set('uDepthOnly', 1);
    if (!NOPRE) gl.drawElementsInstanced(gl.TRIANGLES, n, type, o, count);
    gl.colorMask(true, true, true, true);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    p.set('uDepthOnly', 0);
    gl.drawElementsInstanced(gl.TRIANGLES, n, type, o, count);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    this.stats.draws += 2;
    this.stats.drawn += (n / 3) * count;
  }

  /** The figures' levels (the outline placed them). */
  setup(_gl: WebGL2RenderingContext, frame: OutlineFrame, pixel: number): void {
    this.stats.draws = 0;
    this.stats.drawn = 0;
    if (!this.count) return;
    this.pixel[0] = pixel;
    this.levels(frame.camera.pos, pixel);
  }

  /** Draws the figures of `round` into the outline's scratch target (bound, cleared, depth test on). */
  drawRound(
    gl: WebGL2RenderingContext,
    frame: OutlineFrame,
    applyFrame: ApplyFrame,
    round: number,
    view: Float32Array,
  ): void {
    if (!this.count) return;
    const zero = this.partition(round);
    const total = this.roundCount;
    if (!total) return;
    const p = this.program.use();
    applyFrame(p);
    this.far[0] = frame.far;
    // The figures' time on twos (EntityPass.drawInstances), not the frame's.
    this.time[0] = frame.timeTwos;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    p.set('uBound', this.bound).set('uView', view).set('uMode', 0).set('uCell', 0);
    if (this.clips) p.tex('uClips', this.clips);
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    const used = total * FIG_FLOATS;
    if (used > this.capacity) {
      this.capacity = this.sorted.length;
      gl.bufferData(gl.ARRAY_BUFFER, this.capacity * 4, gl.DYNAMIC_DRAW);
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.sorted, 0, used);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    if (zero > 0) {
      this.instancesFrom(gl, 0);
      this.drawLevel(gl, p, 0, zero);
    }
    if (total > zero) {
      this.instancesFrom(gl, zero);
      this.drawLevel(gl, p, 1, total - zero);
    }
    gl.disable(gl.CULL_FACE);
    gl.bindVertexArray(null);
  }

  /** The figures of `round` straight into the bound target, lines and all (direct.ts). */
  drawDirect(
    gl: WebGL2RenderingContext,
    frame: OutlineFrame,
    applyFrame: ApplyFrame,
    round: number,
    view: Float32Array,
    cell: boolean,
  ): void {
    if (!this.count) return;
    const zero = this.partition(round);
    const total = this.roundCount;
    if (!total) return;
    const p = this.program.use();
    applyFrame(p);
    this.far[0] = frame.far;
    this.time[0] = frame.timeTwos;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    p.set('uBound', this.bound)
      .set('uView', view)
      .set('uCell', cell ? 1 : 0);
    p.set('uEdge', this.edge).set('uAgain', this.again);
    p.set('uDbg', ((globalThis as any).__outlineCut ?? 0) & 128 ? 1 : 0);
    if (this.clips) p.tex('uClips', this.clips);
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    const used = total * FIG_FLOATS;
    if (used > this.capacity) {
      this.capacity = this.sorted.length;
      gl.bufferData(gl.ARRAY_BUFFER, this.capacity * 4, gl.DYNAMIC_DRAW);
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.sorted, 0, used);
    gl.enable(gl.CULL_FACE);
    for (let mode = 1; mode <= (((globalThis as any).__outlineCut ?? 0) & 512 ? 1 : 3); mode++) {
      directState(gl, mode, cell);
      p.set('uMode', mode);
      for (let level = 0; level < 2; level++) {
        const first = level ? zero : 0;
        const count = level ? total - zero : zero;
        if (!count) continue;
        this.instancesFrom(gl, first);
        if (mode === 1) this.drawLevel(gl, p, level, count);
        else {
          gl.drawElementsInstanced(
            gl.TRIANGLES,
            this.levelIndices[level]!,
            this.indexType,
            this.levelOffset[level]!,
            count,
          );
          this.stats.draws++;
        }
      }
    }
    directState(gl, 0, cell);
    gl.disable(gl.CULL_FACE);
    gl.bindVertexArray(null);
  }
}
