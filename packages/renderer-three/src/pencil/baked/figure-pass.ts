// Draws baked figures (issue 338) as instanced rigid part meshes, in place of the raymarched figure. Debug only: the
// debug kit loads it (`__debug.meshFigures`), the raymarched path stays the default.
//
// The pass is the same for every archetype. A `FigureRig` (humanoid-rig.ts for the humanoid) says which parts a figure
// wears and where each one goes in the pose drawn; `covers` leaves every figure its rig refuses to the raymarched pass.
//
// - Placement: the vertex shader runs the rig's pose (the code the raymarched figure and the worn gear run, on the
//   same instance floats and the same `uTime` on twos) and its `placePart`. The parts are closed (the bake caps each
//   where it meets its neighbour inside the figure), so overlapping parts draw the SDF's union through the depth test.
//   The vertices are kept in figure space at rest; the parts' rest frames are constants of the program.
// - Shading: the fragment shader runs the rig's `entPose()` and `entSurf` at the posed point, then entities.js's
//   lighting, pencil lays, rank ink and rank rim, line for line, on plain paper.
// - Lines: the pass draws each figure straight into its sprite cache cell or onto the entity target, and its contour,
//   second stroke and inner lines as the same mesh pushed out along its smooth normals, back faces only (direct.ts).
// - A draw a run of parts for the body and each hull. The parts every figure wears are one run; a look's own parts are
//   runs of the figures that wear them.
// - Two levels of each part: a figure less than `level1Across` px across on the target draws the bake's level 1 (a
//   fifth of the triangles), and goes back to level 0 past a tenth more.
//
// A frame allocates nothing: the instance floats go into an array that only grows, and up as uniforms (direct.ts
// FigureBatch).
import { flatIndices, Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import '../strokes.js';
import { ARCHETYPES, BOSS_PENCIL, ELITE_PENCIL, RANK_FLAG } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import { VERTEX_FLOATS } from '../gear/mesh';
import type { BakedModel } from './model';
import {
  DIRECT_FS,
  DIRECT_VS,
  FIG_FLOATS,
  FIG_FS,
  FIG_GLSL,
  FIG_VS,
  FigureBatch,
  directState,
  type FigureFrame,
  type LinedPass,
} from './direct';

/**
 * An archetype's parts and how to pose them, for `MeshFigurePass`. Its GLSL comes after the pass's declarations: the
 * instance's `ePose, eLook, eColA, eColB, eColC, eMove, eExtra, eSpare` (entities.js), `P_<part>` (each part's id),
 * `restO(part)` and `restB(part)` (the part's joint frame at rest: origin and basis, in figure space).
 */
export interface FigureRig {
  archetype: string;
  /** The part names, in id order. Parts every figure wears first: adjacent parts worn by the same figures share a draw. */
  parts: readonly string[];
  /** A part drawn from another's baked mesh, placed its own way (the humanoid's arrow is its bowstring's): name to name. */
  alias?: Readonly<Record<string, string>>;
  /** Parts (by baked name) drawn from level 0's mesh at level 1 too: the bowstring's level 1 is a sliver of 4 vertices. */
  keepLevel0?: readonly string[];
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
/** The pass's own vertex: position, normal, outline (figure space at rest), material slot, seam, part, cord. */
const FLOATS = 13;

const num = (v: number): string => v.toFixed(6);
const vec3At = (a: readonly number[], at: number): string =>
  `vec3(${num(a[at]!)}, ${num(a[at + 1]!)}, ${num(a[at + 2]!)})`;
const vec3Of = (c: readonly number[]): string => `vec3(${c.map((v) => v.toFixed(3)).join(', ')})`;

function vertexShader(rig: FigureRig, header: string, boundY: number, boundR: number): string {
  return glsl`
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec3 aOut;
layout(location = 3) in vec4 aInfo;
uniform mat4 uViewProj;
uniform vec4 uView;
uniform float uPixel, uFar;
${DIRECT_VS}
${FIG_GLSL}
${FIG_VS}
out vec3 vWorld, vFig, vNormal;
out vec4 vMatW;
flat out ivec4 vMats;
flat out float vLod;

#include <common>
#include <frame>
#ifdef FORM_STROKES
#include <slices>
out vec2 vStroke;
#endif

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${header}
${rig.vertexGlsl}

invariant gl_Position;

void main() {
  vAt = figureAt();
  vec4 iPosScale = uFig[vAt], iPose = uFig[vAt + 1], iLook = uFig[vAt + 2];
  vec4 iColA = uFig[vAt + 3], iColB = uFig[vAt + 4], iColC = uFig[vAt + 5];
  // Where the figure is drawn (direct.ts FIG_FLOATS).
  vec4 iPlace = uFig[vAt + 6];
  ePose = vec4(iPose.yzw, iColA.w);
  eLook = iLook;
  eColA = iColA.rgb; eColB = iColB.rgb; eColC = iColC.rgb;
  eMove = iColA.w; eExtra = iColB.w; eSpare = iColC.w;
  rigPose();
  int slot = int(aInfo.x + 0.5);
  float seam = aInfo.y;
  int part = int(aInfo.z + 0.5);
  vec3 nFig = aNormal, oFig = aOut;
  vec3 p = placePart(part, aPos, nFig, oFig, aInfo.w);
  nFig = normalize(nFig);
  oFig = normalize(oFig);

  float scale = iPosScale.w;
  float c = cos(iPose.x), s = sin(iPose.x);
  mat2 back = transpose(mat2(c, -s, s, c));
  vec3 world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  float dist = length(world - uCamPos);
  // The raymarched figure takes a ray within half a pixel of its surface as a hit (entities.js: d < 0.5 pix t), so its
  // body is half a pixel fatter than the SDF: a far figure's line is thin.
  float wLine = lineWidth(uPixel * dist / (scale * scale), iLook.w);
  p += oFig * hullPush(uPixel * dist / (scale * scale), wLine, p.xy, iLook.x);
  world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  dist = length(world - uCamPos);
  vWorld = world;
  vFig = p;
  vec3 nOut = uMode > 1.5 ? oFig : nFig;
  vNormal = vec3(back * nOut.xz, nOut.y).xzy;
#ifdef FORM_STROKES
  // The strokes are cut from the figure at rest, so they stay on it as it moves (strokes.js).
  vec3 toEye = uCamPos - iPosScale.xyz - vec3(0.0, ${boundY.toFixed(2)} * scale, 0.0);
  vStroke = formSlices(aPos, vec3(mat2(c, -s, s, c) * toEye.xz, toEye.y).xzy);
#endif
  vMatW = vec4(equal(ivec4(slot), ivec4(0, 1, 2, 3)));
  vMats = PART_MATS[part];
  // The sprite cache's level of detail (sprite-cache.ts measure): the figure's bound across on the target, in px.
  float bR = ${boundR.toFixed(2)} * scale * 1.1;
  float bD = max(length(iPosScale.xyz + vec3(0.0, ${boundY.toFixed(2)} * scale, 0.0) - uCamPos), bR * 1.01);
  float across = 2.0 * (bR * bD / sqrt(bD * bD - bR * bR) * 1.0824 * 1.03 + 0.02) / (bD * uPixel) + 2.0;
  vLod = clamp((across - 40.0) / 80.0, 0.0, 1.0);
  gl_Position = uViewProj * vec4(world, 1.0);
  // From the entity target (uView.xy) to the bound target (uView.zw), moved by the figure's offset.
  gl_Position.xy = gl_Position.xy * (uView.xy / uView.zw) + gl_Position.w * ((uView.xy + 2.0 * iPlace.xy) / uView.zw - 1.0);
  // The depth the raymarched figures write (distance over far), a seam a little behind its neighbour.
  float depth = dist + seam * ${SEAM_BIAS.toFixed(3)} * scale;
  gl_Position.z = (clamp(hullDepth(depth, iPlace.z, ${boundR.toFixed(4)} * scale, wLine * scale), 0.0, 0.9999) * 2.0 - 1.0) * gl_Position.w;
}
`;
}

function fragmentShader(rig: FigureRig, boundY: number, boundR: number): string {
  return glsl`
const vec2 BOUND = vec2(${boundY.toFixed(4)}, ${boundR.toFixed(4)});
in vec3 vWorld, vFig, vNormal;
in vec4 vMatW;
flat in ivec4 vMats;
flat in float vLod;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
uniform float uPixel;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
#ifdef FORM_STROKES
#include <strokes>
in vec2 vStroke;
#endif
${DIRECT_FS}
${FIG_GLSL}
${FIG_FS}

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${rig.fragmentGlsl}

void main() {
  vec2 hullC = hullFacing(vWorld, vNormal);
#ifdef FORM_STROKES
  float strokeG = length(vec2(dFdx(vStroke.x), dFdy(vStroke.x)));
#endif
  // Nothing past the figure's own rectangle (its cell).
  if (any(lessThan(gl_FragCoord.xy, fRect.xy)) || any(greaterThanEqual(gl_FragCoord.xy, fRect.zw))) discard;
  // Nor past the sphere the raymarched figure marches in (entities.js: 1.1 boundR round the bound's centre), which
  // cuts what reaches out of it (the lash on an attack's crack).
  vec3 fromC = vFig - vec3(0.0, BOUND.x, 0.0);
  if (dot(fromC, fromC) > BOUND.y * BOUND.y * 1.21) discard;
  // entities.js: the rank's pencil and the ink (a ranked monster keeps its own, hovered too).
  float flags = fLook.w;
  float rank = floor(flags / ${RANK_FLAG.toFixed(1)});
  bool boss = rank > 1.5;
  vec3 rankPencil = boss ? ${vec3Of(BOSS_PENCIL)} : ${vec3Of(ELITE_PENCIL)};
  bool hover = mod(flags, 4.0) >= 2.0;
  vec3 ink = hover ? P_VERMILION * 0.85 : INK_DARK;
  if (rank > 0.5) ink = mix(boss ? rankPencil * 0.8 : rankPencil * 0.62, ink, hover ? 0.5 : 0.0);
  if (uMode > 1.5) {
    hullInk(hullC, vWorld, vFig, fPosScale.w, fLook, fD, ink, 1.0, oColor, oAux);
    return;
  }
  float dist = length(vWorld - uCamPos);
  vec3 rdW = (vWorld - uCamPos) / dist;
  float scale = fPosScale.w;
  ePose = vec4(fPose.yzw, fColA.w); eLook = fLook;
  eColA = fColA.rgb; eColB = fColB.rgb; eColC = fColC.rgb;
  eMove = fColA.w; eExtra = fColB.w; eSpare = fColC.w;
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
  // Plain paper, as a sprite cell (bodyOut puts a live figure's grain back).
  vec3 page = PAPER;
#ifdef FORM_STROKES
  vec3 col = formColour(page, pig, cover, shade, s.soft, s.solid, vStroke, strokeG, uPixel * dist / scale);
#else
  float sheet = max(dot(fPosScale.xyz - uCamPos, uCamFwd), 0.5);
  vec3 rel = uCamPos + rdW * (sheet / dot(rdW, uCamFwd)) - fPosScale.xyz;
  vec2 boil = (hash22(vec2(uPencil.z, eLook.x * 91.0)) - 0.5) * 0.01;
  vec2 uv = vec2(dot(rel, uCamRight), dot(rel, uCamUp)) + vec2(eLook.x * 7.3, eLook.x * 3.1) + boil;
  vec2 lod = pencilLod(sheet);
  float m1 = mix(pencilLay(uv, lod, cover, s.soft, SLANT, eLook.x), step(0.02, cover), s.solid);
  vec3 col = layOn(page, pig, m1);
  // A small figure (vLod < 0.25) has only the hard shade lay of the two, as the raymarched one.
  float m2 = pencilLay(uv, lod, shade * 0.8, 0.0, SLANT - 0.105, eLook.x + 5.0);
  if (vLod >= 0.25) m2 = mix(m2, pencilLay(uv, lod, shade * 0.8, 1.0, SLANT - 0.105, eLook.x + 5.0), 0.5);
  m2 *= 1.0 - s.solid;
  col = shadeOn(col, shadowPencil(pig), m2);
#endif
  if (rank > 0.5) {
    float rim = 1.0 - smoothstep(0.25, boss ? 0.65 : 0.5, abs(dot(N, rdW)));
    col = mix(col, rankPencil, rim * (boss ? 0.7 : 0.5));
  }
  float marks = smoothstep(0.25, 0.5, s.ink) * 0.85;
  col = inkOn(col, ink, marks);
  oColor = vec4(col, 1.0);
  bodyOut(dist, fD, fLook.w, marks, oColor, oAux);
}
`;
}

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
  /** The floats of a figure in `data` (`add` returns a multiple of it). */
  readonly stride: number;
}

export class MeshFigurePass implements MeshFigures, LinedPass {
  private readonly program: Program;
  private readonly rig: FigureRig;
  private readonly vao: WebGLVertexArrayObject;
  private readonly indexType: number;
  private readonly indexBytes: number;
  /** Each part's first index and index count in the merged mesh. */
  private readonly partFirst: Int32Array;
  private readonly partCount: Int32Array;
  private readonly batch = new FigureBatch();
  /** The parts each figure of the frame wears; the bins: the batch's figures wearing each part, as `uWho` takes them. */
  private readonly wears: (readonly number[])[] = [];
  /** Each figure of the frame's own record of its level (PencilEntity.meshLevel), for the hysteresis. */
  private readonly owners: { meshLevel: number }[] = [];
  private last: readonly number[] | null = null;
  private readonly binWho: Int32Array;
  private readonly binCount: Int32Array;
  /** The frame's runs of parts: index byte offset, index count, the figures and how many they are. */
  private readonly runOffset: Int32Array;
  private readonly runCount: Int32Array;
  private readonly runWho: Int32Array;
  private readonly runFigures: Int32Array;
  private runs = 0;
  private readonly far = new Float32Array(1);
  private readonly pixel = new Float32Array(1);
  private readonly time = new Float32Array(1);
  private linked = false;
  data = new Float32Array(FIG_FLOATS * 16);
  count = 0;
  readonly stride = FIG_FLOATS;
  readonly k = 1;
  readonly edge: number;
  readonly again: number;
  /**
   * A figure whose bound is less than this many px across on the target draws level 1. Level 1's p99 error is about
   * 8 mm of a bound 2.4 across, so 300 px keeps it within a pixel. 0: level 0 always. A figure at level 1 goes back to
   * level 0 only past a tenth more (the hysteresis), so a camera shake at the limit does not flicker.
   */
  level1Across = 300;
  private level = new Uint8Array(16);
  readonly boundR: number;
  readonly boundY: number;
  /**
   * Level 0's mesh (vertices, triangles, seam vertices, parts) and level 1's, and of the last frame: the draw calls, the
   * figures at level 1 and the triangles drawn.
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
    const byLevel = [0, 1].map(
      (level) =>
        new Map(models.flatMap((m) => m.parts.filter((p) => p.lod === level).map((p) => [p.name, p] as const))),
    );
    const parts = [0, 1].flatMap((level) =>
      rig.parts.map((name) => {
        const baked = rig.alias?.[name] ?? name;
        const p = byLevel[rig.keepLevel0?.includes(baked) ? 0 : level]!.get(baked);
        if (!p) throw new Error(`no baked part ${name} level ${level} for the ${rig.archetype} rig`);
        return p;
      }),
    );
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
        v[dst + 12] = p.vertices[src + 11]!;
        seam += isSeam ? 1 : 0;
      }
      for (let i = 0; i < p.indices.length; i++) indices[at + i] = p.indices[i]! + base;
      this.partFirst[at2] = at;
      this.partCount[at2] = p.indices.length;
      base += count;
      at += p.indices.length;
    });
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
    this.binWho = new Int32Array(2 * n);
    this.binCount = new Int32Array(2 * n);
    this.runOffset = new Int32Array(2 * n);
    this.runCount = new Int32Array(2 * n);
    this.runWho = new Int32Array(2 * n);
    this.runFigures = new Int32Array(2 * n);

    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, v, gl.STATIC_DRAW);
    for (let i = 0; i < 4; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, i < 3 ? 3 : 4, gl.FLOAT, false, FLOATS * 4, i * 12);
    }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, flatIndices(gl, indices), gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    this.vao = vao;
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
    this.edge = def.outline ?? 1;
    this.again = def.again ?? 0.3;
    this.program = new Program(
      gl,
      'mesh-figure:' + rig.archetype,
      vertexShader(rig, header, def.boundY, def.boundR),
      fragmentShader(rig, def.boundY, def.boundR),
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
    if ((this.count + 1) * FIG_FLOATS > this.data.length) {
      const bigger = new Float32Array(this.data.length * 2);
      bigger.set(this.data);
      this.data = bigger;
    }
    if (this.count >= this.level.length) this.level = new Uint8Array(this.level.length * 2);
    this.wears[this.count] = this.last!;
    this.owners[this.count] = owner;
    return this.count++ * FIG_FLOATS;
  }

  /**
   * Sorts the batch's figures into per-part bins (a part at level 1 is its own bin), and the parts into runs: adjacent
   * parts worn by the same figures. `hull`: every figure's parts at level 1.
   */
  private bin(hull: boolean): void {
    const n = this.rig.parts.length;
    const n2 = 2 * n;
    const counts = this.binCount;
    const who = this.binWho;
    counts.fill(0);
    who.fill(0);
    for (let i = 0; i < this.batch.count; i++) {
      const f = this.batch.figures[i]!;
      const parts = this.wears[f]!;
      const off = hull ? n : this.level[f]! * n;
      for (let k = 0; k < parts.length; k++) {
        const q = parts[k]! + off;
        who[q] = who[q]! | (i << (4 * counts[q]!));
        counts[q] = counts[q]! + 1;
      }
    }
    let runs = 0;
    for (let q = 0; q < n2;) {
      const c = counts[q]!;
      if (!c) {
        q++;
        continue;
      }
      let e = q + 1;
      while (e < n2 && counts[e] === c && who[e] === who[q]) e++;
      this.runOffset[runs] = this.partFirst[q]! * this.indexBytes;
      this.runCount[runs] = this.partFirst[e - 1]! + this.partCount[e - 1]! - this.partFirst[q]!;
      this.runWho[runs] = who[q]!;
      this.runFigures[runs] = c;
      runs++;
      q = e;
    }
    this.runs = runs;
  }

  private drawRuns(gl: WebGL2RenderingContext, p: Program): void {
    for (let r = 0; r < this.runs; r++) {
      const n = this.runCount[r]!;
      const figures = this.runFigures[r]!;
      p.set('uWho', this.runWho[r]!);
      gl.drawElementsInstanced(gl.TRIANGLES, n, this.indexType, this.runOffset[r]!, figures);
      this.stats.drawn += (n / 3) * figures;
    }
    this.stats.draws += this.runs;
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
      const o = f * FIG_FLOATS;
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

  /** The figures' levels (direct.ts placed them). */
  setup(frame: FigureFrame, pixel: number): void {
    this.stats.draws = 0;
    this.stats.drawn = 0;
    if (!this.count) return;
    this.pixel[0] = pixel;
    this.levels(frame.camera.pos, pixel);
  }

  /**
   * The figures of `round` straight into the bound target, lines and all (direct.ts): the body, then the contour
   * and the inner lines.
   */
  drawDirect(
    gl: WebGL2RenderingContext,
    frame: FigureFrame,
    applyFrame: ApplyFrame,
    round: number,
    view: Float32Array,
    cell: boolean,
  ): void {
    let at = this.batch.take(this.data, this.count, round, 0);
    if (!this.batch.count) return;
    const p = this.program.use();
    applyFrame(p);
    this.far[0] = frame.far;
    // The figures' time on twos (EntityPass.drawInstances), not the frame's.
    this.time[0] = frame.timeTwos;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    p.set('uView', view)
      .set('uCell', cell ? 1 : 0)
      .set('uEdge', this.edge)
      .set('uAgain', this.again);
    gl.bindVertexArray(this.vao);
    gl.enable(gl.CULL_FACE);
    while (this.batch.count) {
      this.batch.send(gl, p);
      this.bin(false);
      directState(gl, 1, cell);
      p.set('uMode', 1);
      this.drawRuns(gl, p);
      this.bin(true);
      for (let mode = 2; mode <= 3; mode++) {
        directState(gl, mode, cell);
        p.set('uMode', mode);
        this.drawRuns(gl, p);
      }
      at = this.batch.take(this.data, this.count, round, at);
    }
    directState(gl, 0, cell);
    gl.disable(gl.CULL_FACE);
    gl.bindVertexArray(null);
  }
}
