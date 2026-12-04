// The Great Beast's marks as icons (docs/content/skill-effects.md §4.11), by content key: they take their place among
// skill-icons.ts's own. Drawn in a 40 by 40 box, in the same pen frame: heavy shapes in dark brown and amber.
const BROWN = '#57300f';
const AMBER = '#e89417';
const PAPER = '#f1ebdc';
const INK = '#623c1e';

/** A great paw: its pad and four toes, about (20, 24). */
const PAW =
  'M11 29c0-7 4-11 9-11s9 4 9 11c0 5-5 5-9 3-4 2-9 2-9-3zM4 19a3.6 4.6 0 1 0 7.2 0 3.6 4.6 0 1 0-7.2 0zM11 10a3.8 5 0 1 0 7.6 0 3.8 5 0 1 0-7.6 0zM21.4 10a3.8 5 0 1 0 7.6 0 3.8 5 0 1 0-7.6 0zM28.8 19a3.6 4.6 0 1 0 7.2 0 3.6 4.6 0 1 0-7.2 0z';

export const BEAST_ICONS: Record<string, (c: string) => string> = {
  // A lowered head with a curled horn, charging, three gouges behind it.
  ram: () =>
    `<path d="M2 15h10M3 23h9M2 31h13" stroke="${AMBER}" stroke-width="3.8"/><path d="M15 12c8-8 19-5 22 5l1 13c-4 7-13 8-17 2-7-4-10-13-6-20z" fill="${BROWN}" stroke="${INK}" stroke-width="1.4"/><path d="M23 13c10-3 16 7 10 13-5 4-10-1-7-5 2-2 4 0 3 1" stroke="${AMBER}" stroke-width="3.8"/><circle cx="21" cy="27" r="2" fill="${PAPER}" stroke="none"/>`,
  // Two half-rings that face each other, and a blow from above split between them.
  back_to_back: () =>
    `<path d="M8 15c8 5 8 17 0 22M32 15c-8 5-8 17 0 22" stroke="${INK}" stroke-width="7.4"/><path d="M8 15c8 5 8 17 0 22M32 15c-8 5-8 17 0 22" stroke="${AMBER}" stroke-width="4.8"/><path d="M20 2v10M20 12L9 12M20 12h11" stroke="${BROWN}" stroke-width="3.6"/><path d="M12 7l-6 5 6 4M28 7l6 5-6 4" stroke="${BROWN}" stroke-width="2.8"/><path d="M15 28c3-4 7 4 10 0" stroke="${BROWN}" stroke-width="2.6"/>`,
  // One life between two: a heart, one half whole and amber, the other burst into ink, and a pale line between.
  great_beast: () =>
    `<path d="M21 11c5-8 17-5 16 5-1 8-9 14-16 20z" fill="${AMBER}" stroke="${INK}" stroke-width="1.4"/><path d="M18 11c-3-5-9-6-12-2l3 4-7 3 6 4-4 6 7-1-1 7 6-3 2 7z" fill="${BROWN}" stroke="${INK}" stroke-width="1"/><circle cx="4" cy="6" r="2.4" fill="${BROWN}" stroke="none"/><circle cx="6" cy="34" r="2" fill="${BROWN}" stroke="none"/><path d="M8 20c7-7 13 8 22-2" stroke="${PAPER}" stroke-width="3.2"/><circle cx="30" cy="18" r="2.8" fill="${PAPER}" stroke="${INK}" stroke-width="1"/>`,
  // The branch: a great beast's head beside a small hero's, shoulder to shoulder.
  branch_great_beast: (c) =>
    `<path d="M17 36c-2-6-3-11-1-17l-1-13 9 6h5l9-6-2 13c3 6 2 11-1 17z" fill="${c}" stroke="${INK}" stroke-width="1.6"/><path d="M22 22l3 2M34 22l-3 2" stroke="${BROWN}" stroke-width="2.6"/><path d="M23 29h10l-5 6z" fill="${BROWN}" stroke="none"/><circle cx="9" cy="21" r="5" fill="${BROWN}" stroke="${INK}" stroke-width="1.2"/><path d="M2 36c0-6 3-9 7-9s7 3 7 9z" fill="${BROWN}" stroke="${INK}" stroke-width="1.2"/>`,
  // Two places changed: heavy arrows that pass each other.
  scamper: () =>
    `<path d="M6 17c3-11 18-13 25-5" stroke="${AMBER}" stroke-width="4.6"/><path d="M35 5l-1 13-11-4z" fill="${AMBER}" stroke="${INK}" stroke-width="1.2"/><path d="M34 23c-3 11-18 13-25 5" stroke="${BROWN}" stroke-width="4.6"/><path d="M5 35l1-13 11 4z" fill="${BROWN}" stroke="${INK}" stroke-width="1.2"/>`,
  // The beast drawn over: a thick charcoal stick on a looping line, and a cross that mends.
  redraw: () =>
    `<path d="M4 30c8-14 18-12 14-3-3 7-12 3-6-3 6-5 14 9 24 5" stroke="${BROWN}" stroke-width="3"/><path d="M18 20L30 5l7 6-12 15-8 3z" fill="${BROWN}" stroke="${INK}" stroke-width="1.2"/><path d="M11 3v13M4.5 9.5h13" stroke="${INK}" stroke-width="6.4"/><path d="M11 3v13M4.5 9.5h13" stroke="${AMBER}" stroke-width="4"/>`,
  // Three heavy strokes torn down the page.
  bold_strokes: () =>
    `<path d="M17 3C15 17 11 27 2 36c11-5 20-17 15-33zM29 3c-2 15-7 26-16 34 12-6 22-18 16-34zM37 9c-2 11-5 20-13 27 12-5 18-15 13-27z" fill="${AMBER}" stroke="${BROWN}" stroke-width="1.8"/>`,
  // A paw drawn as large as the page, in a burst.
  great_sketch: () =>
    `<path d="M3 5l5 5M37 5l-5 5M2 31l6-2M38 31l-6-2M20 39v-4" stroke="${AMBER}" stroke-width="3.2"/><path d="${PAW}" fill="${BROWN}" stroke="${AMBER}" stroke-width="2"/>`,
};
