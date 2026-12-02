// The ground's patches for a frame (CDLOD, Strugar 2009): a quadtree over the view circle whose nodes are drawn as one
// 16 × 16 grid patch each (shaders.ts mesh-patch), finer near the camera. Level L has spacing 2^L m and range RANGES[L]:
// a node is split while its box is inside the next finer level's range. A vertex past 75 % of its level's range
// slides onto the coarser grid (the vertex shader), and RANGES[L] >= 2 × a level-L node's diagonal, so a node only
// ever meets a neighbour one level coarser along a fully morphed edge. Patches come out front to back (early depth).
// A frame allocates nothing: the instance data and the order live in arrays made once.
import { PATCH_QUADS } from './shaders';

export const LEVELS = 3;
/** Each level's range (m from the camera, 3D): the uniform uRanges. */
export const RANGES = new Float32Array([48, 96, 192, 0]);
/** More than a frame can select (about 80 at the default view). */
export const MAX_PATCHES = 512;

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

  /**
   * Selects the patches of the circle of radius `view` around (fx, fz), seen from (ex, ey, ez); the ground lies
   * between yLo and yHi.
   */
  select(ex: number, ey: number, ez: number, fx: number, fz: number, view: number, yLo: number, yHi: number): number {
    this.ex = ex;
    this.ey = ey;
    this.ez = ez;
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

  /** Every level-0 patch of the square [x0, x0 + span)² (the static shadow layer's terrain). */
  grid(x0: number, z0: number, span: number): number {
    this.count = 0;
    for (let z = z0; z < z0 + span; z += PATCH_QUADS)
      for (let x = x0; x < x0 + span; x += PATCH_QUADS) {
        if (this.count >= MAX_PATCHES) return this.count;
        const o = this.count++ * 4;
        this.data[o] = x;
        this.data[o + 1] = z;
        this.data[o + 2] = 1;
        this.data[o + 3] = 0;
      }
    return this.count;
  }

  private node(x: number, z: number, level: number): void {
    const size = PATCH_QUADS << level;
    if (!this.inCircle(x, z, size)) return;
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
