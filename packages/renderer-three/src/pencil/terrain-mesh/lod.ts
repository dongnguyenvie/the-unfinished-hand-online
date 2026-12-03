// The ground's patches for a frame (CDLOD, Strugar 2009): a quadtree over the view circle whose nodes are drawn as one
// 16 × 16 grid patch each (shaders.ts mesh-patch), finer near the camera. Level L has spacing 2^L m and range RANGES[L]:
// a node is split while its box is inside the next finer level's range. A vertex past 75 % of its level's range
// slides onto the coarser grid (the vertex shader), and RANGES[L] >= 2 × a level-L node's diagonal, so a node only
// ever meets a neighbour one level coarser along a fully morphed edge. Patches come out front to back (early depth).
// A frame allocates nothing: the instance data and the order live in arrays made once.
import { WORLD } from '../vendor/config.js';
import { DRAW_PATCHES, PATCH_QUADS } from './shaders';

export const LEVELS = 3;
/** Each level's range (m from the camera, 3D): the uniform uRanges. */
export const RANGES = new Float32Array([48, 96, 192, 0]);
/** More than a frame can select (about 80 at the default view). */
export const MAX_PATCHES = 512;

/** Cells of the loaded window a side, one level-0 patch each: GroundBounds. */
const CELLS = WORLD.TEX / PATCH_QUADS;
const PER_CHUNK = WORLD.CHUNK / PATCH_QUADS;
/** How far a patch's mesh goes under its ground at most: its skirt (shaders.ts patchVertex). */
const SKIRT = 9;

interface Slots {
  slots: ({ cx: number; cz: number } | null)[];
  world: { chunk(cx: number, cz: number): { height: Float32Array } };
}

/** The lowest and highest ground of each level-0 patch of the loaded window, kept as its chunks come. */
export class GroundBounds {
  private readonly of: (object | null)[] = new Array<object | null>((WORLD.TEX / WORLD.CHUNK) ** 2).fill(null);
  private readonly lo = new Float32Array(CELLS * CELLS).fill(-1e3);
  private readonly hi = new Float32Array(CELLS * CELLS).fill(1e3);
  /** Set by `range`. */
  min = 0;
  max = 0;

  /** Reads the chunks that came since the last call (nothing in most frames). */
  update(t: Slots): void {
    const N = WORLD.CHUNK;
    for (let s = 0; s < this.of.length; s++) {
      const slot = t.slots[s] ?? null;
      if (slot === this.of[s]) continue;
      this.of[s] = slot;
      if (!slot) continue;
      const h = t.world.chunk(slot.cx, slot.cz).height;
      for (let j = 0; j < PER_CHUNK; j++)
        for (let i = 0; i < PER_CHUNK; i++) {
          let lo = Infinity,
            hi = -Infinity;
          for (let z = 0; z < PATCH_QUADS; z++)
            for (let x = 0; x < PATCH_QUADS; x++) {
              const y = h[((j * PATCH_QUADS + z) * N + i * PATCH_QUADS + x) * 4]!;
              if (y < lo) lo = y;
              if (y > hi) hi = y;
            }
          const k = this.cell(slot.cx * PER_CHUNK + i, slot.cz * PER_CHUNK + j);
          this.lo[k] = lo;
          this.hi[k] = hi;
        }
    }
  }

  private cell(i: number, j: number): number {
    return (j & (CELLS - 1)) * CELLS + (i & (CELLS - 1));
  }

  /** The heights the mesh over the square at (x, z) may have, into `min` and `max`: a vertex is lifted to its neighbours'. */
  range(x: number, z: number, size: number): void {
    const i0 = x / PATCH_QUADS - 1,
      j0 = z / PATCH_QUADS - 1,
      n = size / PATCH_QUADS + 2;
    let lo = Infinity,
      hi = -Infinity;
    for (let j = 0; j < n; j++)
      for (let i = 0; i < n; i++) {
        const k = this.cell(i0 + i, j0 + j);
        if (this.lo[k]! < lo) lo = this.lo[k]!;
        if (this.hi[k]! > hi) hi = this.hi[k]!;
      }
    this.min = lo - SKIRT;
    this.max = hi + 1;
  }
}

/** A camera's axes, and the part of its picture that is drawn: left, right, bottom, top in -1 to 1. */
export interface ViewRect {
  pos: ArrayLike<number>;
  right: ArrayLike<number>;
  up: ArrayLike<number>;
  fwd: ArrayLike<number>;
  tan: ArrayLike<number>;
}

export class PatchSelection {
  /** (origin x, origin z, spacing, level) per patch, front to back. */
  readonly data = new Float32Array(MAX_PATCHES * 4);
  count = 0;
  private readonly raw = new Float32Array(MAX_PATCHES * 4);
  private readonly dist = new Float32Array(MAX_PATCHES);
  private readonly order = new Uint16Array(MAX_PATCHES);
  private ex = 0;
  private ey = 0;
  private ez = 0;
  private fx = 0;
  private fz = 0;
  private view = 0;
  private yLo = 0;
  private yHi = 0;
  /** The four sides of the part of the view drawn: a normal (3) each, pointing in, through the camera. */
  private readonly sides = new Float32Array(12);
  private bounds: GroundBounds | null = null;

  /**
   * Selects the patches of the circle of radius `view` around (fx, fz) that the camera sees in the part `rect` (left,
   * right, bottom, top, -1 to 1) of its picture; the ground lies between yLo and yHi, and within `bounds`.
   */
  select(
    cam: ViewRect,
    rect: Float32Array,
    bounds: GroundBounds,
    fx: number,
    fz: number,
    view: number,
    yLo: number,
    yHi: number,
  ): number {
    this.ex = cam.pos[0]!;
    this.ey = cam.pos[1]!;
    this.ez = cam.pos[2]!;
    this.bounds = bounds;
    const s = this.sides;
    for (let i = 0; i < 3; i++) {
      const f = cam.fwd[i]!,
        r = cam.right[i]!,
        u = cam.up[i]!;
      s[i] = r - f * cam.tan[0]! * rect[0]!;
      s[3 + i] = f * cam.tan[0]! * rect[1]! - r;
      s[6 + i] = u - f * cam.tan[1]! * rect[2]!;
      s[9 + i] = f * cam.tan[1]! * rect[3]! - u;
    }
    this.fx = fx;
    this.fz = fz;
    this.view = view;
    this.yLo = yLo;
    this.yHi = yHi;
    this.count = 0;
    const top = LEVELS - 1,
      size = PATCH_QUADS << top;
    const x0 = Math.floor((fx - view) / size) * size,
      z0 = Math.floor((fz - view) / size) * size;
    for (let z = z0; z < fz + view; z += size) for (let x = x0; x < fx + view; x += size) this.node(x, z, top);
    this.sort();
    return this.count;
  }

  /**
   * The level-0 patches of the square [x0, x0 + span)² (the shadow layer's terrain) that reach into the slab
   * lo < dot(point - o, axis) < hi (a strip of the layer, along its axis up the sun's plane).
   */
  grid(
    x0: number,
    z0: number,
    span: number,
    bounds: GroundBounds,
    o: Float32Array,
    axis: Float32Array,
    lo: number,
    hi: number,
  ): number {
    const h = PATCH_QUADS / 2,
      ax = axis[0]!,
      ay = axis[1]!,
      az = axis[2]!;
    this.count = 0;
    for (let z = z0; z < z0 + span; z += PATCH_QUADS)
      for (let x = x0; x < x0 + span; x += PATCH_QUADS) {
        if (this.count >= MAX_PATCHES) return this.count;
        bounds.range(x, z, PATCH_QUADS);
        const hy = (bounds.max - bounds.min) / 2;
        const at = (x + h - o[0]!) * ax + ((bounds.max + bounds.min) / 2 - o[1]!) * ay + (z + h - o[2]!) * az;
        const reach = (Math.abs(ax) + Math.abs(az)) * h + Math.abs(ay) * hy;
        if (at + reach < lo || at - reach > hi) continue;
        const k = this.count++ * 4;
        this.data[k] = x;
        this.data[k + 1] = z;
        this.data[k + 2] = 1;
        this.data[k + 3] = 0;
      }
    return this.count;
  }

  private node(x: number, z: number, level: number): void {
    const size = PATCH_QUADS << level;
    if (!this.inCircle(x, z, size)) return;
    if (!this.inView(x, z, size)) return;
    if (level === 0 || this.boxDist(x, z, size) >= RANGES[level - 1]!) {
      this.add(x, z, level);
      return;
    }
    const h = size / 2;
    this.node(x, z, level - 1);
    this.node(x + h, z, level - 1);
    this.node(x, z + h, level - 1);
    this.node(x + h, z + h, level - 1);
  }

  /** Whether the node's box is not all outside one side of the view. */
  private inView(x: number, z: number, size: number): boolean {
    const b = this.bounds!;
    b.range(x, z, size);
    const h = size / 2,
      cx = x + h - this.ex,
      cy = (b.min + b.max) / 2 - this.ey,
      cz = z + h - this.ez,
      hy = (b.max - b.min) / 2;
    const s = this.sides;
    for (let i = 0; i < 12; i += 3) {
      const a = s[i]!,
        c = s[i + 1]!,
        d = s[i + 2]!;
      if (a * cx + c * cy + d * cz + Math.abs(a) * h + Math.abs(c) * hy + Math.abs(d) * h < 0) return false;
    }
    return true;
  }

  /** The camera's distance to a node's box (0 inside). */
  private boxDist(x: number, z: number, size: number): number {
    const dx = Math.max(x - this.ex, 0, this.ex - x - size);
    const dz = Math.max(z - this.ez, 0, this.ez - z - size);
    const dy = Math.max(this.yLo - this.ey, 0, this.ey - this.yHi);
    return Math.sqrt(dx * dx + dy * dy + dz * dz);
  }

  private inCircle(x: number, z: number, size: number): boolean {
    const dx = Math.max(x - this.fx, 0, this.fx - x - size);
    const dz = Math.max(z - this.fz, 0, this.fz - z - size);
    return dx * dx + dz * dz < this.view * this.view;
  }

  private add(x: number, z: number, level: number): void {
    if (this.count >= MAX_PATCHES) return;
    const i = this.count++,
      o = i * 4;
    this.raw[o] = x;
    this.raw[o + 1] = z;
    this.raw[o + 2] = 1 << level;
    this.raw[o + 3] = level;
    this.dist[i] = this.boxDist(x, z, PATCH_QUADS << level);
    this.order[i] = i;
  }

  /** Insertion sort of the order by distance (few patches, mostly in order already), then the data in that order. */
  private sort(): void {
    const ord = this.order,
      dist = this.dist,
      n = this.count;
    for (let i = 1; i < n; i++) {
      const k = ord[i]!,
        d = dist[k]!;
      let j = i - 1;
      while (j >= 0 && dist[ord[j]!]! > d) {
        ord[j + 1] = ord[j]!;
        j--;
      }
      ord[j + 1] = k;
    }
    const src = this.raw,
      dst = this.data;
    for (let i = 0; i < n; i++) {
      const s = ord[i]! * 4,
        o = i * 4;
      dst[o] = src[s]!;
      dst[o + 1] = src[s + 1]!;
      dst[o + 2] = src[s + 2]!;
      dst[o + 3] = src[s + 3]!;
    }
  }
}

/**
 * Draws `count` patches of a selection's `data` with `p` (its patchVertex): `indices` of the patch's index buffer from
 * `first`, in the vertex array bound.
 */
export function drawPatches(
  gl: WebGL2RenderingContext,
  p: { uniforms: object },
  data: Float32Array,
  count: number,
  indices: number,
  first: number,
): void {
  const at = (p.uniforms as Record<string, { loc: WebGLUniformLocation } | undefined>).uPatch;
  if (!at) return;
  for (let from = 0; from < count; from += DRAW_PATCHES) {
    const n = Math.min(count - from, DRAW_PATCHES);
    gl.uniform4fv(at.loc, data, from * 4, n * 4);
    gl.drawElementsInstanced(gl.TRIANGLES, indices, gl.UNSIGNED_SHORT, first * 2, n);
  }
}
