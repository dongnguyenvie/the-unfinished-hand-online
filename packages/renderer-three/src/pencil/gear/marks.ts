// The ornament a unique or set piece adds to its base (`ItemMark` of content/uniques.json `mark`), around the mark
// point of the base's family. All original.
import type { content } from '@repo/contract';

import { arc, ball, blade, box, cone, disc, Mat, ring, taper, type Part } from './parts';

const { metal, cloth, trim, glow, paper, ink } = Mat;
const HALF = Math.PI / 2;

type Mark = (x: number, y: number, z: number) => Part[];

export const MARKS: Record<content.ItemMark, Mark> = {
  crest: (x, y, z) => [
    taper(trim, x, y + 0.07, x + 0.09, y - 0.02, 0.022, 0.012, { z }),
    taper(trim, x, y + 0.07, x - 0.09, y - 0.02, 0.022, 0.012, { z }),
  ],
  fang: (x, y, z) => [
    taper(trim, x + 0.08, y + 0.04, x + 0.17, y - 0.03, 0.036, 0.016, { z }),
    taper(trim, x + 0.17, y - 0.03, x + 0.14, y - 0.12, 0.016, 0.003, { z }),
  ],
  drip: (x, y, z) => [
    taper(ink, x + 0.07, y + 0.02, x + 0.09, y - 0.13, 0.008, 0.012, { z }),
    ball(ink, x + 0.093, y - 0.15, 0.034, { z }),
  ],
  wings: (x, y, z) => [
    blade(trim, x + 0.05, y, x + 0.24, y + 0.11, 0.045, 0, { z }),
    blade(trim, x - 0.05, y, x - 0.24, y + 0.11, 0.045, 0, { z }),
    blade(paper, x + 0.05, y - 0.04, x + 0.19, y - 0.02, 0.028, 0, { z }),
  ],
  ribbon: (x, y, z) => [
    blade(cloth, x - 0.02, y, x - 0.1, y - 0.22, 0.028, 0.044, { z }),
    blade(cloth, x + 0.02, y, x + 0.08, y - 0.2, 0.028, 0.044, { z }),
    ball(trim, x, y, 0.034, { z }),
  ],
  thorns: (x, y, z) => [
    taper(trim, x + 0.04, y, x + 0.16, y + 0.07, 0.022, 0.002, { z }),
    taper(trim, x - 0.04, y + 0.08, x - 0.15, y + 0.17, 0.022, 0.002, { z }),
    taper(trim, x - 0.04, y - 0.06, x - 0.15, y - 0.05, 0.022, 0.002, { z }),
  ],
  bell: (x, y, z) => [
    taper(metal, x + 0.07, y + 0.03, x + 0.14, y - 0.03, 0.008, 0.008, { z }),
    cone(trim, x + 0.14, y - 0.09, 0.062, 0.024, 0.052, { z }),
    ball(ink, x + 0.14, y - 0.155, 0.02, { z }),
  ],
  flame: (x, y, z) => [
    blade(glow, x, y + 0.02, x + 0.02, y + 0.17, 0.055, 0, { z }),
    ball(glow, x, y + 0.01, 0.052, { z }),
  ],
  leaf: (x, y, z) => [
    blade(cloth, x + 0.04, y + 0.02, x + 0.12, y + 0.08, 0.01, 0.052, { z }),
    blade(cloth, x + 0.12, y + 0.08, x + 0.23, y + 0.15, 0.052, 0, { z }),
  ],
  star: (x, y, z) => [
    blade(glow, x, y, x, y + 0.12, 0.034, 0, { z }),
    blade(glow, x, y, x, y - 0.12, 0.034, 0, { z }),
    blade(glow, x, y, x + 0.12, y, 0.034, 0, { z }),
    blade(glow, x, y, x - 0.12, y, 0.034, 0, { z }),
  ],
  loop: (x, y, z) => [ring(trim, x, y, 0.1, 0.018, { z }), ring(trim, x + 0.09, y + 0.07, 0.055, 0.014, { z })],
  horns: (x, y, z) => [
    arc(trim, x + 0.1, y + 0.07, 0.1, 0.022, -HALF - 0.5, 1.0, { z }),
    arc(trim, x - 0.1, y + 0.07, 0.1, 0.022, -HALF + 0.5, 1.0, { z }),
  ],
  tassel: (x, y, z) => [
    taper(trim, x + 0.06, y, x + 0.13, y - 0.08, 0.012, 0.012, { z }),
    ball(trim, x + 0.13, y - 0.085, 0.03, { z }),
    blade(cloth, x + 0.13, y - 0.1, x + 0.15, y - 0.22, 0.016, 0.05, { z }),
  ],
  halo: (x, y, z) => [ring(glow, x, y + 0.13, 0.085, 0.017, { z })],
  eye: (x, y, z) => [ball(paper, x, y, 0.058, { z }, 0.034), ball(ink, x, y, 0.026, { z: z + 0.03 })],
  road: (x, y, z) => [
    ball(trim, x - 0.04, y - 0.02, 0.034, { z }, 0.02),
    ball(trim, x - 0.015, y + 0.035, 0.022, { z }, 0.016),
    ball(trim, x + 0.055, y + 0.06, 0.034, { z }, 0.02),
    ball(trim, x + 0.08, y + 0.115, 0.022, { z }, 0.016),
  ],
  oath: (x, y, z) => [
    disc(paper, x, y, 0.062, 0.014, { z }),
    blade(trim, x, y + 0.055, x, y - 0.07, 0.034, 0, { z: z + 0.016 }),
  ],
  layers: (x, y, z) => [
    box(trim, x - 0.025, y + 0.055, 0.065, 0.012, 0.016, { z }),
    box(metal, x, y + 0.01, 0.065, 0.012, 0.016, { z }),
    box(ink, x + 0.025, y - 0.035, 0.065, 0.012, 0.016, { z }),
  ],
  slate: (x, y, z) => [
    box(ink, x, y, 0.075, 0.058, 0.014, { z }),
    taper(paper, x - 0.045, y - 0.025, x + 0.045, y + 0.03, 0.01, 0.01, { z: z + 0.018 }),
  ],
};
