// The overworld's gates as a graph, for auto-walk across zones (docs/specs/client.md §9.6). A zone's walkable ground can
// be in pieces ("lands": an islet, two halves with a river between), and a gate joins the land it stands on to the land it
// leads to, so a node is one land of one zone, not a zone: a way that enters a zone on the wrong side of its water is no
// way. The zones are the content's (`story.ZONE_CELLS`), each with its level gate (`story.ZONE_MIN_LEVELS`, §13.9); the
// gates' lands are the generated table `zone-land.ts`, which the `world_walk` test of `rb_sim_world` keeps in step with
// the terrain. `plan` fills, in one breadth-first pass over tables sized once, how many gates every land is from the goal;
// the walk asks it once per zone it enters, never per frame.
import { story } from '@repo/contract';

import { GATE_LAND, OFF_MAIN } from './zone-land';

/** Neighbour offsets in cells: north (-z), south, west (-x), east. */
const DX = [0, 0, -1, 1] as const;
const DZ = [-1, 1, 0, 0] as const;
const SIDES = 'nswe';
/** Most lands of one zone with a gate or a fixed area on them, and most gates of one zone (`ZONE_GATES_KEPT`). */
const LANDS = 4;
const GATES = 16;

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

// Per cell and gate (`i * GATES + g`), from `zone-land.ts`: the side it is on (-1: it leads nowhere), the land it stands on
// and the land it leads to.
const SIDE = new Int8Array(N * GATES).fill(-1);
const FROM = new Uint8Array(N * GATES);
const TO = new Uint8Array(N * GATES);
/** Per cell: its gates stand on more than one land. */
const SPLIT = new Uint8Array(N);
for (let i = 0; i < N; i++) {
  const row = GATE_LAND[`${(i % W) + minX}:${Math.floor(i / W) + minZ}`];
  if (!row) continue;
  let first = -1;
  row.split(' ').forEach((gate, g) => {
    if (gate === '-' || g >= GATES) return;
    const k = i * GATES + g;
    const land = Number(gate[1]);
    SIDE[k] = SIDES.indexOf(gate.charAt(0));
    FROM[k] = land;
    TO[k] = Number(gate[2]);
    if (first < 0) first = land;
    else if (land !== first) SPLIT[i] = 1;
  });
}

export class ZoneRoute {
  /** Gates from each land (`cell * LANDS + land`) to the goal's; -1 where there is no way (with `plan`'s level). */
  private readonly dist = new Int16Array(N * LANDS);
  private readonly queue = new Int16Array(N * LANDS);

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

  /** Whether the gates of the zone at `i` stand on more than one land: not all of it can be walked to inside it. */
  split(i: number): boolean {
    return i >= 0 && SPLIT[i] === 1;
  }

  /** The land of the zone at `i` a goal at (x, z) is on: a fixed area's is known, anything else is taken to be on 0. */
  landAt(i: number, x: number, z: number): number {
    if (i < 0) return 0;
    const key = `${this.cellX(i)}:${this.cellZ(i)}`;
    for (const a of OFF_MAIN) {
      if (a.zone === key && Math.hypot(a.x - x, a.z - z) <= a.r) return a.land;
    }
    return 0;
  }

  /** The land gate `g` (`zone_gates`'s order) of the zone at `i` stands on. */
  gateLand(i: number, g: number): number {
    return FROM[i * GATES + g] ?? 0;
  }

  /** The zone gate `g` of the zone at `i` leads to, or -1. */
  private gateZone(i: number, g: number): number {
    const s = SIDE[i * GATES + g] as number;
    return s < 0 ? -1 : this.index(this.cellX(i) + (DX[s] as number), this.cellZ(i) + (DZ[s] as number));
  }

  /** Gates from a land of the zone at `i` to the goal (-1 for `land`: from its nearest one), -1 for no way. */
  steps(i: number, land = -1): number {
    if (i < 0) return -1;
    if (land >= 0) return this.dist[i * LANDS + land] ?? -1;
    let best = -1;
    for (let p = 0; p < LANDS; p++) {
      const d = this.dist[i * LANDS + p] as number;
      if (d >= 0 && (best < 0 || d < best)) best = d;
    }
    return best;
  }

  /** Gates left to the goal once through gate `g` of the zone at `i`; -1 for no way, or into a zone closed to `level`. */
  stepsThrough(i: number, g: number, level: number): number {
    const to = this.gateZone(i, g);
    return to >= 0 && this.enterable(to, level) ? this.steps(to, TO[i * GATES + g]) : -1;
  }

  /**
   * Counts the gates from every land to land `land` of the goal zone (gx, gz) for a hero of `level` (negative: ignore
   * level gates). Only zones the hero may enter are passed through; the zone the hero stands in need not be one.
   */
  plan(gx: number, gz: number, land: number, level: number): void {
    const dist = this.dist;
    dist.fill(-1);
    const goal = this.index(gx, gz);
    if (goal < 0 || !this.enterable(goal, level)) return;
    const q = this.queue;
    let head = 0;
    let tail = 0;
    dist[goal * LANDS + land] = 0;
    q[tail++] = goal * LANDS + land;
    while (head < tail) {
      const at = q[head++] as number;
      const i = Math.floor(at / LANDS);
      const p = at % LANDS;
      const d = dist[at] as number;
      for (let s = 0; s < 4; s++) {
        const j = this.index(this.cellX(i) + (DX[s] as number), this.cellZ(i) + (DZ[s] as number));
        if (j < 0) continue;
        // The gates of j that lead to this land: on its side facing i (s flipped).
        for (let k = j * GATES; k < (j + 1) * GATES; k++) {
          if (SIDE[k] !== (s ^ 1) || TO[k] !== p) continue;
          const from = j * LANDS + (FROM[k] as number);
          if ((dist[from] as number) >= 0) continue;
          dist[from] = d + 1;
          // A zone the hero may not enter is only a start, never a way through.
          if (this.enterable(j, level)) q[tail++] = from;
        }
      }
    }
  }

  /**
   * After `plan` with a negative level: on a shortest way from `land` (-1: any) of the zone `from`, the first zone a hero
   * of `level` may not enter (the goal's zone itself included), or -1.
   */
  blocker(from: number, land: number, level: number): number {
    if (from < 0) return -1;
    let cur = from;
    let p = land;
    for (let d = this.steps(from, land); d > 0; d--) {
      let next = -1;
      let nextLand = 0;
      for (let g = 0; g < GATES; g++) {
        const to = this.gateZone(cur, g);
        if (to < 0 || (p >= 0 && this.gateLand(cur, g) !== p)) continue;
        const through = TO[cur * GATES + g] as number;
        if (this.steps(to, through) !== d - 1) continue;
        // An open zone first: the first closed one on the way is the one that stops the hero.
        if (next < 0 || (this.enterable(to, level) && !this.enterable(next, level))) {
          next = to;
          nextLand = through;
        }
      }
      if (next < 0) return -1;
      if (!this.enterable(next, level)) return next;
      cur = next;
      p = nextLand;
    }
    return -1;
  }
}
