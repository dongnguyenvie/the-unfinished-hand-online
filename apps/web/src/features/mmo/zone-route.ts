// The overworld's zone graph for auto-walk across zones (docs/specs/client.md §9.6). The zones are the content's
// (`story.ZONE_CELLS`); each is joined to the four beside it, since every zone side has road gates (mmo.md §5.1), and
// each has its level gate (`story.ZONE_MIN_LEVELS`, §13.9). A side the zone's own gate list turns out to lack is closed
// (`closeSide`); a side whose gates the hero cannot reach on foot is cut for one walk (`cutSide`, `clearCuts`). `plan` fills, in one breadth-first pass over tables sized once, how many gates every zone is from the
// goal zone; the walk asks it once per zone it enters, never per frame.
import { story } from '@repo/contract';

/** Neighbour offsets in cells: north (-z), south, west (-x), east. */
const DX = [0, 0, -1, 1] as const;
const DZ = [-1, 1, 0, 0] as const;

// The content's cells, on a grid over their bounds.
let minX = 0;
let minZ = 0;
let maxX = -1;
let maxZ = -1;
for (const at of story.ZONE_CELLS) {
  if (!at) continue;
  const x = at[0] ?? 0;
  const z = at[1] ?? 0;
  if (maxX < minX) {
    minX = maxX = x;
    minZ = maxZ = z;
  } else {
    minX = Math.min(minX, x);
    maxX = Math.max(maxX, x);
    minZ = Math.min(minZ, z);
    maxZ = Math.max(maxZ, z);
  }
}
const W = maxX - minX + 1;
const H = maxZ - minZ + 1;
const N = Math.max(0, W * H);
/** Each cell's minimum level, 0 where the content has no zone (no gate leads there). */
const LEVELS = new Uint8Array(N);
story.ZONE_CELLS.forEach((at, id) => {
  if (!at) return;
  const i = ((at[1] ?? 0) - minZ) * W + ((at[0] ?? 0) - minX);
  LEVELS[i] = Math.max(1, story.ZONE_MIN_LEVELS[id] ?? 1);
});

export class ZoneRoute {
  /** Gates from each cell to the goal's cell; -1 where there is no way (with the level `plan` was given). */
  private readonly dist = new Int16Array(N);
  private readonly queue = new Int16Array(N);
  /** Per cell, a bit per side (DX/DZ order) that leads nowhere: its zone has no gate there. */
  private readonly closed = new Uint8Array(N);
  /**
   * Per cell, the sides this walk found cut off: the zone has gates there, but water or a wall keeps the hero from
   * them, or keeps one who comes in through them from the rest of the zone. Cleared for each walk (`clearCuts`).
   */
  private readonly cut = new Uint8Array(N);
  private goal = -1;

  /** The grid index of the zone cell (x, z), or -1 when the content has no zone there. */
  index(x: number, z: number): number {
    if (x < minX || x > maxX || z < minZ || z > maxZ) return -1;
    const i = (z - minZ) * W + (x - minX);
    return LEVELS[i] ? i : -1;
  }

  cellX(i: number): number {
    return (i % W) + minX;
  }

  cellZ(i: number): number {
    return Math.floor(i / W) + minZ;
  }

  /** The level the zone at index `i` lets in at. */
  minLevel(i: number): number {
    return LEVELS[i] ?? 0;
  }

  /** Whether a hero of `level` may enter the zone at `i` (a negative level: any). */
  enterable(i: number, level: number): boolean {
    const need = LEVELS[i] ?? 0;
    return need > 0 && (level < 0 || need <= level);
  }

  /** Gates from the zone at `i` to the goal zone, -1 for no way. */
  steps(i: number): number {
    return i >= 0 ? (this.dist[i] ?? -1) : -1;
  }

  /**
   * Counts the gates from every zone to the goal zone (gx, gz) for a hero of `level` (negative: ignore level gates).
   * Only zones the hero may enter are passed through; the zone the hero stands in need not be one.
   */
  plan(gx: number, gz: number, level: number): void {
    const dist = this.dist;
    dist.fill(-1);
    const goal = this.index(gx, gz);
    this.goal = goal;
    if (goal < 0 || !this.enterable(goal, level)) return;
    const q = this.queue;
    let head = 0;
    let tail = 0;
    dist[goal] = 0;
    q[tail++] = goal;
    while (head < tail) {
      const i = q[head++] as number;
      const x = this.cellX(i);
      const z = this.cellZ(i);
      const d = dist[i] as number;
      for (let s = 0; s < 4; s++) {
        const j = this.index(x + (DX[s] as number), z + (DZ[s] as number));
        if (j < 0 || (dist[j] as number) >= 0) continue;
        // The way from j into i: j's side facing i (s flipped) must have gates.
        if ((this.shut(j) & (1 << (s ^ 1))) !== 0) continue;
        dist[j] = d + 1;
        // A zone the hero may not enter is only a start, never a way through.
        if (this.enterable(j, level)) q[tail++] = j;
      }
    }
  }

  /**
   * After `plan` with a negative level: on a shortest way from `from`, the first zone a hero of `level` may not enter
   * (the goal's zone itself included), or -1.
   */
  blocker(from: number, level: number): number {
    let cur = from;
    for (let n = 0; n < N && cur >= 0 && cur !== this.goal; n++) {
      const d = this.steps(cur);
      if (d <= 0) return -1;
      const x = this.cellX(cur);
      const z = this.cellZ(cur);
      let next = -1;
      for (let s = 0; s < 4; s++) {
        const j = this.index(x + (DX[s] as number), z + (DZ[s] as number));
        if (j < 0 || this.steps(j) !== d - 1 || (this.shut(cur) & (1 << s)) !== 0) continue;
        // An open zone first: the first closed one on the way is the one that stops the hero.
        if (next < 0 || (this.enterable(j, level) && !this.enterable(next, level))) next = j;
      }
      if (next < 0) return -1;
      if (!this.enterable(next, level)) return next;
      cur = next;
    }
    return -1;
  }

  /** The zone at `i` has no gate towards cell (x + dx, z + dz): that side leads nowhere, both ways. */
  closeSide(i: number, dx: number, dz: number): void {
    this.mark(this.closed, i, dx, dz);
  }

  /**
   * The zone at `i` has gates towards cell (x + dx, z + dz), but none the hero can walk to from where they stand: for
   * this walk that side leads nowhere, both ways (coming in through those gates lands on the same cut-off ground).
   */
  cutSide(i: number, dx: number, dz: number): void {
    this.mark(this.cut, i, dx, dz);
  }

  /** A new walk: the sides cut off for the last one (from where that hero stood) count again. */
  clearCuts(): void {
    this.cut.fill(0);
  }

  private shut(i: number): number {
    return (this.closed[i] as number) | (this.cut[i] as number);
  }

  private mark(bits: Uint8Array, i: number, dx: number, dz: number): void {
    for (let s = 0; s < 4; s++) {
      if (DX[s] !== dx || DZ[s] !== dz) continue;
      bits[i] = (bits[i] as number) | (1 << s);
      const j = this.index(this.cellX(i) + dx, this.cellZ(i) + dz);
      if (j >= 0) bits[j] = (bits[j] as number) | (1 << (s ^ 1));
    }
  }
}
