// Skill bar and class card icons. Skills the reference had keep its drawings (../world/icons.ts); the glyphs below
// are brushwild-online's own, in the same pen frame. The strings are built when a screen or the bar is built.
import { content } from '@repo/contract';

import { ELEMENT_PENCIL, glyph, iconFrame } from '../world/icons';
import { FROST_ICONS } from './classes/frost/frost-icons';
import { GLOSS_BRANCH_COLORS, GLOSS_ICONS } from './classes/gloss/gloss-icons';
import { INK, PAPER, PEN, RED, type IconSet } from './icon-ink';
import { KILN_ICONS } from './classes/kiln/kiln-icons';
import { NIB_ICONS } from './classes/nib/nib-icons';
import { STRIDER_ICONS } from './classes/strider/strider-icons';
import { TAMER_BRANCH_COLORS, TAMER_ICONS } from './classes/tamer/tamer-icons';

const ELEMENTS = [
  ELEMENT_PENCIL.physical,
  ELEMENT_PENCIL.fire,
  ELEMENT_PENCIL.frost,
  ELEMENT_PENCIL.storm,
  ELEMENT_PENCIL.poison,
  ELEMENT_PENCIL.shadow,
] as const;

const OWN: IconSet = {
  // The Emberwright's branches.
  ...KILN_ICONS,
  ...FROST_ICONS,
  ...NIB_ICONS,
  // Warden
  brandblade: (c) =>
    `<path d="M9 31L28 9l5-2-1 6-20 21z" fill="${c}"/><path d="M7 26l8 8"/><path d="M27 22c5 3 7 7 4 10-4 3-9 0-6-5 1 2 2 2 2 0 0-2-1-3 0-5z" fill="${RED}"/>`,
  reap: (c) =>
    `<path d="M10 35L24 7"/><path d="M24 7c-9-3-17 2-19 11 6-5 12-5 17-3z" fill="${c}"/><path d="M20 29c6 0 11-3 14-9" stroke="${RED}"/>`,
  pyre: (c) =>
    `<path d="M5 33h30" stroke-width="2.6"/><path d="M9 32c-3-6 3-8 3-14 4 4 4 8 3 14zM18 32c-4-9 3-13 2-23 6 6 8 14 3 23zM27 32c-1-6 4-8 3-14 4 4 5 9 2 14z" fill="${c}"/>`,
  bulwark: (c) =>
    `<path d="M5 12h10v20L10 35l-5-3zM25 12h10v20l-5 3-5-3z" fill="${c}"/><path d="M14 7h12v24l-6 4-6-4z" fill="${c}"/><path d="M20 11v20M15 18h10" stroke-width="1.4"/>`,
  chainhook: (c) =>
    `<ellipse cx="9" cy="10" rx="4" ry="3" transform="rotate(40 9 10)"/><ellipse cx="15" cy="16" rx="4" ry="3" transform="rotate(40 15 16)"/><ellipse cx="21" cy="21" rx="4" ry="3" transform="rotate(40 21 21)"/><path d="M24 24l6 5c4 3 7-3 3-6M30 29c-2 5-9 6-10 1" stroke="${c}" stroke-width="3.6"/><path d="M24 24l6 5c4 3 7-3 3-6M30 29c-2 5-9 6-10 1"/>`,
  // The Warden's branches (class-branches.md): boards and chalk, red tally strokes, fire on the ground. The new skills
  // and passives are named by their content key, so a row needs no icon name of its own.
  keep_door: (c) =>
    `<path d="M8 34V9c4-5 20-5 24 0v25z" fill="${c}"/><path d="M16 6v28M24 6v28M8 14h24M8 28h24" stroke-width="1.5"/><path d="M9 27L31 15" stroke="${PAPER}" stroke-width="5"/><path d="M9 27L31 15M9 24L31 12M9 30L31 18" stroke-width="1.2"/>`,
  debt_cut: () =>
    `<path d="M7 5h26v30H7z" fill="${PAPER}"/><path d="M12 10v19M18 10v19M24 10v19M30 10v19" stroke="${RED}" stroke-width="3"/><path d="M5 30L36 9" stroke="${RED}" stroke-width="3.4"/><path d="M5 30L36 9" stroke-width="1"/>`,
  call_in: (c) =>
    `<path d="M4 13h17M2 20h17M6 27h15" stroke="${RED}" stroke-width="2.4"/><path d="M20 8h14v24H20z" fill="${PAPER}"/><path d="M24 13v8M27 13v8M30 13v8M23 25h8" stroke-width="1.5"/><path d="M14 35l22-30" stroke="${RED}" stroke-width="4"/><path d="M36 5l-1 8-5-4z" fill="${c}"/>`,
  page_ripper: () =>
    `<path d="M5 4h13l-3 6 4 5-5 6 4 5-4 5 2 5H5z" fill="${PAPER}"/><path d="M23 4h12v32H21l2-5-4-5 4-5-4-6 4-5z" fill="${PAPER}"/><path d="M8 11h6M8 17h7M8 23h5M8 29h6M27 11h5M27 17h5M27 23h5M27 29h5" stroke-width="1.3"/><path d="M3 31L37 10" stroke="${RED}" stroke-width="3.4"/>`,
  take_fire: (c) =>
    `<path d="M4 36h32" stroke-dasharray="5 3" stroke-width="2.4"/><path d="M8 33c-3-5 2-7 2-12 4 4 4 8 2 12zM29 33c-2-5 3-7 3-12 4 4 3 9 1 12z" fill="${c}"/><path d="M20 35V15M14 20l6-8 6 8" stroke-width="2.6"/><path d="M20 13c-5-3-4-8 0-11 4 3 5 8 0 11z" fill="${RED}"/>`,
  wall_mortar: (c) =>
    `<path d="M4 12h32v22H4z" fill="${c}"/><path d="M4 19h32M4 27h32M14 12v7M26 12v7M9 19v8M20 19v8M31 19v8M14 27v7M26 27v7" stroke-width="1.6"/><path d="M20 2v12M14 8h12" stroke="${RED}" stroke-width="3.4"/>`,
  wall_echo: (c) =>
    `<path d="M9 5h12l-4 9 5 7-5 14C10 31 7 25 7 18V8z" fill="${c}"/><path d="M24 12c5 5 5 13 0 18M30 8c7 8 7 18 0 26" stroke-width="2"/>`,
  ledger_ink: () =>
    `<path d="M10 15h20v18c0 3-20 3-20 0z" fill="${PAPER}"/><path d="M10 23h20v10c0 3-20 3-20 0z" fill="${RED}"/><path d="M14 15V9h12v6"/><path d="M28 12l8-9" stroke-width="3"/><path d="M15 27v5M20 27v5M25 27v5" stroke="${PAPER}" stroke-width="2"/>`,
  ledger_swift: (c) =>
    `<path d="M14 6h20v26H14z" fill="${PAPER}"/><path d="M20 12v9M25 12v9M30 12v9M18 24l14-13" stroke="${RED}" stroke-width="2.4"/><path d="M2 12h9M4 19h7M2 26h9" stroke="${c}" stroke-width="3"/><path d="M2 12h9M4 19h7M2 26h9" stroke-width="1"/>`,
  cinder_reach: (c) =>
    `<path d="M4 25h32" stroke-width="2.4"/><path d="M12 24c-3-6 3-8 2-14 5 4 5 9 3 14zM23 24c-3-6 3-8 2-14 5 4 5 9 3 14z" fill="${c}"/><path d="M4 33h32M8 29l-5 4 5 4M32 29l5 4-5 4" stroke="${RED}" stroke-width="2"/>`,
  cinder_stoke: (c) =>
    `<path d="M5 20c4-10 10-14 18-15-4 4-4 8 2 9-5 1-5 5 1 7-8 0-9 6-1 12C14 33 7 29 5 20z" fill="${c}"/><path d="M28 12h8M30 20h8M28 28h8" stroke="${RED}" stroke-width="2.4"/>`,
  // The three branches.
  branch_wall: (c) =>
    `<path d="M6 35V12h5V7h5v5h8V7h5v5h5v23z" fill="${c}"/><path d="M16 35V24c0-5 8-5 8 0v11M6 19h28" stroke-width="1.8"/>`,
  branch_ledger: () =>
    `<path d="M6 7c5-3 10-3 14 0 4-3 9-3 14 0v26c-5-3-10-3-14 0-4-3-9-3-14 0z" fill="${PAPER}"/><path d="M20 7v26"/><path d="M9 13v12M12 13v12M15 13v12M8 22l9-7M24 13v12M27 13v12" stroke="${RED}" stroke-width="2"/>`,
  branch_cinder: (c) =>
    `<path d="M3 34h34" stroke-width="3"/><path d="M20 32c-9-3-9-12-3-17 1 4 3 5 4 5 2-6 0-10-3-16 10 4 15 13 11 21-2 4-5 7-9 7z" fill="${c}"/><path d="M6 33c-2-4 2-6 2-10 4 4 4 7 2 10zM31 33c-1-4 3-6 3-10 3 4 3 7 1 10z" fill="${RED}"/>`,
  // Emberwright
  ember: (c) =>
    `<path d="M24 30c-6 0-9-4-7-9 1-3 5-5 4-10 5 3 9 8 9 12 0 4-2 7-6 7z" fill="${c}"/><circle cx="10" cy="31" r="2.4" fill="${RED}"/><circle cx="7" cy="22" r="1.6" fill="${c}"/><path d="M14 36l2-3" stroke-width="1.4"/>`,
  wreath: (c) =>
    `<circle cx="20" cy="21" r="11" stroke="${c}" stroke-width="5"/><path d="M20 4c3 3 3 6 0 8M33 12c0 4-2 6-5 6M7 12c0 4 2 6 5 6M32 33c-3 1-6 0-6-3M8 33c3 1 6 0 6-3" fill="${c}"/><circle cx="20" cy="21" r="5.5" stroke-width="1.4"/>`,
  emberstep: (c) =>
    `<path d="M22 8c5-1 9 3 8 8l-3 8c-2 4-8 3-8-1l-1-7c0-4 1-7 4-8z" fill="${c}"/><path d="M6 34c3-6 8-6 8-12 3 4 4 8 1 12z" fill="${RED}"/><path d="M19 29c1 3 5 4 6 1"/>`,
  stormcrown: (c) =>
    `<path d="M7 17l6 5 7-12 7 12 6-5-3 13H10z" fill="${c}"/><path d="M13 33l-3 5M21 32l-3 6M29 33l-2 5" stroke="#88b4d8"/><path d="M22 3l-4 5h3l-2 5"/>`,
  stormring: (c) =>
    `<ellipse cx="20" cy="24" rx="15" ry="8" stroke="${c}" stroke-width="4"/><ellipse cx="20" cy="24" rx="15" ry="8" stroke-width="1"/><path d="M22 4l-8 15h7l-3 13 10-18h-7z" fill="${PAPER}"/>`,
  // A column of heat let out of the page: a flame fan over a burst ring.
  vent: (c) =>
    `<ellipse cx="20" cy="31" rx="15" ry="5" stroke="${c}" stroke-width="3.6"/><ellipse cx="20" cy="31" rx="15" ry="5" stroke-width="1"/><path d="M20 27c-7-3-6-10-1-14 0 4 2 5 3 5 2-5 0-9-3-13 8 3 13 10 10 17-2 4-5 6-9 5z" fill="${c}"/><path d="M6 20l4 3M34 20l-4 3M7 9l5 5M34 9l-4 4" stroke-width="1.6"/>`,
  frostward: (c) =>
    `<path d="M20 4l13 5v11c0 8-5 13-13 16-8-3-13-8-13-16V9z" fill="${c}"/><path d="M20 11v18M12 16l16 9M28 16l-16 9" stroke="${PAPER}" stroke-width="2.6"/><path d="M20 11v18M12 16l16 9M28 16l-16 9" stroke-width="1"/>`,
  cauterize: (c) =>
    `<path d="M20 34C9 27 5 21 7 14c2-6 10-7 13-1 3-6 11-5 13 1 2 7-2 13-13 20z" fill="${c}"/><path d="M11 25l18-12" stroke="${PAPER}" stroke-width="4"/><path d="M11 25l18-12M14 19l3 5M19 16l3 5M24 13l3 5" stroke-width="1.4"/>`,
  // Strider
  // A bow drawn to its full, the long arrow nocked.
  longdraw: (c) =>
    `<path d="M24 4c13 8 13 24 0 32" stroke="${c}" stroke-width="4.4"/><path d="M24 4c13 8 13 24 0 32"/><path d="M24 4L9 20l15 16" stroke-width="1.2"/><path d="M5 20h32" stroke-width="2.2"/><path d="M39 20l-6-4v8z" fill="${c}"/><path d="M5 20l3-4M5 20l3 4M10 20l3-4M10 20l3 4" stroke-width="1.4"/>`,
  thorn: (c) =>
    `<path d="M5 35C14 30 24 20 34 6" stroke-width="2.4"/><path d="M34 6l-9 3 5 6z" fill="${c}"/><path d="M13 29l-6-3 5-2zM20 23l-6-5 6-1zM20 24l5 7 1-6z" fill="${c}"/>`,
  vial: (c) =>
    `<path d="M15 6h10M17 6v9l-8 13c-2 4 0 7 4 7h14c4 0 6-3 4-7l-8-13V6"/><path d="M13 26h14l2 5c1 2 0 3-2 3H13c-2 0-3-1-2-3z" fill="${c}" stroke="none"/><circle cx="31" cy="10" r="2.6" fill="${c}"/><circle cx="35" cy="18" r="1.6" fill="${c}"/><circle cx="8" cy="12" r="2" fill="${c}"/>`,
  fang: (c) =>
    `<path d="M7 8c9 4 17 4 26 0-1 10-4 20-9 26-1-6-1-10-4-14-3 4-3 8-4 14-5-6-8-16-9-26z" fill="${c}"/><path d="M12 14c5 2 11 2 16 0" stroke-width="1.4"/>`,
  hook: (c) =>
    `<path d="M6 34L24 15" stroke-dasharray="4 2"/><path d="M22 17l7-7M29 10c-4-6-12-4-12 1M29 10c6 4 5 12 0 13" stroke="${c}" stroke-width="3.6"/><path d="M22 17l7-7M29 10c-4-6-12-4-12 1M29 10c6 4 5 12 0 13"/>`,
  caltrop: (c) =>
    `<path d="M14 22L9 8l9 11 12-8-8 12 10 8-13-5-7 10 4-12z" fill="${c}"/><path d="M28 29l-1-7 3 6 6-1-6 4 2 5-4-5-5 2z" fill="${c}"/>`,
  nightfall: (c) =>
    `<path d="M25 6a15 15 0 1 0 9 25 12 12 0 0 1-9-25z" fill="${c}"/><path d="M31 8l1.4 3.6L36 13l-3.6 1.4L31 18l-1.4-3.6L26 13l3.6-1.4z" fill="${PAPER}"/><path d="M6 36h28" stroke-width="1.4"/>`,
  // Cyborg
  backprop: (c) =>
    `<path d="M34 12H14l5-6M14 12l5 6" stroke="${c}" stroke-width="3.4"/><path d="M34 12H14l5-6M14 12l5 6"/><circle cx="9" cy="30" r="4" fill="${c}"/><circle cx="21" cy="30" r="4" fill="${c}"/><circle cx="33" cy="30" r="4" fill="${c}"/><path d="M13 30h4M25 30h4"/>`,
  quantize: (c) =>
    `<path d="M6 34h7v-7h7v-7h7v-7h7V6" stroke="${c}" stroke-width="4"/><path d="M6 34C18 30 30 18 34 6" stroke-dasharray="2 3"/><path d="M6 34h7v-7h7v-7h7v-7h7V6" stroke-width="1.2"/>`,
  tune: (c) =>
    `<path d="M10 6v28M20 6v28M30 6v28" stroke-width="1.6"/><rect x="6" y="22" width="8" height="6" rx="1.5" fill="${c}"/><rect x="16" y="11" width="8" height="6" rx="1.5" fill="${c}"/><rect x="26" y="18" width="8" height="6" rx="1.5" fill="${c}"/>`,
  checkpoint: (c) =>
    `<path d="M11 34V7"/><path d="M11 8h19l-4 6 4 6H11" fill="${c}"/><path d="M33 27c-3 7-12 9-17 4M16 31l1-6M16 31l6 1" stroke="${RED}"/>`,
  regularize: (c) =>
    `<path d="M7 8v24M33 8v24M7 8h5M7 32h5M33 8h-5M33 32h-5" stroke-width="2.4"/><path d="M12 24c3-14 5 8 8-4s5 6 8-2" stroke="${c}" stroke-width="3.4"/>`,
  benchmark: (c) =>
    `<path d="M5 35h30"/><rect x="8" y="23" width="6" height="12" fill="${c}"/><rect x="17" y="15" width="6" height="20" fill="${c}"/><rect x="26" y="6" width="6" height="29" fill="${c}"/><path d="M7 15l8-7 5 3 7-8" stroke="${RED}"/>`,
  // Tamer
  // A rawhide lash looping out to its crack.
  whipcrack: (c) =>
    `<path d="M5 36l7-8" stroke-width="4.4"/><path d="M12 28C23 21 5 15 12 9s21 2 17 12c-2 5 0 8 4 6" stroke="${c}" stroke-width="3.6"/><path d="M12 28C23 21 5 15 12 9s21 2 17 12c-2 5 0 8 4 6" stroke-width="1.1"/><path d="M35 23l3-4M36 29h4M33 32l2 5" stroke="${RED}" stroke-width="2.2"/>`,
  // A paw coming down out of a high leap.
  pounce: (c) =>
    `<path d="M4 27C5 10 17 4 26 10" stroke="${RED}" stroke-width="3"/><path d="M27 5l-1 6-6-1" stroke="${RED}" stroke-width="2.2"/><path d="M17 32c0-5 5-8 8-8s8 3 8 8c0 4-4 4-8 3-4 1-8 1-8-3z" fill="${c}"/><ellipse cx="16" cy="23" rx="2.6" ry="3.4" fill="${c}"/><ellipse cx="22" cy="18" rx="2.6" ry="3.4" fill="${c}"/><ellipse cx="29" cy="18" rx="2.6" ry="3.4" fill="${c}"/><ellipse cx="35" cy="23" rx="2.6" ry="3.4" fill="${c}"/>`,
  // One long leap, and the pack's prints landing beside yours.
  bound: (c) =>
    `<path d="M5 31C9 6 27 6 31 25" stroke="${c}" stroke-width="3.8"/><path d="M5 31C9 6 27 6 31 25" stroke-width="1.1" stroke-dasharray="4 3"/><path d="M25 23l6 5 3-8"/><ellipse cx="29" cy="34" rx="9" ry="3" stroke="${RED}" stroke-width="1.8"/><circle cx="13" cy="35" r="2.4" fill="${PEN}"/><circle cx="10" cy="31" r="1.1" fill="${PEN}"/><circle cx="14" cy="30" r="1.1" fill="${PEN}"/><circle cx="17" cy="32" r="1.1" fill="${PEN}"/>`,
  // Glossator
  nib: (c) =>
    `<path d="M20 36L10 20l4-12h12l4 12z" fill="${PAPER}"/><path d="M20 36V21"/><circle cx="20" cy="18" r="2.6" fill="${PEN}"/><path d="M14 8V4h12v4" fill="${c}"/><circle cx="31" cy="31" r="3.4" fill="${INK}"/><circle cx="35" cy="24" r="1.6" fill="${INK}"/>`,
  penknife: (c) =>
    `<path d="M7 33l9-9 4 4-9 9z" fill="#b08054"/><path d="M16 24L31 6c4 6 2 14-11 22z" fill="${c}"/><path d="M20 24l9-12" stroke-width="1.3"/>`,
  rubric: (c) =>
    `<path d="M12 34V8h9c10 0 10 13 0 13h-9M20 21l11 13" stroke="${RED}" stroke-width="4.6"/><path d="M12 34V8h9c10 0 10 13 0 13h-9M20 21l11 13" stroke-width="1.2"/><path d="M6 8h8M6 34h12" stroke="${c}"/>`,
  strikeline: (c) =>
    `<path d="M8 12h24M8 20h18M8 28h22" stroke-width="1.4"/><path d="M3 25L37 14" stroke="${c}" stroke-width="5"/><path d="M3 25L37 14" stroke="${RED}" stroke-width="2.2"/>`,
  blot: (c) =>
    `<path d="M19 8c5 1 4 6 9 7s7 6 3 9-1 8-7 8-5-4-10-3-9-4-5-8-1-6 2-9 4-5 8-4z" fill="${c}"/><circle cx="33" cy="8" r="3" fill="${c}"/><circle cx="7" cy="34" r="2" fill="${c}"/><circle cx="35" cy="33" r="1.6" fill="${c}"/>`,
  redline: (c) =>
    `<path d="M4 30L13 12l8 16 8-18 7 12" stroke="${RED}" stroke-width="3.4"/><circle cx="13" cy="12" r="3.6" fill="${c}"/><circle cx="21" cy="28" r="3.6" fill="${c}"/><circle cx="29" cy="10" r="3.6" fill="${c}"/>`,
  word: (c) =>
    `<ellipse cx="20" cy="31" rx="15" ry="5" fill="${c}" opacity="0.55"/><path d="M10 11h20M20 6v22M12 28c8-3 12-8 15-17M13 17c3 6 8 10 15 11" stroke-width="2.2"/><circle cx="33" cy="7" r="2.4" fill="${INK}"/>`,
  readaloud: (c) =>
    `<path d="M6 8h15v24H6z" fill="${PAPER}"/><path d="M10 14h7M10 20h7M10 26h5" stroke-width="1.4"/><path d="M25 14c4 3 4 9 0 12M30 10c6 5 6 15 0 20" stroke="${c}" stroke-width="3.6"/>`,
  secondpass: (c) =>
    `<path d="M8 12h24M8 20h18M8 28h22" stroke-width="1.4"/><path d="M3 22L37 11M3 31L37 20" stroke="${c}" stroke-width="5"/><path d="M3 22L37 11M3 31L37 20" stroke="${RED}" stroke-width="2.2"/>`,
  stet: (c) =>
    `<path d="M8 22V12c0-3 5-3 5 0M20 22V9M17 14h8M29 22V12M26 17h7" stroke-width="2.4"/><circle cx="9" cy="31" r="2.8" fill="${c}"/><circle cx="20" cy="31" r="2.8" fill="${c}"/><circle cx="31" cy="31" r="2.8" fill="${c}"/>`,
  asterisk: (c) =>
    `<path d="M20 6v28M8 13l24 14M8 27l24-14" stroke="${c}" stroke-width="5"/><path d="M20 6v28M8 13l24 14M8 27l24-14" stroke-width="1.3"/>`,
  caret: (c) =>
    `<path d="M9 32l11-18 11 18" stroke="${c}" stroke-width="5"/><path d="M9 32l11-18 11 18"/><path d="M20 3v8M16 7h8" stroke="${RED}" stroke-width="2.4"/>`,
  page: (c) =>
    `<path d="M9 5h22v30H9z" fill="${PAPER}"/><path d="M31 5c-9 3-12 9-11 30l11-9z" fill="${c}"/><path d="M13 12h6M13 18h4M13 24h4" stroke-width="1.4"/>`,
  transpose: (c) =>
    `<path d="M5 27c0-18 14-18 15-7s15 11 15-7" stroke="${RED}" stroke-width="3.4"/><path d="M8 33h9M23 7h9" stroke="${c}" stroke-width="4"/><path d="M5 27l-3-6M5 27l6-4M35 13l-6 4M35 13l3 6" stroke-width="1.8"/>`,
  ring: (c) =>
    `<path d="M24 7C10 4 4 18 8 27s22 11 26-2C37 14 27 7 17 10" stroke="${c}" stroke-width="4.4"/><path d="M24 7C10 4 4 18 8 27s22 11 26-2C37 14 27 7 17 10" stroke-width="1.2"/><circle cx="21" cy="21" r="3.4" fill="${PEN}"/>`,
  palimpsest: (c) =>
    `<path d="M7 11l22-5 5 24-22 5z" fill="${c}"/><path d="M10 9h22v26H10z" fill="${PAPER}" opacity="0.82"/><path d="M14 16h14M14 22h14M14 28h9" stroke-width="1.4"/><path d="M13 31l16-19" stroke="${RED}" stroke-width="2.4"/>`,
  draftsword: (c) =>
    `<path d="M9 31L29 9l3 4-20 21z" fill="${c}"/><path d="M12 23l10 10" stroke-width="3"/><path d="M29 9l5-5-2 9" stroke-dasharray="3 2"/><path d="M5 37c8-2 14 1 22-2" stroke-width="1.2" stroke-dasharray="4 3"/>`,
  draftbow: (c) =>
    `<path d="M13 4c18 6 18 26 0 32" stroke="${c}" stroke-width="4.4"/><path d="M13 4v32" stroke-width="1.2" stroke-dasharray="3 2"/><path d="M5 20h30M35 20l-6-4M35 20l-6 4M5 20l4-4M5 20l4 4" stroke-width="2"/>`,
  firstdraft: (c) =>
    `<path d="M8 5h24v30H8z" fill="${PAPER}"/><circle cx="14" cy="14" r="3" fill="${c}"/><circle cx="26" cy="14" r="3" fill="${c}"/><circle cx="20" cy="23" r="3.6" fill="${c}"/><path d="M14 17v10M26 17v10M20 27v6" stroke-width="1.8"/><path d="M4 38l32-34" stroke="${RED}" stroke-width="2.2" stroke-dasharray="6 3"/>`,
  redpen: (c) =>
    `<path d="M11 29L28 6l6 5-17 23-8 3z" fill="${RED}"/><path d="M24 11l6 5M11 29l6 5" stroke-width="1.4"/><path d="M4 36c6-4 9 3 15-1s9 1 15-2" stroke="${c}" stroke-width="2.4"/>`,
  // The Glossator's branches; a key that is one of those above is theirs.
  ...GLOSS_ICONS,
  // The Tamer's branches.
  ...TAMER_ICONS,
  ...STRIDER_ICONS,
};

/** The one Sketch button (companion orders): a pencil drawing a paw. */
export const SKETCH_ICON = iconFrame(
  `<path d="M5 27l3-9L21 5l7 7-13 13z" fill="#e2bc82"/><path d="M18 8l7 7M8 18l7 7" stroke-width="1.4"/><path d="M5 27l4-3" stroke-width="3"/><path d="M20 33c0-5 3-7 7-7s7 2 7 7c0 3-3 4-7 3-4 1-7 0-7-3z" fill="${INK}"/><circle cx="20" cy="25" r="2.4" fill="${INK}"/><circle cx="26" cy="21" r="2.4" fill="${INK}"/><circle cx="33" cy="24" r="2.4" fill="${INK}"/>`,
);

/** The icon content names `name`: one of ours, else the reference's. */
export function namedIcon(name: string, color: string): string {
  const own = OWN[name];
  return own ? iconFrame(own(color)) : glyph(name, color);
}

/** The pencil of a skill row's element. */
export const skillColor = (skill: number): string =>
  ELEMENTS[content.SKILL_INFO[skill]?.[1] ?? 0] ?? ELEMENT_PENCIL.physical;

/** The icon of a content row: ours under its own key, else the one it names. */
export function rowIcon(key: string | undefined, name: string, color: string): string {
  return namedIcon(key !== undefined && OWN[key] ? key : name, color);
}

/** The icon of a skill row, filled with its element's pencil. */
export function skillIcon(skill: number): string {
  const info = content.SKILL_INFO[skill];
  return rowIcon(content.SKILL_KEYS[skill], info?.[0] ?? 'slash', skillColor(skill));
}

/** The pencil a branch's own icon is filled with, for those that are of an element. */
const BRANCH_PENCIL: Readonly<Record<string, string>> = {
  branch_cinder: ELEMENT_PENCIL.fire,
  branch_kiln: ELEMENT_PENCIL.fire,
  branch_frost: ELEMENT_PENCIL.frost,
  branch_nib: ELEMENT_PENCIL.storm,
};

/** The icon of a class branch by its content key, or '' for one without. */
export function branchIcon(key: string): string {
  const name = Object.keys(OWN).find((n) => n.startsWith('branch_') && key.includes(n.slice('branch_'.length)));
  return name
    ? namedIcon(
        name,
        GLOSS_BRANCH_COLORS[name] ?? TAMER_BRANCH_COLORS[name] ?? BRANCH_PENCIL[name] ?? ELEMENT_PENCIL.physical,
      )
    : '';
}
