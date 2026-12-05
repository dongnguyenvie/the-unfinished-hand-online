// The Storm-Nib's icons: iron pen nibs and the line between them. Named by content key. Every one has a dark iron nib and
// violet lightning, so the branch reads apart from the Kiln and the Frost-Ink at a glance.
import { type IconSet, PAPER, PEN, RED } from '../../icon-ink';

const IRON = '#4b4d60';
const VIOLET = '#9678be';
const PALE = '#cdbbe8';

/** A nib with its point at (x, y), turned `turn` degrees from straight down, `s` of the frame's full size. */
const nib = (x: number, y: number, turn: number, s: number): string =>
  `<g transform="translate(${x} ${y}) rotate(${turn}) scale(${s})"><path d="M0 0L-8-14-6-27H6L8-14z" fill="${IRON}" stroke="${PEN}" stroke-width="${1.6 / s}"/><path d="M-6-23H6" stroke="${PALE}" stroke-width="${1.4 / s}"/><path d="M0-1V-12" stroke="${PAPER}" stroke-width="${1.5 / s}"/><circle cx="0" cy="-14" r="2.4" fill="${PALE}" stroke="none"/></g>`;

/** Lightning along `d`: a violet stroke with a pale heart. */
const bolt = (d: string, wide: number): string =>
  `<path d="${d}" stroke="${VIOLET}" stroke-width="${wide}" fill="none" stroke-linejoin="miter"/><path d="${d}" stroke="${PAPER}" stroke-width="${wide * 0.32}" fill="none"/>`;

export const NIB_ICONS: IconSet = {
  // Stabbed into the page, the page torn and crackling round it.
  set_nib: () =>
    `<path d="M4 33h9M27 33h9M13 33l-4 5M27 33l5 4" stroke-width="1.6"/>${nib(20, 34, 12, 1.08)}${bolt('M4 22l7 3-3 3 8 4', 2.8)}<path d="M33 15l-4 6 5 1-4 7" stroke="${VIOLET}" stroke-width="2"/>`,
  // The ruled line and the hard beam along it.
  ruled_bolt: () =>
    `<path d="M3 29L27 5M13 37L37 13" stroke-width="1.2"/><path d="M8 24l3 3M13 19l3 3M18 14l3 3M23 9l3 3" stroke-width="1.2"/>${bolt('M12 28L37 3', 6)}${nib(14, 26, 45, 0.55)}<path d="M29 17l5 1M23 7l-1-4" stroke="${VIOLET}" stroke-width="1.8"/>`,
  // The lunge along sparks to a nib that stands.
  back_to_nib: () =>
    `<path d="M22 35h15" stroke-width="2"/>${nib(30, 35, 8, 0.82)}${bolt('M3 30l6-8 3 5 8-9', 3)}<path d="M13 14l8 3-3 8" stroke-width="2.6" fill="none"/><path d="M3 18h7M5 11h6" stroke="${VIOLET}" stroke-width="1.8"/>`,
  // Key passive: the triangle of the caster and two nibs, struck.
  livingstorm: () =>
    `<circle cx="20" cy="8" r="4.5" fill="${VIOLET}"/>${bolt('M20 10l-7 9 3 2-8 10', 3.2)}${bolt('M20 10l7 9-3 2 8 10', 3.2)}${bolt('M10 33l8-3 3 4 9-2', 3.2)}${nib(7, 38, 22, 0.52)}${nib(33, 38, -22, 0.52)}<path d="M9 8l4 1M31 8l-4 1M20 0v2" stroke="${RED}" stroke-width="1.8"/>`,
  // Rod Resonance: two nibs that answer each other.
  storm_circuit: () =>
    `${nib(9, 35, -8, 0.82)}${nib(31, 35, 8, 0.82)}${bolt('M11 15l7-5 4 8 7-5', 3.2)}<path d="M13 6c4-4 10-4 14 0M16 24c2 2 6 2 8 0" stroke="${VIOLET}" stroke-width="1.8" fill="none"/><path d="M3 37h12M25 37h12" stroke-width="1.6"/>`,
  // Grounded Nib: one nib, and the ground round it held.
  storm_ink: () =>
    `<ellipse cx="20" cy="32" rx="16" ry="6" stroke="${VIOLET}" stroke-width="2.6" fill="none"/><ellipse cx="20" cy="32" rx="8" ry="3" stroke-width="1.2" fill="none"/>${nib(20, 32, 0, 1)}<path d="M8 20l4 2M32 20l-4 2M9 12l4 4M31 12l-4 4" stroke="${VIOLET}" stroke-width="1.8"/>`,
  branch_nib: () =>
    `${nib(17, 37, 22, 1.2)}${bolt('M33 3l-8 13 7 1-9 17', 4.2)}<path d="M4 37h10M22 37h13" stroke="${VIOLET}" stroke-width="2"/>`,
};
