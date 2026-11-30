// One builder per silhouette family of content (`ItemForm`, content/item_bases.json `form`). `t` is the item tier,
// 0..4 (`tier.<n>.name`): every tier changes the outline, not only the colour. All original shapes.
import type { content } from '@repo/contract';

import { arc, ball, blade, box, cone, disc, dome, fan, Mat, ring, taper, type Part } from './parts';

/** How a family is held or worn: which anchor of the figure it follows. */
export const Hold = {
  hand: 0,
  upright: 1,
  bow: 2,
  arm: 3,
  shield: 4,
  float: 5,
  back: 6,
  head: 7,
  chest: 8,
  hands: 9,
  legs: 10,
  hips: 11,
  feet: 12,
  /** Too small to see on a figure: drawn alone (icons, drops). */
  trinket: 13,
} as const;
export type Hold = (typeof Hold)[keyof typeof Hold];

export interface Form {
  hold: Hold;
  /** Where a unique's ornament goes. */
  mark: [number, number, number];
  /** The tip of a bow's string, mirrored to the other limb. */
  tip?: [number, number];
  build(t: number): Part[];
}

const { metal, iron, wood, leather, cloth, trim, glow, paper, ink, deep } = Mat;
const HALF = Math.PI / 2;

/** Keeps the parts a tier has reached. */
const from = (t: number, at: number, ...parts: Part[]): Part[] => (t >= at ? parts : []);

function held(hold: Hold, mark: [number, number, number], build: (t: number) => Part[]): Form {
  return { hold, mark, build };
}

/** The grip every blade shares. */
const grip = (low: number, high: number): Part => taper(leather, 0, low, 0, high, 0.03);

function bow(halfSpan: number, reach: number, extra: (t: number, cx: number, half: number) => Part[]): Form {
  const cx = (reach * reach + halfSpan * halfSpan) / (2 * reach);
  const half = Math.asin(halfSpan / cx);
  return {
    hold: Hold.bow,
    mark: [0.02, 0.02, 0.03],
    tip: [reach, halfSpan],
    build: (t) => [
      arc(wood, cx, 0, cx, 0.024, Math.PI, half),
      taper(cloth, 0, -0.07, 0, 0.07, 0.038),
      ...extra(t, cx, half),
    ],
  };
}

const dagger = held(Hold.hand, [0, 0.12, 0.03], (t) => [
  grip(-0.09, 0.05),
  box(trim, 0, 0.07, 0.07 + 0.008 * t, 0.018),
  blade(metal, 0, 0.09, 0, 0.28 + 0.02 * t, 0.045, 0.045),
  blade(metal, 0, 0.28 + 0.02 * t, 0, 0.42 + 0.025 * t, 0.045, 0),
  ...from(t, 1, ball(trim, 0, -0.11, 0.035)),
  ...from(t, 2, taper(trim, 0.07, 0.07, 0.11, 0.14, 0.018, 0.006, { mirror: true })),
  ...from(t, 3, blade(metal, 0, 0.13, 0.1, 0.24, 0.025, 0)),
  ...from(t, 4, blade(metal, 0, 0.2, -0.11, 0.33, 0.025, 0)),
]);

export const FORMS: Record<content.ItemForm, Form> = {
  sword: held(Hold.hand, [0, 0.14, 0.03], (t) => {
    const tip = 0.72 + 0.06 * t;
    return [
      grip(-0.1, 0.08),
      box(trim, 0, 0.1, 0.11 + 0.012 * t, 0.022),
      blade(metal, 0, 0.11, 0, tip, 0.056, 0.044),
      blade(metal, 0, tip, 0, tip + 0.13, 0.044, 0),
      ...from(t, 1, ball(trim, 0, -0.13, 0.042)),
      ...from(t, 2, taper(trim, 0.11, 0.1, 0.18, 0.19, 0.022, 0.01, { mirror: true })),
      ...from(t, 3, blade(metal, 0, 0.13, 0, 0.32, 0.1, 0.05)),
      ...from(t, 4, taper(trim, 0.04, tip - 0.1, 0.15, tip + 0.03, 0.022, 0.004, { mirror: true })),
    ];
  }),
  sabre: held(Hold.hand, [0.01, 0.16, 0.03], (t) => {
    const up = 0.04 * t;
    return [
      grip(-0.1, 0.08),
      arc(trim, 0.03, -0.01, 0.1, 0.016, 0, HALF),
      blade(metal, 0, 0.1, 0.02, 0.42, 0.045, 0.05),
      blade(metal, 0.02, 0.4, 0.09, 0.64 + up, 0.05, 0.055),
      blade(metal, 0.08, 0.62 + up, 0.2, 0.82 + up, 0.055, 0),
      ...from(t, 1, ball(trim, -0.01, -0.12, 0.038)),
      ...from(t, 2, blade(metal, 0.06, 0.58 + up, -0.06, 0.68 + up, 0.025, 0)),
      ...from(t, 3, taper(cloth, -0.01, -0.12, -0.11, -0.26, 0.028, 0.012)),
      ...from(t, 4, blade(metal, 0.02, 0.38, -0.09, 0.47, 0.024, 0)),
    ];
  }),
  leafblade: held(Hold.hand, [0, 0.13, 0.03], (t) => [
    grip(-0.1, 0.08),
    box(wood, 0, 0.1, 0.07, 0.022),
    blade(metal, 0, 0.11, 0, 0.45 + 0.03 * t, 0.034, 0.11),
    blade(metal, 0, 0.45 + 0.03 * t, 0, 0.78 + 0.06 * t, 0.11, 0),
    taper(cloth, 0, 0.14, 0, 0.62 + 0.05 * t, 0.012, 0.004, { z: 0.02 }),
    ...from(t, 1, blade(cloth, 0.02, 0.12, 0.13, 0.23, 0.034, 0, { mirror: true })),
    ...from(t, 2, arc(wood, 0, -0.15, 0.05, 0.015, -HALF, 2.4)),
    ...from(t, 3, blade(metal, 0.07, 0.44, 0.17, 0.58, 0.032, 0, { mirror: true })),
    ...from(t, 4, ball(glow, 0, 0.45, 0.04, { z: 0.02 })),
  ]),
  nib: held(Hold.hand, [0, 0.2, 0.04], (t) => [
    grip(-0.1, 0.08),
    box(trim, 0, 0.12, 0.055, 0.042, 0.03),
    blade(metal, 0, 0.15, 0, 0.42, 0.045, 0.12),
    blade(metal, 0, 0.42, 0, 0.82 + 0.06 * t, 0.12, 0),
    ball(ink, 0, 0.46, 0.03, { z: 0.016 }),
    blade(ink, 0, 0.47, 0, 0.74 + 0.05 * t, 0.008, 0.003, { z: 0.016 }),
    ...from(t, 1, ball(ink, 0, -0.13, 0.04)),
    ...from(t, 2, ring(trim, 0, 0.17, 0.065, 0.016)),
    ...from(t, 3, blade(trim, 0.08, 0.28, 0.2, 0.5, 0.034, 0, { mirror: true })),
    ...from(t, 4, taper(ink, 0.12, 0.43, 0.15, 0.3, 0.012, 0.03, { mirror: true })),
  ]),
  axe: held(Hold.hand, [0, 0.2, 0.03], (t) => {
    const top = 0.52 + 0.035 * t;
    return [
      taper(wood, 0, -0.16, 0, top + 0.08, 0.028),
      box(iron, 0, top, 0.045, 0.07, 0.035),
      fan(metal, 0, top, 0.15 + 0.01 * t, 0.07, 0, 1.1),
      blade(metal, 0.03, top, 0.13, top, 0.05, 0.08),
      ...from(t, 1, taper(metal, -0.03, top, -0.16, top, 0.028, 0.003)),
      ...from(t, 2, taper(metal, 0, top + 0.07, 0, top + 0.19, 0.026, 0.003)),
      ...from(t, 3, ring(trim, 0, -0.17, 0.034, 0.014), box(trim, 0, top - 0.11, 0.04, 0.016, 0.035)),
      ...from(t, 4, fan(metal, 0, top, 0.14, 0.055, Math.PI, 0.9)),
    ];
  }),
  hatchet: held(Hold.hand, [0, 0.16, 0.03], (t) => {
    const top = 0.4 + 0.02 * t;
    return [
      taper(wood, 0.02, -0.14, -0.01, top + 0.05, 0.03, 0.026),
      blade(metal, -0.01, top, 0.17 + 0.01 * t, top, 0.045, 0.09 + 0.008 * t),
      box(iron, -0.03, top, 0.04, 0.05, 0.034),
      ...from(t, 1, blade(metal, 0.12, top - 0.04, 0.14, top - 0.17, 0.035, 0)),
      ...from(t, 2, box(iron, -0.1, top, 0.04, 0.032, 0.03)),
      ...from(t, 3, taper(trim, 0.03, -0.16, 0.08, -0.22, 0.03, 0.016)),
      ...from(t, 4, blade(metal, -0.02, top + 0.03, -0.12, top + 0.16, 0.034, 0)),
    ];
  }),
  crescent: held(Hold.hand, [0, 0.2, 0.03], (t) => {
    const top = 0.6 + 0.03 * t;
    return [
      taper(wood, 0, -0.18, 0, top + 0.12, 0.028),
      fan(metal, 0.02, top, 0.2 + 0.012 * t, 0.085, 0, 1.4),
      blade(metal, 0, top, 0.18, top, 0.028, 0.028),
      ball(cloth, 0, top, 0.05),
      ...from(t, 1, taper(trim, 0, -0.18, 0, -0.26, 0.035, 0.004)),
      ...from(t, 2, taper(metal, -0.02, top, -0.14, top + 0.03, 0.026, 0.003)),
      ...from(t, 3, ball(glow, 0, top + 0.15, 0.036)),
      ...from(t, 4, fan(metal, -0.02, top, 0.14, 0.05, Math.PI, 1.1)),
    ];
  }),
  mace: held(Hold.hand, [0, 0.18, 0.03], (t) => {
    const top = 0.52 + 0.035 * t;
    return [
      taper(wood, 0, -0.14, 0, top, 0.03),
      ball(metal, 0, top + 0.03, 0.09 + 0.006 * t),
      blade(metal, 0.07, top + 0.03, 0.17, top + 0.03, 0.045, 0.016, { mirror: true }),
      taper(metal, 0, top + 0.1, 0, top + 0.2, 0.025, 0.004),
      ...from(t, 1, ring(trim, 0, -0.16, 0.036, 0.014)),
      ...from(t, 2, taper(metal, 0.05, top + 0.08, 0.13, top + 0.15, 0.024, 0.004, { mirror: true })),
      ...from(t, 3, taper(metal, 0.05, top - 0.02, 0.13, top - 0.09, 0.024, 0.004, { mirror: true })),
      ...from(t, 4, ball(glow, 0, top + 0.22, 0.036)),
    ];
  }),
  stamp: held(Hold.hand, [0, 0.16, 0.03], (t) => {
    const top = 0.5 + 0.03 * t;
    return [
      taper(wood, 0, -0.14, 0, top, 0.03),
      box(wood, 0, top + 0.07, 0.12 + 0.008 * t, 0.075, 0.075),
      box(trim, 0, top + 0.16, 0.13 + 0.008 * t, 0.022, 0.085),
      ball(wood, 0, -0.17, 0.045),
      ...from(t, 1, ring(trim, 0, top - 0.04, 0.042, 0.016)),
      ...from(t, 2, ball(iron, 0.13, top + 0.07, 0.035, { mirror: true })),
      ...from(t, 3, ball(glow, 0, top + 0.22, 0.05)),
      ...from(t, 4, taper(ink, 0.1, top + 0.15, 0.1, top + 0.01, 0.01, 0.032, { mirror: true })),
    ];
  }),
  greatsword: held(Hold.hand, [0, 0.18, 0.04], (t) => {
    const tip = 0.98 + 0.05 * t;
    return [
      grip(-0.2, 0.09),
      box(trim, 0, 0.11, 0.16 + 0.014 * t, 0.028),
      blade(metal, 0, 0.12, 0, tip, 0.078, 0.062),
      blade(metal, 0, tip, 0, tip + 0.18, 0.062, 0),
      ...from(t, 1, disc(trim, 0, -0.24, 0.052, 0.03)),
      ...from(t, 2, taper(trim, 0.16, 0.11, 0.22, 0.03, 0.028, 0.012, { mirror: true })),
      ...from(t, 3, blade(metal, 0.06, 0.34, 0.17, 0.4, 0.03, 0, { mirror: true })),
      ...from(t, 4, blade(metal, 0.05, tip - 0.08, 0.15, tip + 0.1, 0.034, 0, { mirror: true })),
    ];
  }),
  ruler: held(Hold.hand, [0, 0.2, 0.04], (t) => {
    const end = 1.12 + 0.05 * t;
    return [
      grip(-0.2, 0.09),
      box(trim, 0, 0.11, 0.12 + 0.012 * t, 0.028),
      blade(wood, 0, 0.12, 0, end, 0.074, 0.074),
      box(ink, 0.045, 0.36, 0.028, 0.007, 0.022),
      box(ink, 0.052, 0.56, 0.022, 0.007, 0.022),
      box(ink, 0.045, 0.76, 0.028, 0.007, 0.022),
      ...from(t, 1, box(metal, 0, end, 0.085, 0.032, 0.026)),
      ...from(t, 2, ball(trim, 0, -0.23, 0.045)),
      ...from(t, 3, blade(metal, -0.07, 0.18, -0.07, end - 0.06, 0.016, 0.016)),
      ...from(t, 4, blade(metal, 0.07, end - 0.03, 0.18, end + 0.1, 0.034, 0, { mirror: true })),
    ];
  }),
  greataxe: held(Hold.hand, [0, 0.2, 0.04], (t) => {
    const top = 0.84 + 0.04 * t;
    return [
      taper(wood, 0, -0.3, 0, top + 0.1, 0.034),
      fan(metal, 0.01, top, 0.18 + 0.012 * t, 0.095, 0, 1.2),
      fan(metal, -0.01, top, 0.18 + 0.012 * t, 0.095, Math.PI, 1.2),
      blade(iron, -0.16, top, 0.16, top, 0.04, 0.04),
      ...from(t, 1, taper(metal, 0, top + 0.08, 0, top + 0.25, 0.03, 0.003)),
      ...from(t, 2, ring(trim, 0, -0.32, 0.042, 0.018)),
      ...from(t, 3, taper(trim, 0.03, top - 0.18, 0.12, top - 0.28, 0.026, 0.004, { mirror: true })),
      ...from(t, 4, taper(metal, 0.09, top + 0.15, 0.2, top + 0.28, 0.03, 0.003, { mirror: true })),
    ];
  }),
  scraper: held(Hold.hand, [0, 0.2, 0.04], (t) => {
    const neck = 0.68 + 0.03 * t;
    const end = neck + 0.36 + 0.02 * t;
    return [
      taper(wood, 0, -0.3, 0, neck, 0.034),
      box(trim, 0, neck, 0.06, 0.035, 0.035),
      blade(metal, 0, neck, 0, end, 0.045, 0.19 + 0.014 * t),
      ball(wood, 0, -0.33, 0.045),
      ...from(t, 1, ball(ink, 0, end - 0.12, 0.034, { z: 0.016 })),
      ...from(t, 2, blade(metal, 0.17, end - 0.02, 0.22, end + 0.14, 0.032, 0, { mirror: true })),
      ...from(t, 3, taper(cloth, -0.02, neck - 0.05, -0.14, neck - 0.28, 0.03, 0.01)),
      ...from(t, 4, blade(metal, 0, end - 0.03, 0, end + 0.18, 0.05, 0)),
    ];
  }),
  staff: held(Hold.upright, [0, 0.66, 0.04], (t) => [
    taper(wood, 0, -0.55, 0, 0.8, 0.028, 0.032),
    arc(wood, 0, 0.9, 0.11 + 0.006 * t, 0.028, HALF, 2.4),
    ball(glow, 0, 0.9, 0.05 + 0.005 * t),
    ...from(t, 1, ring(trim, 0, 0.74, 0.038, 0.016)),
    ...from(t, 2, taper(trim, 0.03, 0.76, 0.17, 0.82, 0.022, 0.004, { mirror: true })),
    ...from(t, 3, ball(glow, 0, 1.08, 0.036)),
    ...from(t, 4, arc(trim, 0, 0.9, 0.2, 0.018, HALF, 1.2), ring(trim, 0, -0.56, 0.036, 0.016)),
  ]),
  brush: held(Hold.upright, [0, 0.56, 0.04], (t) => [
    taper(wood, 0, -0.55, 0, 0.76, 0.024, 0.034),
    box(metal, 0, 0.8, 0.048, 0.066, 0.048),
    blade(cloth, 0, 0.85, 0, 0.99 + 0.02 * t, 0.05, 0.095 + 0.008 * t),
    blade(cloth, 0, 0.99 + 0.02 * t, 0.03, 1.18 + 0.04 * t, 0.095 + 0.008 * t, 0),
    ...from(t, 1, ring(trim, 0, 0.74, 0.044, 0.014)),
    ...from(t, 2, ball(ink, 0.08, 0.9, 0.032)),
    ...from(t, 3, taper(cloth, 0.04, 0.7, 0.14, 0.5, 0.022, 0.01)),
    ...from(t, 4, blade(ink, 0.05, 0.9, 0.17, 1.06, 0.036, 0, { mirror: true })),
  ]),
  lantern: held(Hold.upright, [0, 0.52, 0.04], (t) => [
    taper(wood, 0, -0.55, 0, 0.92, 0.028),
    arc(wood, 0.08, 0.92, 0.08, 0.022, HALF, HALF),
    box(iron, 0.16, 0.78, 0.07 + 0.006 * t, 0.085 + 0.006 * t, 0.07),
    ball(glow, 0.16, 0.78, 0.055, { z: 0.055 }),
    cone(trim, 0.16, 0.89 + 0.006 * t, 0.095, 0.02, 0.03),
    ...from(t, 1, ball(trim, 0.16, 0.66, 0.028)),
    ...from(t, 2, arc(wood, -0.06, 0.94, 0.07, 0.018, HALF, 1.9)),
    ...from(t, 3, box(iron, -0.15, 0.8, 0.045, 0.055, 0.045), ball(glow, -0.15, 0.8, 0.03, { z: 0.035 })),
    ...from(t, 4, taper(trim, 0, 0.92, 0, 1.14, 0.024, 0.004)),
  ]),
  branch: held(Hold.upright, [0, 0.56, 0.04], (t) => [
    taper(wood, 0, -0.55, 0.03, 0.34, 0.032, 0.03),
    taper(wood, 0.03, 0.34, -0.01, 0.82, 0.03, 0.022),
    taper(wood, -0.01, 0.74, -0.14, 0.96 + 0.02 * t, 0.022, 0.01),
    taper(wood, -0.01, 0.78, 0.11, 1.02 + 0.02 * t, 0.022, 0.01),
    blade(cloth, -0.1, 0.9, -0.21, 1.02 + 0.03 * t, 0.045, 0),
    ...from(t, 1, blade(cloth, 0.08, 0.96, 0.13, 1.16 + 0.03 * t, 0.045, 0)),
    ...from(t, 2, ball(leather, 0.13, 0.86, 0.042), taper(wood, 0, 0.7, 0.14, 0.84, 0.016, 0.008)),
    ...from(t, 3, blade(cloth, 0.02, 0.56, -0.16, 0.66, 0.045, 0)),
    ...from(t, 4, ball(glow, -0.01, 0.98, 0.05)),
  ]),
  wand: held(Hold.hand, [0, 0.14, 0.03], (t) => [
    taper(wood, 0, -0.1, 0, 0.36 + 0.025 * t, 0.026, 0.015),
    ball(glow, 0, 0.4 + 0.025 * t, 0.04 + 0.004 * t),
    taper(leather, 0, -0.1, 0, 0.04, 0.034),
    ...from(t, 1, ring(trim, 0, 0.07, 0.036, 0.012)),
    ...from(t, 2, taper(trim, 0.02, 0.36, 0.09, 0.42, 0.016, 0.003, { mirror: true })),
    ...from(t, 3, arc(wood, 0, -0.16, 0.055, 0.016, -HALF, 2.6)),
    ...from(t, 4, ring(trim, 0, 0.5, 0.09, 0.014)),
  ]),
  quill: held(Hold.hand, [0, 0.12, 0.03], (t) => [
    taper(paper, 0, -0.06, 0, 0.42, 0.016, 0.01, { z: 0.01 }),
    blade(cloth, 0.01, 0.1, 0.03, 0.34 + 0.02 * t, 0.02, 0.085 + 0.008 * t),
    blade(cloth, 0.03, 0.34 + 0.02 * t, 0.09, 0.6 + 0.04 * t, 0.085 + 0.008 * t, 0),
    blade(metal, 0, -0.06, 0, -0.17, 0.024, 0),
    ...from(t, 1, ball(ink, 0, -0.19, 0.022)),
    ...from(t, 2, ring(trim, 0, 0.02, 0.028, 0.012)),
    ...from(t, 3, blade(trim, -0.01, 0.2, -0.11, 0.42, 0.035, 0)),
    ...from(t, 4, blade(cloth, 0.02, 0.18, 0.18, 0.42, 0.036, 0), ball(glow, 0.09, 0.66, 0.028)),
  ]),
  chalkstick: held(Hold.hand, [0, 0.1, 0.045], (t) => [
    taper(cloth, 0, -0.08, 0, 0.36 + 0.02 * t, 0.045, 0.036),
    box(paper, 0, 0, 0.054, 0.07, 0.054),
    ball(paper, 0.07, 0.44 + 0.02 * t, 0.018),
    ...from(t, 1, ring(trim, 0, 0.07, 0.056, 0.014)),
    ...from(t, 2, ball(paper, -0.07, 0.39 + 0.02 * t, 0.024)),
    ...from(t, 3, taper(trim, 0, -0.08, 0, -0.16, 0.036, 0.012)),
    ...from(t, 4, blade(glow, 0.04, 0.4, 0.13, 0.54, 0.024, 0, { mirror: true })),
  ]),
  // The Glossator's pen: a flight feather held nib down, its vane torn into barbs along one edge.
  pinion: held(Hold.hand, [0, 0.12, 0.03], (t) => [
    taper(wood, 0, -0.08, 0.04, 0.5 + 0.03 * t, 0.018, 0.008, { z: 0.012 }),
    blade(paper, 0.01, 0.12, -0.07, 0.3, 0.012, 0.062 + 0.006 * t),
    blade(paper, -0.07, 0.3, 0.05, 0.55 + 0.03 * t, 0.062 + 0.006 * t, 0),
    blade(paper, 0.04, 0.2, 0.12, 0.34, 0.044, 0),
    box(metal, 0, -0.1, 0.02, 0.035),
    blade(metal, 0, -0.13, -0.02, -0.25, 0.032, 0),
    ...from(t, 1, ring(trim, 0, -0.04, 0.03, 0.012)),
    ...from(t, 2, blade(paper, 0.05, 0.31, 0.15, 0.46, 0.042, 0)),
    ...from(t, 3, taper(leather, 0, -0.02, -0.09, -0.12, 0.012, 0.004), ball(ink, -0.1, -0.15, 0.026)),
    ...from(t, 4, blade(glow, 0.05, 0.55, 0.13, 0.72, 0.026, 0), ball(glow, -0.03, -0.3, 0.022)),
  ]),
  shortbow: bow(0.46, 0.26, (t, cx, half) => {
    const tx = cx - cx * Math.cos(half);
    const ty = cx * Math.sin(half);
    return [
      ...from(t, 1, ball(trim, tx, ty, 0.036), ball(trim, tx, -ty, 0.036)),
      ...from(t, 2, ring(trim, 0.02, 0.15, 0.03, 0.014), ring(trim, 0.02, -0.15, 0.03, 0.014)),
      ...from(
        t,
        3,
        taper(wood, tx, ty, tx - 0.04, ty + 0.12, 0.022, 0.008),
        taper(wood, tx, -ty, tx - 0.04, -ty - 0.12, 0.022, 0.008),
      ),
      ...from(t, 4, blade(metal, 0.02, 0.2, -0.12, 0.29, 0.03, 0), blade(metal, 0.02, -0.2, -0.12, -0.29, 0.03, 0)),
    ];
  }),
  longbow: bow(0.66, 0.24, (t, cx, half) => {
    const tx = cx - cx * Math.cos(half);
    const ty = cx * Math.sin(half);
    return [
      taper(cloth, 0.01, 0.2, 0.03, 0.28, 0.03),
      taper(cloth, 0.01, -0.2, 0.03, -0.28, 0.03),
      ...from(t, 1, ball(trim, tx, ty, 0.034), ball(trim, tx, -ty, 0.034)),
      ...from(t, 2, blade(cloth, tx, ty, tx + 0.14, ty - 0.14, 0.028, 0)),
      ...from(t, 3, ring(trim, 0, 0.1, 0.034, 0.016), ring(trim, 0, -0.1, 0.034, 0.016)),
      ...from(t, 4, blade(metal, 0.06, 0.38, -0.09, 0.48, 0.028, 0), blade(metal, 0.06, -0.38, -0.09, -0.48, 0.028, 0)),
    ];
  }),
  recurve: bow(0.4, 0.22, (t, cx, half) => {
    const tx = cx - cx * Math.cos(half);
    const ty = cx * Math.sin(half);
    return [
      arc(wood, tx - 0.09, ty, 0.09, 0.022, 0.5, 1.0),
      arc(wood, tx - 0.09, -ty, 0.09, 0.022, -0.5, 1.0),
      ...from(t, 1, ball(trim, 0, 0.1, 0.032), ball(trim, 0, -0.1, 0.032)),
      ...from(
        t,
        2,
        taper(paper, 0.03, 0.2, -0.1, 0.28, 0.026, 0.004),
        taper(paper, 0.03, -0.2, -0.1, -0.28, 0.026, 0.004),
      ),
      ...from(t, 3, ring(trim, 0.01, 0, 0.05, 0.016)),
      ...from(
        t,
        4,
        taper(paper, tx, ty + 0.05, tx - 0.12, ty + 0.19, 0.028, 0.003),
        taper(paper, tx, -ty - 0.05, tx - 0.12, -ty - 0.19, 0.028, 0.003),
      ),
    ];
  }),
  dagger,
  burin: held(Hold.hand, [0, 0.1, 0.04], (t) => [
    ball(wood, 0, -0.08, 0.065, undefined, 0.045),
    ring(trim, 0, 0, 0.032, 0.016),
    taper(metal, 0, 0.01, 0, 0.36 + 0.02 * t, 0.018, 0.018),
    blade(metal, 0, 0.36 + 0.02 * t, 0.03, 0.48 + 0.025 * t, 0.034, 0),
    ...from(t, 1, ring(trim, 0, 0.09, 0.028, 0.012)),
    ...from(t, 2, arc(iron, 0.03, 0.06, 0.07, 0.014, 0, HALF)),
    ...from(t, 3, blade(metal, 0, 0.24, -0.09, 0.35, 0.022, 0)),
    ...from(t, 4, ball(glow, 0, -0.16, 0.03), blade(metal, 0, 0.18, 0.09, 0.28, 0.022, 0)),
  ]),
  cannon: held(Hold.arm, [0, 0.1, 0.1], (t) => [
    taper(iron, 0, -0.12, 0, 0.36 + 0.02 * t, 0.095, 0.075),
    ring(glow, 0, 0.38 + 0.02 * t, 0.06, 0.022),
    box(cloth, 0, 0.02, 0.105, 0.07, 0.105),
    ...from(t, 1, blade(metal, 0.09, -0.04, 0.17, -0.16, 0.034, 0, { mirror: true })),
    ...from(t, 2, ring(trim, 0, 0.22, 0.092, 0.018)),
    ...from(t, 3, ball(glow, 0.11, 0.04, 0.04, { mirror: true })),
    ...from(t, 4, taper(iron, 0.09, 0.14, 0.09, 0.46, 0.03, 0.022, { mirror: true })),
  ]),
  round: held(Hold.shield, [0, 0, 0.07], (t) => {
    const r = 0.2 + 0.012 * t;
    return [
      disc(cloth, 0, 0, r, 0.025),
      ring(metal, 0, 0, r, 0.022),
      ball(metal, 0, 0, 0.06, { z: 0.02 }, 0.045),
      ...from(t, 1, ball(trim, r * 0.66, 0, 0.026, { mirror: true, z: 0.025 })),
      ...from(t, 2, taper(metal, 0, r, 0, r + 0.1, 0.034, 0.003), taper(metal, 0, -r, 0, -r - 0.1, 0.034, 0.003)),
      ...from(t, 3, taper(metal, r, 0, r + 0.1, 0, 0.034, 0.003, { mirror: true })),
      ...from(t, 4, ring(trim, 0, 0, r * 0.56, 0.018, { z: 0.028 })),
    ];
  }),
  kite: held(Hold.shield, [0, 0.02, 0.05], (t) => {
    const w = 0.18 + 0.008 * t;
    return [
      box(cloth, 0, 0.1, w, 0.09, 0.025, undefined, 0.07),
      blade(cloth, 0, 0.04, 0, -0.34 - 0.02 * t, w, 0),
      taper(trim, 0, 0.17, 0, -0.26, 0.015, 0.008, { z: 0.026 }),
      taper(trim, -w * 0.8, 0.05, w * 0.8, 0.05, 0.015, 0.015, { z: 0.026 }),
      ...from(t, 1, ring(metal, 0, 0.05, 0.055, 0.016, { z: 0.028 })),
      ...from(t, 2, taper(metal, w - 0.03, 0.16, w + 0.07, 0.27, 0.032, 0.003, { mirror: true })),
      ...from(t, 3, taper(cloth, 0, -0.34, 0.07, -0.5, 0.012, 0.008), ball(trim, 0.07, -0.5, 0.028)),
      ...from(t, 4, taper(metal, 0, 0.18, 0, 0.34, 0.036, 0.003)),
    ];
  }),
  tower: held(Hold.shield, [0, 0.04, 0.05], (t) => {
    const h = 0.27 + 0.016 * t;
    return [
      box(cloth, 0, 0, 0.17, h, 0.028),
      box(iron, 0, h * 0.55, 0.18, 0.022, 0.036),
      box(iron, 0, -h * 0.55, 0.18, 0.022, 0.036),
      ...from(t, 1, ball(trim, 0.12, h * 0.55, 0.026, { mirror: true, z: 0.035 })),
      ...from(t, 2, box(cloth, 0.12, h + 0.04, 0.045, 0.045, 0.028, { mirror: true })),
      ...from(t, 3, box(trim, 0, 0, 0.022, h * 0.55, 0.036)),
      ...from(
        t,
        4,
        box(cloth, 0, h + 0.05, 0.035, 0.06, 0.028),
        taper(iron, 0.14, -h, 0.14, -h - 0.1, 0.028, 0.004, { mirror: true }),
      ),
    ];
  }),
  palette: held(Hold.shield, [0, -0.04, 0.05], (t) => [
    disc(wood, 0, 0, 0.22 + 0.008 * t, 0.022),
    ball(ink, 0.1, -0.07, 0.045, { z: 0.012 }),
    ball(cloth, -0.11, 0.07, 0.044, { z: 0.024 }),
    ball(trim, 0.01, 0.13, 0.044, { z: 0.024 }),
    ...from(t, 1, ball(glow, 0.12, 0.07, 0.04, { z: 0.024 })),
    ...from(t, 2, taper(wood, -0.18, -0.2, 0.18, -0.16, 0.016), blade(ink, 0.18, -0.16, 0.3, -0.147, 0.03, 0)),
    ...from(t, 3, ring(metal, 0, 0, 0.23 + 0.008 * t, 0.018)),
    ...from(t, 4, disc(wood, -0.19, -0.13, 0.09, 0.022), ball(cloth, -0.2, -0.14, 0.032, { z: 0.024 })),
  ]),
  orb: held(Hold.float, [0, 0.15, 0], (t) => [
    ball(glow, 0, 0, 0.085 + 0.007 * t),
    ring(trim, 0, 0, 0.12 + 0.006 * t, 0.015),
    ...from(t, 1, ball(trim, 0, -0.15, 0.032)),
    ...from(t, 2, arc(metal, 0, 0, 0.17, 0.016, -HALF, 1.1)),
    ...from(t, 3, taper(trim, 0.14, 0, 0.23, 0, 0.022, 0.003, { mirror: true })),
    ...from(t, 4, ball(glow, 0.16, 0.13, 0.03, { mirror: true }), taper(trim, 0, 0.14, 0, 0.26, 0.022, 0.003)),
  ]),
  inkpot: held(Hold.float, [0, 0.16, 0], (t) => [
    box(cloth, 0, -0.02, 0.09 + 0.006 * t, 0.075, 0.075, undefined, 0.035),
    taper(cloth, 0, 0.05, 0, 0.1, 0.04),
    box(wood, 0, 0.13, 0.034, 0.024, 0.034),
    box(paper, 0, -0.02, 0.05, 0.035, 0.082),
    ...from(t, 1, ball(ink, 0.12, -0.11, 0.028)),
    ...from(t, 2, ring(trim, 0, 0.09, 0.045, 0.014)),
    ...from(t, 3, taper(paper, 0.02, 0.12, 0.13, 0.28, 0.01, 0.034)),
    ...from(t, 4, ball(glow, -0.14, 0.09, 0.034), ball(glow, -0.09, 0.19, 0.022)),
  ]),
  // A squat well that hangs open at the Glossator's side, a drop of ink rising out of it.
  inkwell: held(Hold.float, [0, 0.19, 0], (t) => [
    cone(deep, 0, -0.05, 0.12 + 0.006 * t, 0.085, 0.07),
    ring(metal, 0, 0.03, 0.07 + 0.004 * t, 0.018),
    ball(ink, 0, 0.035, 0.055),
    ball(ink, 0, 0.13 + 0.008 * t, 0.032 + 0.003 * t),
    box(paper, 0, -0.06, 0.042, 0.03, 0.125),
    ...from(t, 1, ring(trim, 0, -0.12, 0.115, 0.014)),
    ...from(t, 2, arc(metal, 0.11, -0.04, 0.06, 0.014, 0, 1.4)),
    ...from(t, 3, taper(wood, -0.02, 0.04, -0.14, 0.27, 0.014, 0.009), blade(paper, -0.11, 0.21, -0.19, 0.38, 0.04, 0)),
    ...from(t, 4, ball(glow, 0.07, 0.24, 0.026), ball(glow, 0.14, 0.15, 0.019)),
  ]),
  sketchbook: held(Hold.float, [0, 0.19, 0], (t) => [
    box(cloth, 0, 0, 0.1 + 0.007 * t, 0.13 + 0.006 * t, 0.035),
    box(paper, 0.012, 0, 0.095, 0.118, 0.045),
    box(cloth, -0.014, 0, 0.095, 0.128, 0.022, { z: 0.032 }),
    ...from(t, 1, box(leather, 0.03, 0, 0.015, 0.14, 0.055)),
    ...from(t, 2, box(trim, 0.09, 0.115, 0.025, 0.025, 0.056)),
    ...from(t, 3, taper(trim, -0.05, -0.12, -0.07, -0.25, 0.018, 0.008)),
    ...from(t, 4, ring(glow, -0.02, 0, 0.055, 0.014, { z: 0.058 })),
  ]),
  quiver: held(Hold.back, [0.02, 0.06, -0.09], (t) => [
    taper(cloth, -0.06, -0.26, 0.07, 0.2, 0.062, 0.075),
    ring(leather, 0.07, 0.2, 0.062, 0.018),
    taper(wood, 0.06, 0.2, 0.09, 0.36, 0.012),
    blade(trim, 0.085, 0.31, 0.11, 0.42, 0.036, 0.008),
    ...from(t, 1, taper(wood, 0.03, 0.2, 0.01, 0.34, 0.012), blade(trim, 0.015, 0.3, -0.01, 0.41, 0.036, 0.008)),
    ...from(t, 2, taper(wood, 0.09, 0.2, 0.18, 0.31, 0.012), blade(trim, 0.15, 0.27, 0.23, 0.37, 0.036, 0.008)),
    ...from(t, 3, ring(trim, -0.03, -0.13, 0.068, 0.018)),
    ...from(t, 4, ball(glow, -0.07, -0.31, 0.042)),
  ]),
  tube: held(Hold.back, [0.02, 0.02, -0.09], (t) => [
    taper(cloth, -0.12, -0.24, 0.12, 0.24 + 0.01 * t, 0.062),
    ball(leather, -0.12, -0.24, 0.072),
    ball(leather, 0.12, 0.24 + 0.01 * t, 0.072),
    taper(paper, 0.13, 0.27, 0.17, 0.37, 0.034),
    ...from(t, 1, ring(trim, -0.04, -0.08, 0.066, 0.018)),
    ...from(t, 2, taper(paper, 0.08, 0.27, 0.07, 0.4, 0.028)),
    ...from(t, 3, ring(trim, 0.05, 0.1, 0.066, 0.018)),
    ...from(t, 4, taper(leather, 0.15, 0.2, 0.2, -0.02, 0.014), ball(glow, 0.2, -0.04, 0.034)),
  ]),
  hood: held(Hold.head, [0, 0.4, 0.14], (t) => [
    dome(cloth, 0, 0.01, 0.405, 0.035, -0.17, 0.17),
    ...from(t, 1, arc(trim, 0, 0.0, 0.34, 0.022, HALF, 1.75, { z: 0.22 })),
    ...from(t, 2, taper(cloth, 0, 0.34, -0.02, 0.56, 0.11, 0.012, { z: -0.14 })),
    ...from(t, 3, ball(trim, 0.26, -0.2, 0.042, { mirror: true, z: 0.24 })),
    ...from(t, 4, taper(cloth, 0.3, 0.18, 0.49, 0.38, 0.07, 0.006, { mirror: true })),
  ]),
  cap: held(Hold.head, [0, 0.38, 0.2], (t) => [
    dome(cloth, 0, 0.02, 0.392, 0.03, 0.1, 9),
    box(leather, 0, 0.14, 0.19, 0.024, 0.09, { z: 0.38 }),
    ball(trim, 0, 0.42, 0.04),
    ...from(t, 1, cone(trim, 0, 0.15, 0.4, 0.385, 0.026)),
    ...from(t, 2, blade(cloth, 0.37, 0.12, 0.43, -0.14, 0.075, 0.03, { mirror: true })),
    ...from(t, 3, blade(paper, 0.25, 0.26, 0.45, 0.55, 0.045, 0)),
    ...from(t, 4, ball(glow, 0, 0.25, 0.045, { z: 0.34 })),
  ]),
  helm: held(Hold.head, [0, 0.3, 0.33], (t) => [
    dome(metal, 0, 0.01, 0.405, 0.035, -0.13, 0.19),
    taper(trim, 0, 0.38, 0, 0.5 + 0.015 * t, 0.034, 0.02),
    blade(metal, 0, 0.2, 0, -0.04, 0.032, 0.016, { z: 0.38 }),
    ...from(t, 1, cone(iron, 0, 0.2, 0.42, 0.4, 0.024)),
    ...from(t, 2, blade(metal, 0.34, -0.06, 0.26, -0.28, 0.07, 0.02, { mirror: true, z: 0.16 })),
    ...from(t, 3, taper(paper, 0.34, 0.2, 0.55, 0.44, 0.055, 0.004, { mirror: true })),
    ...from(t, 4, arc(trim, 0, 0.5, 0.13, 0.034, HALF, 1.4)),
  ]),
  hat: held(Hold.head, [0.2, 0.36, 0.27], (t) => {
    // At most the brim of the reference's townsfolk hats: wider hides the figure from above.
    const brim = 0.45 + 0.017 * t;
    return [
      cone(cloth, 0, 0.2, brim, brim * 0.9, 0.02),
      cone(cloth, 0, 0.34, 0.33, 0.2, 0.12 + 0.016 * t),
      cone(leather, 0, 0.25, 0.345, 0.33, 0.028),
      ...from(t, 1, ball(trim, 0.2, 0.26, 0.045, { z: 0.27 })),
      ...from(t, 2, blade(paper, 0.24, 0.28, 0.48, 0.58, 0.05, 0)),
      ...from(t, 3, taper(leather, 0.4, 0.18, 0.34, -0.18, 0.012, 0.012, { mirror: true })),
      ...from(t, 4, cone(trim, 0, 0.5 + 0.016 * t, 0.1, 0.01, 0.07)),
    ];
  }),
  circlet: held(Hold.head, [0, 0.2, 0.38], (t) => [
    cone(trim, 0, 0.18, 0.4, 0.392, 0.024),
    ball(glow, 0, 0.19, 0.042, { z: 0.39 }),
    taper(cloth, 0.15, 0.2, 0.19, 0.3, 0.022, 0.003, { mirror: true, z: 0.34 }),
    ...from(t, 1, taper(cloth, 0.32, 0.2, 0.4, 0.31, 0.024, 0.003, { mirror: true, z: 0.2 })),
    ...from(t, 2, taper(trim, 0, 0.21, 0, 0.38, 0.026, 0.003, { z: 0.38 })),
    ...from(t, 3, blade(cloth, 0.39, 0.18, 0.57, 0.36, 0.05, 0, { mirror: true })),
    ...from(t, 4, ball(glow, 0.19, 0.31, 0.028, { mirror: true, z: 0.34 }), cone(trim, 0, 0.11, 0.402, 0.4, 0.016)),
  ]),
  jerkin: held(Hold.chest, [0, 0.0, 0.2], (t) => [
    cone(cloth, 0, 0.13, 0.17, 0.13, 0.03),
    blade(cloth, 0.08, 0.12, 0.03, -0.1, 0.036, 0.014, { mirror: true, z: 0.165 }),
    cone(leather, 0, -0.17, 0.19, 0.18, 0.028),
    ...from(t, 1, box(trim, 0, -0.17, 0.034, 0.032, 0.02, { z: 0.19 })),
    ...from(t, 2, ball(cloth, 0.19, 0.08, 0.075, { mirror: true })),
    ...from(t, 3, blade(cloth, 0.1, -0.2, 0.16, -0.34, 0.06, 0.04, { mirror: true, z: 0.16 })),
    ...from(t, 4, taper(metal, 0.22, 0.12, 0.34, 0.21, 0.034, 0.003, { mirror: true })),
  ]),
  robe: held(Hold.chest, [0, 0.02, 0.19], (t) => [
    cone(cloth, 0, -0.28, 0.28 + 0.01 * t, 0.17, 0.15),
    cone(cloth, 0, 0.12, 0.18, 0.12, 0.034),
    cone(trim, 0, -0.15, 0.19, 0.185, 0.026),
    ...from(t, 1, cone(trim, 0, -0.42, 0.292 + 0.01 * t, 0.278 + 0.01 * t, 0.022)),
    ...from(t, 2, cone(cloth, 0, 0.07, 0.27, 0.15, 0.045)),
    ...from(t, 3, blade(trim, 0.06, 0.1, 0.1, -0.34, 0.03, 0.042, { mirror: true, z: 0.22 })),
    ...from(t, 4, taper(cloth, 0.18, 0.1, 0.33, 0.28, 0.06, 0.006, { mirror: true, z: -0.05 })),
  ]),
  smock: held(Hold.chest, [-0.07, 0.03, 0.2], (t) => [
    cone(cloth, 0, -0.14, 0.23 + 0.006 * t, 0.17, 0.17),
    box(deep, 0.07, -0.14, 0.055, 0.048, 0.018, { z: 0.205 }),
    taper(wood, 0.08, -0.12, 0.11, 0.0, 0.013, 0.013, { z: 0.21 }),
    ...from(t, 1, cone(paper, 0, 0.1, 0.19, 0.12, 0.03)),
    ...from(t, 2, ball(trim, -0.09, -0.19, 0.04, { z: 0.19 }), ball(glow, -0.02, -0.25, 0.03, { z: 0.21 })),
    ...from(t, 3, taper(trim, 0.0, 0.1, -0.13, -0.18, 0.026, 0.018, { z: 0.2 })),
    ...from(t, 4, taper(cloth, 0.16, 0.12, 0.28, -0.04, 0.062, 0.05, { mirror: true })),
  ]),
  mail: held(Hold.chest, [0, 0.0, 0.21], (t) => [
    cone(metal, 0, -0.09, 0.205, 0.17, 0.19),
    cone(cloth, 0, -0.02, 0.2, 0.19, 0.02),
    cone(cloth, 0, -0.14, 0.215, 0.205, 0.02),
    ...from(t, 1, ball(metal, 0.2, 0.09, 0.075, { mirror: true })),
    ...from(t, 2, blade(cloth, 0.06, -0.27, 0.08, -0.38, 0.055, 0, { mirror: true, z: 0.19 })),
    ...from(t, 3, cone(trim, 0, 0.12, 0.17, 0.14, 0.032)),
    ...from(
      t,
      4,
      taper(cloth, 0.2, 0.13, 0.33, 0.26, 0.045, 0.003, { mirror: true }),
      ball(glow, 0, 0.02, 0.036, { z: 0.21 }),
    ),
  ]),
  plate: held(Hold.chest, [0, 0.02, 0.21], (t) => [
    ball(cloth, 0, -0.01, 0.185, { z: 0.03 }, 0.165),
    ball(cloth, 0.21, 0.09, 0.095 + 0.006 * t, { mirror: true }),
    cone(iron, 0, 0.13, 0.17, 0.13, 0.032),
    ...from(t, 1, cone(iron, 0, -0.17, 0.2, 0.19, 0.028)),
    ...from(t, 2, taper(deep, 0, 0.1, 0, -0.14, 0.018, 0.018, { z: 0.195 })),
    ...from(t, 3, taper(cloth, 0.24, 0.14, 0.38, 0.28, 0.048, 0.003, { mirror: true })),
    ...from(
      t,
      4,
      blade(cloth, 0.09, -0.18, 0.15, -0.36, 0.07, 0.03, { mirror: true, z: 0.17 }),
      ball(glow, 0, 0.0, 0.04, { z: 0.2 }),
    ),
  ]),
  plating: held(Hold.chest, [0, -0.12, 0.2], (t) => [
    box(cloth, 0, -0.03, 0.17, 0.15, 0.17, undefined, 0.07),
    ball(glow, 0, 0.02, 0.052, { z: 0.17 }),
    box(iron, 0.2, 0.09, 0.07, 0.05, 0.08, { mirror: true }),
    ...from(t, 1, ring(metal, 0, 0.02, 0.08, 0.016, { z: 0.18 })),
    ...from(t, 2, taper(metal, 0.24, 0.12, 0.28, 0.28, 0.03, 0.022, { mirror: true, z: -0.05 })),
    ...from(t, 3, box(glow, 0.11, -0.12, 0.016, 0.06, 0.02, { mirror: true, z: 0.17 })),
    ...from(t, 4, blade(iron, 0.24, 0.1, 0.44, 0.16, 0.05, 0, { mirror: true })),
  ]),
  gloves: held(Hold.hands, [0, 0.02, 0.085], (t) => [
    ball(cloth, 0, -0.012, 0.083),
    taper(cloth, -0.06, -0.005, -0.11, -0.055, 0.032, 0.026),
    cone(cloth, 0, 0.082, 0.07, 0.092 + 0.003 * t, 0.04),
    ...from(t, 1, cone(trim, 0, 0.1, 0.094, 0.098, 0.012)),
    ...from(t, 2, ball(metal, 0, -0.01, 0.026, { z: 0.08 })),
    ...from(t, 3, blade(cloth, 0.06, 0.09, 0.14, 0.17, 0.034, 0)),
    ...from(t, 4, taper(metal, 0.03, -0.04, 0.07, -0.11, 0.018, 0.003)),
  ]),
  wraps: held(Hold.hands, [0, 0.03, 0.085], (t) => [
    ball(cloth, 0, -0.01, 0.081),
    taper(cloth, -0.06, -0.005, -0.1, -0.05, 0.028, 0.022),
    cone(paper, 0, 0.065, 0.078, 0.08, 0.018),
    cone(cloth, 0, 0.105, 0.075, 0.076, 0.016),
    ...from(t, 1, taper(cloth, 0.07, 0.07, 0.15, -0.04, 0.016, 0.01)),
    ...from(t, 2, cone(trim, 0, 0.14, 0.073, 0.074, 0.015)),
    ...from(t, 3, ball(glow, 0, 0.005, 0.026, { z: 0.08 })),
    ...from(t, 4, taper(trim, 0.07, 0.12, 0.17, 0.2, 0.018, 0.004)),
  ]),
  gauntlets: held(Hold.hands, [0, 0.02, 0.1], (t) => [
    ball(cloth, 0, -0.012, 0.092),
    taper(iron, -0.065, 0.0, -0.125, -0.055, 0.036, 0.028),
    cone(cloth, 0, 0.09, 0.08, 0.12 + 0.005 * t, 0.045),
    ...from(t, 1, cone(iron, 0, 0.135, 0.122 + 0.005 * t, 0.128 + 0.005 * t, 0.014)),
    ...from(t, 2, ball(metal, 0.03, -0.045, 0.028, { z: 0.075 }), ball(metal, -0.04, -0.045, 0.028, { z: 0.075 })),
    ...from(t, 3, taper(metal, 0.09, 0.11, 0.19, 0.19, 0.028, 0.003)),
    ...from(t, 4, ball(glow, 0, 0.07, 0.03, { z: 0.1 }), taper(metal, 0, -0.07, 0, -0.14, 0.024, 0.003)),
  ]),
  breeches: held(Hold.legs, [0, 0.03, 0.095], (t) => [
    cone(cloth, 0, -0.01, 0.07, 0.1, 0.13),
    box(deep, 0, -0.02, 0.042, 0.042, 0.016, { z: 0.08 }),
    cone(leather, 0, 0.125, 0.103, 0.104, 0.016),
    ...from(t, 1, cone(leather, 0, -0.085, 0.09, 0.09, 0.018)),
    ...from(t, 2, ball(trim, 0.09, 0.06, 0.028)),
    ...from(t, 3, ball(metal, 0, 0.03, 0.04, { z: 0.09 }, 0.026)),
    ...from(t, 4, blade(cloth, 0.07, 0.07, 0.17, -0.05, 0.045, 0)),
  ]),
  greaves: held(Hold.legs, [0, -0.02, 0.1], (t) => [
    cone(cloth, 0, -0.02, 0.085, 0.095, 0.1),
    ball(metal, 0, 0.1, 0.052, { z: 0.06 }, 0.04),
    ...from(t, 1, cone(iron, 0, -0.1, 0.098, 0.096, 0.018)),
    ...from(t, 2, taper(metal, 0, 0.12, 0, 0.21, 0.03, 0.003, { z: 0.06 })),
    ...from(t, 3, taper(trim, 0, 0.06, 0, -0.1, 0.015, 0.015, { z: 0.092 })),
    ...from(t, 4, blade(metal, 0.08, 0.08, 0.18, 0.15, 0.036, 0)),
  ]),
  kilt: held(Hold.hips, [0, -0.01, 0.23], (t) => [
    cone(cloth, 0, 0, 0.26 + 0.008 * t, 0.17, 0.095),
    cone(leather, 0, 0.1, 0.178, 0.17, 0.024),
    taper(deep, 0.1, 0.07, 0.14, -0.08, 0.012, 0.012, { mirror: true, z: 0.2 }),
    ...from(t, 1, taper(deep, 0, 0.07, 0, -0.08, 0.012, 0.012, { z: 0.23 })),
    ...from(t, 2, cone(trim, 0, -0.08, 0.268 + 0.008 * t, 0.256 + 0.008 * t, 0.018)),
    ...from(t, 3, ball(trim, 0.15, 0.1, 0.038, { z: 0.11 })),
    ...from(t, 4, blade(cloth, 0.2, -0.05, 0.3, -0.21, 0.07, 0, { mirror: true, z: 0.08 })),
  ]),
  boots: held(Hold.feet, [0.09, 0.12, 0.02], (t) => [
    taper(cloth, 0, 0.0, 0, 0.13 + 0.008 * t, 0.078, 0.082),
    ball(cloth, 0, -0.012, 0.076, { z: 0.065 }, 0.095),
    cone(deep, 0, 0.145 + 0.008 * t, 0.088, 0.096, 0.024),
    ...from(t, 1, box(trim, 0, 0.07, 0.03, 0.025, 0.018, { z: 0.082 })),
    ...from(t, 2, cone(trim, 0, -0.045, 0.092, 0.09, 0.012)),
    ...from(t, 3, blade(paper, 0.075, 0.1, 0.19, 0.2, 0.036, 0)),
    ...from(t, 4, taper(metal, 0, 0.17, 0, 0.26, 0.032, 0.003, { z: 0.07 })),
  ]),
  sandals: held(Hold.feet, [0.06, 0.1, 0.07], (t) => [
    box(leather, 0, -0.05, 0.085, 0.02, 0.13, { z: 0.035 }),
    taper(cloth, 0.07, -0.035, 0, 0.035, 0.018, 0.018, { mirror: true, z: 0.08 }),
    cone(cloth, 0, 0.04, 0.073, 0.073, 0.018),
    ...from(t, 1, cone(cloth, 0, 0.11, 0.074, 0.074, 0.016)),
    ...from(t, 2, ball(trim, 0, 0.035, 0.028, { z: 0.085 })),
    ...from(t, 3, taper(cloth, 0.06, 0.12, 0.13, 0.03, 0.014, 0.01)),
    ...from(t, 4, blade(trim, 0.075, 0.05, 0.19, 0.16, 0.036, 0)),
  ]),
  sabatons: held(Hold.feet, [0.09, 0.1, 0.02], (t) => [
    cone(cloth, 0, 0.05, 0.082, 0.092, 0.09 + 0.006 * t),
    ball(cloth, 0, -0.015, 0.082, { z: 0.07 }, 0.11),
    taper(metal, 0, -0.02, 0, 0.0, 0.052, 0.012, { z: 0.17 }),
    ...from(t, 1, cone(iron, 0, 0.145 + 0.006 * t, 0.098, 0.1, 0.018)),
    ...from(t, 2, ball(metal, 0, 0.15, 0.036, { z: 0.085 })),
    ...from(t, 3, cone(trim, 0, 0.04, 0.098, 0.096, 0.012)),
    ...from(t, 4, taper(metal, 0.07, 0.09, 0.18, 0.17, 0.03, 0.003)),
  ]),
  pendant: held(Hold.trinket, [0, 0.17, 0.02], (t) => [
    arc(metal, 0, 0.13, 0.15, 0.012, -HALF, 1.9),
    disc(trim, 0, -0.07, 0.07 + 0.006 * t, 0.025),
    ball(glow, 0, -0.07, 0.032, { z: 0.025 }),
    ...from(t, 1, ball(trim, 0, -0.17, 0.026)),
    ...from(t, 2, ring(metal, 0, -0.07, 0.1, 0.012)),
    ...from(t, 3, ball(glow, 0.12, 0.03, 0.026, { mirror: true })),
    ...from(t, 4, blade(trim, 0.07, -0.07, 0.19, -0.13, 0.036, 0, { mirror: true })),
  ]),
  locket: held(Hold.trinket, [0, 0.17, 0.03], (t) => [
    arc(metal, 0, 0.13, 0.15, 0.012, -HALF, 1.9),
    ball(cloth, 0, -0.08, 0.095 + 0.005 * t, undefined, 0.05),
    box(ink, 0, -0.08, 0.005, 0.08, 0.052),
    ...from(t, 1, ball(trim, 0, 0.025, 0.026)),
    ...from(t, 2, ring(trim, 0, -0.08, 0.105 + 0.005 * t, 0.012)),
    ...from(t, 3, blade(cloth, 0.07, -0.02, 0.19, 0.04, 0.04, 0, { mirror: true })),
    ...from(t, 4, taper(trim, 0, -0.19, 0, -0.28, 0.026, 0.004), ball(glow, 0, -0.08, 0.028, { z: 0.055 })),
  ]),
  charm: held(Hold.trinket, [0, 0.19, 0.02], (t) => [
    arc(leather, 0, 0.14, 0.14, 0.012, -HALF, 1.9),
    fan(cloth, 0, -0.09, 0.055 + 0.004 * t, 0.055 + 0.004 * t, HALF, 1.7),
    taper(paper, 0, -0.09, 0, -0.18, 0.034, 0.042),
    ...from(t, 1, ball(paper, 0.04, -0.04, 0.018, { z: 0.02 }), ball(paper, -0.05, -0.07, 0.015, { z: 0.02 })),
    ...from(t, 2, fan(cloth, 0.11, -0.16, 0.034, 0.034, HALF, 1.7), taper(paper, 0.11, -0.16, 0.09, -0.2, 0.018)),
    ...from(t, 3, ball(glow, -0.11, -0.19, 0.026), ball(glow, -0.14, -0.1, 0.018)),
    ...from(t, 4, ring(trim, 0, -0.1, 0.17, 0.012)),
  ]),
  band: held(Hold.trinket, [0, 0.16, 0.02], (t) => [
    ring(metal, 0, -0.03, 0.11, 0.024 + 0.002 * t),
    ball(glow, 0, 0.09, 0.044 + 0.005 * t),
    ...from(t, 1, ball(trim, 0.06, 0.075, 0.025, { mirror: true })),
    ...from(t, 2, ring(trim, 0, -0.03, 0.155, 0.01)),
    ...from(t, 3, taper(trim, 0, 0.11, 0, 0.2, 0.024, 0.003)),
    ...from(t, 4, taper(trim, 0.13, -0.03, 0.22, -0.03, 0.022, 0.003, { mirror: true })),
  ]),
  signet: held(Hold.trinket, [0, 0.19, 0.02], (t) => [
    ring(cloth, 0, -0.06, 0.11, 0.034),
    box(trim, 0, 0.07, 0.07 + 0.006 * t, 0.045 + 0.004 * t, 0.045),
    blade(ink, 0, 0.04, 0, 0.11, 0.022, 0, { z: 0.047 }),
    ...from(t, 1, ball(trim, 0.09, 0.025, 0.026, { mirror: true })),
    ...from(t, 2, box(metal, 0, 0.13 + 0.006 * t, 0.045, 0.015, 0.03)),
    ...from(t, 3, ball(glow, 0, 0.17 + 0.006 * t, 0.03)),
    ...from(t, 4, blade(trim, 0.11, -0.06, 0.2, 0.03, 0.036, 0, { mirror: true })),
  ]),
  // brushwild-online: the Tamer's (docs/content/variety.md). A short rawhide lash: a wrapped grip and the coiled
  // thong; better tiers braid it, cap it and add a cracker.
  lash: held(Hold.hand, [0, 0.12, 0.03], (t) => [
    taper(wood, 0, -0.1, 0, 0.18, 0.03, 0.022),
    taper(leather, 0, -0.1, 0, 0.02, 0.036),
    arc(leather, 0.09, 0.24, 0.09, 0.014, 0, 2.6),
    arc(leather, 0.08, 0.27, 0.07 + 0.006 * t, 0.012, 0.4, 2.4),
    taper(leather, 0.17, 0.25, 0.26, 0.04 - 0.02 * t, 0.01, 0.004),
    ...from(t, 1, ring(trim, 0, 0.12, 0.034, 0.01)),
    ...from(t, 2, ball(trim, 0, -0.12, 0.032)),
    ...from(t, 3, arc(cloth, 0.08, 0.27, 0.05, 0.01, 0.8, 2.2)),
    ...from(t, 4, blade(glow, 0.26, 0.04 - 0.08, 0.31, -0.08, 0.026, 0)),
  ]),
  whistle: held(Hold.trinket, [0, 0.16, 0.02], (t) => [
    taper(paper, -0.12, -0.03, 0.12, 0.03, 0.04, 0.032),
    box(ink, -0.02, 0.025, 0.022, 0.012, 0.01, { z: 0.035 }),
    arc(leather, -0.13, 0.08, 0.1, 0.01, HALF, 1.4),
    ...from(t, 1, ring(trim, 0.1, 0.025, 0.036, 0.01)),
    ...from(t, 2, ball(paper, -0.15, -0.035, 0.03)),
    ...from(t, 3, taper(trim, 0.02, 0.06, 0.08, 0.12, 0.01, 0.004)),
    ...from(t, 4, ball(glow, 0.15, 0.035, 0.024)),
  ]),
  // brushwild-online: mounts (issue 211). Never drawn on a figure (no mount model yet): folded paper figurines for
  // the icon and the drop. A paper horse, an ink stag, a quill bird; better tiers add a saddle, a mane and a glow.
  steed: held(Hold.trinket, [0.02, 0.1, 0.02], (t) => [
    blade(paper, -0.12, 0.02, 0.12, 0.04, 0.09, 0.08),
    taper(paper, 0.1, 0.05, 0.18, 0.18, 0.035, 0.03),
    blade(paper, 0.16, 0.2, 0.25, 0.15, 0.05, 0.02),
    taper(paper, -0.09, -0.02, -0.11, -0.16, 0.022),
    taper(paper, -0.04, -0.02, -0.05, -0.16, 0.022),
    taper(paper, 0.05, -0.02, 0.06, -0.16, 0.022),
    taper(paper, 0.1, -0.02, 0.12, -0.16, 0.022),
    taper(ink, -0.12, 0.04, -0.2, -0.04, 0.016, 0.006),
    ...from(t, 1, box(leather, 0, 0.08, 0.05, 0.02)),
    ...from(t, 2, taper(ink, 0.12, 0.18, 0.08, 0.1, 0.014, 0.006)),
    ...from(t, 3, box(trim, 0, 0.06, 0.06, 0.012)),
    ...from(t, 4, ball(glow, 0.2, 0.2, 0.022)),
  ]),
  stag: held(Hold.trinket, [0.02, 0.1, 0.02], (t) => [
    blade(deep, -0.12, 0.02, 0.11, 0.04, 0.085, 0.075),
    taper(deep, 0.09, 0.05, 0.15, 0.17, 0.03, 0.026),
    blade(deep, 0.14, 0.18, 0.22, 0.15, 0.042, 0.016),
    taper(deep, -0.09, -0.02, -0.1, -0.17, 0.018),
    taper(deep, -0.04, -0.02, -0.05, -0.17, 0.018),
    taper(deep, 0.05, -0.02, 0.06, -0.17, 0.018),
    taper(deep, 0.09, -0.02, 0.1, -0.17, 0.018),
    taper(ink, 0.15, 0.21, 0.1, 0.33, 0.012, 0.006),
    taper(ink, 0.16, 0.21, 0.22, 0.33, 0.012, 0.006),
    ...from(t, 1, taper(ink, 0.12, 0.27, 0.07, 0.29, 0.01, 0.004)),
    ...from(t, 2, taper(ink, 0.2, 0.28, 0.26, 0.29, 0.01, 0.004)),
    ...from(t, 3, box(trim, 0, 0.08, 0.05, 0.015)),
    ...from(t, 4, ball(glow, 0.16, 0.34, 0.02)),
  ]),
  quillbird: held(Hold.trinket, [0, 0.12, 0.02], (t) => [
    ball(paper, 0, 0.02, 0.1, undefined, 0.06),
    ball(paper, 0.11, 0.1, 0.05),
    blade(trim, 0.15, 0.1, 0.22, 0.08, 0.025, 0),
    blade(paper, -0.04, 0.06, -0.2, 0.2, 0.09, 0.02),
    blade(ink, -0.08, 0.0, -0.26, -0.04, 0.05, 0.01),
    taper(trim, 0.0, -0.08, -0.02, -0.17, 0.012),
    taper(trim, 0.04, -0.08, 0.05, -0.17, 0.012),
    ...from(t, 1, blade(ink, -0.06, 0.1, -0.16, 0.26, 0.03, 0)),
    ...from(t, 2, taper(ink, 0.1, 0.14, 0.06, 0.22, 0.01, 0.004)),
    ...from(t, 3, blade(paper, 0.02, 0.06, 0.12, 0.24, 0.06, 0.01)),
    ...from(t, 4, ball(glow, 0.12, 0.12, 0.016)),
  ]),
};
