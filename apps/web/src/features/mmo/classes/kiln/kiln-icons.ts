// The Kiln's icons: fired clay and crackled glaze. Named by content key. Each is terracotta bricks or a crazed pale
// glaze outlined in burnt clay, so the branch reads apart from plain fire's flames and the Warden's charcoal.
import { type IconSet, PAPER, PEN, RED } from '../../icon-ink';

const CLAY = '#cc6a37';
const PALE = '#f4bd7d';
const BURNT = '#6a2c17';
const GLOW = '#ffd466';

/** A fired brick with a glowing seam, its top left at (x, y). */
const brick = (x: number, y: number, wide: number, tall: number, fill: string = CLAY): string =>
  `<path d="M${x} ${y}h${wide}v${tall}h-${wide}z" fill="${fill}" stroke="${BURNT}" stroke-width="1.6"/><path d="M${x + 1.5} ${y + tall * 0.55}l${wide * 0.35}-1.5 ${wide * 0.3} 2 ${wide * 0.25}-1.5" stroke="${GLOW}" stroke-width="1.3" fill="none"/>`;

/** The crazing of a glaze along `d`. */
const craze = (d: string, wide: number): string =>
  `<path d="${d}" stroke="${BURNT}" stroke-width="${wide}" fill="none" stroke-linejoin="round"/>`;

/** A shard of glaze at (x, y), turned `turn` degrees, `s` of its full size. */
const shard = (x: number, y: number, turn: number, s: number): string =>
  `<path transform="translate(${x} ${y}) rotate(${turn}) scale(${s})" d="M-8 3C-4-6 4-6 8 1L1 0z" fill="${PALE}" stroke="${BURNT}" stroke-width="${1.5 / s}"/>`;

/** The kiln's mouth: an arch with its foot at y 36, filled with `fill`. */
const arch = (fill: string): string =>
  `<path d="M6 36V19C6 8 12 4 20 4s14 4 14 15v17z" fill="${fill}" stroke="${BURNT}" stroke-width="2"/>`;

export const KILN_ICONS: IconSet = {
  // The crazed pot of glaze that stands round a body, a seam already lit, a shard come off.
  crackle_glaze: () =>
    `<path d="M20 4c9 0 15 9 15 19 0 9-6 14-15 14S5 32 5 23C5 13 11 4 20 4z" fill="${PALE}" stroke="${BURNT}" stroke-width="2.4"/>${craze('M7 17l8 4 2 8-9 3M15 21l9-5-2-10M24 16l10 6M17 29l10-1 4 6M27 28l-3 8', 1.5)}<path d="M17 29l-2 7M24 16l3 12" stroke="${GLOW}" stroke-width="2.4"/><path d="M10 15c2-4 5-7 8-8" stroke="${PAPER}" stroke-width="2.6" fill="none"/>${shard(34, 7, 40, 0.75)}`,
  // Key passive, White-Hot: the mouth of the kiln burning white, and the strokes that say twice as fast.
  conflagration: () =>
    `${arch(CLAY)}<path d="M11 36V20c0-7 4-10 9-10s9 3 9 10v16z" fill="${GLOW}" stroke="${BURNT}" stroke-width="1.6"/><path d="M15 36V23c0-4 2-6 5-6s5 2 5 6v13z" fill="${PAPER}" stroke="none"/><path d="M14 22l6 5-6 5M21 22l6 5-6 5" stroke="${RED}" stroke-width="2.4" fill="none"/><path d="M20 4v6M9 9l4 4M31 9l-4 4M6 22h5M29 22h5" stroke="${BURNT}" stroke-width="1.4"/>`,
  // Kiln Draft: the air drawn quick out of the mouth.
  kiln_draft: (c) =>
    `<path d="M22 36V20c0-8 3-12 8-12s8 4 8 12v16z" fill="${CLAY}" stroke="${BURNT}" stroke-width="1.8"/><path d="M26 36V22c0-4 2-6 4-6s4 2 4 6v14z" fill="${GLOW}" stroke="${BURNT}" stroke-width="1.2"/><path d="M3 14h13c5 0 5-7 0-6M2 22h19M5 30h11c5 0 5 6 0 5" stroke="${c}" stroke-width="3.2" fill="none"/><path d="M3 14h13c5 0 5-7 0-6M2 22h19M5 30h11c5 0 5 6 0 5" stroke="${PEN}" stroke-width="1" fill="none"/>`,
  // Thick Ash: courses of brick laid thick, the glaze banked over them.
  kiln_ash: () =>
    `${brick(4, 28, 15, 8)}${brick(21, 28, 15, 8)}${brick(11, 19, 18, 8)}<path d="M5 20C7 9 13 4 20 4s13 5 15 16l-5-3-4-6-6-2-6 2-4 6z" fill="${PALE}" stroke="${BURNT}" stroke-width="1.8"/>${craze('M10 14l5 1 2-8M24 6l1 6 7 3', 1.3)}<circle cx="6" cy="24" r="1.6" fill="${PEN}"/><circle cx="34" cy="23" r="2" fill="${PEN}"/>`,
  // The branch: the shut door of the kiln, light under it.
  branch_kiln: () =>
    `${arch(CLAY)}<path d="M8 15l5 3M15 7l2 5M25 7l-2 5M32 15l-5 3M7 25h4M33 25h-4" stroke="${PAPER}" stroke-width="1.6"/><path d="M12 32V20c0-6 3-9 8-9s8 3 8 9v12z" fill="${BURNT}" stroke="${PEN}" stroke-width="1.4"/><path d="M12 21h16M12 27h16" stroke="${PEN}" stroke-width="2.6"/><path d="M16 13l3 8-3 6 4 5" stroke="${GLOW}" stroke-width="1.5" fill="none"/><path d="M12 34.500h16" stroke="${GLOW}" stroke-width="3.4"/><path d="M3 37h34" stroke="${BURNT}" stroke-width="2"/>`,
};
