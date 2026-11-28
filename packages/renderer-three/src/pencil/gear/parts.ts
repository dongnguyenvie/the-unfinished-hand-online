// The shape language of an item (docs/content/variety.md). An item is a short list of parts in its own space:
// +Y runs along a held thing (up for a worn one), X is across, Z is depth, 1 unit is the hero's. The 3D shader
// (mesh.ts, pass.ts) and the SVG icon (apps/web `features/world/icons.ts`) both read these lists, so they cannot drift.

export const PartKind = {
  /** Round segment a→b, radius r1→r2. */
  taper: 0,
  /** Flat segment a→b, half width r1→r2 (r2 = 0 is a point). */
  blade: 1,
  /** Ball at a, radius r1, depth radius r2. */
  ball: 2,
  /** Ring at a facing front, radius r1, tube r2. */
  ring: 3,
  /** Round plate at a, radius r1, half depth r2. */
  disc: 4,
  /** Box at a, half extents b, corner r1, half depth r2. */
  box: 5,
  /** Round arc at a, radius r1, tube r2; b = (middle angle, half angle). */
  arc: 6,
  /** Flat crescent at a, radius r1, half width r2 thinning to the tips; b = (middle angle, half angle). */
  fan: 7,
  /** Head shell at a, radius r1, thickness r2; b = (cut height, face opening z). */
  dome: 8,
  /** Standing frustum at a, bottom radius r1, top radius r2, half height b.y. */
  cone: 9,
} as const;
export type PartKind = (typeof PartKind)[keyof typeof PartKind];

export const Mat = {
  metal: 0,
  iron: 1,
  wood: 2,
  leather: 3,
  /** The item's own pencil. */
  cloth: 4,
  /** The rarity's pencil. */
  trim: 5,
  glow: 6,
  paper: 7,
  ink: 8,
  /** The item's own pencil, pressed harder. */
  deep: 9,
} as const;
export type Mat = (typeof Mat)[keyof typeof Mat];

export interface Part {
  k: PartKind;
  m: Mat;
  ax: number;
  ay: number;
  bx: number;
  by: number;
  r1: number;
  r2: number;
  z: number;
  /** Drawn twice, mirrored across x = 0. */
  mirror: boolean;
}

/** Depth and mirroring of a part. */
export interface PartOpts {
  z?: number;
  mirror?: boolean;
}

const make = (
  k: PartKind,
  m: Mat,
  ax: number,
  ay: number,
  bx: number,
  by: number,
  r1: number,
  r2: number,
  o: PartOpts = {},
): Part => ({ k, m, ax, ay, bx, by, r1, r2, z: o.z ?? 0, mirror: o.mirror ?? false });

export const taper = (m: Mat, ax: number, ay: number, bx: number, by: number, r1: number, r2 = r1, o?: PartOpts) =>
  make(PartKind.taper, m, ax, ay, bx, by, r1, r2, o);
export const blade = (m: Mat, ax: number, ay: number, bx: number, by: number, w1: number, w2 = w1, o?: PartOpts) =>
  make(PartKind.blade, m, ax, ay, bx, by, w1, w2, o);
export const ball = (m: Mat, x: number, y: number, r: number, o?: PartOpts, depth = r) =>
  make(PartKind.ball, m, x, y, 0, 0, r, depth, o);
export const ring = (m: Mat, x: number, y: number, r: number, tube: number, o?: PartOpts) =>
  make(PartKind.ring, m, x, y, 0, 0, r, tube, o);
export const disc = (m: Mat, x: number, y: number, r: number, half = 0.025, o?: PartOpts) =>
  make(PartKind.disc, m, x, y, 0, 0, r, half, o);
export const box = (m: Mat, x: number, y: number, hw: number, hh: number, depth = 0.02, o?: PartOpts, round = 0.01) =>
  make(PartKind.box, m, x, y, hw, hh, round, depth, o);
export const arc = (m: Mat, x: number, y: number, r: number, tube: number, mid: number, half: number, o?: PartOpts) =>
  make(PartKind.arc, m, x, y, mid, half, r, tube, o);
export const fan = (m: Mat, x: number, y: number, r: number, width: number, mid: number, half: number, o?: PartOpts) =>
  make(PartKind.fan, m, x, y, mid, half, r, width, o);
export const dome = (m: Mat, x: number, y: number, r: number, thick: number, cut: number, face: number, o?: PartOpts) =>
  make(PartKind.dome, m, x, y, cut, face, r, thick, o);
export const cone = (m: Mat, x: number, y: number, bottom: number, top: number, halfHeight: number, o?: PartOpts) =>
  make(PartKind.cone, m, x, y, 0, halfHeight, bottom, top, o);

/** The bounding circle of a part in the XY plane, plus its depth: `[x0, y0, x1, y1, depth]`. */
export function partBounds(p: Part): [number, number, number, number, number] {
  let x0 = p.ax;
  let y0 = p.ay;
  let x1 = p.ax;
  let y1 = p.ay;
  let depth = 0.03;
  switch (p.k) {
    case PartKind.taper:
    case PartKind.blade: {
      const r = Math.max(p.r1, p.r2);
      x0 = Math.min(p.ax, p.bx) - r;
      y0 = Math.min(p.ay, p.by) - r;
      x1 = Math.max(p.ax, p.bx) + r;
      y1 = Math.max(p.ay, p.by) + r;
      depth = p.k === PartKind.taper ? r : 0.02;
      break;
    }
    case PartKind.box:
      x0 -= p.bx;
      x1 += p.bx;
      y0 -= p.by;
      y1 += p.by;
      depth = p.r2;
      break;
    case PartKind.cone: {
      const r = Math.max(p.r1, p.r2);
      x0 -= r;
      x1 += r;
      y0 -= p.by;
      y1 += p.by;
      depth = r;
      break;
    }
    case PartKind.arc:
    case PartKind.fan: {
      // Only the swept part of the circle: a long bow is a short arc of a wide one.
      x0 = Infinity;
      y0 = Infinity;
      x1 = -Infinity;
      y1 = -Infinity;
      for (let i = 0; i <= 8; i++) {
        const a = p.bx + p.by * (i / 4 - 1);
        const x = p.ax + Math.cos(a) * p.r1;
        const y = p.ay + Math.sin(a) * p.r1;
        x0 = Math.min(x0, x - p.r2);
        y0 = Math.min(y0, y - p.r2);
        x1 = Math.max(x1, x + p.r2);
        y1 = Math.max(y1, y + p.r2);
      }
      depth = Math.max(0.03, p.r2);
      break;
    }
    default: {
      const r = p.k === PartKind.ball || p.k === PartKind.disc ? p.r1 : p.r1 + p.r2;
      x0 -= r;
      x1 += r;
      y0 -= r;
      y1 += r;
      depth = p.k === PartKind.ball || p.k === PartKind.dome ? r : Math.max(0.03, p.r2);
    }
  }
  if (p.mirror) {
    const wide = Math.max(Math.abs(x0), Math.abs(x1));
    x0 = -wide;
    x1 = wide;
  }
  return [x0, y0, x1, y1, Math.abs(p.z) + depth];
}
