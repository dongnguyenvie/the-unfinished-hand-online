// A way across an overworld zone for a hero that runs without a stop (flows/straight-run.mjs): from one side of the zone
// to the other over walkable ground, clear of everything that stops a hero, with as few turns as the land allows. The
// ground is the client's own generator (the vendored world.js), so the path needs no server and is the same every run.
import { World } from '../../../packages/renderer-three/src/pencil/vendor/world/world.js';
import { GAME } from '../../../packages/renderer-three/src/pencil/vendor/config.js';

const ZONE = 1024;
/** One cell of the search grid (world units), and how far from the zone's middle the path may go (the gates are at 512). */
const CELL = 2;
const REACH = 452;
const N = Math.floor((2 * REACH) / CELL) + 1;
/** A hero keeps this much from what collides. */
const CLEAR = 1.6;
const DIRS = [
  [1, 0],
  [1, 1],
  [0, 1],
  [-1, 1],
  [-1, 0],
  [-1, -1],
  [0, -1],
  [1, -1],
];

const world = new World(GAME.SEED);
/** Walkable cells per zone (building one takes about 2 s: it makes the zone's chunks). */
const grids = new Map();

function grid(zx, zz) {
  const key = `${zx}:${zz}`;
  const known = grids.get(key);
  if (known) return known;
  const x0 = zx * ZONE - REACH;
  const z0 = zz * ZONE - REACH;
  const free = new Uint8Array(N * N);
  for (let j = 0; j < N; j++) {
    for (let i = 0; i < N; i++) free[j * N + i] = world.walkable(x0 + i * CELL, z0 + j * CELL) ? 1 : 0;
  }
  world.forEachProp(zx * ZONE, zz * ZONE, REACH * 1.5, (p) => {
    const r = p.def.collide * p.scale;
    if (r <= 0) return;
    const m = r + CLEAR;
    for (let j = Math.ceil((p.z - m - z0) / CELL); j <= (p.z + m - z0) / CELL; j++) {
      for (let i = Math.ceil((p.x - m - x0) / CELL); i <= (p.x + m - x0) / CELL; i++) {
        if (i < 0 || j < 0 || i >= N || j >= N) continue;
        if (Math.hypot(x0 + i * CELL - p.x, z0 + j * CELL - p.z) < m) free[j * N + i] = 0;
      }
    }
  });
  // A cell beside one that is not free is not free either: the hero does not scrape along the water.
  const wide = new Uint8Array(N * N);
  for (let j = 1; j < N - 1; j++) {
    for (let i = 1; i < N - 1; i++) {
      let ok = free[j * N + i];
      for (const [dx, dz] of DIRS) ok &= free[(j + dz) * N + i + dx];
      wide[j * N + i] = ok;
    }
  }
  const g = { free: wide, x0, z0 };
  grids.set(key, g);
  return g;
}

/**
 * The path from the zone's `from` side to the one across (`w`, `e`, `n`, `s`; n is the low z), as points a cell apart:
 * Dijkstra from the whole first edge to the last, a turn costing a few cells. Null when the land is cut in two.
 */
export function pathAcross(zx, zz, from) {
  const { free, x0, z0 } = grid(zx, zz);
  const COST = new Float64Array(N * N * 8).fill(Infinity);
  const prev = new Int32Array(N * N * 8).fill(-1);
  const along = { w: 0, e: 4, n: 2, s: 6 }[from];
  const [ax, az] = DIRS[along];
  // Costs are small whole steps of 0.1: a bucket queue.
  const buckets = [];
  const push = (cost, s) => {
    const b = Math.round(cost * 10);
    (buckets[b] ??= []).push(s);
  };
  // How far along the way across a cell is (cells from the first edge).
  const ahead = (i, j) => (ax ? (ax > 0 ? i : N - 1 - i) : az > 0 ? j : N - 1 - j);
  for (let c = 0; c < N * N; c++) {
    if (free[c] && ahead(c % N, Math.floor(c / N)) === 2) {
      const s = c * 8 + along;
      COST[s] = 0;
      push(0, s);
    }
  }
  for (let b = 0; b < buckets.length; b++) {
    const list = buckets[b];
    if (!list) continue;
    for (let k = 0; k < list.length; k++) {
      const s = list[k];
      if (Math.round(COST[s] * 10) !== b) continue;
      const c = Math.floor(s / 8);
      const d = s % 8;
      const i = c % N;
      const j = Math.floor(c / N);
      if (ahead(i, j) >= N - 3) {
        const out = [];
        for (let q = s; q >= 0; q = prev[q]) {
          const cell = Math.floor(q / 8);
          out.push([x0 + (cell % N) * CELL, z0 + Math.floor(cell / N) * CELL]);
        }
        return out.reverse();
      }
      for (let t = -1; t <= 1; t++) {
        const nd = (d + t + 8) % 8;
        const [dx, dz] = DIRS[nd];
        const ni = i + dx;
        const nj = j + dz;
        if (ni < 1 || nj < 1 || ni >= N - 1 || nj >= N - 1 || !free[nj * N + ni]) continue;
        const cost = COST[s] + (dx && dz ? 1.4 : 1) + (t ? 4 : 0);
        const ns = (nj * N + ni) * 8 + nd;
        if (cost < COST[ns] - 1e-6) {
          COST[ns] = cost;
          prev[ns] = s;
          push(cost, ns);
        }
      }
    }
    buckets[b] = undefined;
  }
  return null;
}
