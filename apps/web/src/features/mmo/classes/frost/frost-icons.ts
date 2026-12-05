// Frost-Ink's icons: pale chalk lines and thin ice outlined in cold ink. Named by content key. Each is blue ice and
// straight ruled strokes, so the branch reads apart from the Storm-Nib's iron and violet and the Kiln's clay.
import { type IconSet, PAPER, PEN, RED } from '../../icon-ink';

const PALE = '#bfe0ee';
const FROST = '#7fbcd8';
const COLD = '#2f5878';

/** A chalk line along `d`: a broad pale stroke with a cold heart between two faint rims. */
const chalk = (d: string, wide: number): string =>
  `<path d="${d}" stroke="${FROST}" stroke-width="${wide}" fill="none"/><path d="${d}" stroke="${PALE}" stroke-width="${wide * 0.62}" stroke-dasharray="5 1" fill="none"/><path d="${d}" stroke="${PAPER}" stroke-width="${wide * 0.2}" stroke-dasharray="3 2" fill="none"/>`;

/** A shard of thin ice from (x, y), turned `turn` degrees from straight up, `s` of its full length of 12. */
const shard = (x: number, y: number, turn: number, s: number): string =>
  `<g transform="translate(${x} ${y}) rotate(${turn}) scale(${s})"><path d="M0 0L-3.5-5 0-12 3.5-5z" fill="${PALE}" stroke="${COLD}" stroke-width="${1.2 / s}"/><path d="M0-2V-9" stroke="${PAPER}" stroke-width="${1.1 / s}"/></g>`;

/** A crystal of six ruled arms with their barbs, about (x, y). */
const crystal = (x: number, y: number, s: number, wide: number): string => {
  const arm = 'M0 0V-14M0-8l-4-4M0-8l4-4';
  const arms = [0, 60, 120, 180, 240, 300].map((turn) => `<path d="${arm}" transform="rotate(${turn})"/>`).join('');
  return `<g transform="translate(${x} ${y}) scale(${s})" stroke="${COLD}" stroke-width="${wide / s}" fill="none">${arms}</g>`;
};

/** A hammer with an iced head, its middle at (x, y), turned `turn` degrees. */
const hammer = (x: number, y: number, turn: number, s: number): string =>
  `<g transform="translate(${x} ${y}) rotate(${turn}) scale(${s})"><path d="M-2.2 2H2.2L2 20H-2z" fill="${PEN}" stroke="${PEN}" stroke-width="${1 / s}"/><path d="M-11-8H11V3H-11z" fill="${FROST}" stroke="${COLD}" stroke-width="${1.6 / s}"/><path d="M11-8l6 5.500-6 5.500zM-11-8l-3 3v5l3 3" fill="${PALE}" stroke="${COLD}" stroke-width="${1.4 / s}"/><path d="M-8-5H7" stroke="${PAPER}" stroke-width="${1.8 / s}"/></g>`;

export const FROST_ICONS: IconSet = {
  // The line ruled across the page, its measure marked, and the chime of a crossing.
  frost_rule: () =>
    `${chalk('M3 33L37 13', 6)}<path d="M2 27L33 9M8 38L38 20" stroke="${COLD}" stroke-width="1"/><path d="M8 24l2 3M15 20l2 3M22 16l2 3M29 11l2 3" stroke="${COLD}" stroke-width="1.2"/>${shard(13, 27, -28, 0.8)}${shard(31, 27, 152, 0.7)}<path d="M22 2v10M17 7h10M19 4l6 6M25 4l-6 6" stroke="${COLD}" stroke-width="1.2"/><circle cx="22" cy="7" r="2" fill="${PAPER}" stroke="${COLD}" stroke-width="1"/>`,
  // The wide sweep and the frost-tipped head at the end of it.
  hammer_tap: () =>
    `<path d="M4 31C3 14 14 5 28 5" stroke="${FROST}" stroke-width="4" fill="none"/><path d="M9 33C9 20 17 12 27 11" stroke="${PALE}" stroke-width="2.4" fill="none"/>${hammer(25, 20, 38, 0.95)}${shard(6, 38, -40, 0.6)}<path d="M35 31l3 3M31 35v4M37 27h3" stroke="${COLD}" stroke-width="1.6"/>`,
  // Key passive, Permafrost: the great crystal, and under it the count of changes, one still to come.
  shatter: () =>
    `<circle cx="20" cy="16" r="14.5" fill="${PALE}" stroke="none"/>${crystal(20, 16, 1, 2.2)}<circle cx="20" cy="16" r="2.6" fill="${PAPER}" stroke="${COLD}" stroke-width="1.4"/><circle cx="9" cy="35" r="3.4" fill="${COLD}" stroke="${COLD}"/><circle cx="20" cy="36" r="3.4" fill="${COLD}" stroke="${COLD}"/><circle cx="31" cy="35" r="3.4" fill="${PAPER}" stroke="${COLD}" stroke-width="1.8"/>`,
  // Steady Hand's wait: a pendulum with a weight of ice that swings slowly.
  frost_pendulum: () =>
    `<path d="M10 4h20" stroke="${PEN}" stroke-width="2.2"/><path d="M20 4l7 21" stroke="${PEN}" stroke-width="1.6"/><path d="M27 23l6 8-6 7-6-7z" fill="${FROST}" stroke="${COLD}" stroke-width="1.6"/><path d="M27 27v7" stroke="${PAPER}" stroke-width="1.4"/><path d="M5 27c3 6 8 9 13 10" stroke="${COLD}" stroke-width="1.4" stroke-dasharray="3 3" fill="none"/><path d="M20 4l-7 21" stroke="${COLD}" stroke-width="1" stroke-dasharray="2 3"/>`,
  // Keen Edge: a long blade of ice into what drags its feet.
  frost_shard_edge: () =>
    `<path d="M36 3L22 27 12 30 15 19z" fill="${PALE}" stroke="${COLD}" stroke-width="1.8"/><path d="M33 7L15 28" stroke="${COLD}" stroke-width="1"/><path d="M30 11L22 19" stroke="${PAPER}" stroke-width="2"/>${shard(9, 25, -55, 0.7)}<path d="M4 34h14M9 38h17" stroke="${COLD}" stroke-width="1.8"/><path d="M27 28l4 5 5 1M31 33l-2 5" stroke="${RED}" stroke-width="1.6" fill="none"/>`,
  branch_frost: () =>
    `${crystal(20, 17, 1.12, 2.4)}<circle cx="20" cy="17" r="3" fill="${PALE}" stroke="${COLD}" stroke-width="1.4"/>${chalk('M3 37L37 30', 4.5)}`,
};
