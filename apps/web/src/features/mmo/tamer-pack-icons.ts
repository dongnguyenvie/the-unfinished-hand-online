// The Pack's marks as icons (docs/content/skill-effects.md §4.11), by content key: they take their place among
// skill-icons.ts's own. Drawn in a 40 by 40 box, in the same pen frame; `c` is the pencil of the row's element. Grass
// green and paw prints: the whistle's arrows fanning, three paws on one life bar, a margin crowded with prints.
const PK_GREEN = '#5a8c22';
const PK_LIGHT = '#9ec244';
const PK_PAPER = '#f1ebdc';
const PK_INK = '#623c1e';
const PK_RED = '#d64634';

/** A paw print about 18 wide at scale 1, toes up, its middle at (x, y), turned `rot` degrees. */
const pkPaw = (x: number, y: number, scale: number, rot: number, fill: string): string =>
  `<g transform="translate(${x} ${y}) rotate(${rot}) scale(${scale})" fill="${fill}" stroke="${PK_INK}" stroke-width="${(1 / scale).toFixed(2)}"><path d="M0 -1C4 -1 7.5 4 6.5 6.5C5.5 9.5 2 7 0 7S-5.5 9.5-6.5 6.5C-7.5 4-4-1 0-1z"/><ellipse cx="-7.2" cy="-2.2" rx="2.1" ry="2.8"/><ellipse cx="-2.7" cy="-6.2" rx="2.2" ry="3"/><ellipse cx="2.7" cy="-6.2" rx="2.2" ry="3"/><ellipse cx="7.2" cy="-2.2" rx="2.1" ry="2.8"/></g>`;

export const PACK_ICONS: Record<string, (c: string) => string> = {
  // Three arrows fanning out from the whistle.
  fan_out: () =>
    `<path d="M17 28C16 22 14 18 10 14M20 27V11M23 28c1-6 3-10 7-14" stroke-width="6.4"/><path d="M17 28C16 22 14 18 10 14M20 27V11M23 28c1-6 3-10 7-14" stroke="${PK_GREEN}" stroke-width="3.6"/><path d="M20 3l6 10H14zM4 7l12 2-8 9zM36 7l-12 2 8 9z" fill="${PK_LIGHT}" stroke-width="1.6"/><circle cx="20" cy="32" r="5.5" fill="${PK_LIGHT}"/><path d="M25 31h8v4h-9" fill="${PK_LIGHT}"/><circle cx="20" cy="32" r="1.6" fill="${PK_INK}"/>`,
  // One life bar under the whole pack: a leader and two more, all tied to it.
  pack_leader: () =>
    `<path d="M8 27v4M20 23v8M32 27v4" stroke="${PK_INK}" stroke-width="1.6"/>${pkPaw(20, 13, 1.05, 0, PK_GREEN)}${pkPaw(7, 23, 0.5, -20, PK_LIGHT)}${pkPaw(33, 23, 0.5, 20, PK_LIGHT)}<rect x="3" y="30" width="34" height="7" rx="1.5" fill="${PK_PAPER}"/><rect x="4.5" y="31.5" width="23" height="4" fill="${PK_RED}"/>`,
  // The margin of a page crowded with prints.
  crowded_margin: () =>
    `<path d="M5 4h30v32H5z" fill="${PK_PAPER}"/><path d="M14 4v32" stroke="${PK_RED}" stroke-width="1.6"/><path d="M7 11h4M7 18h4M7 25h4" stroke-width="1.2"/>${pkPaw(23, 11, 0.55, -25, PK_GREEN)}${pkPaw(31, 20, 0.5, 30, PK_LIGHT)}${pkPaw(20, 24, 0.6, 15, PK_GREEN)}${pkPaw(30, 33, 0.55, -15, PK_GREEN)}${pkPaw(10, 33, 0.42, -30, PK_LIGHT)}`,
  // The branch: three paws trotting together, with their quick strokes.
  branch_pack: (c) =>
    `<path d="M3 20l7-4M5 37l6-3M31 36l6-5M14 7l5-4" stroke="${PK_LIGHT}" stroke-width="2.4"/>${pkPaw(13, 26, 0.95, 18, c)}${pkPaw(29, 28, 0.68, 42, PK_LIGHT)}${pkPaw(26, 11, 0.82, 30, c)}`,
};
