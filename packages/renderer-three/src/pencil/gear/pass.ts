// Draws worn and dropped items as instanced meshes (mesh.ts) into the entity target, after the raymarched figures
// and against their depth. A worn piece follows the humanoid skeleton in the vertex shader, is shaded by the same
// pencil functions as the figure, and is outlined by an inked hull. A frame allocates nothing: meshes are built the
// first time a look is seen, instance data goes into arrays that only grow.
import { SKELETON } from '../vendor/gfx/archetypes/humanoid.js';
import { flatIndices, Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/lighting.js';
import '../strokes.js';
import { INSTANCE_FLOATS } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import {
  ACCENTS,
  decodePiece,
  GEAR_PIECES,
  HATCH,
  itemArt,
  LINE_WEIGHT,
  rarityClass,
  type ItemRef,
  type Rgb,
  upgradeGlow,
} from './art';
import { Hold } from './forms';
import { gearMesh, VERTEX_FLOATS } from './mesh';
import { Mat } from './parts';

/** Outfit 0 means "dressed by the class kit"; the rest are the caller's. */
export const OUTFIT_ROWS = 256;
/** The vertex shader's hold of an item drawn alone (a drop, the item sheet). */
const ALONE = 20;
/** A figure's instance floats, then `[rarity class, hold, glow 0..2, 1 when the glow holds still]`. */
const PIECE_FLOATS = INSTANCE_FLOATS + 4;
/** Index of the helm among the worn pieces; the weapon is the first. */
const HELM = 2;

const vec3 = (c: Rgb): string => `vec3(${c.map((v) => (v / 255).toFixed(3)).join(', ')})`;
const floats = (a: readonly number[]): string => a.map((v) => v.toFixed(2)).join(', ');

/**
 * How worn gear is drawn on a figure of another skeleton (the modelled hero's: hero/gear.ts), as GLSL in place of the
 * humanoid's own below.
 */
export interface GearStyle {
  /** The skeleton (humanoid.js SKELETON). */
  skeleton: string;
  /** Where a worn piece goes: sets p, n and o from q, n and o, by `uHold`. */
  place: string;
  /** A bow's string tip (`uTip`) as the piece is scaled. */
  tip: string;
  /** The outline's width, figure units (`pix`: a pixel there). */
  line: string;
  /** The lines that set `col` from `s`, `N`, `shade`, `cover`, `pig` (below) and the strokes' `vStroke` and `strokeG`. */
  lay: string;
}

const PLACE = `
    mat3 turn = mat3(1.0);
    vec3 at = vec3(0.0);
    if (uHold == ${Hold.hand}) {
      vec3 side = normalize(cross(hBlade, vec3(0.0, 0.0, 1.0)) + 1e-3);
      turn = mat3(side, hBlade, normalize(cross(side, hBlade)));
      at = hHandR;
    } else if (uHold == ${Hold.upright}) at = hHandR + vec3(0.03, 0.0, 0.06);
    else if (uHold == ${Hold.bow}) { turn = mat3(vec3(0.0, 0.0, -1.0), vec3(0.0, 1.0, 0.0), vec3(1.0, 0.0, 0.0)); at = hHandL; }
    else if (uHold == ${Hold.arm}) { turn = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, -1.0, 0.0)); at = hHandR; }
    else if (uHold == ${Hold.shield}) at = hHandL + vec3(-0.05, 0.02, 0.07);
    else if (uHold == ${Hold.float}) at = hHandL + vec3(-0.11, 0.15 + 0.025 * sin(uTime * 2.2 + eLook.x * 6.28), 0.07);
    else if (uHold == ${Hold.back}) at = hChest + vec3(0.08, 0.04, -0.27);
    else if (uHold == ${Hold.head}) at = hHead;
    else if (uHold == ${Hold.chest}) at = hChest + vec3(0.0, -0.05, 0.0);
    else if (uHold == ${Hold.hips}) at = hHip + vec3(0.0, -0.07, 0.0);
    else if (uHold == ${Hold.hands}) at = limb < 0.0 ? hHandL : hHandR;
    else if (uHold == ${Hold.legs}) at = mix(kneeOf(limb), limb < 0.0 ? hFootL : hFootR, 0.55);
    else at = limb < 0.0 ? hFootL : hFootR;
    p = turn * q + at;
    n = turn * n;
    o = turn * o;`;

const LAY = `
    vec3 page = paperSheet(gl_FragCoord.xy);
#ifdef SLICED
    col = formColour(page, pig, cover, shade, s.soft, s.solid, vStroke, strokeG, uPixel * dist / scale);
#else
    float sheet = max(dot(vPosScale.xyz - uCamPos, uCamFwd), 0.5);
    vec3 rel = uCamPos + rdW * (sheet / dot(rdW, uCamFwd)) - vPosScale.xyz;
    vec2 boil = (hash22(vec2(uPencil.z, vLook.x * 91.0)) - 0.5) * 0.01;
    vec2 uv = vec2(dot(rel, uCamRight), dot(rel, uCamUp)) + vec2(vLook.x * 7.3, vLook.x * 3.1) + boil;
    vec2 lod = pencilLod(sheet);
    float m1 = mix(pencilLay(uv, lod, cover, s.soft, SLANT, vLook.x), step(0.02, cover), s.solid);
    col = layOn(page, pig, m1);
    // One shadow stroke layer, where a figure averages two: gear pieces are small.
    float m2 = pencilLay(uv, lod, shade * 0.8, 1.0, SLANT - 0.105, vLook.x + 5.0) * (1.0 - s.solid);
    col = shadeOn(col, shadowPencil(pig), m2);
#endif`;

const vertexShader = (style?: GearStyle): string => glsl`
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
layout(location = 10) in vec4 iPiece;
uniform mat4 uViewProj;
uniform int uHold;
uniform float uHull, uPixel, uPair, uFar;
uniform vec3 uCentre;
uniform vec2 uTip;
out vec3 vWorld, vNormal, vItem;
flat out vec4 vPosScale, vLook;
flat out vec2 vGlow;
flat out int vCls, vMat;

#include <common>
#include <frame>

vec4 ePose, eLook;
vec3 eColA, eColB, eColC;
float eMove, eExtra, eSpare;
${style?.skeleton ?? SKELETON}
#ifdef SLICED
#include <slices>
out vec2 vStroke;
#endif

const float WEIGHT[6] = float[6](${floats(LINE_WEIGHT)});

invariant gl_Position;

void main() {
  ePose = vec4(iPose.yzw, iColA.w);
  eLook = iLook;
  eMove = iColA.w; eExtra = iColB.w; eSpare = iColC.w;
  float scale = iPosScale.w;
  int cls = int(iPiece.x + 0.5);
  float limb = aInfo.y, cord = aInfo.z;
  vec3 q = aPos, p, n = aNormal, o = aOut;
  float fit = 1.0;

  if (uHold == ${ALONE}) {
    // Alone: a pair side by side, centred, held things on the diagonal, about 0.94 units across.
    q.x += limb * uPair;
    if (cord > 0.5) q += vec3(uTip.x, cord < 1.5 ? uTip.y : cord < 2.5 ? 0.0 : -uTip.y, 0.0);
    int form = int(iPiece.y + 0.5);
    float turn = form == ${Hold.hand} || form == ${Hold.upright} || form == ${Hold.arm} ? 0.7 : 0.0;
    mat2 tilt = mat2(cos(turn), sin(turn), -sin(turn), cos(turn));
    fit = 0.47 / max(uCentre.z + uPair, 0.16);
    p = vec3(tilt * (q.xy - uCentre.xy), q.z) * fit + vec3(0.0, 0.5, 0.0);
    n.xy = tilt * n.xy;
    o.xy = tilt * o.xy;
  } else {
    basePose();
${style?.place ?? PLACE}
    if (cord > 0.5) {
      // The string runs from tip to tip, drawn back to the right hand.
      vec2 tip = ${style?.tip ?? 'uTip'};
      vec3 top = hHandL + vec3(0.0, tip.y, -tip.x), low = hHandL + vec3(0.0, -tip.y, -tip.x);
      p = (cord < 1.5 ? top : cord < 2.5 ? mix((top + low) * 0.5, hHandR, hDraw) : low) + aPos;
      n = aNormal;
    }
  }

  float c = cos(iPose.x), s = sin(iPose.x);
  mat2 back = transpose(mat2(c, -s, s, c));
  vec3 world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  if (uHull > 0.5) {
    // The figure's outline width (entities.js), heavier with rarity: the weights are spread, as the icons' are, to
    // read at a figure's size.
    float weight = (1.0 + (WEIGHT[cls] - 1.0) * 1.7) * (1.0 + 0.75 * iPiece.z);
    float pix = uPixel * length(world - uCamPos) / scale;
    float w = cord > 0.5 ? 0.0 : ${style?.line ?? 'max(1.6 * pix, 0.03) * 0.6'} * weight;
    p += normalize(o) * w;
    world = iPosScale.xyz + vec3(back * p.xz, p.y).xzy * scale;
  }
  vWorld = world;
  float dist = length(world - uCamPos);
  vNormal = vec3(back * n.xz, n.y).xzy;
  vItem = aPos;
#ifdef SLICED
  // The strokes are cut from the piece itself (strokes.js).
  vec3 toEye = uCamPos - iPosScale.xyz - vec3(0.0, 0.8 * scale, 0.0);
  vStroke = formSlices(q * fit, vec3(mat2(c, -s, s, c) * toEye.xz, toEye.y).xzy);
#endif
  vPosScale = iPosScale;
  vLook = iLook;
  vCls = cls;
  vGlow = iPiece.zw;
  vMat = int(aInfo.x + 0.5);
  gl_Position = uViewProj * vec4(world, 1.0);
  // The depth the figures write (distance over far, entities.js), set here so that hidden fragments are rejected
  // before they are shaded. Pieces are small, so interpolating it across a triangle is close enough.
  gl_Position.z = (clamp(dist / uFar, 0.0, 0.9999) * 2.0 - 1.0) * gl_Position.w;
}
`;

const fragmentShader = (style?: GearStyle): string => glsl`
in vec3 vWorld, vNormal, vItem;
flat in vec4 vPosScale, vLook;
flat in vec2 vGlow;
flat in int vCls, vMat;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
uniform float uPixel, uHull, uDepthOnly;
uniform vec3 uTint;

#include <common>
#include <frame>
#include <pencil>
#include <lighting>
#ifdef SLICED
#include <strokes>
in vec2 vStroke;
#endif

const vec3 ACCENT[6] = vec3[6](${ACCENTS.map(vec3).join(', ')});
const float HATCHING[6] = float[6](${floats(HATCH)});
// An upgraded piece's glow (issue 192): a pale sky pencil from +5, a flame one from +7.
const vec3 GLOW_FAINT = vec3(0.52, 0.72, 0.88);
const vec3 GLOW_STRONG = vec3(0.96, 0.64, 0.27);

void gearSurf(int mat, int cls, vec3 p, inout Surf s) {
  vec3 accent = ACCENT[cls];
  if (mat == ${Mat.metal}) { s.albedo = mix(P_SLATE, accent, cls >= 2 ? 0.45 : 0.0); s.cover = cls >= 2 ? 0.42 : 0.22; }
  else if (mat == ${Mat.iron}) { s.albedo = P_CHARCOAL; s.cover = 0.72; }
  else if (mat == ${Mat.wood}) { s.albedo = P_BARK; s.cover = 0.82; }
  else if (mat == ${Mat.leather}) { s.albedo = P_UMBER; s.cover = 0.86; }
  else if (mat == ${Mat.cloth}) { s.albedo = uTint; s.cover = 0.85; }
  else if (mat == ${Mat.trim}) { s.albedo = accent; s.cover = 0.92; }
  else if (mat == ${Mat.glow}) { s.albedo = cls == 0 ? P_SKY : accent; s.cover = 0.7; s.glow = 0.45; }
  else if (mat == ${Mat.paper}) { s.albedo = P_CREAM; s.cover = 0.16; }
  else if (mat == ${Mat.ink}) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; }
  else { s.albedo = uTint * 0.62; s.cover = 0.9; }
  float hatch = HATCHING[cls];
  if (hatch > 0.0 && mat != ${Mat.ink} && mat != ${Mat.glow} && mat != ${Mat.paper}) {
    float pitch = cls == 5 ? 0.062 : 0.042;
    vec2 h = vec2(p.x + p.z, p.y);
    float one = penLine((fract((h.x + h.y) / pitch) - 0.5) * pitch);
    float two = hatch > 1.5 ? penLine((fract((h.x - h.y) / pitch) - 0.5) * pitch) : 0.0;
    s.ink = max(one, two) * 0.34;
  }
}

void main() {
  if (uDepthOnly > 0.5) {
    // The first pass only settles which surface is nearest; its colour is masked off.
    oColor = vec4(0.0);
    oAux = vec4(0.0);
    return;
  }
  float dist = length(vWorld - uCamPos);
  float flags = vLook.w;
  vec3 ink = mod(flags, 4.0) >= 2.0 ? P_VERMILION * 0.85 : INK_DARK;
  vec3 col = ink;
  float alpha = 1.0, line = 0.0;
  float glow = vGlow.x;
  vec3 aura = glow > 1.5 ? GLOW_STRONG : GLOW_FAINT;
  // The pencil's twos: the shimmer moves in steps, and not at all when it holds still (Graphics Low).
  float tick = floor(uTime * 8.0) / 8.0 * (1.0 - vGlow.y);
  if (uHull > 0.5) {
    alpha = mix(0.76, 1.0, vnoise(vItem.xy * 9.0 + vLook.x * 31.0));
    line = alpha;
    if (glow > 0.5) {
      // A hatched aura in place of the ink outline: the widened hull (VS) drawn in slanted strokes of the glow's
      // pencil that drift along, with ink showing between them.
      float dpr = max(uPencil.w, 1.0);
      float s = (gl_FragCoord.x * 0.883 + gl_FragCoord.y * 0.469) / (3.2 * dpr) - tick * (glow > 1.5 ? 6.0 : 3.0);
      float stroke = smoothstep(0.2, 0.5, 0.5 + 0.5 * sin(s * 6.2832)) * mix(0.7, 1.0, hash12(floor(gl_FragCoord.xy / (2.0 * dpr))));
      col = mix(ink, aura, mix(0.55, 1.0, stroke) * (glow > 1.5 ? 1.0 : 0.8));
      alpha = mix(0.55, 1.0, stroke) * (glow > 1.5 ? 1.0 : 0.85);
      line = 0.0;
    }
  } else {
    // The shading of a raymarched figure (entities.js), on a mesh.
    Surf s = newSurf();
    float scale = vPosScale.w;
    gPen = max(uPixel * dist / (scale * scale) * 1.5 * uPencil.w, 0.006);
    gearSurf(vMat, vCls, vItem, s);
    vec3 N = normalize(vNormal);
    vec3 rdW = (vWorld - uCamPos) / dist;
#ifdef SLICED
    float strokeG = length(vec2(dFdx(vStroke.x), dFdy(vStroke.x)));
#endif
    float shade = max(smoothstep(0.2, -0.45, N.y) * 0.85, (1.0 - vLook.z) * 0.75) * s.occ;
    float pool = lightPool(vWorld, N);
    float lift = max(s.glow, vLook.y);
    vec3 pig = mix(s.albedo, nightPencil(s.albedo), uNight * (1.0 - max(pool, s.glow)) * 0.8);
    float cover = s.cover * (1.0 - 0.9 * lift);
    shade *= (1.0 - lift) * (1.0 - 0.5 * pool);
${style?.lay ?? LAY}
    line = smoothstep(0.25, 0.5, s.ink) * 0.85;
    col = inkOn(col, ink, line);
    line *= 0.5;
    if (glow > 0.5) {
      // The metal takes the glow's pencil, and a strong one an ink shimmer: a bright band running up the blade.
      col = mix(col, mix(col, aura, 0.55), (vMat == ${Mat.metal} || vMat == ${Mat.glow} || vMat == ${Mat.trim}) ? glow * 0.3 : glow * 0.12);
      float band = 1.0 - smoothstep(0.0, 0.09, abs(fract(vItem.y * 1.3 - tick * 0.9 + vLook.x) - 0.5) - 0.02);
      col = mix(col, mix(aura, vec3(1.0), 0.35), band * (glow > 1.5 ? 0.6 : 0.0) * (1.0 - vGlow.y));
    }
  }
  oColor = vec4(col * alpha, alpha);
  oAux = vec4(dist, mod(flags, 2.0), line, 1.0);
}
`;

interface Batch {
  look: Look;
  /** [`ALONE`] or the look's own hold. */
  hold: number;
  /** 0: the figures' own program; else the style whose it is (`useStyle`). */
  style: number;
  data: Float32Array;
  count: number;
  vao: WebGLVertexArrayObject;
  buffer: WebGLBuffer;
  capacity: number;
}

interface Look {
  vertices: WebGLBuffer;
  elements: WebGLBuffer;
  indices: number;
  hold: Hold;
  /** Uniform values, in typed arrays (a JS array is converted and a number boxed on each set). */
  tint: Float32Array;
  centre: Float32Array;
  tip: Float32Array;
  pair: Float32Array;
  worn: Batch | null;
  /** Worn on a figure of style i + 1 (`useStyle`). */
  styled: (Batch | null)[];
  alone: Batch | null;
}

type Frame = { camera: { viewProj: Float32Array; tan: ArrayLike<number> }; far: number; timeHero: number };
type ApplyFrame = (program: Program) => void;

export class GearPass {
  private readonly gl: WebGL2RenderingContext;
  private program: Program | null = null;
  private readonly looks: Look[] = [];
  private readonly ids = new Map<number, number>();
  /** Seven look ids (-1: nothing) and rarity classes a row. */
  private readonly rows = new Int32Array(OUTFIT_ROWS * GEAR_PIECES).fill(-1);
  private readonly classes = new Uint8Array(OUTFIT_ROWS * GEAR_PIECES);
  /** The glow of each worn piece a row (`upgradeGlow`). */
  private readonly glows = new Uint8Array(OUTFIT_ROWS * GEAR_PIECES);
  /** The glow holds still (Graphics Low): PencilView sets it each frame. */
  still = false;
  /** The batches with instances this frame. */
  private readonly active: Batch[] = [];
  private activeCount = 0;
  private readonly far = new Float32Array(1);
  private readonly pixel = new Float32Array(1);
  private readonly time = new Float32Array(1);

  /** Whether pieces on a humanoid and drops have the strokes that lie on the form (strokes.js): as the figures. */
  private readonly strokes: Record<string, number>;

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.strokes = (gl as { formStrokes?: boolean }).formStrokes ? { SLICED: 1 } : {};
  }

  /**
   * Starts compiling the program ahead of the first geared figure (it links in the background, issue 119); returns it,
   * for its first draw ahead of time (renderer.js warmNext, issue 168).
   */
  warm(): Program {
    return (this.program ??= new Program(this.gl, 'gear', vertexShader(), fragmentShader(), this.strokes));
  }

  private readonly styles: (Program | undefined)[] = [];

  /** Worn gear on the figures `wear` is given style `id` (1 and up) for is drawn this way, by a program of its own. */
  useStyle(id: number, style: GearStyle): Program {
    return (this.styles[id] ??= new Program(this.gl, `gear-${id}`, vertexShader(style), fragmentShader(style), {
      SLICED: 1,
    }));
  }

  /** The id of an item's look, its mesh built on first use; -1 for an item this content does not have. */
  look(ref: ItemRef): number {
    const key = (ref.unique >= 0 ? 0x10000 + ref.unique : ref.base) * 8 + ref.tier;
    const held = this.ids.get(key);
    if (held !== undefined) return held;
    const art = itemArt(ref);
    if (!art) return -1;
    const gl = this.gl;
    const mesh = gearMesh(art);
    gl.bindVertexArray(null);
    const vertices = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
    gl.bufferData(gl.ARRAY_BUFFER, mesh.vertices, gl.STATIC_DRAW);
    const elements = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, elements);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, flatIndices(gl, mesh.indices), gl.STATIC_DRAW);
    const [x0, y0, x1, y1, depth] = art.bounds;
    const id = this.looks.length;
    this.looks.push({
      vertices,
      elements,
      indices: mesh.indices.length,
      hold: art.hold,
      tint: new Float32Array([art.tint[0] / 255, art.tint[1] / 255, art.tint[2] / 255]),
      centre: new Float32Array([(x0 + x1) / 2, (y0 + y1) / 2, Math.hypot((x1 - x0) / 2, (y1 - y0) / 2, depth)]),
      tip: new Float32Array([art.tip?.[0] ?? 0, art.tip?.[1] ?? 0]),
      pair: new Float32Array([art.pair]),
      worn: null,
      styled: [],
      alone: null,
    });
    this.ids.set(key, id);
    return id;
  }

  /**
   * Sets outfit `row` (1..255) from an appearance: `pieces[i]` is the piece word of the i-th drawn slot, `upgrades`
   * holds its upgrade level (its glow) in bits `4 * i` (the wire's `GearUpgrades`). Returns the row, or 0 when nothing is worn (the figure keeps its class kit).
   */
  outfit(row: number, pieces: ArrayLike<number>, upgrades = 0): number {
    if (row <= 0 || row >= OUTFIT_ROWS) return 0;
    let worn = false;
    for (let i = 0; i < GEAR_PIECES; i++) {
      this.glows[row * GEAR_PIECES + i] = upgradeGlow((upgrades >>> (4 * i)) & 15);
      const piece = decodePiece(pieces[i] ?? 0xffff);
      const look = piece ? this.look(piece) : -1;
      this.rows[row * GEAR_PIECES + i] = look;
      this.classes[row * GEAR_PIECES + i] = piece ? rarityClass(piece.rarity, piece.unique) : 0;
      worn ||= look >= 0;
    }
    return worn ? row : 0;
  }

  /** The bits the humanoid shader reads for a figure in outfit `row`: its kit is put away, a helm drops the hood. */
  bodyBits(row: number): number {
    if (row <= 0) return 0;
    return this.rows[row * GEAR_PIECES + HELM]! >= 0 ? 64 + 128 : 64;
  }

  /** Forgets last frame's instances. */
  begin(): void {
    for (let i = 0; i < this.activeCount; i++) this.active[i]!.count = 0;
    this.activeCount = 0;
  }

  /** The pieces of a figure in outfit `row`; `figure` holds its instance floats at `at`; `style`: `useStyle`. */
  wear(row: number, figure: Float32Array, at: number, style = 0): void {
    for (let i = 0; i < GEAR_PIECES; i++) {
      const id = this.rows[row * GEAR_PIECES + i]!;
      if (id < 0) continue;
      const look = this.looks[id]!;
      if (look.hold === Hold.trinket) continue;
      let worn: Batch;
      if (style && this.styles[style]) worn = look.styled[style - 1] ??= this.batch(look, look.hold, style);
      else worn = look.worn ??= this.batch(look, look.hold);
      this.push(worn, figure, at, this.classes[row * GEAR_PIECES + i]!, this.glows[row * GEAR_PIECES + i]!);
    }
  }

  /** An item on its own, of rarity class `cls`, placed like a figure. */
  alone(id: number, cls: number, figure: Float32Array, at: number): void {
    const look = this.looks[id];
    if (!look) return;
    look.alone ??= this.batch(look, ALONE);
    this.push(look.alone, figure, at, cls, 0);
  }

  /** Called by the entity pass with its target bound, depth test and blending on. */
  draw(gl: WebGL2RenderingContext, frame: Frame, applyFrame: ApplyFrame, targetHeight: number): void {
    if (!this.activeCount) return;
    // Scalars through preallocated arrays: a number passed to Program.set is boxed by V8.
    this.far[0] = frame.far;
    this.pixel[0] = (2 * (frame.camera.tan[1] as number)) / targetHeight;
    let plain = 0;
    for (let i = 0; i < this.activeCount; i++) if (!this.active[i]!.style) plain++;
    if (plain) this.drawStyle(this.use(), 0, frame, applyFrame);
    if (plain < this.activeCount)
      for (let k = 1; k < this.styles.length; k++)
        if (this.styles[k]) this.drawStyle(this.styles[k]!.use(), k, frame, applyFrame);
    gl.disable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.bindVertexArray(null);
  }

  private drawStyle(p: Program, style: number, frame: Frame, applyFrame: ApplyFrame): void {
    const gl = this.gl;
    applyFrame(p);
    p.set('uViewProj', frame.camera.viewProj).set('uFar', this.far).set('uPixel', this.pixel);
    if (style) {
      this.time[0] = frame.timeHero;
      p.set('uTime', this.time);
    }
    gl.enable(gl.CULL_FACE);
    gl.cullFace(gl.BACK);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    // Depth first, so that the pencil shading below runs once for each pixel, not once for each layer of parts.
    gl.colorMask(false, false, false, false);
    p.set('uHull', 0).set('uDepthOnly', 1);
    this.drawBatches(p, style, true);
    gl.colorMask(true, true, true, true);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(false);
    p.set('uDepthOnly', 0);
    this.drawBatches(p, style, false);
    // The outlines: the back of a slightly larger hull, in ink, which shows only where no surface is nearer.
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.cullFace(gl.FRONT);
    p.set('uHull', 1);
    this.drawBatches(p, style, false);
  }

  private drawBatches(p: Program, style: number, upload: boolean): void {
    for (let i = 0; i < this.activeCount; i++) {
      const b = this.active[i]!;
      if (b.style === style) this.drawBatch(p, b, upload);
    }
  }

  private drawBatch(p: Program, batch: Batch, upload: boolean): void {
    const gl = this.gl;
    const look = batch.look;
    gl.bindVertexArray(batch.vao);
    if (upload) {
      gl.bindBuffer(gl.ARRAY_BUFFER, batch.buffer);
      const used = batch.count * PIECE_FLOATS;
      if (used > batch.capacity) {
        batch.capacity = batch.data.length;
        gl.bufferData(gl.ARRAY_BUFFER, batch.capacity * 4, gl.DYNAMIC_DRAW);
      }
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, batch.data, 0, used);
    }
    p.set('uHold', batch.hold).set('uTint', look.tint).set('uPair', look.pair);
    p.set('uCentre', look.centre).set('uTip', look.tip);
    gl.drawElementsInstanced(gl.TRIANGLES, look.indices, gl.UNSIGNED_SHORT, 0, batch.count);
  }

  private use(): Program {
    this.program ??= new Program(this.gl, 'gear', vertexShader(), fragmentShader(), this.strokes);
    return this.program.use();
  }

  private push(batch: Batch, figure: Float32Array, at: number, cls: number, glow: number): void {
    if ((batch.count + 1) * PIECE_FLOATS > batch.data.length) {
      const bigger = new Float32Array(batch.data.length * 2);
      bigger.set(batch.data);
      batch.data = bigger;
    }
    if (batch.count === 0) this.active[this.activeCount++] = batch;
    const data = batch.data;
    const o = batch.count++ * PIECE_FLOATS;
    for (let i = 0; i < INSTANCE_FLOATS; i++) data[o + i] = figure[at + i]!;
    data[o + INSTANCE_FLOATS] = cls;
    data[o + INSTANCE_FLOATS + 1] = batch.look.hold;
    data[o + INSTANCE_FLOATS + 2] = glow;
    data[o + INSTANCE_FLOATS + 3] = this.still ? 1 : 0;
  }

  private batch(look: Look, hold: number, style = 0): Batch {
    const gl = this.gl;
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, look.vertices);
    for (let i = 0; i < 4; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, VERTEX_FLOATS * 4, i * 12);
    }
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    for (let i = 0; i < PIECE_FLOATS / 4; i++) {
      gl.enableVertexAttribArray(4 + i);
      gl.vertexAttribPointer(4 + i, 4, gl.FLOAT, false, PIECE_FLOATS * 4, i * 16);
      gl.vertexAttribDivisor(4 + i, 1);
    }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, look.elements);
    gl.bindVertexArray(null);
    return { look, hold, style, data: new Float32Array(PIECE_FLOATS * 4), count: 0, vao, buffer, capacity: 0 };
  }
}
