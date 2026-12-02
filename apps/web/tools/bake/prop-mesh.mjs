// The steps of the prop bake (bake-props.mjs, issue 338 P4) between Surface Nets and the file: they put the vertices on
// the prop's edges, give every triangle one material and every corner its face's normal, so a house's wall is never
// painted as its roof. Pure but for `probe`, which evaluates the prop's SDF at points (xyz each) and returns 8 floats a
// point: distance, material, gradient length, 0, then the unit gradient.

import { deflateRawSync } from 'node:zlib';

/** The eight corners of a cube, for the planes `refine` takes round a vertex. */
const CUBE = [-1, 1].flatMap((x) => [-1, 1].flatMap((y) => [-1, 1].map((z) => [x, y, z])));
/** How much a vertex is held to the mean of its planes' points (a flat spot leaves the other directions free). */
const HOLD = 0.03;

/**
 * Moves each vertex onto the surface and, where two or three faces meet near it, onto their edge or corner: the point
 * nearest the tangent planes taken at eight points around it (dual contouring's least squares; Surface Nets alone
 * rounds every edge by about a voxel). Vertices below `floor` (the flat end of the grid under the ground) stay.
 */
export async function refine(positions, step, floor, probe) {
  const n = positions.length / 3;
  const points = new Float32Array(n * 24);
  for (let i = 0; i < n; i++)
    for (let k = 0; k < 8; k++)
      for (let a = 0; a < 3; a++) points[(i * 8 + k) * 3 + a] = positions[i * 3 + a] + CUBE[k][a] * step * 0.5;
  const hit = await probe(points);
  const moved = positions.slice();
  for (let i = 0; i < n; i++) {
    if (positions[i * 3 + 1] < floor) continue;
    // Normal equations of sum (n . x - n . s)^2 + HOLD |x - mean|^2, x from the vertex.
    const A = [0, 0, 0, 0, 0, 0];
    const b = [0, 0, 0];
    const mean = [0, 0, 0];
    let count = 0;
    for (let k = 0; k < 8; k++) {
      const h = (i * 8 + k) * 8;
      const d = hit[h] / Math.max(hit[h + 2], 0.2);
      const nx = hit[h + 4],
        ny = hit[h + 5],
        nz = hit[h + 6];
      const s = [0, 1, 2].map((a) => CUBE[k][a] * step * 0.5 - d * hit[h + 4 + a]);
      if (!Number.isFinite(nx + ny + nz) || Math.hypot(...s) > step * 1.3) continue;
      const dot = nx * s[0] + ny * s[1] + nz * s[2];
      A[0] += nx * nx;
      A[1] += nx * ny;
      A[2] += nx * nz;
      A[3] += ny * ny;
      A[4] += ny * nz;
      A[5] += nz * nz;
      b[0] += nx * dot;
      b[1] += ny * dot;
      b[2] += nz * dot;
      for (let a = 0; a < 3; a++) mean[a] += s[a];
      count++;
    }
    if (count < 4) continue;
    const w = HOLD * count;
    for (let a = 0; a < 3; a++) b[a] += (w * mean[a]) / count;
    const x = solve3(A[0] + w, A[1], A[2], A[3] + w, A[4], A[5] + w, b);
    const len = Math.hypot(...x);
    if (!Number.isFinite(len) || len > step * 1.2) continue;
    for (let a = 0; a < 3; a++) moved[i * 3 + a] += x[a];
  }
  // Keep a move only where it is no farther from the surface than the vertex was.
  const was = await probe(positions);
  const now = await probe(moved);
  for (let i = 0; i < n; i++)
    if (Math.abs(now[i * 8]) > Math.abs(was[i * 8]) + step * 0.05)
      for (let a = 0; a < 3; a++) moved[i * 3 + a] = positions[i * 3 + a];
  return moved;
}

/** Solves the symmetric 3 x 3 system by Cramer's rule. */
function solve3(a, b, c, d, e, f, r) {
  const m0 = d * f - e * e,
    m1 = c * e - b * f,
    m2 = b * e - c * d;
  const det = a * m0 + b * m1 + c * m2;
  const m4 = a * f - c * c,
    m5 = b * c - a * e,
    m8 = a * d - b * b;
  return [
    (m0 * r[0] + m1 * r[1] + m2 * r[2]) / det,
    (m1 * r[0] + m4 * r[1] + m5 * r[2]) / det,
    (m2 * r[0] + m5 * r[1] + m8 * r[2]) / det,
  ];
}

/** The triangles without the grid's flat end under the ground (every corner below `floor`), which nothing sees. */
export function dropFloor(positions, indices, floor) {
  const kept = [];
  for (let f = 0; f < indices.length; f += 3) {
    const t = [indices[f], indices[f + 1], indices[f + 2]];
    if (t.some((v) => positions[v * 3 + 1] >= floor)) kept.push(...t);
  }
  return Uint32Array.from(kept);
}

/**
 * One material a triangle (the SDF's at its middle), then the vertices doubled where two materials meet, so that the
 * simplifier keeps the border (two vertices at one place are a seam to it) and no vertex belongs to both sides.
 */
export async function splitMaterials(positions, indices, probe) {
  const tris = indices.length / 3;
  const mids = new Float32Array(tris * 3);
  for (let f = 0; f < tris; f++)
    for (let a = 0; a < 3; a++)
      mids[f * 3 + a] =
        (positions[indices[f * 3] * 3 + a] +
          positions[indices[f * 3 + 1] * 3 + a] +
          positions[indices[f * 3 + 2] * 3 + a]) /
        3;
  const hit = await probe(mids);
  const mat = new Uint8Array(tris);
  for (let f = 0; f < tris; f++) mat[f] = Math.max(0, Math.min(255, Math.round(hit[f * 8 + 1])));
  // A triangle whose neighbours all have one other material is a speck of the grid: it takes theirs.
  const edges = new Map();
  for (let f = 0; f < tris; f++)
    for (let k = 0; k < 3; k++) {
      const p = indices[f * 3 + k],
        q = indices[f * 3 + ((k + 1) % 3)];
      const key = p < q ? p * 4294967296 + q : q * 4294967296 + p;
      const e = edges.get(key);
      if (e) e.push(f);
      else edges.set(key, [f]);
    }
  const around = Array.from({ length: tris }, () => []);
  for (const e of edges.values()) for (const f of e) for (const g of e) if (f !== g) around[f].push(g);
  for (let pass = 0; pass < 2; pass++)
    for (let f = 0; f < tris; f++) {
      const g = around[f];
      const other = g.filter((x) => mat[x] !== mat[f]);
      if (g.length >= 2 && other.length === g.length && other.every((x) => mat[x] === mat[other[0]]))
        mat[f] = mat[other[0]];
    }
  const ids = new Map();
  const from = [];
  const mats = [];
  const out = new Uint32Array(indices.length);
  for (let i = 0; i < indices.length; i++) {
    const m = mat[Math.floor(i / 3)];
    const key = indices[i] * 256 + m;
    let id = ids.get(key);
    if (id === undefined) {
      ids.set(key, (id = from.length));
      from.push(indices[i]);
      mats.push(m);
    }
    out[i] = id;
  }
  const split = new Float32Array(from.length * 3);
  for (let i = 0; i < from.length; i++) split.set(positions.subarray(from[i] * 3, from[i] * 3 + 3), i * 3);
  return { positions: split, indices: out, mats: Uint8Array.from(mats) };
}

/** `open` (the world pass' ao term for a prop: the distance 0.4 out along the normal, over 0.4) at points. */
export async function openAt(positions, normals, probe) {
  const up = positions.map((x, i) => x + normals[i] * 0.4);
  const far = await probe(up);
  return Float32Array.from({ length: positions.length / 3 }, (_, i) => Math.max(0, Math.min(1, far[i * 8] / 0.4)));
}

/** `open` at the vertices themselves, for the simplifier: a flat roof keeps the vertices round its chimney's foot. */
export async function openOf(positions, probe) {
  const hit = await probe(positions);
  return openAt(
    positions,
    positions.map((_, i) => hit[Math.floor(i / 3) * 8 + 4 + (i % 3)]),
    probe,
  );
}

/** The cosine between two corners' normals past which a vertex is doubled (a crease). */
const CREASE = Math.cos((35 * Math.PI) / 180);

/**
 * A level's vertices: for every corner the SDF's normal a little into its triangle (on an edge the gradient itself is
 * between the faces), the corners of a vertex that agree sharing one vertex, and `open` at it. `slope` is the mean length of the SDF's gradient.
 * @returns {{ positions: Float32Array, normals: Float32Array, mat: Uint8Array, open: Uint8Array, indices: Uint32Array,
 *   slope: number }}
 */
export async function corners(positions, mats, indices, step, probe) {
  const points = new Float32Array(indices.length * 3);
  for (let f = 0; f < indices.length; f += 3) {
    const at = [0, 1, 2].map((k) => indices[f + k] * 3);
    for (let k = 0; k < 3; k++) {
      const v = [0, 1, 2].map(
        (a) => (positions[at[0] + a] + positions[at[1] + a] + positions[at[2] + a]) / 3 - positions[at[k] + a],
      );
      const s = Math.min(0.5, (1.5 * step) / (Math.hypot(...v) || 1));
      for (let a = 0; a < 3; a++) points[(f + k) * 3 + a] = positions[at[k] + a] + v[a] * s;
    }
  }
  const hit = await probe(points);
  const groups = new Map();
  const outPos = [];
  const outMat = [];
  const sum = [];
  const out = new Uint32Array(indices.length);
  for (let i = 0; i < indices.length; i++) {
    const v = indices[i];
    const n = [hit[i * 8 + 4], hit[i * 8 + 5], hit[i * 8 + 6]];
    let list = groups.get(v);
    if (!list) groups.set(v, (list = []));
    let id = list.find((g) => {
      const s = sum[g];
      return (s[0] * n[0] + s[1] * n[1] + s[2] * n[2]) / Math.hypot(...s) > CREASE;
    });
    if (id === undefined) {
      id = sum.length;
      list.push(id);
      sum.push([0, 0, 0]);
      outPos.push(positions[v * 3], positions[v * 3 + 1], positions[v * 3 + 2]);
      outMat.push(mats[v]);
    }
    for (let a = 0; a < 3; a++) sum[id][a] += n[a];
    out[i] = id;
  }
  const pos = Float32Array.from(outPos);
  const normals = new Float32Array(pos.length);
  sum.forEach((s, i) => {
    const l = Math.hypot(...s) || 1;
    for (let a = 0; a < 3; a++) normals[i * 3 + a] = s[a] / l;
  });
  const open = Uint8Array.from(await openAt(pos, normals, probe), (x) => Math.round(x * 255));
  let slope = 0;
  for (let i = 0; i < indices.length; i++) slope += hit[i * 8 + 2] / indices.length;
  return { positions: pos, normals, mat: Uint8Array.from(outMat), open, indices: out, slope };
}

/** Bits of a packed position: 13 over the kind's largest side, under a millimetre on a house. */
const POSITION_MAX = 8191;

/** The shaders' octEncode (glsl/common.js), in signed bytes. */
const oct = (x, y, z) => {
  const l = Math.abs(x) + Math.abs(y) + Math.abs(z) || 1;
  let u = x / l,
    v = z / l;
  if (y < 0) [u, v] = [(1 - Math.abs(v)) * (u < 0 ? -1 : 1), (1 - Math.abs(u)) * (v < 0 ? -1 : 1)];
  return [Math.round(u * 127), Math.round(v * 127)];
};
const zigzag = (d) => (d << 1) ^ (d >> 31);

/**
 * The file the game loads (packages/renderer-three/src/pencil/mesh-props/pack.ts reads it): every kind, variant and
 * level in one, deflated (raw). The header's length (u32), the header (JSON), then the meshes in the header's order,
 * their bytes kept apart by meaning, which deflates them as well as meshopt's codec does, and the browser inflates it.
 *   header: { hash, vertices, indices, kinds: [{ id, type, reach, height, slope, errors: [level], select,
 *             variants: [{ seed, pal }], origin, scale, meshes: [variant][level] = [vertices, indices] }] }
 *   planes: x, y, z (the step from the mesh's last vertex, zigzag, low bytes then high bytes), material, open, normal
 *           u, v (octahedral i8), each `vertices` bytes; then the indices (the distance back from the next new vertex),
 *           low bytes then high bytes, each `indices` bytes. A position is origin + value * scale.
 */
export function pack(kinds, hash) {
  const header = { hash, vertices: 0, indices: 0, kinds: [] };
  const planes = Array.from({ length: 10 }, () => []);
  const index = [[], []];
  for (const k of kinds) {
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const v of k.levels)
      for (const l of v)
        for (let i = 0; i < l.positions.length; i++) {
          lo[i % 3] = Math.min(lo[i % 3], l.positions[i]);
          hi[i % 3] = Math.max(hi[i % 3], l.positions[i]);
        }
    const scale = Math.max(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / POSITION_MAX;
    const meshes = k.levels.map((v) =>
      v.map((l) => {
        const last = [0, 0, 0];
        for (let i = 0; i < l.mat.length; i++) {
          for (let a = 0; a < 3; a++) {
            const x = Math.round((l.positions[i * 3 + a] - lo[a]) / scale);
            const d = zigzag(x - last[a]);
            planes[a * 2].push(d & 255);
            planes[a * 2 + 1].push(d >> 8);
            last[a] = x;
          }
          planes[6].push(l.mat[i]);
          planes[7].push(l.open[i]);
          const n = oct(l.normals[i * 3], l.normals[i * 3 + 1], l.normals[i * 3 + 2]);
          n.forEach((x, j) => planes[8 + j].push(x & 255));
        }
        let next = 0;
        for (const x of l.indices) {
          index[0].push((next - x) & 255);
          index[1].push((next - x) >> 8);
          if (x === next) next++;
        }
        return [l.mat.length, l.indices.length];
      }),
    );
    const { id, type, reach, height, errors, select, variants } = k;
    const slope = +k.levels[0][0].slope.toFixed(3);
    header.kinds.push({ id, type, reach, height, slope, errors, select, variants, origin: lo, scale, meshes });
  }
  header.vertices = planes[0].length;
  header.indices = index[0].length;
  const text = Buffer.from(JSON.stringify(header));
  const size = Buffer.alloc(4);
  size.writeUInt32LE(text.length);
  return deflateRawSync(Buffer.concat([size, text, ...[...planes, ...index].map((p) => Buffer.from(p))]), { level: 9 });
}
