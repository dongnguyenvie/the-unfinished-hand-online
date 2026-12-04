// The sprite cache of the entity pass (docs/performance.md "Sprite cache"). A raymarched figure costs a march per
// pixel, and the pencil look draws figures on twos (their pose and time change at 12 Hz), so most frames would march
// the same picture again. Each figure that is not too large on screen is marched into its own cell of an atlas, and
// every frame composites the cell back at the figure's place, moved and scaled with it, with its depth and its aux.
// A cell is marched again when its picture is out of date (the pose or the look changed, the figure is seen from a
// different angle or size, or it is old), the most out of date first, until the frame's march budget is spent. A figure
// without a cell is always marched (it costs what drawing it would). The paper grain under a figure is the screen's,
// so a cell is marched on plain paper and the composite puts the grain back.
//
// A frame allocates nothing: the slots, cells and per-frame lists are fixed arrays made once.
import type { Camera } from './vendor/gfx/camera.js';
import { Program } from './vendor/gfx/gl.js';
import './vendor/gfx/glsl/common.js';
import './vendor/gfx/glsl/pencil.js';
import { WAY_MASK } from './gait';
import { ARCHETYPES, INSTANCE_FLOATS } from './vendor/gfx/passes/entities.js';
import { glsl } from './vendor/gfx/shaderlib.js';
import { BOX_FLOATS } from './baked/clip-boxes';
import type { PencilEntity } from './pencil-types';

const F = INSTANCE_FLOATS;
/** A figure's spare word without the way it runs. */
const lookOf = (spare: number): number => spare & ~WAY_MASK;
/**
 * Figures staged per frame (as many as the view draws). Past it a figure is marched live every frame: a long fight's
 * loot on the ground (600 to 700 drops in the perf bench's boss scene) made the entity pass 18 to 22 ms on the 780M at
 * 512 (issue 170). The arrays are made once.
 */
export const MAX_STAGED = 1024;

/** Copies `n` floats from src[so] to dst[d], with no subarray view (a new object per call). */
export function copyFloats(dst: Float32Array, d: number, src: Float32Array, so: number, n: number): void {
  for (let k = 0; k < n; k++) dst[d + k] = src[so + k] as number;
}
const MAX_SLOTS = 1024;
/** The atlas is this wide, and 2048 or 4096 high by the entity target's size (atlasFor). */
const ATLAS_W = 4096;
/** On a phone (`sparing`) it is this wide while the entity target has no more pixels than SMALL_PX (half the memory). */
const ATLAS_W_SMALL = 2048;
const SMALL_PX = 1_400_000;
/** Cell sides, px (about 15% apart). A figure whose box is larger than the last is drawn live. */
const CLASSES = [48, 56, 64, 76, 88, 104, 120, 140, 160, 184, 212, 244, 280, 320, 368, 424, 488, 560];
const MAX_ROWS = 128;
const ROW_CELLS = 96;
/** The march budget of a frame for cells that have a picture: this share of the entity target's pixels. */
const BUDGET = 0.09;
/** A picture older than this is marched again (the idle bob and blink run on the shader clock). */
const MAX_AGE = 0.25;
/** A figure nearer than this many radii of its bounding sphere is drawn live. */
const NEAR = 2.2;

export const SPRITE_LIVE = 0;
export const SPRITE_MARCH = 1;
export const SPRITE_CACHED = 2;

const OCT_COS = new Float64Array(8);
const OCT_SIN = new Float64Array(8);
for (let k = 0; k < 8; k++) {
  OCT_COS[k] = Math.cos((k + 0.5) * 0.7853982);
  OCT_SIN[k] = Math.sin((k + 0.5) * 0.7853982);
}

interface Slot {
  owner: PencilEntity | null;
  /** The frame it was last staged in. */
  seen: number;
  cell: number;
  /** The instance floats it was marched with. */
  snap: Float32Array;
  /** When it was marched (scene seconds), and what the camera saw then. */
  at: number;
  dx: number;
  dy: number;
  dz: number;
  tx: number;
  ty: number;
  w: number;
  h: number;
  /** The figure's centre in the atlas, px, and the used part of its cell. */
  ax: number;
  ay: number;
  uw: number;
  uh: number;
}

interface Bounds {
  boundY: number;
  boundR: number;
  lodR?: number;
  boxes?: Float32Array;
}

interface Batch {
  data: Float32Array;
  tiles: Float32Array;
  count: number;
}

/** What the entity pass calls to draw marched instances (vendor/gfx/passes/entities.js). */
interface EntityDraw {
  drawInstances(id: string, data: Float32Array, count: number, tiles: Float32Array | null, height: number): void;
}

const COMPOSITE_FLOATS = 12;

const COMPOSITE_VS = glsl`
layout(location = 0) in vec4 aRect;
layout(location = 1) in vec4 aMap;
layout(location = 2) in vec4 aClip;
uniform vec2 uScreen;
flat out vec4 vMap, vClip;
void main() {
  vec2 c = vec2(float(int(gl_VertexID) & 1), float(int(gl_VertexID) >> 1));
  gl_Position = vec4(mix(aRect.xy, aRect.zw, c) / uScreen * 2.0 - 1.0, 0.0, 1.0);
  vMap = aMap;
  vClip = aClip;
}
`;

// The aux cell holds the ray depth less the distance to the figure's centre (it keeps its precision in a half float)
// and, packed in one channel, line + 2 ghost + 4 hit (entities.js writes it). vMap.w is the distance now.
const COMPOSITE_FS = glsl`
flat in vec4 vMap, vClip;
uniform sampler2D uAtlas, uAtlasAux;
uniform vec4 uFar;
layout(location = 0) out vec4 oColor;
layout(location = 1) out vec4 oAux;
#include <common>
#include <pencil>
void main() {
  vec2 a = gl_FragCoord.xy * vMap.x + vMap.yz;
  if (a.x < vClip.x || a.y < vClip.y || a.x >= vClip.z || a.y >= vClip.w) discard;
  ivec2 ia = ivec2(a);
  vec4 c = texelFetch(uAtlas, ia, 0);
  if (c.a < 0.01) discard;
  vec2 x = texelFetch(uAtlasAux, ia, 0).rg;
  float g = x.y;
  float hit = step(3.5, g);
  g -= 4.0 * hit;
  float ghost = step(1.5, g);
  g -= 2.0 * ghost;
  vec3 col = c.rgb;
  if (hit > 0.5) col *= paperSheet(gl_FragCoord.xy).r / PAPER.r;
  float tw = x.x + vMap.w;
  oColor = vec4(col, c.a);
  oAux = vec4(tw, ghost, g, 1.0);
  gl_FragDepth = clamp(tw / uFar.x, 0.0, 0.9999);
}
`;

export class SpriteCache {
  /** Off: every figure is drawn live (the debug kit's `sprites(false)`). */
  enabled = true;
  /** False once the GPU failed to make the atlas: every figure is drawn live. */
  supported = true;
  /** The atlas size, px (the entity pass maps the entity target onto it); 0 until it is first needed. */
  atlasW = ATLAS_W;
  atlasH = 0;

  // Per frame: the staged figures and what each gets.
  n = 0;
  readonly figs: (PencilEntity | null)[] = [];
  readonly stage = new Float32Array(MAX_STAGED * F);
  /** What was drawn for each figure (a cached one keeps the pose it was marched with): the gear follows it. */
  readonly drawn = new Float32Array(MAX_STAGED * F);
  readonly mode = new Uint8Array(MAX_STAGED);
  /**
   * Debug only (issue 338): a figure the baked mesh passes draw (baked/figure-set.ts), as its pass + 1; 0 for a raymarched
   * one. A mesh figure is not marched: its cell is drawn by the mesh passes, lines and all (baked/direct.ts), from
   * `box`, `cen` and `tile`.
   */
  readonly meshOf = new Uint8Array(MAX_STAGED);
  private readonly slotOf = new Int32Array(MAX_STAGED);
  private readonly need = new Int8Array(MAX_STAGED);
  /** Each staged figure's box on the entity target (x0, y0, x1, y1) and centre (x, y, clip w, distance). */
  readonly box = new Float64Array(MAX_STAGED * 4);
  readonly cen = new Float64Array(MAX_STAGED * 4);
  /** A marched figure's offset from the entity target to the atlas (its cell less its box's corner), px. */
  readonly tile = new Float64Array(MAX_STAGED * 2);
  private readonly prio = new Float64Array(MAX_STAGED);
  private readonly order = new Int32Array(MAX_STAGED);
  private readonly lod = new Float32Array(MAX_STAGED);

  // Slots (a figure's cached picture) and cells (rows of one class each).
  private readonly slots: Slot[] = [];
  private slotCursor = 0;
  private readonly rowY = new Int32Array(MAX_ROWS);
  private readonly rowClass = new Int8Array(MAX_ROWS);
  private rows = 0;
  private rowTop = 0;
  private readonly cellOwner = new Int32Array(MAX_ROWS * ROW_CELLS).fill(-1);
  private fails = 0;
  private pressure = 0;
  /** The layout failed in a 2048 atlas: it is 4096 high from then on (atlasFor). */
  private tall = false;

  private frameNo = 0;
  private time = 0;
  private cam: Camera | null = null;
  private player: PencilEntity | null = null;
  private target: PencilEntity | null = null;
  private entW = 1;
  private entH = 1;

  // GL.
  private readonly gl: WebGL2RenderingContext;
  private fbo: WebGLFramebuffer | null = null;
  private color: WebGLTexture | null = null;
  private aux: WebGLTexture | null = null;
  private program: Program | null = null;
  private readonly vao: WebGLVertexArrayObject;
  private readonly vbo: WebGLBuffer;
  private capacity = 0;
  private readonly batches = new Map<string, Batch>();
  private readonly marchCells = new Int32Array(MAX_STAGED);
  private marchN = 0;
  private readonly comp = new Float32Array(MAX_STAGED * COMPOSITE_FLOATS);
  private compN = 0;
  private readonly screen = new Float32Array(2);
  private readonly far = new Float32Array(4);
  private readonly zero = new Float32Array(4);
  private readonly drawBuffers: number[];
  private readonly drawBatch: (b: Batch, id: string) => void;
  private pass: EntityDraw | null = null;
  // Counters for the profile: sums since the last read.
  stats = { frames: 0, marched: 0, cached: 0, live: 0, marchPx: 0 };

  resetStats(): void {
    const s = this.stats;
    s.frames = s.marched = s.cached = s.live = s.marchPx = 0;
  }

  /** Means per frame since `resetStats()`; `pixels` is the entity target's size. Allocates (a profile read). */
  readStats(pixels: number): { marched: number; cached: number; live: number; marchShare: number } {
    const s = this.stats;
    const n = Math.max(1, s.frames);
    return { marched: s.marched / n, cached: s.cached / n, live: s.live / n, marchShare: s.marchPx / n / pixels };
  }

  private readonly sparing: boolean;

  constructor(gl: WebGL2RenderingContext, sparing = false) {
    this.gl = gl;
    this.sparing = sparing;
    for (let i = 0; i < MAX_STAGED; i++) this.figs.push(null);
    for (let i = 0; i < MAX_SLOTS; i++) {
      this.slots.push({
        owner: null,
        seen: -10,
        cell: -1,
        snap: new Float32Array(F),
        at: 0,
        dx: 0,
        dy: 0,
        dz: 0,
        tx: 0,
        ty: 0,
        w: 1,
        h: 1,
        ax: 0,
        ay: 0,
        uw: 0,
        uh: 0,
      });
    }
    this.drawBuffers = [gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1];
    this.vao = gl.createVertexArray()!;
    this.vbo = gl.createBuffer()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    for (let i = 0; i < 3; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 4, gl.FLOAT, false, COMPOSITE_FLOATS * 4, i * 16);
      gl.vertexAttribDivisor(i, 1);
    }
    gl.bindVertexArray(null);
    this.drawBatch = (b, id) => {
      if (b.count) this.pass!.drawInstances(id, b.data, b.count, b.tiles, this.entH);
    };
  }

  /**
   * Makes (or remakes) the atlas `h` px high. Colour is sRGB in bytes (the GPU encodes the linear colour on write and
   * decodes it on read, so the darks keep their steps), the aux two half floats: 8 bytes a pixel, 64 MB at 4096 x 2048.
   */
  private makeAtlas(w: number, h: number): boolean {
    const gl = this.gl;
    if (this.fbo) {
      gl.deleteFramebuffer(this.fbo);
      gl.deleteTexture(this.color);
      gl.deleteTexture(this.aux);
      this.fbo = this.color = this.aux = null;
    }
    this.atlasW = w;
    this.atlasH = h;
    this.resetCells();
    const tex = (internal: number): WebGLTexture => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, internal, w, h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      return t;
    };
    this.color = tex(gl.SRGB8_ALPHA8);
    this.aux = tex(gl.RG16F);
    this.fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.color, 0);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, this.aux, 0);
    const ok = gl.checkFramebufferStatus(gl.FRAMEBUFFER) === gl.FRAMEBUFFER_COMPLETE;
    if (ok) {
      gl.drawBuffers(this.drawBuffers);
      gl.clearBufferfv(gl.COLOR, 0, this.zero);
      gl.clearBufferfv(gl.COLOR, 1, this.zero);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    if (!ok) {
      gl.deleteFramebuffer(this.fbo);
      gl.deleteTexture(this.color);
      gl.deleteTexture(this.aux);
      this.fbo = this.color = this.aux = null;
      this.atlasH = 0;
    }
    return ok;
  }

  /**
   * The atlas height for an entity target: about three times its pixels (a crowd's cells, with the rows' waste), and
   * 4096 once the layout failed at 2048 (`tall`: a crowd near the camera, every figure 160 to 560 px, wants a row per
   * size class, about 3200 px of rows).
   */
  private atlasFor(entW: number, entH: number): number {
    return this.tall || entW * entH > 3_000_000 ? 4096 : 2048;
  }

  /** Starts a frame: `entW`, `entH` are the entity target's size. */
  begin(
    cam: Camera,
    entW: number,
    entH: number,
    time: number,
    player: PencilEntity,
    target: PencilEntity | null,
  ): void {
    this.frameNo++;
    this.n = 0;
    this.cam = cam;
    this.entW = entW;
    this.entH = entH;
    this.time = time;
    this.player = player;
    this.target = target;
    this.marchN = 0;
    this.compN = 0;
    this.batches.forEach(resetBatch);
    if (this.enabled && this.supported) {
      const h = this.atlasFor(entW, entH);
      const w = this.sparing && entW * entH <= SMALL_PX ? ATLAS_W_SMALL : ATLAS_W;
      if (h !== this.atlasH || w !== this.atlasW) this.supported = this.makeAtlas(w, h);
    }
  }

  /** Takes a figure for this frame: its 24 instance floats go into `stage` at the returned offset (-1: full). */
  add(e: PencilEntity): number {
    if (this.n >= MAX_STAGED) return -1;
    const i = this.n++;
    this.figs[i] = e;
    this.meshOf[i] = 0;
    return i * F;
  }

  /** Decides, for every staged figure, whether it is drawn live, marched into its cell, or composited from it. */
  plan(): void {
    const n = this.n;
    const st = this.stats;
    st.frames++;
    if (this.pressure > 20) {
      // The rows no longer suit the figures: lay them out again, in a taller atlas the first time (begin()).
      if (this.atlasH < 4096) this.tall = true;
      this.resetCells();
    }
    this.fails = 0;
    const on = this.enabled && this.supported && this.fbo !== null;
    let queued = 0;
    for (let i = 0; i < n; i++) {
      this.mode[i] = SPRITE_LIVE;
      this.slotOf[i] = -1;
      const e = this.figs[i] as PencilEntity;
      if (!on || e.kind === 'missile' || !this.measure(i, e)) continue;
      const s = this.slotFor(e);
      if (s < 0) continue;
      this.slotOf[i] = s;
      const slot = this.slots[s] as Slot;
      slot.seen = this.frameNo;
      let pr = Infinity;
      if (slot.cell >= 0) {
        this.mode[i] = SPRITE_CACHED;
        pr = this.staleness(i, e, slot);
      }
      this.prio[i] = pr;
      if (pr > 0) {
        // Insertion into the queue, most out of date first.
        let j = queued++;
        while (j > 0 && (this.prio[this.order[j - 1] as number] as number) < pr) {
          this.order[j] = this.order[j - 1] as number;
          j--;
        }
        this.order[j] = i;
      }
    }
    const budget = BUDGET * this.entW * this.entH;
    let spent = 0;
    for (let q = 0; q < queued; q++) {
      const i = this.order[q] as number;
      const b = i * 4;
      const area =
        ((this.box[b + 2] as number) - (this.box[b] as number)) *
        ((this.box[b + 3] as number) - (this.box[b + 1] as number));
      const fresh = this.mode[i] === SPRITE_LIVE;
      if (!fresh && spent + area > budget && spent > 0) continue;
      if (!this.march(i)) continue;
      spent += area;
    }
    if (this.fails) this.pressure++;
    else if (this.pressure > 0) this.pressure--;

    for (let i = 0; i < n; i++) {
      const m = this.mode[i] as number;
      const o = i * F;
      if (m === SPRITE_CACHED) {
        const snap = (this.slots[this.slotOf[i] as number] as Slot).snap;
        for (let k = 0; k < 4; k++) this.drawn[o + k] = this.stage[o + k] as number;
        for (let k = 4; k < F; k++) this.drawn[o + k] = snap[k] as number;
      } else copyFloats(this.drawn, o, this.stage, o, F);
      if (m === SPRITE_LIVE) st.live++;
      else {
        if (m === SPRITE_MARCH) st.marched++;
        else st.cached++;
        this.composite(i);
      }
    }
    st.marchPx += spent;
  }

  /** The bounds figure `i` is drawn with: its archetype's, or its stand-in's where it is marched for want of meshes. */
  private figure(i: number, e: PencilEntity): Bounds | undefined {
    const def = ARCHETYPES.get(e.archetype) as (Bounds & { stand?: Bounds }) | undefined;
    return def?.stand && !this.meshOf[i] ? def.stand : def;
  }

  /** The figure's box on the entity target (the octagon the entity pass draws) and its centre; false: draw it live. */
  private measure(i: number, e: PencilEntity): boolean {
    const def = this.figure(i, e);
    if (!def) return false;
    // A figure that plays clips fills much less than the sphere round all of them.
    const boxes = this.meshOf[i] ? def.boxes : undefined;
    const cam = this.cam as Camera;
    const o = i * F;
    const s = this.stage[o + 3] as number;
    const cx = this.stage[o] as number;
    const cy = (this.stage[o + 1] as number) + def.boundY * s;
    const cz = this.stage[o + 2] as number;
    const r = def.boundR * s * 1.1;
    const pos = cam.pos as number[];
    const vx = cx - (pos[0] as number);
    const vy = cy - (pos[1] as number);
    const vz = cz - (pos[2] as number);
    const D = Math.sqrt(vx * vx + vy * vy + vz * vz);
    if (D < (boxes && def.lodR ? def.lodR * s * 1.1 : r) * NEAR) return false;
    const b = i * 4;
    const boxed = boxes !== undefined && poseBox(cam, this.entW, this.entH, boxes, this.stage, o, this.box, b);
    if (!boxed && !octagonBox(cam, this.entW, this.entH, cx, cy, cz, r, D, this.box, b)) return false;
    const x0 = this.box[b] as number;
    const y0 = this.box[b + 1] as number;
    const x1 = this.box[b + 2] as number;
    const y1 = this.box[b + 3] as number;
    const size = Math.max(x1 - x0, y1 - y0);
    let cls = 0;
    while (cls < CLASSES.length && (CLASSES[cls] as number) < size) cls++;
    if (cls >= CLASSES.length) return false;
    const m = cam.viewProj as Float32Array;
    const W = this.entW;
    const H = this.entH;
    const w = (m[3] as number) * cx + (m[7] as number) * cy + (m[11] as number) * cz + (m[15] as number);
    this.cen[b] =
      ((((m[0] as number) * cx + (m[4] as number) * cy + (m[8] as number) * cz + (m[12] as number)) / w) * 0.5 + 0.5) *
      W;
    this.cen[b + 1] =
      ((((m[1] as number) * cx + (m[5] as number) * cy + (m[9] as number) * cz + (m[13] as number)) / w) * 0.5 + 0.5) *
      H;
    this.cen[b + 2] = w;
    this.cen[b + 3] = D;
    this.need[i] = cls;
    // Level of detail: under about 60 px across a figure is marched with fewer steps and one shade lay.
    this.lod[i] = Math.min(1, Math.max(0, (size - 40) / 80));
    return true;
  }

  /** How out of date a figure's picture is (0: up to date): the march queue's order. */
  private staleness(i: number, e: PencilEntity, slot: Slot): number {
    const o = i * F;
    const st = this.stage;
    const sn = slot.snap;
    let look = false;
    // The way a figure runs (gait.ts), in its spare word, is part of its pose, not of its look.
    const spare = st[23] !== sn[23];
    if (st[8] !== sn[8] || st[11] !== sn[11] || st[19] !== sn[19] || (spare && lookOf(st[23]!) !== lookOf(sn[23]!)))
      look = true;
    else if (Math.abs((st[9] as number) - (sn[9] as number)) > 0.04) look = true;
    else if (Math.abs((st[10] as number) - (sn[10] as number)) > 0.03) look = true;
    else if (Math.abs((st[15] as number) - (sn[15] as number)) > 0.02) look = true;
    else if (Math.abs((st[3] as number) / Math.max(sn[3] as number, 1e-6) - 1) > 0.01) look = true;
    else {
      for (let k = 12; k < 23; k++) {
        if (k === 15 || k === 19) continue;
        if (Math.abs((st[k] as number) - (sn[k] as number)) > 0.004) {
          look = true;
          break;
        }
      }
    }
    const pose = spare || st[4] !== sn[4] || st[5] !== sn[5] || st[6] !== sn[6] || st[7] !== sn[7];
    const age = this.time - slot.at;
    // The angle the figure is seen from moved (the camera or the figure), or its place on screen did (the
    // perspective leans a figure more off centre), or its size did: in px of the picture.
    const cam = this.cam as Camera;
    const b = i * 4;
    const D = this.cen[b + 3] as number;
    const pos = cam.pos as number[];
    const ox = st[o] as number;
    const def = this.figure(i, e) as Bounds;
    const vx = (ox - (pos[0] as number)) / D;
    const vy = ((st[o + 1] as number) + def.boundY * (st[o + 3] as number) - (pos[1] as number)) / D;
    const vz = ((st[o + 2] as number) - (pos[2] as number)) / D;
    const ddx = vx - slot.dx;
    const ddy = vy - slot.dy;
    const ddz = vz - slot.dz;
    const turn = Math.sqrt(ddx * ddx + ddy * ddy + ddz * ddz);
    const R = cam.right as number[];
    const U = cam.up as number[];
    const Fw = cam.fwd as number[];
    const z = vx * (Fw[0] as number) + vy * (Fw[1] as number) + vz * (Fw[2] as number);
    const tx = (vx * (R[0] as number) + vy * (R[1] as number) + vz * (R[2] as number)) / z;
    const ty = (vx * (U[0] as number) + vy * (U[1] as number) + vz * (U[2] as number)) / z;
    const lean = Math.sqrt((tx - slot.tx) ** 2 + (ty - slot.ty) ** 2) * 0.75;
    const half =
      0.5 *
      Math.max(
        (this.box[b + 2] as number) - (this.box[b] as number),
        (this.box[b + 3] as number) - (this.box[b + 1] as number),
      );
    const k = this.scaleOf(i, slot);
    const px = Math.max(turn, lean) * half + Math.abs(k - 1) * half * 0.5;
    if (!look && !pose && px < 1.5 && age < MAX_AGE) return 0;
    const weight = (e === this.player ? 4 : e === this.target || e.hover ? 2 : 1) * (0.6 + half / 200);
    return (age + 0.04) * weight * (look ? 4 : 1) * (1 + px * 0.5);
  }

  /** How much larger the figure is on screen now than in its picture. */
  private scaleOf(i: number, slot: Slot): number {
    const s = this.stage[i * F + 3] as number;
    return (
      ((slot.w / (this.cen[i * 4 + 2] as number)) * (s / Math.max(slot.snap[3] as number, 1e-6)) * this.entH) / slot.h
    );
  }

  /** Marches figure `i` into a cell this frame; false when no cell is free. */
  private march(i: number): boolean {
    const s = this.slotOf[i] as number;
    const slot = this.slots[s] as Slot;
    const cls = this.need[i] as number;
    if (slot.cell >= 0) {
      const have = this.rowClass[(slot.cell / ROW_CELLS) | 0] as number;
      // Keep a cell that fits and is not much too large.
      if (have < cls || have > cls + 2) {
        const c = this.alloc(cls, s, have < cls);
        if (c >= 0) {
          this.cellOwner[slot.cell] = -1;
          slot.cell = c;
        } else if (have < cls) return false;
      }
    } else {
      const c = this.alloc(cls, s, true);
      if (c < 0) return false;
      slot.cell = c;
    }
    const row = (slot.cell / ROW_CELLS) | 0;
    const side = CLASSES[this.rowClass[row] as number] as number;
    const cx = (slot.cell % ROW_CELLS) * side;
    const cy = this.rowY[row] as number;
    const b = i * 4;
    const x0 = this.box[b] as number;
    const y0 = this.box[b + 1] as number;
    const Tx = cx - x0;
    const Ty = cy - y0;
    const o = i * F;
    const st = this.stage;
    copyFloats(slot.snap, 0, st, o, F);
    slot.at = this.time;
    const D = this.cen[b + 3] as number;
    const cam = this.cam as Camera;
    const pos = cam.pos as number[];
    const def = this.figure(i, this.figs[i] as PencilEntity) as Bounds;
    slot.dx = ((st[o] as number) - (pos[0] as number)) / D;
    slot.dy = ((st[o + 1] as number) + def.boundY * (st[o + 3] as number) - (pos[1] as number)) / D;
    slot.dz = ((st[o + 2] as number) - (pos[2] as number)) / D;
    const R = cam.right as number[];
    const U = cam.up as number[];
    const Fw = cam.fwd as number[];
    const z = slot.dx * (Fw[0] as number) + slot.dy * (Fw[1] as number) + slot.dz * (Fw[2] as number);
    slot.tx = (slot.dx * (R[0] as number) + slot.dy * (R[1] as number) + slot.dz * (R[2] as number)) / z;
    slot.ty = (slot.dx * (U[0] as number) + slot.dy * (U[1] as number) + slot.dz * (U[2] as number)) / z;
    slot.w = this.cen[b + 2] as number;
    slot.h = this.entH;
    slot.ax = (this.cen[b] as number) + Tx;
    slot.ay = (this.cen[b + 1] as number) + Ty;
    slot.uw = (this.box[b + 2] as number) - x0;
    slot.uh = (this.box[b + 3] as number) - y0;

    this.tile[i * 2] = Tx;
    this.tile[i * 2 + 1] = Ty;
    this.mode[i] = SPRITE_MARCH;
    // A mesh figure's cell is not cleared here: the mesh figures clear their own cells in the pass that draws them
    // (baked/direct.ts), and binding the atlas only to clear it costs a load and a store of it all on a tiled GPU.
    if (this.meshOf[i]) return true;
    this.marchCells[this.marchN++] = slot.cell;
    const e = this.figs[i] as PencilEntity;
    let batch = this.batches.get(e.archetype);
    if (!batch) {
      batch = { data: new Float32Array(F * 16), tiles: new Float32Array(4 * 16), count: 0 };
      this.batches.set(e.archetype, batch);
    }
    if ((batch.count + 1) * F > batch.data.length) {
      const d = new Float32Array(batch.data.length * 2);
      d.set(batch.data);
      batch.data = d;
      const t = new Float32Array(batch.tiles.length * 2);
      t.set(batch.tiles);
      batch.tiles = t;
    }
    copyFloats(batch.data, batch.count * F, st, o, F);
    const t = batch.count * 4;
    batch.tiles[t] = Tx;
    batch.tiles[t + 1] = Ty;
    batch.tiles[t + 2] = 0;
    batch.tiles[t + 3] = this.lod[i] as number;
    batch.count++;
    return true;
  }

  /** Writes the composite instance of figure `i` from its slot's picture. */
  private composite(i: number): void {
    const slot = this.slots[this.slotOf[i] as number] as Slot;
    const b = i * 4;
    const k = this.scaleOf(i, slot);
    const cx = this.cen[b] as number;
    const cy = this.cen[b + 1] as number;
    const row = (slot.cell / ROW_CELLS) | 0;
    const side = CLASSES[this.rowClass[row] as number] as number;
    const tx = (slot.cell % ROW_CELLS) * side;
    const ty = this.rowY[row] as number;
    const c = this.comp;
    const o = this.compN++ * COMPOSITE_FLOATS;
    c[o] = Math.floor(cx + (tx - slot.ax) * k) - 1;
    c[o + 1] = Math.floor(cy + (ty - slot.ay) * k) - 1;
    c[o + 2] = Math.ceil(cx + (tx + slot.uw - slot.ax) * k) + 1;
    c[o + 3] = Math.ceil(cy + (ty + slot.uh - slot.ay) * k) + 1;
    c[o + 4] = 1 / k;
    c[o + 5] = slot.ax - cx / k;
    c[o + 6] = slot.ay - cy / k;
    c[o + 7] = this.cen[b + 3] as number;
    c[o + 8] = tx;
    c[o + 9] = ty;
    c[o + 10] = tx + slot.uw;
    c[o + 11] = ty + slot.uh;
  }

  /** A slot for the figure: its own, or a free one. -1: none free. */
  private slotFor(e: PencilEntity): number {
    const own = e.sprite;
    if (own >= 0 && own < MAX_SLOTS && (this.slots[own] as Slot).owner === e) return own;
    for (let t = 0; t < MAX_SLOTS; t++) {
      const s = (this.slotCursor + t) % MAX_SLOTS;
      const slot = this.slots[s] as Slot;
      if (slot.owner && slot.seen >= this.frameNo - 2) continue;
      this.slotCursor = (s + 1) % MAX_SLOTS;
      if (slot.cell >= 0) this.cellOwner[slot.cell] = -1;
      slot.owner = e;
      slot.cell = -1;
      e.sprite = s;
      return s;
    }
    return -1;
  }

  /** A free cell of class `cls` for slot `s` (one whose figure was not seen last frame counts as free). */
  private alloc(cls: number, s: number, loose: boolean): number {
    // A free cell of this class or up to two larger, then a new row, then (`loose`) any larger free cell.
    let c = this.freeCell(cls, cls + 2, s);
    if (c >= 0) return c;
    const side = CLASSES[cls] as number;
    if (this.rows < MAX_ROWS && this.rowTop + side <= this.atlasH) {
      const r = this.rows++;
      this.rowY[r] = this.rowTop;
      this.rowClass[r] = cls;
      this.rowTop += side;
      c = r * ROW_CELLS;
      this.cellOwner[c] = s;
      return c;
    }
    if (!loose) return -1;
    c = this.freeCell(cls + 3, CLASSES.length - 1, s);
    if (c < 0) this.fails++;
    return c;
  }

  private freeCell(lo: number, hi: number, s: number): number {
    for (let r = 0; r < this.rows; r++) {
      const k = this.rowClass[r] as number;
      if (k < lo || k > hi) continue;
      const count = Math.min(ROW_CELLS, Math.floor(this.atlasW / (CLASSES[k] as number)));
      for (let j = 0; j < count; j++) {
        const c = r * ROW_CELLS + j;
        const owner = this.cellOwner[c] as number;
        if (owner >= 0) {
          const o = this.slots[owner] as Slot;
          if (o.seen >= this.frameNo - 1 && o.cell === c) continue;
          if (o.cell === c) o.cell = -1;
        }
        this.cellOwner[c] = s;
        return c;
      }
    }
    return -1;
  }

  /** Forgets the layout (cells too small or large for the figures after a zoom): every figure is marched again. */
  private resetCells(): void {
    this.rows = 0;
    this.rowTop = 0;
    this.cellOwner.fill(-1);
    for (let i = 0; i < this.slots.length; i++) (this.slots[i] as Slot).cell = -1;
    this.pressure = 0;
  }

  /**
   * Forgets the cells of every figure of `archetype`: drawn another way from now on (raymarched to meshes, mesh-figures.ts),
   * each is drawn again into a new cell on its next stage, so no figure keeps its old picture.
   */
  dropArchetype(archetype: string): void {
    for (let i = 0; i < this.slots.length; i++) {
      const slot = this.slots[i] as Slot;
      if (slot.owner && slot.owner.archetype === archetype) slot.cell = -1;
    }
  }

  /** The atlas's framebuffer (colour and aux), for the mesh figures' cells (baked/direct.ts); null when off. */
  get atlasFbo(): WebGLFramebuffer | null {
    return this.fbo;
  }

  /** Called by the entity pass before it binds its target: marches the queued figures into their cells. */
  refresh(pass: EntityDraw): void {
    if (!this.marchN || !this.fbo) return;
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.viewport(0, 0, this.atlasW, this.atlasH);
    gl.drawBuffers(this.drawBuffers);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.enable(gl.SCISSOR_TEST);
    for (let q = 0; q < this.marchN; q++) {
      const c = this.marchCells[q] as number;
      const row = (c / ROW_CELLS) | 0;
      const side = CLASSES[this.rowClass[row] as number] as number;
      gl.scissor((c % ROW_CELLS) * side, this.rowY[row] as number, side, side);
      gl.clearBufferfv(gl.COLOR, 0, this.zero);
      gl.clearBufferfv(gl.COLOR, 1, this.zero);
    }
    gl.disable(gl.SCISSOR_TEST);
    this.pass = pass;
    this.batches.forEach(this.drawBatch);
    this.pass = null;
  }

  /**
   * Starts compiling the composite program ahead of the first cached figure (it links in the background, issue 119);
   * returns it, for its first draw ahead of time (renderer.js warmNext, issue 168).
   */
  prepare(): Program {
    return (this.program ??= new Program(this.gl, 'sprite composite', COMPOSITE_VS, COMPOSITE_FS));
  }

  /** Called by the entity pass with its target bound, depth test and blending on: draws the cached figures. */
  draw(far: number): void {
    if (!this.compN || !this.color || !this.aux) return;
    const gl = this.gl;
    this.program ??= new Program(gl, 'sprite composite', COMPOSITE_VS, COMPOSITE_FS);
    const p = this.program.use();
    this.screen[0] = this.entW;
    this.screen[1] = this.entH;
    this.far[0] = far;
    p.set('uScreen', this.screen).set('uFar', this.far);
    p.tex('uAtlas', this.color).tex('uAtlasAux', this.aux);
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
    const floats = this.compN * COMPOSITE_FLOATS;
    if (floats * 4 > this.capacity) {
      this.capacity = this.comp.byteLength;
      gl.bufferData(gl.ARRAY_BUFFER, this.capacity, gl.DYNAMIC_DRAW);
    }
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.comp, 0, floats);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.compN);
  }
}

/**
 * The box on a `W` x `H` target of what a figure (instance floats `d` from `o`) fills in its pose, from its archetype's
 * boxes a pose (baked/clip-boxes.ts): as octagonBox's. False when a corner is behind the camera.
 */
export function poseBox(
  cam: Camera,
  W: number,
  H: number,
  boxes: Float32Array,
  d: Float32Array,
  o: number,
  out: Float64Array,
  at: number,
): boolean {
  let q = Math.round(d[o + 6] as number) * BOX_FLOATS;
  if (!(q >= 0 && q < boxes.length)) q = 0;
  const s = d[o + 3] as number;
  const c = Math.cos(d[o + 4] as number) * s;
  const sn = Math.sin(d[o + 4] as number) * s;
  const m = cam.viewProj as Float32Array;
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (let k = 0; k < 8; k++) {
    const bx = boxes[q + (k & 1 ? 3 : 0)] as number;
    const by = boxes[q + (k & 2 ? 4 : 1)] as number;
    const bz = boxes[q + (k & 4 ? 5 : 2)] as number;
    const px = (d[o] as number) + bx * c - bz * sn;
    const py = (d[o + 1] as number) + by * s;
    const pz = (d[o + 2] as number) + bx * sn + bz * c;
    const w = (m[3] as number) * px + (m[7] as number) * py + (m[11] as number) * pz + (m[15] as number);
    if (w < 0.05) return false;
    const sx =
      ((((m[0] as number) * px + (m[4] as number) * py + (m[8] as number) * pz + (m[12] as number)) / w) * 0.5 + 0.5) *
      W;
    const sy =
      ((((m[1] as number) * px + (m[5] as number) * py + (m[9] as number) * pz + (m[13] as number)) / w) * 0.5 + 0.5) *
      H;
    if (sx < x0) x0 = sx;
    if (sx > x1) x1 = sx;
    if (sy < y0) y0 = sy;
    if (sy > y1) y1 = sy;
  }
  // Far away a line is some pixels wide, whatever the body's size.
  out[at] = Math.floor(x0) - 4;
  out[at + 1] = Math.floor(y0) - 4;
  out[at + 2] = Math.ceil(x1) + 4;
  out[at + 3] = Math.ceil(y1) + 4;
  return true;
}

/**
 * The box on a `W` x `H` target of the octagon the entity pass draws round a bound sphere of radius `r` at (cx, cy, cz),
 * `D` from the camera: x0, y0, x1, y1 into `out` from `at`, whole px with a pixel to spare. False when a corner is behind
 * the camera.
 */
export function octagonBox(
  cam: Camera,
  W: number,
  H: number,
  cx: number,
  cy: number,
  cz: number,
  r: number,
  D: number,
  out: Float64Array,
  at: number,
): boolean {
  const pos = cam.pos as number[];
  const fx = (cx - (pos[0] as number)) / D;
  const fy = (cy - (pos[1] as number)) / D;
  const fz = (cz - (pos[2] as number)) / D;
  const R = cam.right as number[];
  const rf = (R[0] as number) * fx + (R[1] as number) * fy + (R[2] as number) * fz;
  let ax = (R[0] as number) - fx * rf;
  let ay = (R[1] as number) - fy * rf;
  let az = (R[2] as number) - fz * rf;
  const al = Math.sqrt(ax * ax + ay * ay + az * az);
  ax /= al;
  ay /= al;
  az /= al;
  const bx = fy * az - fz * ay;
  const by = fz * ax - fx * az;
  const bz = fx * ay - fy * ax;
  const rho = ((r * D) / Math.sqrt(D * D - r * r)) * 1.0824 * 1.03 + 0.02;
  const m = cam.viewProj as Float32Array;
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (let k = 0; k < 8; k++) {
    const c = OCT_COS[k] as number;
    const sn = OCT_SIN[k] as number;
    const px = cx + (ax * c + bx * sn) * rho;
    const py = cy + (ay * c + by * sn) * rho;
    const pz = cz + (az * c + bz * sn) * rho;
    const w = (m[3] as number) * px + (m[7] as number) * py + (m[11] as number) * pz + (m[15] as number);
    if (w < 0.05) return false;
    const sx =
      ((((m[0] as number) * px + (m[4] as number) * py + (m[8] as number) * pz + (m[12] as number)) / w) * 0.5 + 0.5) *
      W;
    const sy =
      ((((m[1] as number) * px + (m[5] as number) * py + (m[9] as number) * pz + (m[13] as number)) / w) * 0.5 + 0.5) *
      H;
    if (sx < x0) x0 = sx;
    if (sx > x1) x1 = sx;
    if (sy < y0) y0 = sy;
    if (sy > y1) y1 = sy;
  }
  out[at] = Math.floor(x0) - 1;
  out[at + 1] = Math.floor(y0) - 1;
  out[at + 2] = Math.ceil(x1) + 1;
  out[at + 3] = Math.ceil(y1) + 1;
  return true;
}

const resetBatch = (b: Batch): void => {
  b.count = 0;
};
