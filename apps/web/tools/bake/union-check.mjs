// Does a look's set of part meshes make the figure the SDF makes? (issue 338, P2 bake check.) Two one-sided distances,
// both in figure units at the rest pose:
//   - excess: how far the mesh's own sample points (vertices and triangle centroids) lie outside the figure's surface
//     (the figure's distance there, positive outside). Parts hide inside one another and behind caps, so inside is fine;
//     a mesh that pokes out has an error or a wrong part.
//   - coverage: how far the figure's surface (where its distance, on a grid, changes sign) lies from the nearest mesh
//     triangle. A hole, a missing part or a part cut where the look does not need the cut shows up here.
// Pure: runs in Node.

/**
 * A grid of triangles, for nearest-triangle queries up to one cell away.
 * @param {Float64Array[]} tris each 9 numbers (three corners) in figure space
 * @param {number} cell
 */
export function triGrid(tris, cell) {
  const cells = new Map();
  const key = (x, y, z) => x + 512 + 1024 * (y + 512) + 1048576 * (z + 512);
  tris.forEach((t, i) => {
    const lo = [0, 1, 2].map((a) => Math.floor(Math.min(t[a], t[3 + a], t[6 + a]) / cell));
    const hi = [0, 1, 2].map((a) => Math.floor(Math.max(t[a], t[3 + a], t[6 + a]) / cell));
    for (let x = lo[0]; x <= hi[0]; x++)
      for (let y = lo[1]; y <= hi[1]; y++)
        for (let z = lo[2]; z <= hi[2]; z++) {
          const k = key(x, y, z);
          const list = cells.get(k);
          if (list) list.push(i);
          else cells.set(k, [i]);
        }
  });
  return {
    /** The distance from (x, y, z) to the nearest triangle within a cell, or Infinity. */
    nearest(px, py, pz) {
      const cx = Math.floor(px / cell);
      const cy = Math.floor(py / cell);
      const cz = Math.floor(pz / cell);
      let best = Infinity;
      for (let x = cx - 1; x <= cx + 1; x++)
        for (let y = cy - 1; y <= cy + 1; y++)
          for (let z = cz - 1; z <= cz + 1; z++) {
            const list = cells.get(key(x, y, z));
            if (!list) continue;
            for (const i of list) {
              const d = pointTriangle(px, py, pz, tris[i]);
              if (d < best) best = d;
            }
          }
      return best;
    },
  };
}

/** The distance from a point to a triangle (Ericson, Real-Time Collision Detection 5.1.5). */
export function pointTriangle(px, py, pz, t) {
  const [ax, ay, az, bx, by, bz, cx, cy, cz] = t;
  const abx = bx - ax,
    aby = by - ay,
    abz = bz - az;
  const acx = cx - ax,
    acy = cy - ay,
    acz = cz - az;
  const apx = px - ax,
    apy = py - ay,
    apz = pz - az;
  const d1 = abx * apx + aby * apy + abz * apz;
  const d2 = acx * apx + acy * apy + acz * apz;
  const dist = (x, y, z) => Math.hypot(px - x, py - y, pz - z);
  if (d1 <= 0 && d2 <= 0) return dist(ax, ay, az);
  const bpx = px - bx,
    bpy = py - by,
    bpz = pz - bz;
  const d3 = abx * bpx + aby * bpy + abz * bpz;
  const d4 = acx * bpx + acy * bpy + acz * bpz;
  if (d3 >= 0 && d4 <= d3) return dist(bx, by, bz);
  const vc = d1 * d4 - d3 * d2;
  if (vc <= 0 && d1 >= 0 && d3 <= 0) {
    const v = d1 / (d1 - d3);
    return dist(ax + v * abx, ay + v * aby, az + v * abz);
  }
  const cpx = px - cx,
    cpy = py - cy,
    cpz = pz - cz;
  const d5 = abx * cpx + aby * cpy + abz * cpz;
  const d6 = acx * cpx + acy * cpy + acz * cpz;
  if (d6 >= 0 && d5 <= d6) return dist(cx, cy, cz);
  const vb = d5 * d2 - d1 * d6;
  if (vb <= 0 && d2 >= 0 && d6 <= 0) {
    const w = d2 / (d2 - d6);
    return dist(ax + w * acx, ay + w * acy, az + w * acz);
  }
  const va = d3 * d6 - d5 * d4;
  if (va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0) {
    const w = (d4 - d3) / (d4 - d3 + (d5 - d6));
    return dist(bx + w * (cx - bx), by + w * (cy - by), bz + w * (cz - bz));
  }
  const denom = 1 / (va + vb + vc);
  const v = vb * denom;
  const w = vc * denom;
  return dist(ax + abx * v + acx * w, ay + aby * v + acy * w, az + abz * v + acz * w);
}

/**
 * The points where the field (x fastest, `dim` voxels from `min` by `step`, negative inside) changes sign along a grid
 * edge, placed by linear interpolation.
 * @returns {Float32Array} xyz each
 */
export function crossings(field, dim, min, step) {
  const [nx, ny, nz] = dim;
  const out = [];
  const strides = [1, nx, nx * ny];
  for (let z = 0; z < nz; z++)
    for (let y = 0; y < ny; y++)
      for (let x = 0; x < nx; x++) {
        const i = x + y * nx + z * nx * ny;
        const a = field[i];
        const pos = [x, y, z];
        for (let axis = 0; axis < 3; axis++) {
          if (pos[axis] === dim[axis] - 1) continue;
          const b = field[i + strides[axis]];
          if (a < 0 === b < 0) continue;
          const t = a / (a - b);
          const p = [min[0] + x * step, min[1] + y * step, min[2] + z * step];
          p[axis] += t * step;
          out.push(p[0], p[1], p[2]);
        }
      }
  return Float32Array.from(out);
}

/** Percentile (0..1) of an ascending-sorted array. */
export const pct = (sorted, q) => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))] ?? 0;
