// The part lists (parts.ts) as triangle meshes, for the gear pass (pass.ts). Rasterizing a few hundred triangles a
// piece costs a fraction of raymarching the same parts per pixel (docs/performance.md, "Worn gear").
import type { ItemArt } from './art';
import { Hold } from './forms';
import { PartKind, type Part } from './parts';

/** Floats of a vertex: position, normal, outline direction (3 each), material, limb (-1, 0, 1), cord (see below). */
export const VERTEX_FLOATS = 12;

export interface GearMesh {
  vertices: Float32Array;
  indices: Uint16Array;
}

type V3 = [number, number, number];

/** Half the depth of a flat part. */
const FLAT = 0.017;
const SIDES = 6;

class Builder {
  readonly data: number[] = [];
  readonly index: number[] = [];
  limb = 0;
  mat = 0;

  /** One vertex; `cord` is 0 except on a bowstring. */
  vertex(p: V3, n: V3, out: V3, cord = 0): number {
    const i = this.data.length / VERTEX_FLOATS;
    this.data.push(p[0], p[1], p[2], n[0], n[1], n[2], out[0], out[1], out[2], this.mat, this.limb, cord);
    return i;
  }

  /** A triangle wound so that it faces the way its outline directions point (the pass culls by winding). */
  triangle(a: number, b: number, c: number): void {
    const d = this.data;
    const at = (i: number, k: number): number => d[i * VERTEX_FLOATS + k] as number;
    const ux = at(b, 0) - at(a, 0);
    const uy = at(b, 1) - at(a, 1);
    const uz = at(b, 2) - at(a, 2);
    const vx = at(c, 0) - at(a, 0);
    const vy = at(c, 1) - at(a, 1);
    const vz = at(c, 2) - at(a, 2);
    const nx = uy * vz - uz * vy;
    const ny = uz * vx - ux * vz;
    const nz = ux * vy - uy * vx;
    if (nx * nx + ny * ny + nz * nz < 1e-14) return;
    const facing = nx * (at(a, 3) + at(b, 3) + at(c, 3)) + ny * (at(a, 4) + at(b, 4) + at(c, 4));
    if (facing + nz * (at(a, 5) + at(b, 5) + at(c, 5)) >= 0) this.index.push(a, b, c);
    else this.index.push(a, c, b);
  }

  quad(a: number, b: number, c: number, d: number): void {
    this.triangle(a, b, c);
    this.triangle(a, c, d);
  }
}

const unit = (x: number, y: number, z: number): V3 => {
  const l = Math.hypot(x, y, z) || 1;
  return [x / l, y / l, z / l];
};

/**
 * A surface of revolution about the axis from `origin` along unit `axis`: `profile` points are
 * `[along, radius, normal along, normal radial]`. `squash` scales the third direction.
 */
function revolve(
  b: Builder,
  origin: V3,
  axis: V3,
  profile: readonly (readonly [number, number, number, number])[],
  sides = SIDES,
  squash = 1,
): void {
  const side: V3 = Math.abs(axis[2]) < 0.9 ? unit(axis[1], -axis[0], 0) : [1, 0, 0];
  const up: V3 = [
    axis[1] * side[2] - axis[2] * side[1],
    axis[2] * side[0] - axis[0] * side[2],
    axis[0] * side[1] - axis[1] * side[0],
  ];
  const rings: number[][] = [];
  for (const [along, radius, na, nr] of profile) {
    const ring: number[] = [];
    for (let s = 0; s < sides; s++) {
      const a = (s / sides) * Math.PI * 2;
      const c = Math.cos(a);
      const q = Math.sin(a) * squash;
      const radial: V3 = [side[0] * c + up[0] * q, side[1] * c + up[1] * q, side[2] * c + up[2] * q];
      const p: V3 = [
        origin[0] + axis[0] * along + radial[0] * radius,
        origin[1] + axis[1] * along + radial[1] * radius,
        origin[2] + axis[2] * along + radial[2] * radius,
      ];
      const n = unit(axis[0] * na + radial[0] * nr, axis[1] * na + radial[1] * nr, axis[2] * na + radial[2] * nr);
      ring.push(b.vertex(p, n, n));
    }
    rings.push(ring);
  }
  for (let r = 0; r + 1 < rings.length; r++) {
    const low = rings[r] as number[];
    const high = rings[r + 1] as number[];
    for (let s = 0; s < sides; s++) {
      const t = (s + 1) % sides;
      b.quad(low[s] as number, low[t] as number, high[t] as number, high[s] as number);
    }
  }
}

/** A capsule from `a` to `z`, radius `r1` to `r2`. */
function capsule(b: Builder, a: V3, z: V3, r1: number, r2: number, sides = SIDES): void {
  const length = Math.hypot(z[0] - a[0], z[1] - a[1], z[2] - a[2]);
  const axis = length > 1e-5 ? unit(z[0] - a[0], z[1] - a[1], z[2] - a[2]) : ([0, 1, 0] as V3);
  const h = Math.SQRT1_2;
  revolve(
    b,
    a,
    axis,
    [
      [-r1, 0, -1, 0],
      [-r1 * h, r1 * h, -h, h],
      [0, r1, 0, 1],
      [length, r2, 0, 1],
      [length + r2 * h, r2 * h, h, h],
      [length + r2, 0, 1, 0],
    ],
    sides,
  );
}

/**
 * A flat shape: the strip between two equally long edges in the XY plane (`left` and `right`), `half` deep around
 * `z`. Points may meet (a blade's tip).
 */
function slab(
  b: Builder,
  left: readonly (readonly [number, number])[],
  right: readonly (readonly [number, number])[],
  z: number,
  half: number,
): void {
  const n = left.length;
  // The outline, once round: up the left edge, down the right one.
  const rim: (readonly [number, number])[] = [...left, ...[...right].reverse()];
  let area = 0;
  rim.forEach((p, i) => {
    const q = rim[(i + 1) % rim.length] as readonly [number, number];
    area += p[0] * q[1] - q[0] * p[1];
  });
  const turn = area >= 0 ? 1 : -1;
  const edgeNormal = (p: readonly [number, number], q: readonly [number, number]): [number, number] => {
    const [x, y] = unit(q[1] - p[1], p[0] - q[0], 0);
    return [x * turn, y * turn];
  };
  // The outward direction of each rim point: the mean of its two edges.
  const outward = rim.map((p, i) => {
    let prev = i;
    let next = i;
    // Skip neighbours that coincide with the point.
    for (let k = 1; k < rim.length; k++) {
      prev = (i - k + rim.length) % rim.length;
      const o = rim[prev] as readonly [number, number];
      if (Math.hypot(o[0] - p[0], o[1] - p[1]) > 1e-5) break;
    }
    for (let k = 1; k < rim.length; k++) {
      next = (i + k) % rim.length;
      const o = rim[next] as readonly [number, number];
      if (Math.hypot(o[0] - p[0], o[1] - p[1]) > 1e-5) break;
    }
    const a = edgeNormal(rim[prev] as readonly [number, number], p);
    const c = edgeNormal(p, rim[next] as readonly [number, number]);
    return unit(a[0] + c[0], a[1] + c[1], 0);
  });
  for (const face of [1, -1]) {
    const ids = rim.map((p, i) => {
      const o = outward[i] as V3;
      return b.vertex([p[0], p[1], z + half * face], [0, 0, face], unit(o[0], o[1], face * 0.8));
    });
    for (let i = 0; i + 1 < n; i++) {
      // left[i], left[i + 1], right[i + 1], right[i]; `right` sits reversed in the rim.
      b.quad(ids[i] as number, ids[i + 1] as number, ids[2 * n - 2 - i] as number, ids[2 * n - 1 - i] as number);
    }
  }
  rim.forEach((p, i) => {
    const j = (i + 1) % rim.length;
    const q = rim[j] as readonly [number, number];
    if (Math.hypot(q[0] - p[0], q[1] - p[1]) < 1e-5) return;
    const normal = edgeNormal(p, q);
    const op = outward[i] as V3;
    const oq = outward[j] as V3;
    const side = (pt: readonly [number, number], o: V3, face: number): number =>
      b.vertex([pt[0], pt[1], z + half * face], [normal[0], normal[1], 0], unit(o[0], o[1], face * 0.8));
    b.quad(side(p, op, 1), side(q, oq, 1), side(q, oq, -1), side(p, op, -1));
  });
}

/** A ring about +Z, or the part of one from `mid - half` to `mid + half`, with round ends. */
function torus(
  b: Builder,
  cx: number,
  cy: number,
  z: number,
  r: number,
  tube: number,
  mid: number,
  half: number,
): void {
  const full = half >= Math.PI - 1e-3;
  const steps = Math.max(3, Math.ceil((half / Math.PI) * 12));
  const minor = 4;
  const rings: number[][] = [];
  for (let i = 0; i <= steps; i++) {
    const a = mid - half + (2 * half * i) / steps;
    const c = Math.cos(a);
    const s = Math.sin(a);
    const ring: number[] = [];
    for (let k = 0; k < minor; k++) {
      const m = (k / minor) * Math.PI * 2;
      const n: V3 = [c * Math.cos(m), s * Math.cos(m), Math.sin(m)];
      ring.push(b.vertex([cx + c * r + n[0] * tube, cy + s * r + n[1] * tube, z + n[2] * tube], n, n));
    }
    rings.push(ring);
  }
  for (let i = 0; i < steps; i++) {
    const low = rings[i] as number[];
    const high = rings[i + 1] as number[];
    for (let k = 0; k < minor; k++) {
      const l = (k + 1) % minor;
      b.quad(low[k] as number, low[l] as number, high[l] as number, high[k] as number);
    }
  }
  if (!full) {
    for (const end of [mid - half, mid + half]) {
      const p: V3 = [cx + Math.cos(end) * r, cy + Math.sin(end) * r, z];
      capsule(b, p, p, tube, tube, 6);
    }
  }
}

/** A head shell: a sphere above `cut`, open at the face (`z > face` below y 0.2), as the part describes. */
function dome(b: Builder, p: Part): void {
  // Two shells, the outer and the lining: every mesh is then closed to the eye and back faces can be culled.
  shell(b, p, p.r1 + p.r2 * 0.5, 1);
  shell(b, p, p.r1 - p.r2 * 0.5, -1);
}

function shell(b: Builder, p: Part, r: number, facing: 1 | -1): void {
  const stacks = 8;
  const slices = 12;
  const grid: number[][] = [];
  const kept: boolean[][] = [];
  const low = Math.asin(Math.max(-1, Math.min(1, p.bx / r)));
  for (let i = 0; i <= stacks; i++) {
    const lat = low + ((Math.PI / 2 - low) * i) / stacks;
    const row: number[] = [];
    const keep: boolean[] = [];
    for (let k = 0; k < slices; k++) {
      const a = (k / slices) * Math.PI * 2;
      const n: V3 = [Math.cos(lat) * Math.sin(a), Math.sin(lat), Math.cos(lat) * Math.cos(a)];
      const at: V3 = [p.ax + n[0] * r, p.ay + n[1] * r, p.z + n[2] * r];
      const out: V3 = [n[0] * facing, n[1] * facing, n[2] * facing];
      row.push(b.vertex(at, out, out));
      keep.push(!(n[2] * r > p.by && n[1] * r < 0.2));
    }
    grid.push(row);
    kept.push(keep);
  }
  for (let i = 0; i < stacks; i++) {
    for (let k = 0; k < slices; k++) {
      const l = (k + 1) % slices;
      const corners: [number, number][] = [
        [i, k],
        [i, l],
        [i + 1, l],
        [i + 1, k],
      ];
      if (corners.filter(([y, x]) => kept[y]![x]).length < 3) continue;
      const [a, c, d, e] = corners.map(([y, x]) => grid[y]![x] as number) as [number, number, number, number];
      b.quad(a, c, d, e);
    }
  }
}

function part(b: Builder, p: Part): void {
  b.mat = p.m;
  switch (p.k) {
    case PartKind.taper:
      capsule(b, [p.ax, p.ay, p.z], [p.bx, p.by, p.z], p.r1, p.r2);
      break;
    case PartKind.blade: {
      const [dx, dy] = unit(p.bx - p.ax, p.by - p.ay, 0);
      const nx = -dy;
      const ny = dx;
      slab(
        b,
        [
          [p.ax + nx * p.r1, p.ay + ny * p.r1],
          [p.bx + nx * p.r2, p.by + ny * p.r2],
        ],
        [
          [p.ax - nx * p.r1, p.ay - ny * p.r1],
          [p.bx - nx * p.r2, p.by - ny * p.r2],
        ],
        p.z,
        FLAT,
      );
      break;
    }
    case PartKind.ball: {
      const h = Math.SQRT1_2;
      const r = p.r1;
      revolve(
        b,
        [p.ax, p.ay, p.z],
        [0, 1, 0],
        [
          [-r, 0, -1, 0],
          [-r * h, r * h, -h, h],
          [0, r, 0, 1],
          [r * h, r * h, h, h],
          [r, 0, 1, 0],
        ],
        8,
        p.r2 / r,
      );
      break;
    }
    case PartKind.ring:
      torus(b, p.ax, p.ay, p.z, p.r1, p.r2, 0, Math.PI);
      break;
    case PartKind.arc:
      torus(b, p.ax, p.ay, p.z, p.r1, p.r2, p.bx, p.by);
      break;
    case PartKind.disc:
      revolve(
        b,
        [p.ax, p.ay, p.z],
        [0, 0, 1],
        [
          [-p.r2, 0, -1, 0],
          [-p.r2, p.r1, -0.7, 0.7],
          [p.r2, p.r1, 0.7, 0.7],
          [p.r2, 0, 1, 0],
        ],
        10,
      );
      break;
    case PartKind.box:
      slab(
        b,
        [
          [p.ax - p.bx, p.ay - p.by],
          [p.ax - p.bx, p.ay + p.by],
        ],
        [
          [p.ax + p.bx, p.ay - p.by],
          [p.ax + p.bx, p.ay + p.by],
        ],
        p.z,
        p.r2,
      );
      break;
    case PartKind.fan: {
      const outer: [number, number][] = [];
      const inner: [number, number][] = [];
      for (let i = 0; i <= 8; i++) {
        const u = i / 4 - 1;
        const a = p.bx + p.by * u;
        const w = p.r2 * (1 - 0.8 * u * u);
        outer.push([p.ax + Math.cos(a) * (p.r1 + w), p.ay + Math.sin(a) * (p.r1 + w)]);
        inner.push([p.ax + Math.cos(a) * (p.r1 - w), p.ay + Math.sin(a) * (p.r1 - w)]);
      }
      slab(b, outer, inner, p.z, FLAT);
      break;
    }
    case PartKind.dome:
      dome(b, p);
      break;
    default:
      revolve(
        b,
        [p.ax, p.ay, p.z],
        [0, 1, 0],
        [
          [-p.by, 0, -1, 0],
          [-p.by, p.r1, -0.7, 0.7],
          [p.by, p.r2, 0.7, 0.7],
          [p.by, 0, 1, 0],
        ],
        10,
      );
  }
}

/** Appends a copy of what was built since `from` and `fromIndex`, mirrored across x = 0 for limb `limb`. */
function mirror(b: Builder, from: number, fromIndex: number, limb: number | null): void {
  const to = b.data.length / VERTEX_FLOATS;
  for (let i = from; i < to; i++) {
    const v = b.data.slice(i * VERTEX_FLOATS, (i + 1) * VERTEX_FLOATS);
    v[0] = -v[0]!;
    v[3] = -v[3]!;
    v[6] = -v[6]!;
    if (limb !== null) v[10] = limb;
    b.data.push(...v);
  }
  const shift = to - from;
  const end = b.index.length;
  for (let i = fromIndex; i < end; i += 3) {
    // Mirroring turns the winding over.
    b.index.push(b.index[i]! + shift, b.index[i + 2]! + shift, b.index[i + 1]! + shift);
  }
}

/**
 * A bowstring from tip to tip: a thin prism the vertex shader stretches to the drawing hand. `cord` is 1 at the top
 * tip, 2 where it is pulled, 3 at the low tip; the position carries only the offset round the string.
 */
function cord(b: Builder): void {
  b.mat = 0;
  const sides = 4;
  const rings: number[][] = [];
  for (const along of [1, 2, 3]) {
    const ring: number[] = [];
    for (let s = 0; s < sides; s++) {
      const a = (s / sides) * Math.PI * 2;
      const n: V3 = [Math.cos(a), 0, Math.sin(a)];
      ring.push(b.vertex([n[0] * 0.007, 0, n[2] * 0.007], n, n, along));
    }
    rings.push(ring);
  }
  // Wound by hand: before the shader moves them the rings lie on one another.
  for (let r = 0; r < 2; r++) {
    for (let s = 0; s < sides; s++) {
      const t = (s + 1) % sides;
      const low = rings[r] as number[];
      const high = rings[r + 1] as number[];
      b.index.push(low[s]!, high[s]!, high[t]!, low[s]!, high[t]!, low[t]!);
    }
  }
}

/** The mesh of an item. A pair (gloves, legs, boots) holds both limbs, the left one mirrored. */
export function gearMesh(art: ItemArt): GearMesh {
  const b = new Builder();
  for (const p of art.parts) {
    const from = b.data.length / VERTEX_FLOATS;
    const fromIndex = b.index.length;
    part(b, p);
    if (p.mirror) mirror(b, from, fromIndex, null);
  }
  if (art.pair > 0) {
    const count = b.data.length / VERTEX_FLOATS;
    for (let i = 0; i < count; i++) b.data[i * VERTEX_FLOATS + 10] = 1;
    mirror(b, 0, 0, -1);
  }
  if (art.hold === Hold.bow && art.tip) cord(b);
  return { vertices: new Float32Array(b.data), indices: new Uint16Array(b.index) };
}
