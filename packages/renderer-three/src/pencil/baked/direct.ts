// The lines of the baked mesh figures (issue 338), shared by the humanoid pass (figure-pass.ts) and the creature
// passes (creature-pass.ts): each figure is drawn straight into its sprite cache cell or onto the entity target, lines
// and all, in the render pass that is open there. No scratch target, no resolve, no screen-space pass: on a tiled GPU
// (ANGLE Metal) each of those cost about the same whatever its area, which made the figures heavier than raymarched.
//
// Each figure is drawn three times with the same mesh and pose:
//
// 1. The body (`uMode` 1): its colour and the aux the cell or the entity target keeps, half a pixel fatter than the SDF
//    (the raymarched hit). No depth pass before it: on these closed meshes it cost more vertices than it saved pixels.
// 2. The contour (`uMode` 2): the mesh pushed out along its smooth outward normals (the bake's `aOut`) by the line
//    width w, or by the reach of the second stroke, 1.85 w, where the stroke noise lets that stroke show (per vertex),
//    its back faces only. That shell's outline is where a ray passes within its push of the surface: entities.js's
//    `minD`. A fragment of it knows how far it is from the shell's own outline, from how fast the shell turns from the
//    eye there (exact on a sphere), so `minD` is the push less that. Its depth is one flat value behind the figure:
//    hidden by its own body, drawn once a pixel where its layers overlap.
// 3. The inner lines (`uMode` 3): the same at 0.6 w, at its own depth plus the step an inner line needs (INNER_STEP),
//    drawn only over what is already drawn (the blend scales it by the alpha there): a limb in front of the body puts
//    its line on the body beside it.
//
// The hulls are always the mesh's level 1: a line needs only the outline. The figures' floats are uniforms (`uFig`), no
// buffer or texture is filled in a frame.
//
// The pressure and the second stroke come from entities.js's noise at the shell's figure-space x, y, as the
// raymarched ones at the surface's. A frame allocates nothing: the jobs are fixed arrays.
import type { Camera } from '../vendor/gfx/camera.js';
import type { Program } from '../vendor/gfx/gl.js';
import { INSTANCE_FLOATS, RANK_FLAG } from '../vendor/gfx/passes/entities.js';

/**
 * A figure's floats in a mesh pass: the instance floats, then where it is drawn: its offset from the entity target to
 * the bound target (x, y: its cell's tile, or 0 live), its distance D (the sprite cache's), whether it is drawn live
 * (1), in a cell (0) or not at all (-1), and its rectangle in the bound target (x0, y0, x1, y1), past which it draws
 * nothing.
 */
export const FIG_FLOATS = INSTANCE_FLOATS + 8;

/**
 * A step in depth draws an inner line when it is this many line widths `w` deep (beyond the surface's own slope):
 * about where entities.js's ray, passing a limb of radius rho at its silhouette, gets 0.5 w away from it before it meets
 * the surface behind (sqrt(rho w) along the ray).
 */
export const INNER_STEP = 1.5;

/**
 * Figures a draw takes at most: their floats are uniforms (`uFig`), 8 vectors each. A pass with more in a round draws
 * them in several goes; the sprite cache refreshes two or three cells a frame.
 */
export const FIG_BATCH = 8;

/** `uWho` for a draw of the batch's first figures, in order. */
export const WHO_ALL = 0x76543210;

/** The GLSL of the batch, in both stages: `uFig[at + k]`, vector k of the figure whose vectors start at `at`. */
export const FIG_GLSL = `
uniform vec4 uFig[${FIG_BATCH * (FIG_FLOATS / 4)}];
`;

/** Vertex side: where the instance's figure starts in `uFig` (`uWho` has 4 bits an instance: its figure in the batch). */
export const FIG_VS = `
uniform int uWho;
flat out int vAt;
int figureAt() { return ((uWho >> (4 * int(gl_InstanceID))) & 15) * ${FIG_FLOATS / 4}; }
`;

/** Fragment side: the figure's vectors under the names of its instance floats (entities.js). */
export const FIG_FS = `
flat in int vAt;
#define fPosScale uFig[vAt]
#define fPose uFig[vAt + 1]
#define fLook uFig[vAt + 2]
#define fColA uFig[vAt + 3]
#define fColB uFig[vAt + 4]
#define fColC uFig[vAt + 5]
#define fD uFig[vAt + 6].z
#define fRect uFig[vAt + 7]
`;

/**
 * The figures of one batch, sent as uniforms. Filling a buffer or a texture in the frame that draws from it costs about
 * 0.35 ms on ANGLE D3D11 whatever its size (docs/decisions.md), a few hundred bytes of uniforms nothing that shows.
 */
export class FigureBatch {
  /** The figures' numbers in the pass's data, and how many they are. */
  readonly figures = new Int32Array(FIG_BATCH);
  count = 0;
  private readonly floats = new Float32Array(FIG_BATCH * FIG_FLOATS);

  /** Takes the next figures of `round` from number `from` on; returns the number to go on from (`count` 0: none left). */
  take(data: Float32Array, total: number, round: number, from: number): number {
    let n = 0;
    let f = from;
    for (; f < total && n < FIG_BATCH; f++) {
      const o = f * FIG_FLOATS;
      if (data[o + INSTANCE_FLOATS + 3] !== round) continue;
      const at = n * FIG_FLOATS;
      for (let k = 0; k < FIG_FLOATS; k++) this.floats[at + k] = data[o + k] as number;
      this.figures[n++] = f;
    }
    this.count = n;
    return f;
  }

  send(gl: WebGL2RenderingContext, p: Program): void {
    const u = (p.uniforms as Record<string, { loc: WebGLUniformLocation } | undefined>)['uFig'];
    if (u) gl.uniform4fv(u.loc, this.floats, 0, this.count * FIG_FLOATS);
  }
}

export type FigureFrame = { camera: Camera; far: number; timeTwos: number; timeHero: number };

/** A mesh pass whose figures are drawn here. */
export interface LinedPass {
  readonly data: Float32Array;
  readonly count: number;
  /** The archetype's bound (entities.js boundY, boundR), contour share (def.outline), second stroke (def.again). */
  readonly boundY: number;
  readonly boundR: number;
  readonly edge: number;
  readonly again: number;
  /** The factor its SDF returns distances times (creature-pass.ts sdfScale): 1 for the humanoid. */
  readonly k: number;
  /** Picks each figure's level of detail, once a frame. */
  setup(frame: FigureFrame, pixel: number): void;
  /**
   * Draws the figures of `round` (0 the cells, 1 the live ones) into the bound target, depth test on: the body, the
   * contour and the inner lines. `view` is the entity target's size and the bound target's.
   */
  drawDirect(
    gl: WebGL2RenderingContext,
    frame: FigureFrame,
    applyFrame: (p: Program) => void,
    round: number,
    view: Float32Array,
    cell: boolean,
  ): void;
}

const RANK = RANK_FLAG.toFixed(1);

/** Vertex side: after the pass's own uniforms (`uPixel`, `uFar`). */
export const DIRECT_VS = `
uniform float uMode, uCell;
// entities.js's line width w at pix (figure units), a boss's 1.35 times.
float lineWidth(float pix, float flags) {
  return max(1.6 * pix, 0.03) * (floor(flags / ${RANK}) > 1.5 ? 1.35 : 1.0);
}
out float vReach;
// entities.js's stroke noise, a cheap hash: where the second stroke may show.
float againAt(vec2 q) {
  vec2 i = floor(q), f = q - i;
  f = f * f * (3.0 - 2.0 * f);
  vec4 h = fract(sin(vec4(dot(i, vec2(127.1, 311.7)), dot(i + vec2(1.0, 0.0), vec2(127.1, 311.7)),
    dot(i + vec2(0.0, 1.0), vec2(127.1, 311.7)), dot(i + 1.0, vec2(127.1, 311.7)))) * 43758.5453);
  return mix(mix(h.x, h.y, f.x), mix(h.z, h.w, f.x), f.y);
}
// How far out along the outward normal (times the SDF's k): the body half a pixel (the raymarched hit), the contour
// its line w, or 1.85 w where the second stroke shows (fig, the figure-space position, seed the figure's), the inner
// lines 0.6 w. Sets vReach, the reach in w.
float hullPush(float pix, float w, vec2 fig, float seed) {
  vReach = uMode > 2.5 ? 0.6 : 1.0 + 0.85 * smoothstep(0.7, 0.78, againAt(fig * 1.6 + seed * 9.0));
  return uMode > 1.5 ? vReach * w : 0.5 * pix;
}
// The depth in [0, 1]: distance over far on the entity target, round the figure's distance D in a cell. R is the
// bound's radius, wS the line width in world units.
float hullDepth(float depth, float D, float R, float wS) {
  if (uMode > 1.5 && uMode < 2.5) return uCell > 0.5 ? 0.95 : (D + 1.21 * R) / uFar;
  if (uMode > 2.5) depth += ${INNER_STEP.toFixed(2)} * wS;
  return uCell > 0.5 ? 0.5 + (depth - D) / (4.0 * R) : depth / uFar;
}
`;

/** Fragment side: after `<pencil>`. */
export const DIRECT_FS = `
uniform float uMode, uCell, uEdge, uAgain;
in float vReach;
// How far a back face of a shell is from the shell's outline, as 1 - sin of the angle between its normal and the ray
// (on a sphere, orthographic: exactly the distance in from the outline over the radius, so linear across the screen),
// and its gradient in px; outside any branch.
vec2 hullFacing(vec3 world, vec3 n) {
  float c = max(dot(normalize(n), normalize(world - uCamPos)), 0.0);
  float f = 1.0 - sqrt(max(1.0 - c * c, 0.0));
  return vec2(f, length(vec2(dFdx(f), dFdy(f))));
}
// A hull's ink: entities.js's contour and second stroke, or its inner line, from minD.
void hullInk(vec2 cg, vec3 world, vec3 fig, float scale, vec4 look, float D, vec3 ink, float k, out vec4 oColor,
  out vec4 oAux) {
  float dist = length(world - uCamPos);
  float px = uPixel * dist / scale;
  float flags = look.w, seed = look.x;
  float w = max(1.6 * px / scale, 0.03) * (floor(flags / ${RANK}) > 1.5 ? 1.35 : 1.0);
  bool inner = uMode > 2.5;
  // A ray f / |grad f| px in from the shell's outline passes that much nearer the surface than the push h.
  float h = vReach * w;
  float minD = max(h - k * px * cg.x / max(cg.y, 1e-6), 0.0);
  float press = mix(0.72, 1.0, vnoise(fig.xy * 5.0 + seed * 31.0));
  float e;
  if (inner) e = smoothstep(0.6 * w, 0.25 * w, minD) * uEdge * press;
  else e = max(smoothstep(w, 0.5 * w, minD) * uEdge * press,
    smoothstep(1.85 * w, 1.65 * w, minD) * smoothstep(1.2 * w, 1.35 * w, minD)
      * step(1.6, vReach) * uAgain);
  if (e < 0.004) discard;
  float ghost = mod(flags, 2.0);
  float line = inner ? e * 0.5 : e;
  oColor = vec4(ink * e, e);
  oAux = uCell > 0.5 ? vec4(dist - D, line + 2.0 * ghost + (inner ? 4.0 : 0.0), 0.0, 1.0) : vec4(dist, ghost, line, 1.0);
}
// The body's aux as the cell or the entity target keeps it (as entities.js writes it), a live figure on the paper's
// grain.
void bodyOut(float dist, float D, float flags, float marks, inout vec4 oColor, inout vec4 oAux) {
  float ghost = mod(flags, 2.0);
  if (uCell > 0.5) oAux = vec4(dist - D, marks * 0.5 + 2.0 * ghost + 4.0, 0.0, 1.0);
  else {
    oColor.rgb *= paperSheet(gl_FragCoord.xy).r / PAPER.r;
    oAux = vec4(dist, ghost, marks * 0.5, 1.0);
  }
}
`;

/** The GL state of a draw of `mode` (1 body, 2 contour, 3 inner lines, 0 back to the entity pass's). */
export function directState(gl: WebGL2RenderingContext, mode: number, cell: boolean): void {
  if (mode === 2 || mode === 3) {
    gl.cullFace(gl.FRONT);
    gl.enable(gl.BLEND);
    if (mode === 2) {
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.depthFunc(gl.LESS);
      gl.depthMask(true);
    } else {
      gl.blendFunc(gl.DST_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      gl.depthFunc(gl.LEQUAL);
      gl.depthMask(false);
    }
    return;
  }
  gl.cullFace(gl.BACK);
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  gl.depthFunc(gl.LESS);
  gl.depthMask(true);
  if (cell) gl.disable(gl.BLEND);
  else gl.enable(gl.BLEND);
}

/** The sprite cache, as the figures read it. */
interface Cells {
  readonly box: Float64Array;
  readonly cen: Float64Array;
  readonly tile: Float64Array;
  readonly atlasFbo: WebGLFramebuffer | null;
  readonly atlasW: number;
  readonly atlasH: number;
}

const MAX_JOBS = 1024;
const DEPTH_ONLY = [0x8d00];

export class MeshDirect {
  private n = 0;
  private readonly pass = new Int8Array(MAX_JOBS);
  private readonly fig = new Int32Array(MAX_JOBS);
  private readonly live = new Uint8Array(MAX_JOBS);
  /** The cells' rectangles in the atlas (x0, y0, x1, y1). */
  private readonly rect = new Float64Array(MAX_JOBS * 4);
  private cellsN = 0;
  private liveN = 0;
  private readonly view = new Float32Array(4);
  private depth: WebGLRenderbuffer | null = null;
  private depthFbo: WebGLFramebuffer | null = null;
  private depthW = 0;
  private depthH = 0;
  private frame: FigureFrame | null = null;
  private applyFrame: ((p: Program) => void) | null = null;
  private width = 0;
  private height = 0;
  readonly stats = { rounds: 0, jobs: 0, live: 0 };

  constructor(
    private readonly gl: WebGL2RenderingContext,
    private readonly passes: readonly LinedPass[],
  ) {}

  begin(): void {
    this.n = this.cellsN = this.liveN = 0;
  }

  addLive(pass: number, fig: number): void {
    const j = this.job(pass, fig, 1);
    if (j >= 0) this.liveN++;
  }

  addCell(pass: number, fig: number, cells: Cells, i: number): void {
    const j = this.job(pass, fig, 0);
    if (j < 0) return;
    this.cellsN++;
    const p = this.passes[pass] as LinedPass;
    const o = fig * FIG_FLOATS + INSTANCE_FLOATS;
    const tx = cells.tile[i * 2] as number;
    const ty = cells.tile[i * 2 + 1] as number;
    const d = p.data;
    d[o] = tx;
    d[o + 1] = ty;
    d[o + 2] = cells.cen[i * 4 + 3] as number;
    for (let k = 0; k < 4; k++) {
      const v = (cells.box[i * 4 + k] as number) + (k & 1 ? ty : tx);
      d[o + 4 + k] = v;
      this.rect[j * 4 + k] = v;
    }
  }

  private job(pass: number, fig: number, live: number): number {
    const p = this.passes[pass] as LinedPass;
    p.data[fig * FIG_FLOATS + INSTANCE_FLOATS + 3] = live ? 1 : 0;
    if (this.n >= MAX_JOBS) {
      p.data[fig * FIG_FLOATS + INSTANCE_FLOATS + 3] = -1;
      return -1;
    }
    const j = this.n++;
    this.pass[j] = pass;
    this.fig[j] = fig;
    this.live[j] = live;
    return j;
  }

  /** A depth buffer on the atlas (16 bits: a cell's depth is round its figure), made when the atlas is (re)made. */
  private atlasDepth(cells: Cells): boolean {
    const gl = this.gl;
    const fbo = cells.atlasFbo!;
    if (this.depthFbo === fbo && this.depthW === cells.atlasW && this.depthH === cells.atlasH) return true;
    if (this.depth) gl.deleteRenderbuffer(this.depth);
    this.depth = gl.createRenderbuffer();
    gl.bindRenderbuffer(gl.RENDERBUFFER, this.depth);
    gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT16, cells.atlasW, cells.atlasH);
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, this.depth);
    const ok = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
    if (!ok) {
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, null);
      gl.deleteRenderbuffer(this.depth);
      this.depth = null;
      return false;
    }
    this.depthFbo = fbo;
    this.depthW = cells.atlasW;
    this.depthH = cells.atlasH;
    return true;
  }

  /** Before the entity pass binds its target: the cells' figures into the atlas. */
  prepare(
    gl: WebGL2RenderingContext,
    frame: FigureFrame,
    applyFrame: (p: Program) => void,
    width: number,
    height: number,
    cells: Cells | null,
  ): void {
    this.frame = frame;
    this.applyFrame = applyFrame;
    this.width = width;
    this.height = height;
    this.stats.jobs = this.n;
    this.stats.live = this.liveN;
    this.stats.rounds = 0;
    if (!this.n) return;
    const pixel = (2 * (frame.camera.tan[1] as number)) / height;
    if (this.liveN) this.placeLive(frame.camera, width, height);
    for (const p of this.passes) if (p.count) p.setup(frame, pixel);
    if (!this.cellsN || !cells?.atlasFbo || !this.atlasDepth(cells)) return;
    this.stats.rounds = 1;
    gl.bindFramebuffer(gl.FRAMEBUFFER, cells.atlasFbo);
    gl.viewport(0, 0, cells.atlasW, cells.atlasH);
    gl.colorMask(true, true, true, true);
    gl.depthMask(true);
    gl.clearColor(0, 0, 0, 0);
    gl.clearDepth(1);
    gl.enable(gl.SCISSOR_TEST);
    for (let j = 0; j < this.n; j++) {
      if (this.live[j]) continue;
      const r = j * 4;
      const x0 = Math.floor(this.rect[r] as number);
      const y0 = Math.floor(this.rect[r + 1] as number);
      gl.scissor(x0, y0, Math.ceil(this.rect[r + 2] as number) - x0, Math.ceil(this.rect[r + 3] as number) - y0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    }
    gl.disable(gl.SCISSOR_TEST);
    gl.enable(gl.DEPTH_TEST);
    this.view[0] = width;
    this.view[1] = height;
    this.view[2] = cells.atlasW;
    this.view[3] = cells.atlasH;
    for (const p of this.passes) if (p.count) p.drawDirect(gl, frame, applyFrame, 0, this.view, true);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.invalidateFramebuffer(gl.FRAMEBUFFER, DEPTH_ONLY);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  /** The live figures' distance and rectangle (the whole target). */
  private placeLive(cam: Camera, W: number, H: number): void {
    const pos = cam.pos as ArrayLike<number>;
    for (let j = 0; j < this.n; j++) {
      if (!this.live[j]) continue;
      const p = this.passes[this.pass[j] as number] as LinedPass;
      const o = (this.fig[j] as number) * FIG_FLOATS;
      const d = p.data;
      const s = d[o + 3] as number;
      const D = Math.hypot(
        (d[o] as number) - (pos[0] as number),
        (d[o + 1] as number) + p.boundY * s - (pos[1] as number),
        (d[o + 2] as number) - (pos[2] as number),
      );
      const q = o + INSTANCE_FLOATS;
      d[q] = 0;
      d[q + 1] = 0;
      d[q + 2] = D;
      d[q + 4] = 0;
      d[q + 5] = 0;
      d[q + 6] = W;
      d[q + 7] = H;
    }
  }

  /** With the entity target bound, depth test and blending on: the live figures. */
  draw(): void {
    if (!this.liveN || !this.frame || !this.applyFrame) return;
    const gl = this.gl;
    this.view[0] = this.view[2] = this.width;
    this.view[1] = this.view[3] = this.height;
    for (const p of this.passes) if (p.count) p.drawDirect(gl, this.frame, this.applyFrame, 1, this.view, false);
  }
}
