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
// - Lines: the pass draws each figure into its own rectangle of the outline's scratch target (outline.ts), which draws
//   the contour, the second stroke and the inner lines from the figure's silhouette in screen space and puts the figure
//   into its sprite cache cell or onto the entity target. The scratch target's aux carries the depth from the
//   figure's centre, the ink marks and the figure-space x, y.
// - Two draws a run of parts: depth, then colour. The parts every figure wears are one run; a look's own parts are runs
//   of the figures that wear them.
// - Two levels of each part: a figure less than `level1Across` px across on the target draws the bake's level 1 (a
//   fifth of the triangles), and goes back to level 0 past a tenth more.
//
// A frame allocates nothing: the instance floats and the part bins go into arrays that only grow, and up to the GPU
// through two float textures.
import { Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import { ARCHETYPES, BOSS_PENCIL, ELITE_PENCIL, INSTANCE_FLOATS, RANK_FLAG } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import { VERTEX_FLOATS } from '../gear/mesh';
import type { BakedModel } from './model';
import { DIRECT_FS, DIRECT_VS, directState } from './direct';
import { FIG_FLOATS, type OutlinedPass, type OutlineFrame } from './outline';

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
/** Texels of a figure in the instance texture, and the width of the bins' texture. */
const ROW = FIG_FLOATS / 4;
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
layout(location = 3) in vec4 aInfo;
uniform highp sampler2D uInst;
uniform highp sampler2D uWho;
uniform int uWhoBase;
uniform mat4 uViewProj;
uniform vec4 uView;
uniform float uPixel, uFar;
${DIRECT_VS}
out vec3 vWorld, vFig, vNormal;
out float vSeam;
out vec4 vMatW;
flat out ivec4 vMats;
flat out vec4 vPosScale, vPose, vLook, vColA, vColB, vColC, vRect;
flat out float vLod, vD;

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
  // Where the outline placed the figure (outline.ts FIG_FLOATS): its offset to the scratch target, its distance D,
  // and its rectangle there.
  vec4 iPlace = texelFetch(uInst, ivec2(6, who), 0);
  vRect = texelFetch(uInst, ivec2(7, who), 0);
  vD = iPlace.z;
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
  // From the entity target (uView.xy) to the scratch target (uView.zw), moved by the figure's offset.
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
in float vSeam;
in vec4 vMatW;
flat in ivec4 vMats;
flat in vec4 vPosScale, vPose, vLook, vColA, vColB, vColC, vRect;
flat in float vLod, vD;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
uniform float uPixel, uDepthOnly;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
${DIRECT_FS}

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${rig.fragmentGlsl}

void main() {
  vec2 hullC = hullFacing(vWorld, vNormal);
  // Nothing past the figure's own rectangle of the scratch target.
  if (any(lessThan(gl_FragCoord.xy, vRect.xy)) || any(greaterThanEqual(gl_FragCoord.xy, vRect.zw))) discard;
  // Nor past the sphere the raymarched figure marches in (entities.js: 1.1 boundR round the bound's centre), which
  // cuts what reaches out of it (the lash on an attack's crack).
  vec3 fromC = vFig - vec3(0.0, BOUND.x, 0.0);
  if (dot(fromC, fromC) > BOUND.y * BOUND.y * 1.21) discard;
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
  if (uMode > 1.5) {
    hullInk(hullC, vWorld, vFig, vPosScale.w, vLook, vD, ink, 1.0, oColor, oAux);
    return;
  }
  float dist = length(vWorld - uCamPos);
  vec3 rdW = (vWorld - uCamPos) / dist;
  float scale = vPosScale.w;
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
  // Plain paper, as a sprite cell (the outline puts a live figure's grain back).
  vec3 page = PAPER;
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
  // The outline's aux: the depth from the figure's centre, the marks (a line of the cell's), and entities.js's pe.
  oAux = vec4(dist - vD, marks * 0.5, vFig.xy);
  if (uMode > 0.5) bodyOut(dist, vD, vLook.w, marks, oColor, oAux);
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

export class MeshFigurePass implements MeshFigures, OutlinedPass {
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
   * figures at level 1 and the triangles drawn (each of the two draws).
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
    for (let i = 0; i < 4; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, i < 3 ? 3 : 4, gl.FLOAT, false, FLOATS * 4, i * 12);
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
   * Sorts the figures of `round` (outline.ts) into per-part bins (a part at level 1 is its own bin), and the parts into
   * runs: adjacent parts worn by the same figures.
   */
  private bin(round: number): number {
    const n = this.rig.parts.length;
    const n2 = 2 * n;
    const counts = this.binCount;
    const at = this.binAt;
    const level = this.level;
    counts.fill(0);
    let total = 0;
    for (let f = 0; f < this.count; f++) {
      if (this.data[f * FIG_FLOATS + INSTANCE_FLOATS + 3] !== round) continue;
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
      if (this.data[f * FIG_FLOATS + INSTANCE_FLOATS + 3] !== round) continue;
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
    this.stats.drawn += drawn;
    return total;
  }

  private sameBin(a: number, b: number, count: number): boolean {
    for (let i = 0; i < count; i++) if (this.who[a + i] !== this.who[b + i]) return false;
    return true;
  }

  private uploadWho(gl: WebGL2RenderingContext, total: number): void {
    gl.bindTexture(gl.TEXTURE_2D, this.whoTex);
    const rows = Math.ceil(total / WHO_WIDTH);
    if (rows > this.whoRows) {
      this.whoRows = this.who.length / WHO_WIDTH;
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.R32F, WHO_WIDTH, this.whoRows, 0, gl.RED, gl.FLOAT, null);
    }
    if (rows) gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, WHO_WIDTH, rows, gl.RED, gl.FLOAT, this.who);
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

  /** The figures' levels, and their floats up to the GPU (the outline placed them). */
  setup(gl: WebGL2RenderingContext, frame: OutlineFrame, pixel: number): void {
    this.stats.draws = 0;
    this.stats.drawn = 0;
    if (!this.count) return;
    this.pixel[0] = pixel;
    this.levels(frame.camera.pos, pixel);
    gl.bindTexture(gl.TEXTURE_2D, this.instTex);
    if (this.count > this.instRows) {
      this.instRows = this.data.length / FIG_FLOATS;
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, ROW, this.instRows, 0, gl.RGBA, gl.FLOAT, null);
    }
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, ROW, this.count, gl.RGBA, gl.FLOAT, this.data);
  }

  /**
   * Draws the figures of `round` into the outline's scratch target (bound, cleared, depth test on): depth first, so the
   * pencil shading runs once a pixel (gear/pass.ts), then colour.
   */
  drawRound(
    gl: WebGL2RenderingContext,
    frame: OutlineFrame,
    applyFrame: ApplyFrame,
    round: number,
    view: Float32Array,
  ): void {
    if (!this.count) return;
    const total = this.bin(round);
    if (!total) return;
    this.uploadWho(gl, total);
    this.stats.draws += this.runs * 2;
    const p = this.program.use();
    applyFrame(p);
    this.far[0] = frame.far;
    // The figures' time on twos (EntityPass.drawInstances), not the frame's.
    this.time[0] = frame.timeTwos;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    p.set('uView', view).set('uMode', 0).set('uCell', 0);
    p.tex('uInst', this.instTex).tex('uWho', this.whoTex);
    gl.bindVertexArray(this.vao);
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.colorMask(false, false, false, false);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    p.set('uDepthOnly', 1);
    if (!(((globalThis as any).__outlineCut ?? 0) & 16)) this.drawRuns(gl, p);
    gl.colorMask(true, true, true, true);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    p.set('uDepthOnly', 0);
    this.drawRuns(gl, p);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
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
    const total = this.bin(round);
    if (!total) return;
    this.uploadWho(gl, total);
    this.stats.draws += this.runs * 4;
    const p = this.program.use();
    applyFrame(p);
    this.far[0] = frame.far;
    this.time[0] = frame.timeTwos;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    p.set('uView', view)
      .set('uCell', cell ? 1 : 0)
      .set('uEdge', this.edge)
      .set('uAgain', this.again);
    p.set('uDbg', ((globalThis as any).__outlineCut ?? 0) & 128 ? 1 : 0);
    p.tex('uInst', this.instTex).tex('uWho', this.whoTex);
    gl.bindVertexArray(this.vao);
    gl.enable(gl.CULL_FACE);
    directState(gl, 1, cell);
    p.set('uMode', 1);
    gl.colorMask(false, false, false, false);
    p.set('uDepthOnly', 1);
    if (!(((globalThis as any).__outlineCut ?? 0) & 16)) this.drawRuns(gl, p);
    gl.colorMask(true, true, true, true);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    p.set('uDepthOnly', 0);
    this.drawRuns(gl, p);
    for (let mode = 2; mode <= (((globalThis as any).__outlineCut ?? 0) & 512 ? 1 : 3); mode++) {
      directState(gl, mode, cell);
      p.set('uMode', mode);
      this.drawRuns(gl, p);
    }
    directState(gl, 0, cell);
    gl.disable(gl.CULL_FACE);
    gl.bindVertexArray(null);
  }
}
