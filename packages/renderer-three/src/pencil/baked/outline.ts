// The outline of the baked mesh figures (issue 338), in screen space from each figure's silhouette, shared by the
// humanoid pass (figure-pass.ts) and the creature passes (creature-pass.ts). Debug only, as they are.
//
// A mesh has no `minD` (how close a ray passed the figure, which entities.js draws its lines from), but a picture of the
// figure does: a pixel's distance to the silhouette, in px, times the size of a px at the figure is that distance in
// figure units. So each figure drawn this frame is drawn once into its own rectangle of a scratch target, and its lines
// are worked out there and put through entities.js's own formulas (pressure, soft edge, the faint second stroke).
//
// 1. The mesh passes draw the figures' colour (on plain paper, premultiplied), and an aux of the depth from the figure's
//    centre, the ink marks and the figure-space x, y (entities.js's `pe`, for the pressure), 4 samples a pixel. The
//    resolve averages the samples: alpha is the coverage, so an edge pixel knows where in it the silhouette passes.
// 2. Seeds: each edge pixel's point on the silhouette (its outward direction from the coverage's gradient, its offset
//    from the coverage), and each pixel in front of a step in depth (a limb over the body: entities.js's inner lines,
//    where a ray passes one surface and leaves it before it meets the one behind) its point on that step.
// 3. Rows: each pixel's nearest seed along its row, out to the line's reach R.
// 4. Ink: each pixel's nearest seed over the rows above and below (a separable distance transform: exact for seeds on
//    the pixel grid, within a small part of a pixel for these), its distance as `minD`, the seed's depth and `pe`.
//    A pixel of the figure gets the inner lines of the steps in front of it; a pixel outside, the contour and the
//    second stroke.
//
// A figure in the sprite cache is inked into its cell of the atlas when the cache refreshes it (sprite-cache.ts), so a
// crowd costs what raymarched figures cost, and a figure is alone in its cell (no outline over another figure). A
// figure drawn live (near, large or past the cache's slots) is inked into the entity target in the entity pass. The
// silhouette's distance is smooth by construction: no hull to draw.
//
// A frame allocates nothing: the jobs are fixed arrays, the targets grow only when a figure does not fit.
import type { Camera } from '../vendor/gfx/camera.js';
import { Program } from '../vendor/gfx/gl.js';
import '../vendor/gfx/glsl/common.js';
import '../vendor/gfx/glsl/pencil.js';
import { BOSS_PENCIL, ELITE_PENCIL, INSTANCE_FLOATS, RANK_FLAG } from '../vendor/gfx/passes/entities.js';
import { glsl } from '../vendor/gfx/shaderlib.js';
import { octagonBox } from '../sprite-cache';

/**
 * A figure's floats in a mesh pass: the instance floats, then where the outline put it: its offset from the entity
 * target to the scratch target (x, y), its distance (the sprite cache's D), its round (-1: not drawn), and its rectangle
 * in the scratch target (x0, y0, x1, y1), past which it draws nothing.
 */
export const FIG_FLOATS = INSTANCE_FLOATS + 8;

/** A mesh pass the outline drives. */
export interface OutlinedPass {
  readonly data: Float32Array;
  readonly count: number;
  /** The archetype's bound (entities.js boundY, boundR), contour share (def.outline), second stroke (def.again). */
  readonly boundY: number;
  readonly boundR: number;
  readonly edge: number;
  readonly again: number;
  /** The factor its SDF returns distances times (creature-pass.ts sdfScale): 1 for the humanoid. */
  readonly k: number;
  /** Picks each figure's level of detail and uploads the figures, once a frame before the rounds. */
  setup(gl: WebGL2RenderingContext, frame: OutlineFrame, pixel: number): void;
  /**
   * Draws the figures of `round` into the bound scratch target (depth test on, depth and colour cleared): depth, then
   * colour. `view` is the entity target's size and the scratch target's (W, H, SW, SH).
   */
  drawRound(
    gl: WebGL2RenderingContext,
    frame: OutlineFrame,
    applyFrame: (p: Program) => void,
    round: number,
    view: Float32Array,
  ): void;
  /**
   * Draws the figures of `round` (direct.ts: 0 the cells, 1 the live ones) into the bound target, depth test on:
   * the body, the contour and the inner lines. `view` is the entity target's size and the bound target's.
   */
  drawDirect(
    gl: WebGL2RenderingContext,
    frame: OutlineFrame,
    applyFrame: (p: Program) => void,
    round: number,
    view: Float32Array,
    cell: boolean,
  ): void;
}

export type OutlineFrame = { camera: Camera; far: number; timeTwos: number };

/** The sprite cache, as the outline reads it. */
interface Cells {
  readonly box: Float64Array;
  readonly cen: Float64Array;
  readonly tile: Float64Array;
  readonly atlasFbo: WebGLFramebuffer | null;
  readonly atlasW: number;
  readonly atlasH: number;
}

const MAX_JOBS = 1024;
/** The furthest a line reaches from the silhouette, px (a near figure's contour and second stroke). */
const MAX_R = 40;
/** Floats of a job's quad: its scratch rectangle, placement, look and flags (four vec4 attributes). */
const JOB_FLOATS = 16;
/** Samples a pixel of the scratch target's mesh draw. */
const SAMPLES = 4;
/** The scratch target starts this size, px, and grows (to 4096 at most) when the live figures or a figure do not fit. */
const SCRATCH_W = 1024;
const SCRATCH_H = 512;
const SCRATCH_MAX = 4096;
/**
 * A step in depth draws an inner line when it is this many contour widths `w` deep (beyond the surface's own slope):
 * about where entities.js's ray, passing a limb of radius rho at its silhouette, gets 0.5 w away from it before it meets
 * the surface behind (sqrt(rho w) along the ray).
 */
export const INNER_STEP = 1.5;

const vec3Of = (c: readonly number[]): string => `vec3(${c.map((v) => v.toFixed(3)).join(', ')})`;

const QUAD_VS = glsl`
layout(location = 0) in vec4 aJob;
layout(location = 1) in vec4 aPlace;
layout(location = 2) in vec4 aLook;
layout(location = 3) in vec4 aFlags;
uniform vec2 uSize;
uniform vec2 uShrink;
uniform float uDest;
flat out vec4 vJob, vPlace, vLook, vFlags;
void main() {
  vec2 c = vec2(float(int(gl_VertexID) & 1), float(int(gl_VertexID) >> 1));
  // The job's rectangle in the scratch target, less its margin R (uShrink) and moved to where it is drawn (uDest).
  vec4 r = aJob + vec4(aPlace.ww, -aPlace.ww) * uShrink.xyxy - aPlace.xyxy * uDest;
  gl_Position = vec4(mix(r.xy, r.zw, c) / uSize * 2.0 - 1.0, 0.0, 1.0);
  vJob = aJob;
  vPlace = aPlace;
  vLook = aLook;
  vFlags = aFlags;
}
`;

// Seeds: (contour x, y, inner x, y), each the offset from the pixel's centre to its point on the silhouette or on a
// step in depth; 99 where it has none.
const SEED_FS = glsl`
flat in vec4 vJob, vPlace, vLook, vFlags;
uniform sampler2D uCol, uAux;
out vec4 oSeed;
ivec2 lo, hi;
float aAt(ivec2 p) { return texelFetch(uCol, clamp(p, lo, hi), 0).a; }
float zAt(ivec2 p) {
  p = clamp(p, lo, hi);
  return texelFetch(uAux, p, 0).x / max(texelFetch(uCol, p, 0).a, 1e-4);
}
void main() {
  lo = ivec2(vJob.xy);
  hi = ivec2(vJob.zw) - 1;
  ivec2 q = ivec2(gl_FragCoord.xy);
  float a = aAt(q);
  vec4 seed = vec4(99.0);
  if (a > 0.02) {
    float l = aAt(q + ivec2(-1, 0)), r = aAt(q + ivec2(1, 0)), d = aAt(q + ivec2(0, -1)), u = aAt(q + ivec2(0, 1));
    if (a < 0.98 || min(min(l, r), min(d, u)) < 0.02) {
      float ld = aAt(q + ivec2(-1, -1)), rd = aAt(q + ivec2(1, -1)), lu = aAt(q + ivec2(-1, 1)), ru = aAt(q + ivec2(1, 1));
      vec2 g = vec2(ru + 2.0 * r + rd - lu - 2.0 * l - ld, lu + 2.0 * u + ru - ld - 2.0 * d - rd);
      // The coverage rises inwards: the silhouette passes (a - 0.5) px outwards of the centre.
      vec2 n = dot(g, g) > 1e-8 ? -normalize(g) : vec2(0.0);
      seed.xy = n * (a - 0.5);
    }
  }
  if (a > 0.5) {
    // A step in depth to a neighbour behind, beyond the slope of the surface on this side of the pixel. A pixel in
    // front of all four (a part poking through another at a bent joint, for a frame) draws none: the SDF has no such
    // speck. Nor does a step onto a surface the eye grazes (the blotmastiff's ear against its neck): entities.js's ray,
    // once past the edge by the step's own depth (vFlags.z, where it is clear of the near side), must still be half a
    // line width w from the surface behind (d > minD + 0.5 w, in the SDF's k times the distance). Across the ray that is
    // the rest of the step times the cosine of the surface behind, from its slope two pixels on (vFlags.w a pixel).
    float z = zAt(q), best = vFlags.z;
    vec4 zn = vec4(zAt(q + ivec2(1, 0)), zAt(q + ivec2(-1, 0)), zAt(q + ivec2(0, 1)), zAt(q + ivec2(0, -1)));
    vec4 an = vec4(aAt(q + ivec2(1, 0)), aAt(q + ivec2(-1, 0)), aAt(q + ivec2(0, 1)), aAt(q + ivec2(0, -1)));
    bool speck = min(min(zn.x, zn.y), min(zn.z, zn.w)) - z > best && min(min(an.x, an.y), min(an.z, an.w)) > 0.5;
    for (int k = 0; k < 4 && !speck; k++) {
      ivec2 dir = k == 0 ? ivec2(1, 0) : k == 1 ? ivec2(-1, 0) : k == 2 ? ivec2(0, 1) : ivec2(0, -1);
      if (an[k] < 0.5) continue;
      int o = k ^ 1;
      float slope = an[o] > 0.5 ? max(z - zn[o], 0.0) : 0.0;
      float step_ = zn[k] - z - slope;
      if (step_ > best) {
        float far = aAt(q + 2 * dir) > 0.5 ? abs(zAt(q + 2 * dir) - zn[k]) : 0.0;
        if ((zn[k] - z - vFlags.z) * vFlags.w / length(vec2(vFlags.w, far)) > vFlags.z / (3.0 * vLook.y)) {
          best = step_;
          seed.zw = vec2(dir) * 0.5;
        }
      }
    }
  }
  oSeed = seed;
}
`;

// Rows: each pixel's nearest contour seed and inner seed along its row (x offset to it, its y offset, its column).
const ROW_FS = glsl`
flat in vec4 vJob, vPlace, vLook, vFlags;
uniform sampler2D uSeed;
layout(location = 0) out vec4 oContour;
layout(location = 1) out vec4 oInner;
void main() {
  ivec2 q = ivec2(gl_FragCoord.xy);
  int R = int(vPlace.w);
  int x0 = max(q.x - R, int(vJob.x)), x1 = min(q.x + R, int(vJob.z) - 1);
  vec4 c = vec4(99.0, 0.0, 0.0, 0.0), n = vec4(99.0, 0.0, 0.0, 0.0);
  for (int x = x0; x <= x1; x++) {
    vec4 s = texelFetch(uSeed, ivec2(x, q.y), 0);
    float i = float(x - q.x);
    if (s.x < 90.0 && abs(i + s.x) < abs(c.x)) c = vec4(i + s.x, s.y, i, 1.0);
    if (s.z < 90.0 && abs(i + s.z) < abs(n.x)) n = vec4(i + s.z, s.w, i, 1.0);
  }
  oContour = c;
  oInner = n;
}
`;

const INK_FS = glsl`
flat in vec4 vJob, vPlace, vLook, vFlags;
uniform sampler2D uCol, uAux, uRowC, uRowI;
uniform float uPixel, uFar, uLive;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
#include <common>
#include <pencil>
void main() {
  ivec2 q = ivec2(gl_FragCoord.xy + vPlace.xy);
  vec4 c = texelFetch(uCol, q, 0);
  float a = c.a, ia = 1.0 / max(a, 1e-4);
  vec4 x = texelFetch(uAux, q, 0) * ia;
  float D = vPlace.z, scale = vLook.x, k = vLook.y;
  int R = int(vPlace.w);
  int y0 = int(vJob.y), y1 = int(vJob.w) - 1;
  float flags = vFlags.x, seed = vFlags.y;
  // entities.js: the rank's pencil and the ink (a ranked monster keeps its own, hovered too).
  float rank = floor(flags / ${RANK_FLAG.toFixed(1)});
  bool boss = rank > 1.5;
  bool hover = mod(flags, 4.0) >= 2.0;
  vec3 ink = hover ? P_VERMILION * 0.85 : INK_DARK;
  if (rank > 0.5) ink = mix(boss ? ${vec3Of(BOSS_PENCIL)} * 0.8 : ${vec3Of(ELITE_PENCIL)} * 0.62, ink, hover ? 0.5 : 0.0);
  float wide = boss ? 1.35 : 1.0;

  // The contour and the second stroke, outside the figure (a pixel the silhouette crosses, on its outer part).
  float edge = 0.0, zSeed = 0.0;
  if (a < 0.98) {
    float best = 1e9;
    ivec2 at = q;
    for (int y = max(q.y - R, y0); y <= min(q.y + R, y1); y++) {
      vec4 r = texelFetch(uRowC, ivec2(q.x, y), 0);
      if (r.w < 0.5) continue;
      float dy = float(y - q.y) + r.y, d2 = r.x * r.x + dy * dy;
      if (d2 < best) {
        best = d2;
        at = ivec2(q.x + int(r.z), y);
      }
    }
    if (best < 1e8) {
      vec4 s = texelFetch(uAux, at, 0) / max(texelFetch(uCol, at, 0).a, 1e-4);
      zSeed = s.x;
      float dist = s.x + D;
      // entities.js measures in pix t = uPixel dist / scale^2 (its w and its hit), a px at the figure is uPixel dist /
      // scale figure units, and an SDF that returns k times its distance puts its lines 1 / k further out. The distance
      // is to the silhouette itself, as entities.js's minD is to the surface: a line of a few px (24 m and beyond) is
      // as dark as the raymarched one only so (half a px added made it lighter, docs/decisions.md).
      float pix = uPixel * dist / (scale * scale);
      float w = max(1.6 * pix, 0.03) * wide;
      float minD = (a >= 0.5 ? 0.0 : sqrt(best)) * k * uPixel * dist / scale;
      float press = mix(0.72, 1.0, vnoise(s.zw * 5.0 + seed * 31.0));
      float contour = smoothstep(w, w * 0.5, minD) * vLook.z;
      float again = smoothstep(1.85 * w, 1.65 * w, minD) * smoothstep(1.2 * w, 1.35 * w, minD)
        * step(0.76, vnoise(s.zw * 1.6 + seed * 9.0)) * vLook.w;
      edge = max(contour * press, again);
    }
  }

  // The inner lines: a pixel of the figure near a step in depth in front of it.
  float inner = 0.0;
  if (a >= 0.5) {
    float dist = x.x + D;
    float pix = uPixel * dist / (scale * scale), px = k * uPixel * dist / scale;
    float w = max(1.6 * pix, 0.03) * wide;
    int Ri = min(R, int(ceil(0.6 * w / px)) + 1);
    float best = 1e9;
    vec4 s = vec4(0.0);
    for (int y = max(q.y - Ri, y0); y <= min(q.y + Ri, y1); y++) {
      vec4 r = texelFetch(uRowI, ivec2(q.x, y), 0);
      if (r.w < 0.5) continue;
      float dy = float(y - q.y) + r.y, d2 = r.x * r.x + dy * dy;
      if (d2 >= best) continue;
      ivec2 at = ivec2(q.x + int(r.z), y);
      vec4 f = texelFetch(uAux, at, 0) / max(texelFetch(uCol, at, 0).a, 1e-4);
      if (f.x > x.x - vFlags.z * 0.5) continue;
      best = d2;
      s = f;
    }
    if (best < 1e8) {
      float minD = sqrt(best) * px;
      inner = smoothstep(w * 0.6, w * 0.25, minD) * vLook.z * mix(0.72, 1.0, vnoise(s.zw * 5.0 + seed * 31.0));
    }
  }

  bool hit = a >= 0.5;
  vec3 col = inkOn(c.rgb * ia, ink, inner);
  float alpha = a + edge * (1.0 - a);
  vec3 pre = col * a + ink * (edge * (1.0 - a));
  float line = hit ? max(x.y, inner * 0.5) : edge;
  float z = a > 0.02 ? x.x : zSeed;
  float ghost = mod(flags, 2.0);
  if (uLive > 0.5) {
    if (alpha < 0.004) discard;
    // A live figure is drawn on the screen's paper grain (the composite's, sprite-cache.ts).
    if (hit) pre *= paperSheet(gl_FragCoord.xy).r / PAPER.r;
    oAux = vec4(z + D, ghost, line, 1.0);
  } else {
    // A cell's aux: the depth from the figure's centre, and line + 2 ghost + 4 hit (entities.js in sprite mode).
    oAux = vec4(z, line + 2.0 * ghost + (hit ? 4.0 : 0.0), 0.0, 1.0);
  }
  oColor = vec4(pre, alpha);
  gl_FragDepth = clamp((z + D) / uFar, 0.0, 0.9999);
}
`;

export class MeshOutline {
  // Jobs: a figure of a pass, drawn into a cell of the atlas or live.
  private n = 0;
  private readonly pass = new Int8Array(MAX_JOBS);
  private readonly fig = new Int32Array(MAX_JOBS);
  private readonly live = new Uint8Array(MAX_JOBS);
  /** The figure's box on the entity target (x0, y0, x1, y1), its offset to the atlas, its distance, its reach R. */
  private readonly box = new Float64Array(MAX_JOBS * 4);
  private readonly tile = new Float64Array(MAX_JOBS * 2);
  private readonly dist = new Float64Array(MAX_JOBS);
  private readonly reach = new Int32Array(MAX_JOBS);
  private readonly round = new Int32Array(MAX_JOBS);
  private readonly order = new Int32Array(MAX_JOBS);
  private readonly quads = new Float32Array(MAX_JOBS * JOB_FLOATS);
  /** Per round: its first quad, its cells' quads, its live quads, the scratch target's used width and height. */
  private readonly roundFirst = new Int32Array(MAX_JOBS + 1);
  private readonly roundCells = new Int32Array(MAX_JOBS + 1);
  private readonly roundLive = new Int32Array(MAX_JOBS + 1);
  private readonly roundW = new Int32Array(MAX_JOBS + 1);
  private readonly roundH = new Int32Array(MAX_JOBS + 1);
  private rounds = 0;
  private liveReady = false;

  // GL.
  private readonly gl: WebGL2RenderingContext;
  private readonly samples: number;
  private sw = 0;
  private sh = 0;
  private ms: WebGLFramebuffer | null = null;
  private msBuffers: WebGLRenderbuffer[] = [];
  private resolve: WebGLFramebuffer | null = null;
  private col: WebGLTexture | null = null;
  private aux: WebGLTexture | null = null;
  private seedFbo: WebGLFramebuffer | null = null;
  private seed: WebGLTexture | null = null;
  private rowFbo: WebGLFramebuffer | null = null;
  private rowC: WebGLTexture | null = null;
  private rowI: WebGLTexture | null = null;
  private readonly seedProgram: Program;
  private readonly rowProgram: Program;
  private readonly inkProgram: Program;
  private readonly vao: WebGLVertexArrayObject;
  private readonly vbo: WebGLBuffer;
  private capacity = 0;
  /** Why `pack` failed: a job wider, or taller, than the scratch target. */
  private wide = false;
  private tall = false;
  private readonly two: number[];
  private readonly one: number[];
  private readonly only0: number[];
  private readonly only1: number[];
  private readonly view = new Float32Array(4);
  private readonly size = new Float32Array(2);
  private readonly shrink = new Float32Array(2);
  private readonly dest = new Float32Array(1);
  private readonly pixel = new Float32Array(1);
  private readonly far = new Float32Array(1);
  private readonly liveFlag = new Float32Array(1);
  /** The last frame's rounds, jobs and scratch size, for the debug kit. */
  readonly stats = { rounds: 0, jobs: 0, live: 0, scratchW: 0, scratchH: 0 };

  constructor(
    gl: WebGL2RenderingContext,
    private readonly passes: readonly OutlinedPass[],
  ) {
    this.gl = gl;
    const most = (format: number): number => {
      const s = gl.getInternalformatParameter(gl.RENDERBUFFER, format, gl.SAMPLES) as Int32Array | null;
      return s && s.length ? (s[0] as number) : 0;
    };
    this.samples = Math.min(SAMPLES, most(gl.SRGB8_ALPHA8), most(gl.RGBA16F), most(gl.DEPTH_COMPONENT24));
    this.two = [gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1];
    this.one = [gl.COLOR_ATTACHMENT0];
    this.only0 = [gl.COLOR_ATTACHMENT0, gl.NONE];
    this.only1 = [gl.NONE, gl.COLOR_ATTACHMENT1];
    this.seedProgram = new Program(gl, 'mesh outline seeds', QUAD_VS, SEED_FS);
    this.rowProgram = new Program(gl, 'mesh outline rows', QUAD_VS, ROW_FS);
    this.inkProgram = new Program(gl, 'mesh outline ink', QUAD_VS, INK_FS);
    this.vao = gl.createVertexArray()!;
    this.vbo = gl.createBuffer()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    for (let i = 0; i < 4; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 4, gl.FLOAT, false, JOB_FLOATS * 4, i * 16);
      gl.vertexAttribDivisor(i, 1);
    }
    gl.bindVertexArray(null);
    // Their first draws ahead of time go to the targets they draw into in a frame (the ink's: the entity target).
    this.seedProgram.warmInto = () => this.bindFor('seed');
    this.rowProgram.warmInto = () => this.bindFor('row');
  }

  private bindFor(which: 'ms' | 'seed' | 'row'): void {
    if (!this.ms) this.makeScratch(SCRATCH_W, SCRATCH_H);
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, which === 'seed' ? this.seedFbo : which === 'row' ? this.rowFbo : this.ms);
    gl.viewport(0, 0, this.sw, this.sh);
  }

  /** Binds the multisampled target the passes draw into, for a pass program's first draw ahead of time. */
  bindScratch(): void {
    this.bindFor('ms');
  }

  /** The programs, for their first draw ahead of time. */
  warm(): Program[] {
    return [this.seedProgram, this.rowProgram, this.inkProgram];
  }

  /** Whether the programs have linked. */
  ready(): boolean {
    return this.seedProgram.poll() && this.rowProgram.poll() && this.inkProgram.poll();
  }

  /** Forgets last frame's jobs. */
  begin(): void {
    this.n = 0;
    this.rounds = 0;
    this.liveReady = false;
  }

  /** Figure `fig` of pass `pass` is drawn live this frame (its box is measured in `prepare`). */
  addLive(pass: number, fig: number): void {
    const j = this.job(pass, fig);
    if (j >= 0) this.live[j] = 1;
  }

  /**
   * Figure `fig` of pass `pass` is drawn into its cell this frame: staged figure `i` of the sprite cache, which measured
   * its box and placed its cell.
   */
  addCell(pass: number, fig: number, cells: Cells, i: number): void {
    const j = this.job(pass, fig);
    if (j < 0) return;
    this.live[j] = 0;
    for (let k = 0; k < 4; k++) this.box[j * 4 + k] = cells.box[i * 4 + k] as number;
    this.tile[j * 2] = cells.tile[i * 2] as number;
    this.tile[j * 2 + 1] = cells.tile[i * 2 + 1] as number;
    this.dist[j] = cells.cen[i * 4 + 3] as number;
  }

  private job(pass: number, fig: number): number {
    const p = this.passes[pass] as OutlinedPass;
    // Not drawn unless a round takes it.
    p.data[fig * FIG_FLOATS + INSTANCE_FLOATS + 3] = -1;
    if (this.n >= MAX_JOBS) return -1;
    const j = this.n++;
    this.pass[j] = pass;
    this.fig[j] = fig;
    return j;
  }

  /** The live figures' boxes, each one's reach, and every figure's place in the scratch target, round by round. */
  private plan(cam: Camera, W: number, H: number, pixel: number): void {
    const n = this.n;
    let lives = 0;
    for (let j = 0; j < n; j++) {
      const p = this.passes[this.pass[j] as number] as OutlinedPass;
      const o = (this.fig[j] as number) * FIG_FLOATS;
      const d = p.data;
      const s = d[o + 3] as number;
      const cx = d[o] as number;
      const cy = (d[o + 1] as number) + p.boundY * s;
      const cz = d[o + 2] as number;
      const r = p.boundR * s * 1.1;
      if (this.live[j]) {
        lives++;
        const pos = cam.pos as ArrayLike<number>;
        const D = Math.hypot(cx - (pos[0] as number), cy - (pos[1] as number), cz - (pos[2] as number));
        this.dist[j] = D;
        const b = j * 4;
        if (D <= r * 1.01 || !octagonBox(cam, W, H, cx, cy, cz, r, D, this.box, b)) {
          this.box[b] = 0;
          this.box[b + 1] = 0;
          this.box[b + 2] = W;
          this.box[b + 3] = H;
        } else {
          this.box[b] = Math.max(this.box[b] as number, 0);
          this.box[b + 1] = Math.max(this.box[b + 1] as number, 0);
          this.box[b + 2] = Math.min(this.box[b + 2] as number, W);
          this.box[b + 3] = Math.min(this.box[b + 3] as number, H);
        }
        this.tile[j * 2] = 0;
        this.tile[j * 2 + 1] = 0;
      }
      // The reach of the second stroke (1.85 w), at the figure's nearest.
      const near = Math.max((this.dist[j] as number) - r, 0.3);
      const pix = (pixel * near) / (s * s);
      const w = Math.max(1.6 * pix, 0.03) * (Math.floor((d[o + 11] as number) / RANK_FLAG) > 1.5 ? 1.35 : 1);
      this.reach[j] = Math.min(Math.ceil((1.85 * w) / ((p.k * pixel * near) / s)) + 2, MAX_R);
      // The order: the live figures first (they must share the last round, which stays for the entity pass), then
      // the tallest first.
      let at = j;
      const h = this.jobH(j);
      while (at > 0) {
        const prev = this.order[at - 1] as number;
        if (this.live[prev]! > this.live[j]! || (this.live[prev] === this.live[j] && this.jobH(prev) >= h)) break;
        this.order[at] = prev;
        at--;
      }
      this.order[at] = j;
    }
    // Shelves, in rounds of the scratch target; it grows when the live figures do not fit in one, or a job in none:
    // in the side that is short (the shorter side when only the live figures' round is full).
    while (!this.pack() && (this.sw < SCRATCH_MAX || this.sh < SCRATCH_MAX)) {
      if (this.wide && this.sw < SCRATCH_MAX) this.makeScratch(Math.min(this.sw * 2, SCRATCH_MAX), this.sh);
      else if ((this.tall || this.sh <= this.sw) && this.sh < SCRATCH_MAX)
        this.makeScratch(this.sw, Math.min(this.sh * 2, SCRATCH_MAX));
      else this.makeScratch(Math.min(this.sw * 2, SCRATCH_MAX), this.sh);
    }
    this.stats.jobs = n;
    this.stats.live = lives;
  }

  private jobW(j: number): number {
    return (this.box[j * 4 + 2] as number) - (this.box[j * 4] as number) + 2 * (this.reach[j] as number);
  }

  private jobH(j: number): number {
    return (this.box[j * 4 + 3] as number) - (this.box[j * 4 + 1] as number) + 2 * (this.reach[j] as number);
  }

  /** Places the jobs on shelves, round after round; false when the live ones do not fit in round 0 or a job in none. */
  private pack(): boolean {
    this.wide = this.tall = false;
    let round = 0;
    let x = 0;
    let y = 0;
    let shelf = 0;
    this.roundW[0] = this.roundH[0] = 0;
    for (let q = 0; q < this.n; q++) {
      const j = this.order[q] as number;
      const w = this.jobW(j);
      const h = this.jobH(j);
      this.round[j] = -1;
      if (w > this.sw || h > this.sh) {
        // Too big for the scratch target as it is: it grows (a cell as a live figure), unless it is past the most.
        if (w <= SCRATCH_MAX && h <= SCRATCH_MAX) {
          this.wide = w > this.sw;
          this.tall = h > this.sh;
          return false;
        }
        continue;
      }
      if (x + w > this.sw) {
        y += shelf;
        x = 0;
        shelf = 0;
      }
      if (y + h > this.sh) {
        if (this.live[j]) return false;
        round++;
        this.roundW[round] = this.roundH[round] = 0;
        x = y = shelf = 0;
      }
      this.round[j] = round;
      // The job's rectangle in the scratch target is its box with R round it: S = scratch - entity target.
      const R = this.reach[j] as number;
      const b = j * 4;
      const p = this.passes[this.pass[j] as number] as OutlinedPass;
      const o = (this.fig[j] as number) * FIG_FLOATS + INSTANCE_FLOATS;
      const d = p.data;
      d[o] = x + R - (this.box[b] as number);
      d[o + 1] = y + R - (this.box[b + 1] as number);
      d[o + 2] = this.dist[j] as number;
      d[o + 3] = round;
      d[o + 4] = x;
      d[o + 5] = y;
      d[o + 6] = x + w;
      d[o + 7] = y + h;
      x += w;
      shelf = Math.max(shelf, h);
      this.roundW[round] = Math.max(this.roundW[round] as number, x);
      this.roundH[round] = Math.max(this.roundH[round] as number, y + h);
    }
    this.rounds = this.n ? round + 1 : 0;
    return true;
  }

  /** The jobs' quads, round by round, each round's cells before its live figures. */
  private writeQuads(pixel: number): number {
    const qd = this.quads;
    let at = 0;
    for (let r = 0; r < this.rounds; r++) {
      this.roundFirst[r] = at;
      for (let live = 0; live < 2; live++) {
        const from = at;
        for (let j = 0; j < this.n; j++) {
          if (this.round[j] !== r || this.live[j] !== live) continue;
          const p = this.passes[this.pass[j] as number] as OutlinedPass;
          const o = (this.fig[j] as number) * FIG_FLOATS;
          const d = p.data;
          const q = at++ * JOB_FLOATS;
          for (let k = 0; k < 4; k++) qd[q + k] = d[o + INSTANCE_FLOATS + 4 + k] as number;
          // From where it is drawn to the scratch target: S, less the atlas's offset for a cell.
          qd[q + 4] = (d[o + INSTANCE_FLOATS] as number) - (this.tile[j * 2] as number);
          qd[q + 5] = (d[o + INSTANCE_FLOATS + 1] as number) - (this.tile[j * 2 + 1] as number);
          qd[q + 6] = this.dist[j] as number;
          qd[q + 7] = this.reach[j] as number;
          const s = d[o + 3] as number;
          qd[q + 8] = s;
          qd[q + 9] = p.k;
          qd[q + 10] = p.edge;
          qd[q + 11] = p.again;
          const flags = d[o + 11] as number;
          qd[q + 12] = flags;
          qd[q + 13] = d[o + 8] as number;
          // The depth of a step that draws an inner line, at the figure's distance.
          const w =
            Math.max((1.6 * pixel * (this.dist[j] as number)) / (s * s), 0.03) *
            (Math.floor(flags / RANK_FLAG) > 1.5 ? 1.35 : 1);
          qd[q + 14] = INNER_STEP * w * s;
          // A px at the figure (world units), for the gap behind a step.
          qd[q + 15] = pixel * (this.dist[j] as number);
        }
        if (live) this.roundLive[r] = at - from;
        else this.roundCells[r] = at - from;
      }
    }
    return at;
  }

  private makeScratch(w: number, h: number): void {
    const gl = this.gl;
    for (const f of [this.ms, this.resolve, this.seedFbo, this.rowFbo]) if (f) gl.deleteFramebuffer(f);
    for (const t of [this.col, this.aux, this.seed, this.rowC, this.rowI]) if (t) gl.deleteTexture(t);
    for (const b of this.msBuffers) gl.deleteRenderbuffer(b);
    this.sw = w;
    this.sh = h;
    const rb = (format: number): WebGLRenderbuffer => {
      const b = gl.createRenderbuffer()!;
      gl.bindRenderbuffer(gl.RENDERBUFFER, b);
      if (this.samples > 1) gl.renderbufferStorageMultisample(gl.RENDERBUFFER, this.samples, format, w, h);
      else gl.renderbufferStorage(gl.RENDERBUFFER, format, w, h);
      return b;
    };
    const tex = (format: number): WebGLTexture => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, format, w, h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      return t;
    };
    const fbo = (attach: (WebGLRenderbuffer | WebGLTexture)[], depth: WebGLRenderbuffer | null): WebGLFramebuffer => {
      const f = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, f);
      attach.forEach((a, i) => {
        if (a instanceof WebGLRenderbuffer)
          gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.RENDERBUFFER, a);
        else gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, a, 0);
      });
      if (depth) gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
      gl.drawBuffers(attach.length > 1 ? this.two : this.one);
      return f;
    };
    this.msBuffers = [rb(gl.SRGB8_ALPHA8), rb(gl.RGBA16F), rb(gl.DEPTH_COMPONENT24)];
    this.ms = fbo([this.msBuffers[0]!, this.msBuffers[1]!], this.msBuffers[2]!);
    this.col = tex(gl.SRGB8_ALPHA8);
    this.aux = tex(gl.RGBA16F);
    this.resolve = fbo([this.col, this.aux], null);
    this.seed = tex(gl.RGBA16F);
    this.seedFbo = fbo([this.seed], null);
    this.rowC = tex(gl.RGBA16F);
    this.rowI = tex(gl.RGBA16F);
    this.rowFbo = fbo([this.rowC, this.rowI], null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.stats.scratchW = w;
    this.stats.scratchH = h;
  }

  private quadsOf(p: Program, from: number, count: number, w: number, h: number, sx: number, sy: number, dest: number) {
    const gl = this.gl;
    this.size[0] = w;
    this.size[1] = h;
    this.shrink[0] = sx;
    this.shrink[1] = sy;
    this.dest[0] = dest;
    p.set('uSize', this.size).set('uShrink', this.shrink).set('uDest', this.dest);
    for (let i = 0; i < 4; i++)
      gl.vertexAttribPointer(i, 4, gl.FLOAT, false, JOB_FLOATS * 4, (from * JOB_FLOATS + i * 4) * 4);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, count);
  }

  /**
   * Called by the entity pass after the sprite cache refreshed its cells and before it binds its target (`width` x
   * `height`): draws every round's figures, inks the cells into the atlas, and keeps the last round for `draw`.
   */
  prepare(
    gl: WebGL2RenderingContext,
    frame: OutlineFrame,
    applyFrame: (p: Program) => void,
    width: number,
    height: number,
    cells: Cells | null,
  ): void {
    if (!this.n) return;
    const CUT = (globalThis as any).__outlineCut ?? 0;
    if (CUT & 8) return;
    if (!this.ms) this.makeScratch(SCRATCH_W, SCRATCH_H);
    const pixel = (2 * (frame.camera.tan[1] as number)) / height;
    this.pixel[0] = pixel;
    this.far[0] = frame.far;
    this.plan(frame.camera, width, height, pixel);
    const quads = this.writeQuads(pixel);
    this.stats.rounds = this.rounds;
    if (!quads) return;
    for (const p of this.passes) if (p.count) p.setup(gl, frame, pixel);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    if (quads * JOB_FLOATS * 4 > this.capacity) {
      this.capacity = this.quads.byteLength;
      gl.bufferData(gl.ARRAY_BUFFER, this.capacity, gl.DYNAMIC_DRAW);
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.quads, 0, quads * JOB_FLOATS);
    this.view[0] = width;
    this.view[1] = height;
    this.view[2] = this.sw;
    this.view[3] = this.sh;
    // The last round (with the live figures) last: its targets stay for the entity pass's draw.
    for (let r = this.rounds - 1; r >= 0; r--) {
      const uw = this.roundW[r] as number;
      const uh = this.roundH[r] as number;
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.ms);
      gl.viewport(0, 0, this.sw, this.sh);
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(0, 0, uw, uh);
      gl.colorMask(true, true, true, true);
      gl.depthMask(true);
      // One clear of colour, aux and depth: on ANGLE Metal three `clearBufferfv` are three passes over the samples.
      gl.clearColor(0, 0, 0, 0);
      gl.clearDepth(1);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.disable(gl.SCISSOR_TEST);
      gl.disable(gl.BLEND);
      gl.enable(gl.DEPTH_TEST);
      gl.depthFunc(gl.LESS);
      if (!(CUT & 4)) for (const p of this.passes) if (p.count) p.drawRound(gl, frame, applyFrame, r, this.view);
      gl.disable(gl.DEPTH_TEST);
      gl.depthFunc(gl.LESS);
      gl.depthMask(true);
      if (CUT & 2) continue;
      // The samples' average: colour (alpha is the coverage), then the aux.
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.ms);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.resolve);
      gl.readBuffer(gl.COLOR_ATTACHMENT0);
      gl.drawBuffers(this.only0);
      gl.blitFramebuffer(0, 0, uw, uh, 0, 0, uw, uh, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      gl.readBuffer(gl.COLOR_ATTACHMENT1);
      gl.drawBuffers(this.only1);
      gl.blitFramebuffer(0, 0, uw, uh, 0, 0, uw, uh, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      gl.drawBuffers(this.two);
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
      gl.bindVertexArray(this.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
      if (CUT & 1) {
        gl.bindVertexArray(null);
        continue;
      }
      const first = this.roundFirst[r] as number;
      const all = (this.roundCells[r] as number) + (this.roundLive[r] as number);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.seedFbo);
      let p = this.seedProgram.use();
      p.tex('uCol', this.col!).tex('uAux', this.aux!);
      this.quadsOf(p, first, all, this.sw, this.sh, 0, 0, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.rowFbo);
      p = this.rowProgram.use();
      p.tex('uSeed', this.seed!);
      this.quadsOf(p, first, all, this.sw, this.sh, 1, 0, 0);
      const cellCount = this.roundCells[r] as number;
      if (cellCount && cells?.atlasFbo) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, cells.atlasFbo);
        gl.viewport(0, 0, cells.atlasW, cells.atlasH);
        p = this.ink(0);
        this.quadsOf(p, first, cellCount, cells.atlasW, cells.atlasH, 1, 1, 1);
      }
      gl.bindVertexArray(null);
    }
    this.liveReady = (this.roundLive[0] as number) > 0;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  private ink(live: number): Program {
    const p = this.inkProgram.use();
    this.liveFlag[0] = live;
    p.set('uPixel', this.pixel).set('uFar', this.far).set('uLive', this.liveFlag);
    p.tex('uCol', this.col!).tex('uAux', this.aux!).tex('uRowC', this.rowC!).tex('uRowI', this.rowI!);
    return p;
  }

  /** Called by the entity pass with its target (`width` x `height`) bound, depth test and blending on: the live figures. */
  draw(width: number, height: number): void {
    if (!this.liveReady) return;
    const gl = this.gl;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    const p = this.ink(1);
    const first = (this.roundFirst[0] as number) + (this.roundCells[0] as number);
    this.quadsOf(p, first, this.roundLive[0] as number, width, height, 1, 1, 1);
    gl.bindVertexArray(null);
  }
}
