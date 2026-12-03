// The Glossator's branches as icons (docs/content/skill-effects.md §4.10), by content key: they take their place among
// skill-icons.ts's own. Drawn in a 40 by 40 box, in the same pen frame; `c` is the pencil of the row's element. The Red-Pen's
// are bright red: nibstroke, rubric and circle show their correction sign large (two slashes, a solid drop, a hollow ring).
// The Sketch-Guard's are graphite and blueprint blue: a ruled line, a soldier drawn small, an eraser.
const SK_BLUE = '#4a74ad';
const SK_GRAPHITE = '#55524e';
const SK_PINK = '#d7b9b9';
const SK_INK = '#623c1e';

export const GLOSS_ICONS: Record<string, (c: string) => string> = {
  nibstroke: () =>
    `<path d="M9 34L26 6" stroke="#d64634" stroke-width="4.2"/><path d="M16 34L33 6" stroke="#d64634" stroke-width="4.2"/><path d="M8 35L25 7M15 35L32 7" stroke="#623c1e" stroke-width="0.9"/>`,
  rubric: () =>
    `<path d="M20 5c-7 9-12 16-12 22a12 12 0 0 0 24 0c0-6-5-13-12-22z" fill="#d64634"/><path d="M20 5c-7 9-12 16-12 22a12 12 0 0 0 24 0c0-6-5-13-12-22z" stroke="#623c1e" stroke-width="1"/><path d="M13 26a7 7 0 0 0 5 7" stroke="#f1ebdc" stroke-width="2.2"/>`,
  circle: () =>
    `<path d="M29 9A14 14 0 1 0 34 22" stroke="#d64634" stroke-width="4" fill="none"/><path d="M27 4L31 10" stroke="#d64634" stroke-width="3.4"/><path d="M29 9A14 14 0 1 0 34 22" stroke="#623c1e" stroke-width="0.9" fill="none"/>`,
  redline: () =>
    `<path d="M3 31C10 22 14 36 21 26S31 14 37 9" stroke="#d64634" stroke-width="3.4" fill="none" stroke-linecap="round"/><path d="M3 31C10 22 14 36 21 26S31 14 37 9" stroke="#623c1e" stroke-width="0.9" fill="none"/><circle cx="3" cy="31" r="2.4" fill="#d64634"/><circle cx="37" cy="9" r="2.4" fill="#d64634"/>`,
  hand_back: (c) =>
    `<path d="M3 20h17" stroke="${c}" stroke-width="2.6" stroke-dasharray="5 3"/><path d="M19 11l10 9-10 9" stroke="#d64634" stroke-width="3.4" fill="none"/><rect x="27" y="27" width="10" height="9" fill="#d64634"/><rect x="27" y="27" width="10" height="9" fill="none" stroke="#623c1e" stroke-width="1"/>`,
  redpen: (c) =>
    `<path d="M7 33L27 13l5 5L12 38z" fill="${c}"/><path d="M7 33L27 13l5 5L12 38z" stroke="#623c1e" stroke-width="1"/><path d="M27 13l4-6 5 5-6 4z" fill="#d64634"/><circle cx="33" cy="30" r="5.5" stroke="#d64634" stroke-width="2.6" fill="none"/>`,
  overwrite: () =>
    `<path d="M6 8h22v26H6z" fill="#f1ebdc"/><path d="M10 14h14M10 20h14M10 26h10" stroke="#623c1e" stroke-width="1.2"/><path d="M14 34L34 8M34 34L14 8" stroke="#d64634" stroke-width="3.2"/>`,
  red_strict: () =>
    `<path d="M5 31L31 5l4 4L9 35z" fill="#f1ebdc" stroke="#623c1e" stroke-width="1.2"/><path d="M12 28l4 4M18 22l4 4M24 16l4 4" stroke="#d64634" stroke-width="2.6"/>`,
  red_inkwell: () =>
    `<path d="M11 16h18v16c0 3-18 3-18 0z" fill="#d64634"/><path d="M14 16V9h12v7" fill="none" stroke="#623c1e" stroke-width="1.4"/><path d="M29 20c4 0 4 8 0 8" fill="none" stroke="#623c1e" stroke-width="1.4"/>`,
  // The branch: a sheet with the three signs in red, the cut's slashes and the drop and ring beside them.
  branch_red_pen: (c) =>
    `<path d="M6 6h28v28H6z" fill="#f1ebdc"/><path d="M11 12l4 14M16 12l4 14" stroke="${c}" stroke-width="2.4"/><path d="M27 24c-3 3-4 5-4 6a4 4 0 0 0 8 0c0-1-1-3-4-6z" fill="#d64634"/><path d="M26 13a5 5 0 1 0 5 5" stroke="#d64634" stroke-width="2.4" fill="none"/>`,
  // A ruled line the soldiers snap to: the two soldiers standing on it, a few ticks on the line.
  form_up: (c) =>
    `<path d="M3 31H37" stroke="${SK_BLUE}" stroke-width="3"/><path d="M7 28v6M11 28v3M15 28v6M19 28v3M23 28v6M27 28v3M31 28v6M35 28v3" stroke="${SK_GRAPHITE}" stroke-width="1.2"/><circle cx="12" cy="16" r="3.4" fill="${c}"/><path d="M12 19.5v8M12 22l-4 4M12 22l4 4M12 27.5l-3 3.5M12 27.5l3 3.5" stroke="${c}" stroke-width="2.2"/><circle cx="28" cy="16" r="3.4" fill="${c}"/><path d="M28 19.5v8M28 22l-4 4M28 22l4 4M28 27.5l-3 3.5M28 27.5l3 3.5" stroke="${c}" stroke-width="2.2"/><path d="M20 4v10" stroke="${SK_BLUE}" stroke-width="1.4" stroke-dasharray="2 2"/>`,
  // An eraser over a soldier half rubbed out: its head and one arm gone under the block.
  rub_out: (c) =>
    `<circle cx="12" cy="15" r="3.2" fill="${c}"/><path d="M12 18.5v9M12 21l-4 4M12 21l4 4M12 27.5l-3.5 5M12 27.5l3.5 5" stroke="${c}" stroke-width="2.2"/><path d="M4 36H22" stroke="${SK_GRAPHITE}" stroke-width="1.6" stroke-dasharray="3 2"/><path d="M18 7l13 11-7 8-13-11z" fill="${SK_PINK}" stroke="${SK_INK}" stroke-width="1.1"/><path d="M27 16l6 5-3.5 4-6-5z" fill="${SK_BLUE}"/>`,
  // A soldier drawn twice: the old lines under the new, faint and dashed.
  pentimento: (c) =>
    `<g stroke="${SK_GRAPHITE}" stroke-width="1.3" fill="none" opacity="0.55" stroke-dasharray="3 2"><circle cx="17" cy="13" r="3.4"/><path d="M17 16.5v10M17 19l-4 4M17 19l4 4M17 26.5l-3 6M17 26.5l3 6"/></g><circle cx="23" cy="12" r="3.4" fill="${c}"/><path d="M23 15.5v10M23 18l-4 4M23 18l4 4M23 25.5l-3 6M23 25.5l3 6" stroke="${c}" stroke-width="2.2"/>`,
  // A thick stroke of graphite with a blue core: the soldiers hold more ink.
  guard_thick_ink: () =>
    `<path d="M7 33L33 7" stroke="${SK_GRAPHITE}" stroke-width="9" stroke-linecap="round"/><path d="M7 33L33 7" stroke="${SK_BLUE}" stroke-width="2.4"/><path d="M5 37h6M29 3h6" stroke="${SK_INK}" stroke-width="1.2"/>`,
  // An eraser in motion: the block with three speed lines behind it.
  guard_fast_erase: () =>
    `<path d="M14 14l12 9-6 7-12-9z" fill="${SK_PINK}" stroke="${SK_INK}" stroke-width="1.1"/><path d="M20 20l6 5-4 4-6-5z" fill="${SK_BLUE}"/><path d="M4 15h7M3 22h6M5 29h7" stroke="${SK_BLUE}" stroke-width="2.2"/>`,
  // The branch: a soldier behind a ruler, its ticks along the edge.
  branch_sketch_guard: (c) =>
    `<path d="M4 34L34 6" stroke="${SK_BLUE}" stroke-width="3.4"/><path d="M8 30l3-3M13 25l3-3M18 20l3-3M23 15l3-3M28 10l3-3" stroke="${SK_GRAPHITE}" stroke-width="1.4"/><circle cx="23" cy="19" r="3.6" fill="${c}"/><path d="M23 23v8l-4 6M23 23v8l4 6M23 26l-4 3M23 26l4 3" stroke="${c}" stroke-width="2.4"/>`,
};

/** The pencil each branch's icon is filled with. */
export const GLOSS_BRANCH_COLORS: Record<string, string> = {
  branch_red_pen: '#d64634',
  branch_sketch_guard: '#4a74ad',
};
