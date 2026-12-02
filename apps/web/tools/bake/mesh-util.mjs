// Mesh helpers of the prop bake (issue 338, P4b). Pure: runs in Node.

/**
 * The triangles without the pairs the simplifier can fold onto the same three vertices at a thin spot: both of a pair
 * wound opposite ways (a fin of no thickness), one of a pair wound the same way. (The same as bake-models.mjs's.)
 * @param {Uint32Array} indices
 */
export function dropDoubles(indices) {
  const seen = new Map();
  const drop = new Uint8Array(indices.length / 3);
  for (let f = 0; f < indices.length; f += 3) {
    const t = [indices[f], indices[f + 1], indices[f + 2]];
    const key = [...t].sort((x, y) => x - y).join(',');
    const other = seen.get(key);
    if (other === undefined) {
      seen.set(key, f);
      continue;
    }
    const r = indices.subarray(other, other + 3);
    const k = r.indexOf(t[0]);
    const same = r[(k + 1) % 3] === t[1];
    drop[f / 3] = 1;
    if (!same) drop[other / 3] = 1;
  }
  const kept = [];
  for (let f = 0; f < indices.length; f += 3) if (!drop[f / 3]) kept.push(indices[f], indices[f + 1], indices[f + 2]);
  return Uint32Array.from(kept);
}

/**
 * The triangles without the small shells: the connected pieces (by shared vertex) whose bounding box is smaller than
 * `minExtent` on every axis, the specks a noisy field leaves where it crosses zero. The largest piece is always kept.
 * @param {Uint32Array} indices
 * @param {Float32Array} positions xyz a vertex
 * @param {number} minExtent
 * @returns {{ indices: Uint32Array, shells: number, dropped: number, droppedTris: number }}
 */
export function dropIslands(indices, positions, minExtent) {
  const n = positions.length / 3;
  const parent = new Int32Array(n).map((_, i) => i);
  const find = (a) => {
    while (parent[a] !== a) a = parent[a] = parent[parent[a]];
    return a;
  };
  for (let f = 0; f < indices.length; f += 3) {
    const a = find(indices[f]);
    for (let k = 1; k < 3; k++) {
      const b = find(indices[f + k]);
      if (a !== b) parent[b] = a;
    }
  }
  const box = new Map();
  for (let f = 0; f < indices.length; f += 3) {
    const root = find(indices[f]);
    let c = box.get(root);
    if (!c) box.set(root, (c = { tris: 0, lo: [Infinity, Infinity, Infinity], hi: [-Infinity, -Infinity, -Infinity] }));
    c.tris++;
    for (let k = 0; k < 3; k++)
      for (let a = 0; a < 3; a++) {
        const x = positions[indices[f + k] * 3 + a];
        if (x < c.lo[a]) c.lo[a] = x;
        if (x > c.hi[a]) c.hi[a] = x;
      }
  }
  let biggest = -1;
  let most = -1;
  for (const [root, c] of box)
    if (c.tris > most) {
      most = c.tris;
      biggest = root;
    }
  const gone = new Set();
  let droppedTris = 0;
  for (const [root, c] of box) {
    if (root === biggest) continue;
    if (Math.max(c.hi[0] - c.lo[0], c.hi[1] - c.lo[1], c.hi[2] - c.lo[2]) < minExtent) {
      gone.add(root);
      droppedTris += c.tris;
    }
  }
  if (!gone.size) return { indices, shells: box.size, dropped: 0, droppedTris: 0 };
  const kept = new Uint32Array(indices.length - droppedTris * 3);
  let o = 0;
  for (let f = 0; f < indices.length; f += 3)
    if (!gone.has(find(indices[f]))) {
      kept[o++] = indices[f];
      kept[o++] = indices[f + 1];
      kept[o++] = indices[f + 2];
    }
  return { indices: kept, shells: box.size, dropped: gone.size, droppedTris };
}

/**
 * The share of interior edges (two faces) whose faces meet at more than `degrees`: what a crease or ridge pass would draw.
 * @param {Float32Array} positions xyz a vertex
 * @param {ArrayLike<number>} indices
 * @param {number} degrees
 */
export function creaseShare(positions, indices, degrees) {
  const faces = indices.length / 3;
  const normals = new Float32Array(faces * 3);
  const first = new Map();
  const cos = Math.cos((degrees * Math.PI) / 180);
  let interior = 0;
  let sharp = 0;
  for (let f = 0; f < faces; f++) {
    const a = indices[f * 3] * 3;
    const b = indices[f * 3 + 1] * 3;
    const c = indices[f * 3 + 2] * 3;
    const ux = positions[b] - positions[a];
    const uy = positions[b + 1] - positions[a + 1];
    const uz = positions[b + 2] - positions[a + 2];
    const vx = positions[c] - positions[a];
    const vy = positions[c + 1] - positions[a + 1];
    const vz = positions[c + 2] - positions[a + 2];
    const nx = uy * vz - uz * vy;
    const ny = uz * vx - ux * vz;
    const nz = ux * vy - uy * vx;
    const l = Math.hypot(nx, ny, nz) || 1;
    normals[f * 3] = nx / l;
    normals[f * 3 + 1] = ny / l;
    normals[f * 3 + 2] = nz / l;
    for (let k = 0; k < 3; k++) {
      const p = indices[f * 3 + k];
      const q = indices[f * 3 + ((k + 1) % 3)];
      const key = p < q ? p * 4294967296 + q : q * 4294967296 + p;
      const g = first.get(key);
      if (g === undefined) {
        first.set(key, f);
        continue;
      }
      interior++;
      if (
        normals[f * 3] * normals[g * 3] +
          normals[f * 3 + 1] * normals[g * 3 + 1] +
          normals[f * 3 + 2] * normals[g * 3 + 2] <
        cos
      )
        sharp++;
    }
  }
  return interior ? sharp / interior : 0;
}

/**
 * The area-weighted normal of the triangles at each vertex (continuous across the mesh, so an inflated hull does not
 * crack): the `_OUTLINE` attribute.
 * @param {Float32Array} positions xyz a vertex
 * @param {ArrayLike<number>} indices
 */
export function outlineNormals(positions, indices) {
  const out = new Float32Array(positions.length);
  for (let f = 0; f < indices.length; f += 3) {
    const a = indices[f] * 3;
    const b = indices[f + 1] * 3;
    const c = indices[f + 2] * 3;
    const ux = positions[b] - positions[a];
    const uy = positions[b + 1] - positions[a + 1];
    const uz = positions[b + 2] - positions[a + 2];
    const wx = positions[c] - positions[a];
    const wy = positions[c + 1] - positions[a + 1];
    const wz = positions[c + 2] - positions[a + 2];
    const nx = uy * wz - uz * wy;
    const ny = uz * wx - ux * wz;
    const nz = ux * wy - uy * wx;
    for (const o of [a, b, c]) {
      out[o] += nx;
      out[o + 1] += ny;
      out[o + 2] += nz;
    }
  }
  for (let o = 0; o < out.length; o += 3) {
    const len = Math.hypot(out[o], out[o + 1], out[o + 2]) || 1;
    out[o] /= len;
    out[o + 1] /= len;
    out[o + 2] /= len;
  }
  return out;
}

/** Bytes a size line shows: 12.3 kB. */
export const kb = (n) => `${(n / 1000).toFixed(1)} kB`;
