// Draws the modelled hero (docs/decisions.md "The heroes are modelled"): a skinned mesh in place of the humanoid's parts,
// for every player's figure where the setting has the new style and the figures are drawn as meshes (PencilView
// `setHeroStyle`). Townsfolk stay the humanoid.
//
// It stands beside baked/figure-pass.ts in the same MeshFigureSet, as `hero`, and is drawn the same way (direct.ts): into
// the sprite cache's cell or live, the body, then the contour and the inner lines as the mesh pushed out, level 1 for the
// lines and for a small figure. What differs:
// - each vertex is carried by up to three bones (pose.ts), so a joint bends without a seam;
// - the surface, the strokes and the line's width are the hero's own (surface.ts). The vertex gives the outline's weight,
//   so a finger has a finer line than a skirt's hem, and there is no second sketch line;
// - it takes only the players' kits (looks.ts); the humanoid's pass draws the rest.
// A frame allocates nothing.
import { flatIndices, Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import '../strokes.js';
import { ARCHETYPES } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import {
  directState,
  FIG_FLOATS,
  FIG_FS,
  FIG_GLSL,
  FIG_VS,
  FigureBatch,
  type FigureFrame,
  type LinedPass,
} from '../baked/direct';
import type { MeshFigures } from '../baked/figure-pass';
import type { GearPass } from '../gear/pass';
import { WAY_MASK } from '../gait';
import { heroParts } from './looks';
import { HERO_VERTEX_BYTES, type HeroModel } from './model';
import { heroGear } from './gear';
import { heroSkeleton } from './pose';
import { HERO_LINE, heroSurface } from './surface';

type ApplyFrame = (program: Program) => void;

const num = (v: number): string => v.toFixed(4);

const vertexShader = (m: HeroModel, R: number): string => glsl`
layout(location = 0) in vec4 aPos;
layout(location = 1) in vec4 aNormal;
layout(location = 2) in vec4 aOut;
layout(location = 3) in vec4 aBones; // floats: the warm-up (renderer.js warmProgram) draws without arrays
layout(location = 4) in vec4 aWeights;
layout(location = 5) in vec2 aStroke;
uniform mat4 uViewProj;
uniform vec4 uView;
uniform float uPixel, uFar, uMode, uCell;
${FIG_GLSL}
${FIG_VS}
out vec3 vWorld, vFig, vNormal, vRest;
out vec4 vStroke;
flat out int vMat;

#include <common>
#include <frame>

vec4 ePose, eLook;
float eExtra, eSpare;
${heroSkeleton(m)}
#include <slices>
invariant gl_Position;

void main() {
  vAt = figureAt();
  vec4 iPosScale = uFig[vAt], iPose = uFig[vAt + 1], iPlace = uFig[vAt + 6];
  eLook = uFig[vAt + 2];
  ePose = vec4(iPose.yzw, uFig[vAt + 3].w);
  eExtra = uFig[vAt + 4].w; eSpare = uFig[vAt + 5].w;
  basePose();
  vec3 rest = aPos.xyz * 2.0, n = normalize(aNormal.xyz), o = normalize(aOut.xyz);
  vec3 p = skin(rest, ivec3(aBones.xyz), aWeights.xyz, n, o);
  float scale = iPosScale.w, c = cos(iPose.x), s = sin(iPose.x);
  mat2 back = transpose(mat2(c, -s, s, c));
  vec3 world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  float pix = uPixel * length(world - uCamPos) / scale;
  // The line: never under a pixel and a half, finer where the model says so, and swelling a little along it.
  float w = max(${num(HERO_LINE.px)} * pix, ${num(HERO_LINE.least)}) * aPos.w * 2.0 * mix(0.8, 1.2, vnoise(rest.xy * 7.0 + rest.z * 5.0 + eLook.x * 9.0));
  w = max(w, 1.25 * pix);
  float push = uMode > 2.5 ? ${num(HERO_LINE.inner)} * w : uMode > 1.5 ? w : 0.4 * pix;
  p += o * push;
  world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  float dist = length(world - uCamPos);
  vWorld = world; vFig = p; vRest = rest;
  vec3 nOut = uMode > 1.5 ? o : n;
  vNormal = vec3(back * nOut.xz, nOut.y).xzy;
  vec3 toEye = uCamPos - iPosScale.xyz - vec3(0.0, 0.8 * scale, 0.0);
  vec2 st = aNormal.w > 0.5 ? aStroke * 4.0 : formSlices(rest, vec3(mat2(c, -s, s, c) * toEye.xz, toEye.y).xzy);
  vStroke = vec4(st, aWeights.w, push);
  vMat = int(aBones.w);
  gl_Position = uViewProj * vec4(world, 1.0);
  gl_Position.xy = gl_Position.xy * (uView.xy / uView.zw) + gl_Position.w * ((uView.xy + 2.0 * iPlace.xy) / uView.zw - 1.0);
  // direct.ts hullDepth, with this line's width.
  float depth;
  if (uMode > 1.5 && uMode < 2.5) depth = uCell > 0.5 ? 0.95 : (iPlace.z + 1.21 * ${num(R)} * scale) / uFar;
  else {
    float d = dist + (uMode > 2.5 ? 2.0 * w * scale : 0.0);
    depth = uCell > 0.5 ? 0.5 + (d - iPlace.z) / (4.0 * ${num(R)} * scale) : d / uFar;
  }
  gl_Position.z = (clamp(depth, 0.0, 0.9999) * 2.0 - 1.0) * gl_Position.w;
}
`;

const fragmentShader = (m: HeroModel, Y: number, R: number): string => glsl`
in vec3 vWorld, vFig, vNormal, vRest;
in vec4 vStroke;
flat in int vMat;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
uniform float uPixel, uMode, uCell;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
#include <strokes>
${FIG_GLSL}
${FIG_FS}

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eExtra, eSpare;
const vec3 J_head = vec3(${m.joints['head']!.map(num).join(', ')}), J_haR = vec3(${m.joints['haR']!.map(num).join(', ')});
float faceOf() { return mod(floor((eSpare + 0.5) / 8.0), 8.0); }
${heroSurface(m)}

void main() {
  vec3 N = normalize(vNormal);
  vec3 eye = vWorld - uCamPos;
  float dist = length(eye);
  vec3 rdW = eye / dist;
  // For the hulls (direct.ts hullFacing): how far in from the shell's outline, and its gradient; outside any branch.
  float fc = max(dot(N, rdW), 0.0);
  float facing = 1.0 - sqrt(max(1.0 - fc * fc, 0.0));
  float fg = length(vec2(dFdx(facing), dFdy(facing)));
  float g = length(vec2(dFdx(vStroke.x), dFdy(vStroke.x)));
  if (any(lessThan(gl_FragCoord.xy, fRect.xy)) || any(greaterThanEqual(gl_FragCoord.xy, fRect.zw))) discard;
  vec3 fromC = vFig - vec3(0.0, ${num(Y)}, 0.0);
  if (dot(fromC, fromC) > ${num(R * R * 1.21)}) discard;
  float flags = fLook.w, ghost = mod(flags, 2.0), scale = fPosScale.w;
  vec3 ink = mod(flags, 4.0) >= 2.0 ? P_VERMILION * 0.85 : INK_DARK;
  float px = uPixel * dist / scale;
  if (uMode > 1.5) {
    bool inner = uMode > 2.5;
    float h = vStroke.w, minD = max(h - px * facing / max(fg, 1e-6), 0.0);
    // Ink to its full weight but for the last pixel.
    float e = smoothstep(h, h - min(max(1.1 * px, 0.25 * h), 0.8 * h), minD) * (inner ? 0.9 : 1.0);
    if (e < 0.004) discard;
    float line = inner ? e * 0.5 : e;
    oColor = vec4(ink * e, e);
    oAux = uCell > 0.5 ? vec4(dist - fD, line + 2.0 * ghost + (inner ? 4.0 : 0.0), 0.0, 1.0) : vec4(dist, ghost, line, 1.0);
    return;
  }
  ePose = vec4(fPose.yzw, fColA.w); eLook = fLook;
  eColA = fColA.rgb; eColB = fColB.rgb; eColC = fColC.rgb;
  eExtra = fColB.w; eSpare = fColC.w;
  Surf s = newSurf();
  gPx = px;
  gDecal = vec4(0.0);
  float calm;
  heroSurf(vRest, vMat, vStroke.xy, s, N, calm);

  // The light of entities.js (a surface that looks down is in shade), leant to the sun so that a side turns, and the
  // model's own shade (under an arm, the fringe, the hem).
  vec3 sun = normalize(vec3(uSunDir.x * 0.8, 1.0, uSunDir.z * 0.8));
  float shade = smoothstep(0.62, -0.5, dot(N, sun)) * 0.9;
  shade = max(shade, (1.0 - eLook.z) * 0.75);
  shade = 1.0 - (1.0 - shade) * mix(0.3, 1.0, smoothstep(0.2, 0.95, vStroke.z));
  float pool = lightPool(vWorld, N);
  float lift = max(s.glow, eLook.y);
  vec3 pig = mix(s.albedo, nightPencil(s.albedo), uNight * (1.0 - max(pool, s.glow)) * 0.8);
  float cover = s.cover * (1.0 - 0.9 * eLook.y);
  shade *= (1.0 - lift) * (1.0 - 0.5 * pool);

  // Where a surface lies flat to the strokes' slices (their gradient on it goes to nothing) there is tone only.
  float flatly = smoothstep(0.55, 0.25, g / px);
  g = clamp(g, 0.45 * px, 6.0 * px);
  vec2 lod = strokeLod(g), hand = strokeHand(vStroke.xy);
  // A small figure is mostly tone: the strokes are its texture, not a pattern over it.
  float soft = max(max(calm, flatly), 0.92 * smoothstep(0.005, 0.013, px));
  vec3 col = layOn(PAPER, pig, formLay(vStroke.xy, lod, hand, cover, soft));
  vec3 dark = vMat == 0 ? mix(mix(P_APRICOT, P_ROSE, 0.4), nightPencil(P_ROSE), uNight * 0.6) : shadowPencil(pig);
  col = shadeOn(col, dark, shade * mix(0.42, 0.6, soft));
  float hatch = formHatch(vStroke.xy, lod, hand, smoothstep(0.15, 0.9, shade) * 0.7, g) * (1.0 - soft) * (1.0 - s.solid);
  col = shadeOn(col, dark, hatch * 0.6);
  float decal = 1.0 - 0.8 * eLook.y;
  col = col * (1.0 - gDecal.a * decal) + gDecal.rgb * decal;
  float marks = smoothstep(0.25, 0.5, s.ink) * 0.85;
  col = inkOn(col, ink, marks);
  oColor = vec4(col, 1.0);
  if (uCell > 0.5) oAux = vec4(dist - fD, marks * 0.5 + 2.0 * ghost + 4.0, 0.0, 1.0);
  else {
    oColor.rgb *= paperSheet(gl_FragCoord.xy).r / PAPER.r;
    oAux = vec4(dist, ghost, marks * 0.5, 1.0);
  }
}
`;

/** The gear pass' style (`GearPass.useStyle`) of what the hero wears. */
const HERO_GEAR = 1;

export class HeroPass implements MeshFigures, LinedPass {
  /** As MeshFigureSet files its passes. */
  readonly rig = { archetype: 'hero' };
  /** The gear pass' style of what it wears (gear.ts). */
  readonly gearStyle = HERO_GEAR;
  private readonly program: Program;
  private readonly programs: Program[];
  private readonly vao: WebGLVertexArrayObject;
  private readonly partFirst: Int32Array;
  private readonly partCount: Int32Array;
  private readonly names: string[];
  private readonly looks = new Map<number, readonly number[] | null>();
  private readonly batch = new FigureBatch();
  private readonly wears: (readonly number[])[] = [];
  private readonly owners: { meshLevel: number }[] = [];
  private last: readonly number[] | null = null;
  private readonly binWho: Int32Array;
  private readonly binCount: Int32Array;
  private readonly pixel = new Float32Array(1);
  private readonly time = new Float32Array(1);
  private readonly farAt = new Float32Array(1);
  private level = new Uint8Array(16);
  private linked = false;
  data = new Float32Array(FIG_FLOATS * 16);
  count = 0;
  readonly stride = FIG_FLOATS;
  readonly k = 1;
  readonly edge = 1;
  readonly again = 0;
  readonly boundR: number;
  readonly boundY: number;
  /** A figure less than this many px across draws level 1 (figure-pass.ts); 0: never. */
  level1Across = 220;
  readonly stats = { vertices: 0, triangles: 0, vertices1: 0, triangles1: 0, bytes: 0, draws: 0, drawn: 0, level1: 0 };

  constructor(gl: WebGL2RenderingContext, model: HeroModel, gear: GearPass, bytes = 0) {
    const names = (this.names = [...new Set(model.parts.map((p) => p.name))]);
    const n = names.length;
    this.partFirst = new Int32Array(2 * n);
    this.partCount = new Int32Array(2 * n);
    this.binWho = new Int32Array(2 * n);
    this.binCount = new Int32Array(2 * n);
    let indices = 0;
    for (const p of model.parts) {
      indices += p.indices;
    }
    const index = new Uint32Array(indices);
    let base = 0;
    let at = 0;
    for (const p of model.parts) {
      const q = names.indexOf(p.name) + p.lod * n;
      this.partFirst[q] = at;
      this.partCount[q] = p.indices;
      for (let i = 0; i < p.indices; i++) index[at + i] = model.indices[at + i]! + base;
      base += p.vertices;
      at += p.indices;
      if (p.lod) {
        this.stats.vertices1 += p.vertices;
        this.stats.triangles1 += p.indices / 3;
      } else {
        this.stats.vertices += p.vertices;
        this.stats.triangles += p.indices / 3;
      }
    }
    this.stats.bytes = bytes;
    this.vao = gl.createVertexArray();
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, model.vertices, gl.STATIC_DRAW);
    const S = HERO_VERTEX_BYTES;
    for (let i = 0; i < 6; i++) gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(0, 4, gl.SHORT, true, S, 0);
    gl.vertexAttribPointer(1, 4, gl.BYTE, true, S, 8);
    gl.vertexAttribPointer(2, 4, gl.BYTE, true, S, 12);
    gl.vertexAttribPointer(3, 4, gl.UNSIGNED_BYTE, false, S, 16);
    gl.vertexAttribPointer(4, 4, gl.UNSIGNED_BYTE, true, S, 20);
    gl.vertexAttribPointer(5, 2, gl.SHORT, true, S, 24);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, flatIndices(gl, index), gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    const def = ARCHETYPES.get('humanoid') as { boundY: number; boundR: number };
    this.boundR = def.boundR;
    this.boundY = def.boundY;
    this.program = new Program(
      gl,
      this.rig.archetype,
      vertexShader(model, def.boundR),
      fragmentShader(model, def.boundY, def.boundR),
    );
    // What it wears is drawn to fit, by a program of its own.
    this.programs = [this.program, gear.useStyle(HERO_GEAR, heroGear(model))];
  }

  warm(): Program[] {
    return this.programs;
  }

  ready(): boolean {
    return (this.linked ||= this.programs.every((p) => p.poll()));
  }

  /** Asked as `hero` by the view, and as the figure's own archetype by MeshFigureSet.stage. */
  covers(_archetype: string, extra: number, spare: number): boolean {
    if (!this.linked) return false;
    const bits = Math.round(spare) & ~(56 | WAY_MASK);
    const key = Math.round(extra) * 1048576 + bits;
    let parts = this.looks.get(key);
    if (parts === undefined) {
      const wanted = heroParts(Math.round(extra), bits);
      parts = wanted
        ? Object.freeze(
            wanted
              .map((w) => this.names.indexOf(w))
              .filter((i) => i >= 0)
              .sort((a, b) => a - b),
          )
        : null;
      this.looks.set(key, parts);
    }
    this.last = parts;
    return parts !== null;
  }

  begin(): void {
    this.count = 0;
    this.ready();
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

  setup(frame: FigureFrame, pixel: number): void {
    this.stats.draws = this.stats.drawn = this.stats.level1 = 0;
    this.pixel[0] = pixel;
    const cam = frame.camera.pos as ArrayLike<number>;
    for (let f = 0; f < this.count; f++) {
      const o = f * FIG_FLOATS;
      const d = this.data;
      const scale = d[o + 3]!;
      const D = Math.hypot(d[o]! - cam[0]!, d[o + 1]! + this.boundY * scale - cam[1]!, d[o + 2]! - cam[2]!);
      const across = (2.2 * this.boundR * scale) / (Math.max(D, 0.1) * pixel);
      const owner = this.owners[f]!;
      // Back to level 0 only past a tenth more, so a figure at the limit does not flicker.
      const one = across < (owner.meshLevel ? this.level1Across * 1.1 : this.level1Across) ? 1 : 0;
      owner.meshLevel = one;
      this.level[f] = one;
      this.stats.level1 += one;
    }
  }

  private drawParts(gl: WebGL2RenderingContext, p: Program, hull: boolean): void {
    const n = this.names.length;
    const counts = this.binCount;
    const who = this.binWho;
    counts.fill(0);
    who.fill(0);
    for (let i = 0; i < this.batch.count; i++) {
      const f = this.batch.figures[i]!;
      const parts = this.wears[f]!;
      const off = hull || this.level[f] ? n : 0;
      for (let k = 0; k < parts.length; k++) {
        const q = parts[k]! + off;
        who[q] = who[q]! | (i << (4 * counts[q]!));
        counts[q] = counts[q]! + 1;
      }
    }
    for (let q = 0; q < 2 * n;) {
      const c = counts[q]!;
      let e = q + 1;
      if (c) {
        // Adjacent parts worn by the same figures are one draw.
        while (e < 2 * n && counts[e] === c && who[e] === who[q]) e++;
        const first = this.partFirst[q]!;
        const count = this.partFirst[e - 1]! + this.partCount[e - 1]! - first;
        p.set('uWho', who[q]!);
        gl.drawElementsInstanced(gl.TRIANGLES, count, gl.UNSIGNED_INT, first * 4, c);
        this.stats.draws++;
        this.stats.drawn += (count / 3) * c;
      }
      q = e;
    }
  }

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
    this.farAt[0] = frame.far;
    this.time[0] = frame.timeHero;
    p.set('uTime', this.time).set('uViewProj', frame.camera.viewProj).set('uFar', this.farAt).set('uPixel', this.pixel);
    p.set('uView', view).set('uCell', cell ? 1 : 0);
    gl.bindVertexArray(this.vao);
    gl.enable(gl.CULL_FACE);
    while (this.batch.count) {
      this.batch.send(gl, p);
      for (let mode = 1; mode <= 3; mode++) {
        directState(gl, mode, cell);
        p.set('uMode', mode);
        this.drawParts(gl, p, mode > 1);
      }
      at = this.batch.take(this.data, this.count, round, at);
    }
    directState(gl, 0, cell);
    gl.disable(gl.CULL_FACE);
    gl.bindVertexArray(null);
  }
}
