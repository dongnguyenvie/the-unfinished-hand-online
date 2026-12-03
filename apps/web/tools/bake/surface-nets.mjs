// Surface Nets (Gibson 1998, "Constrained elastic surface nets"; the naive form as in Mikola Lysenko's 2012 write-up,
// written fresh here): one vertex per grid cell the surface crosses, at the mean of the crossings on the cell's edges,
// and a quad for every grid edge the surface crosses, joining the four cells round it. It keeps creases better than
// Marching Cubes and gives fewer, better shaped triangles. Written for the model bake (issue 338); pure, so it runs in
// Node or a worker.

// The 12 edges of a cell as pairs of its corners (corner bit 0: x, 1: y, 2: z), flat.
const EDGE_A = new Uint8Array(12);
const EDGE_B = new Uint8Array(12);
for (let i = 0, e = 0; i < 8; i++)
  for (const b of [1, 2, 4])
    if ((i & b) === 0) {
      EDGE_A[e] = i;
      EDGE_B[e++] = i | b;
    }

/**
 * The surface where `field` (x fastest, `dim` voxels from `min` by `step`) crosses 0, negative inside. A cell with a
 * corner equal to `sentinel` (inside the figure, owned by another part; compare it as float32) makes a seam vertex:
 * on a cap, or where the cap meets the outer surface. `borderInside` counts inside voxels on the grid's faces (0 when
 * the grid holds the whole part).
 * @param {Float32Array} field
 * @param {number[]} dim
 * @param {number[]} min
 * @param {number} step
 * @param {number} sentinel
 * @param {number} [farSteps] a cell whose first corner is farther than this many steps outside is skipped (default 4: the
 *   field must not overestimate the distance by more; Infinity skips none)
 * @returns {{ positions: Float32Array, seam: Uint8Array, indices: Uint32Array, borderInside: number }}
 */
export function surfaceNets(field, dim, min, step, sentinel, farSteps = 4) {
  const [nx, ny, nz] = dim;
  const sy = nx;
  const sz = nx * ny;
  const cells = new Int32Array(nx * ny * nz).fill(-1);
  let pos = new Float32Array(3 * 4096);
  let seam = new Uint8Array(4096);
  let count = 0;
  const corner = new Float64Array(8);
  const offset = [0, 1, sy, 1 + sy, sz, 1 + sz, sy + sz, 1 + sy + sz];
  let borderInside = 0;
  // The cell's far corner is step·√3 away; 4 steps leave room for terms that overestimate the distance (the
  // ellipsoids). A miss would not go unnoticed: the quads round its crossed edges would find no vertex and throw.
  const far = farSteps * step;
  for (let z = 0; z < nz; z++)
    for (let y = 0; y < ny; y++) {
      const row = y * sy + z * sz;
      const edgeRow = y === 0 || z === 0 || y === ny - 1 || z === nz - 1;
      for (let x = 0; x < nx; x++) {
        const i = row + x;
        if ((edgeRow || x === 0 || x === nx - 1) && field[i] < 0) borderInside++;
        if (x === nx - 1 || y === ny - 1 || z === nz - 1) continue;
        // A distance bound: far outside the figure, no corner of the cell can be inside. (Not inside: the field steps
        // from a negative distance to the sentinel at a cap.)
        if (field[i] > far) continue;
        let mask = 0;
        let seamy = 0;
        for (let c = 0; c < 8; c++) {
          const v = field[i + offset[c]];
          corner[c] = v;
          if (v < 0) mask |= 1 << c;
          else if (v === sentinel) seamy = 1;
        }
        if (mask === 0 || mask === 255) continue;
        let px = 0;
        let py = 0;
        let pz = 0;
        let n = 0;
        for (let e = 0; e < 12; e++) {
          const a = EDGE_A[e];
          const b = EDGE_B[e];
          if (((mask >> a) & 1) === ((mask >> b) & 1)) continue;
          const t = corner[a] / (corner[a] - corner[b]);
          const d = b ^ a; // the edge's axis bit
          px += (a & 1) + (d === 1 ? t : 0);
          py += ((a >> 1) & 1) + (d === 2 ? t : 0);
          pz += ((a >> 2) & 1) + (d === 4 ? t : 0);
          n++;
        }
        if (count === seam.length) {
          const p = new Float32Array(pos.length * 2);
          p.set(pos);
          pos = p;
          const s = new Uint8Array(seam.length * 2);
          s.set(seam);
          seam = s;
        }
        cells[i] = count;
        pos[count * 3] = min[0] + (x + px / n) * step;
        pos[count * 3 + 1] = min[1] + (y + py / n) * step;
        pos[count * 3 + 2] = min[2] + (z + pz / n) * step;
        seam[count++] = seamy;
      }
    }
  const positions = pos.slice(0, count * 3);
  let indices = new Uint32Array(count * 6 + 6);
  let at = 0;
  // A quad of cells a, b, c, d round an edge along `axis`: split along the shorter diagonal, then wound so the face
  // looks out of the solid (counter-clockwise, as glTF wants): `outward` is +1 when the solid is at the edge's start.
  const quad = (a, b, c, d, axis, outward) => {
    if (at + 6 > indices.length) {
      const grown = new Uint32Array(indices.length * 2);
      grown.set(indices);
      indices = grown;
    }
    if ((a | b | c | d) < 0) throw new Error('surface nets: a crossed edge without its cells');
    const a3 = a * 3;
    const b3 = b * 3;
    const c3 = c * 3;
    const d3 = d * 3;
    const ux = positions[c3] - positions[a3];
    const uy = positions[c3 + 1] - positions[a3 + 1];
    const uz = positions[c3 + 2] - positions[a3 + 2];
    const vx = positions[d3] - positions[b3];
    const vy = positions[d3 + 1] - positions[b3 + 1];
    const vz = positions[d3 + 2] - positions[b3 + 2];
    const normal = axis === 0 ? uy * vz - uz * vy : axis === 1 ? uz * vx - ux * vz : ux * vy - uy * vx;
    const flip = normal * outward < 0;
    if (ux * ux + uy * uy + uz * uz <= vx * vx + vy * vy + vz * vz) {
      // a b c, a c d
      indices[at++] = a;
      indices[at++] = flip ? c : b;
      indices[at++] = flip ? b : c;
      indices[at++] = a;
      indices[at++] = flip ? d : c;
      indices[at++] = flip ? c : d;
    } else {
      // a b d, b c d
      indices[at++] = a;
      indices[at++] = flip ? d : b;
      indices[at++] = flip ? b : d;
      indices[at++] = b;
      indices[at++] = flip ? d : c;
      indices[at++] = flip ? c : d;
    }
  };
  for (let z = 0; z < nz; z++)
    for (let y = 0; y < ny; y++)
      for (let x = 0; x < nx; x++) {
        const i = x + y * sy + z * sz;
        const inside = field[i] < 0;
        // The edge to the next voxel along each axis; the four cells round it lie behind it on the other two axes.
        if (x < nx - 1 && y > 0 && z > 0 && inside !== field[i + 1] < 0)
          quad(cells[i], cells[i - sy], cells[i - sy - sz], cells[i - sz], 0, inside ? 1 : -1);
        if (y < ny - 1 && x > 0 && z > 0 && inside !== field[i + sy] < 0)
          quad(cells[i], cells[i - 1], cells[i - 1 - sz], cells[i - sz], 1, inside ? 1 : -1);
        if (z < nz - 1 && x > 0 && y > 0 && inside !== field[i + sz] < 0)
          quad(cells[i], cells[i - 1], cells[i - 1 - sy], cells[i - sy], 2, inside ? 1 : -1);
      }
  return { positions, seam: seam.slice(0, count), indices: indices.slice(0, at), borderInside };
}
