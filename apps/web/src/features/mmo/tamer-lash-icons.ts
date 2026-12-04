// The Lead-Lash's marks as icons (docs/content/skill-effects.md §4.11), by content key: they take their place among
// skill-icons.ts's own. Drawn in a 40 by 40 box, in the same pen frame; `c` is the pencil of the row's element. Pewter
// and rust with brown ink: a slip knot, scribbled eyes, chevrons on a cord, five cords from one knot, a hand in a loop.
const PEWTER = '#70788a';
const RUST = '#b84d17';
const INK = '#623c1e';
const PAPER = '#f1ebdc';
const RED = '#d64634';

/** A rope: a broad stroke of `color` with a thin ink line along its middle. */
const rope = (d: string, color: string, wide = 4.6): string =>
  `<path d="${d}" stroke="${INK}" stroke-width="${wide + 2}"/><path d="${d}" stroke="${color}" stroke-width="${wide}"/>`;

export const LASH_ICONS: Record<string, (c: string) => string> = {
  // A slip knot: the open loop, the wraps of the knot and the cord it ends.
  the_lead: () =>
    `${rope('M4 36C8 30 12 31 17 25', PEWTER, 4)}${rope('M18 24C12 17 14 6 24 5s15 8 11 15-12 8-17 4', RUST)}<path d="M13 24l8 8M16 21l8 8" stroke="${INK}" stroke-width="3"/>`,
  // Two scribbled eyes under slanting brows, and a jagged stroke running off to another.
  set_them_on: () =>
    `<ellipse cx="11" cy="15" rx="8" ry="6.5" fill="${PAPER}" stroke-width="1.3"/><ellipse cx="29" cy="15" rx="8" ry="6.5" fill="${PAPER}" stroke-width="1.3"/><path d="M11 15c2-1 2 3-1 2s-2-5 2-5 5 6 0 7-8-3-5-7M29 15c-2-1-2 3 1 2s2-5-2-5-5 6 0 7 8-3 5-7" stroke="${RED}" stroke-width="1.8"/><path d="M3 4l15 6M37 4l-15 6" stroke-width="3"/>${rope('M4 33l7-6 6 8 7-8 6 5', RUST, 2.8)}<path d="M27 25l10 8-12 5z" fill="${RUST}" stroke-width="1.3"/>`,
  // Chevrons hurrying up a taut cord to the hook at its end, and the dust under the leap.
  reel_in: () =>
    `<path d="M3 37L31 9" stroke="${PEWTER}" stroke-width="3.4"/><path d="M30 10c3-8 10-4 7 2-2 3-6 3-7 1" stroke="${INK}" stroke-width="2.4"/><path d="M6 21l12-1-1 12M15 12l12-1-1 12" stroke="${INK}" stroke-width="6"/><path d="M6 21l12-1-1 12M15 12l12-1-1 12" stroke="${RUST}" stroke-width="3.6"/><path d="M21 37c3-6 7-6 8-2 2-3 6-2 7 2" stroke-width="1.8"/>`,
  // Five cords fanned from one knot in the hand, each with its hook.
  the_string: () =>
    `<path d="M20 30L4 13M20 30L11 5M20 30V3M20 30l9-25M20 30l16-17" stroke="${RUST}" stroke-width="2.8"/><circle cx="4" cy="12" r="2.6" fill="${PEWTER}" stroke-width="1.2"/><circle cx="11" cy="5" r="2.6" fill="${PEWTER}" stroke-width="1.2"/><circle cx="20" cy="4" r="2.6" fill="${PEWTER}" stroke-width="1.2"/><circle cx="29" cy="5" r="2.6" fill="${PEWTER}" stroke-width="1.2"/><circle cx="36" cy="12" r="2.6" fill="${PEWTER}" stroke-width="1.2"/><circle cx="20" cy="30" r="7" fill="${PEWTER}"/><path d="M15 27l10 5M15 32l8-8" stroke-width="1.5"/><path d="M16 36l-3 3M24 36l3 3" stroke-width="2.2"/>`,
  // A hand with the lead wound round its wrist, held fast.
  bonded_hand: () =>
    `<path d="M12 38V27L6 19c-1-4 3-5 5-2l3 4V8c0-4 5-4 5 0v9-12c0-4 5-4 5 0v12-10c0-4 5-4 5 0v13-7c0-4 5-3 5 0v14c0 5-3 7-5 9v2z" fill="${PAPER}" stroke-width="1.8"/>${rope('M8 30c8 4 18 4 27-1', RUST, 3.4)}${rope('M10 35c8 3 15 3 22 0', PEWTER, 2.6)}<circle cx="33" cy="30" r="3.6" fill="${RUST}" stroke-width="1.3"/>`,
  // A sketched moth: ragged pewter wings, feelers, and smudge under it.
  sketch_moth: () =>
    `<path d="M20 17C15 6 3 5 4 13c0 6 7 8 12 8-8 1-10 11-4 12 4 1 7-4 8-9 1 5 4 10 8 9 6-1 4-11-4-12 5 0 12-2 12-8 1-8-11-7-16 4z" fill="${PEWTER}" stroke-width="1.5"/><path d="M20 15v16" stroke-width="3.4"/><path d="M19 14l-5-9M21 14l5-9" stroke-width="1.4"/><path d="M8 12l5 3M32 12l-5 3M13 28l3-3M27 28l-3-3" stroke="${PAPER}" stroke-width="1.8"/><path d="M8 38h6M18 37h8M30 38h3" stroke="${PEWTER}" stroke-width="1.8"/>`,
  // The branch: a whip coiled on its handle, the tip cracking.
  branch_lead_lash: (c) =>
    `${rope('M12 29C4 22 8 8 20 8s16 13 8 19-17 1-14-6 12-7 12-1-6 4-4 1', c, 3.6)}<path d="M4 37l9-9" stroke="${INK}" stroke-width="7"/><path d="M4 37l9-9" stroke="${PEWTER}" stroke-width="4"/>${rope('M24 9c5-2 7-1 9-5', c, 2)}<path d="M35 8h4M34 12l3 3M29 3l-1-2" stroke="${RED}" stroke-width="2"/>`,
};
