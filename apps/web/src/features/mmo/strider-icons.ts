// The icons of the Strider's branches (docs/content/skill-effects.md §4.13), merged into skill-icons.ts' own. Each
// branch has a shape and a colour family: the Needle a dark steel needle and mustard thread, the Wind-Bow folded paper
// and long pale teal strokes, the Bramble dark green thorns and violet venom. Rows are named by their content key.
const PAPER = '#f1ebdc';
const STEEL = '#4b5566';
const THREAD = '#d9a422';
const TEAL = '#8fd0c4';
const VINE = '#3d6b44';
const VENOM = '#8a4fae';

/** A needle from `(6, 34)` to its eye up right. */
const NEEDLE = `<path d="M4 36L28 12c2-5 6-8 8-7s-1 6-6 8z" fill="${STEEL}"/><path d="M29 11l3-3" stroke="${PAPER}" stroke-width="1.8"/>`;
/** A long open stroke of air that curls at its end. */
const air = (d: string): string =>
  `<path d="${d}" stroke="${TEAL}" stroke-width="4"/><path d="${d}" stroke-width="1"/>`;
/** A drop of venom with its pencil edge. */
const drop = (x: number, y: number, s: number): string =>
  `<path d="M${x} ${y}c${3 * s} ${4 * s} ${5 * s} ${6 * s} ${5 * s} ${9 * s}a${5 * s} ${5 * s} 0 0 1-${10 * s} 0c0-${3 * s} ${2 * s}-${5 * s} ${5 * s}-${9 * s}z" fill="${VENOM}"/>`;
/** A vine with thorns on both sides along `d`; `thorns` are small filled triangles. */
const vine = (d: string, thorns: string): string =>
  `<path d="${d}" stroke="${VINE}" stroke-width="4"/><path d="${d}" stroke-width="1"/><path d="${thorns}" fill="${VINE}"/>`;

export const STRIDER_ICONS: Record<string, () => string> = {
  // The Needle: a needle's stroke through a foe, the mustard thread behind it.
  thread_through: () =>
    `<circle cx="21" cy="20" r="9" stroke-dasharray="4 3"/><path d="M4 36c-3-8 8-6 7-12" stroke="${THREAD}" stroke-width="3"/>${NEEDLE}`,
  // Weak Spot: the mustard seam in a plate of steel, three stitches across it.
  nightwalker: () =>
    `<path d="M20 4l13 5v11c0 8-5 13-13 16-8-3-13-8-13-16V9z" fill="${STEEL}"/><path d="M24 7l-9 26" stroke="${THREAD}" stroke-width="4.6"/><path d="M18 12l10 3M14 20l11 3M12 28l9 3" stroke="${PAPER}" stroke-width="2"/>`,
  needle_patience: () =>
    `<path d="M4 20c9-12 23-12 32 0-9 12-23 12-32 0z" fill="${PAPER}"/><circle cx="20" cy="20" r="6" fill="${THREAD}"/><path d="M20 15v10" stroke="${STEEL}" stroke-width="2.4"/><path d="M8 34h5M18 36h5M28 34h5" stroke="${THREAD}" stroke-width="2.4"/>`,
  needle_seam: () =>
    `<path d="M8 6c6 6 18 4 24 0v28c-6-4-18-6-24 0z" fill="${PAPER}"/><path d="M20 6v28" stroke="${STEEL}" stroke-width="2"/><path d="M14 11l12 4M14 19l12 4M14 27l12 4" stroke="${THREAD}" stroke-width="3.4"/>`,
  branch_needle: () =>
    `${NEEDLE}<path d="M31 9c7 6 4 17-6 14s-18 1-15 8 14 6 24 3" stroke="${THREAD}" stroke-width="2.8"/>`,
  // The Wind-Bow: an arrow creased like folded paper, and the dotted way it unfolds back along.
  folded_arrow: () =>
    `<path d="M5 33C7 12 21 5 34 13" stroke-dasharray="1.5 4" stroke-width="2.6"/><path d="M10 31l8-5 4 3 6-8-2-4 12-4-4 12-3-3-6 9-4-3-8 7z" fill="${PAPER}"/><path d="M18 26l10-9M22 29l-4-3M28 21l-2-4" stroke-width="1.1"/><path d="M38 13l-7-1 3 6z" fill="${TEAL}"/>`,
  // Run the Wind: a boot, and three strokes curling off it.
  run_wind: () =>
    `<path d="M22 8h10v14c4 1 6 4 6 8H21c-3 0-3-4-1-6l2-3z" fill="${PAPER}"/><path d="M21 34h17" stroke-width="2.4"/>${air('M18 12C10 12 4 11 5 7s7-2 5 1')}${air('M17 21C11 21 3 22 3 18')}${air('M17 30c-7 0-13 1-13 5s7 3 6 0')}`,
  // Precision: a mark that waits, an arrow of paper held on it.
  precision: () =>
    `<circle cx="23" cy="17" r="12" stroke="${TEAL}" stroke-width="3.4"/><circle cx="23" cy="17" r="5" stroke-width="1.4"/><path d="M4 36l17-17" stroke-width="2.4"/><path d="M25 15l-10 3 7 7z" fill="${PAPER}"/><path d="M4 36v-7M4 36h7M9 31v-6M9 31h6" stroke-width="1.4"/>`,
  wind_stride: () =>
    `<path d="M20 6h9v15c4 1 7 4 7 8H19c-3 0-3-4-1-6l2-3z" fill="${PAPER}"/>${air('M16 14H4')}${air('M15 23H7')}<path d="M10 36h26" stroke-width="2"/><path d="M28 36l-6-3v6z" fill="${TEAL}"/>`,
  wind_draw: () =>
    `<path d="M22 4c14 8 14 24 0 32" stroke="${TEAL}" stroke-width="4.4"/><path d="M22 4c14 8 14 24 0 32M22 4L10 20l12 16" stroke-width="1.2"/><path d="M5 20h31M36 20l-6-4M36 20l-6 4" stroke-width="2.2"/>`,
  branch_wind_bow: () =>
    `${air('M3 13h20c9 0 9-10 2-9s-4 8 1 6')}${air('M3 22h27c9 0 9 11 1 11s-5-8 1-6')}${air('M6 31h12c6 0 5 7 1 6')}<path d="M22 17l14 0M36 17l-5-4M36 17l-5 4" stroke-width="1.8"/>`,
  // The Bramble: a taut hatched cord from stake to stake, thorns on it.
  trip_cord: () =>
    `<path d="M5 19l5 1-2 17H4zM35 5l3 1-3 17-4-1z" fill="#b08054"/><path d="M8 25L33 12" stroke="${VINE}" stroke-width="3.6"/><path d="M8 25L33 12" stroke-width="1"/><path d="M13 22l-2-6 6 3zM21 19l3 6-7-2zM27 15l-2-6 6 3z" fill="${VINE}"/><path d="M3 38h8M29 25h9" stroke-width="1.4"/>`,
  // Dead End: brambles inked shut round a trap.
  dead_end: () =>
    `${vine('M20 4c11 0 17 8 16 17s-8 15-17 15S4 29 4 20 9 5 18 4', 'M30 7l7-2-3 7zM36 28l1 8-6-4zM9 33l-7 1 3-7zM6 11L5 3l7 4z')}<path d="M12 22l4-4 4 4 4-4 4 4-8 7z" fill="${PAPER}"/><circle cx="20" cy="13" r="3" fill="${VENOM}"/>`,
  // Venomous: a drop that waits inside a thorn.
  venomous: () =>
    `${drop(20, 6, 1.7)}<path d="M12 22c2 4 5 6 9 6" stroke="${PAPER}" stroke-width="2"/>${vine('M4 29c7 10 25 10 32 0', 'M8 32l-6 5 8 0zM20 36l-2 5 6-3zM31 33l7 5-9-1z')}`,
  bramble_coat: () =>
    `<path d="M6 26l6-8 5 7 4-8 5 8 4-7 5 9z" fill="${PAPER}"/><path d="M4 28h32" stroke-width="2.6"/>${vine('M5 34c8-4 20 5 30-1', 'M12 33l-1-6 5 4zM25 35l2 5 3-6z')}<path d="M20 4v8M16 8l4 4 4-4" stroke="${VENOM}" stroke-width="2.6"/>`,
  bramble_dose: () =>
    `${drop(15, 5, 1.5)}${drop(29, 18, 1.1)}<path d="M29 4v10M24 9h10" stroke="${VINE}" stroke-width="3"/>`,
  branch_bramble: () =>
    `${vine('M7 37C3 24 17 24 18 17S9 7 17 4M33 37C37 22 22 25 23 14c1-6 7-8 11-6', 'M8 29l-6-3 8-2zM15 23l7 3-2-7zM13 9L6 8l6-5zM31 29l7-4-8-1zM24 19l-7-3 7-4zM30 7l1-6 4 6z')}${drop(20, 27, 0.9)}`,
};
