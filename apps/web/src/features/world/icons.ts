// Hand-drawn SVG icons, from procedural-rpg src/ui/icons.ts (MIT, THIRD_PARTY_NOTICES.md). Only the glyphs this
// HUD shows are kept; the strings are built once at load.
const PEN = '#623c1e';
const PAPER = '#f1ebdc';
const RED = '#d64634';

const svg = (body: string, cls = ''): string =>
  `<svg viewBox="0 0 40 40" aria-hidden="true" ${cls ? `class="${cls}"` : ''} fill="none" stroke="${PEN}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;

/** Pencil colour of each damage element (the fill of a skill icon). */
export const ELEMENT_PENCIL = {
  physical: '#e2bc82',
  fire: '#f09e4a',
  frost: '#88b4d8',
  storm: '#f4be3e',
  poison: '#86c06a',
  shadow: '#8a7aa8',
} as const;

const GLYPHS: Record<string, (c: string) => string> = {
  slash: (c) =>
    `<path d="M7 33L31 9" stroke-width="5" stroke="${c}"/><path d="M7 33L31 9"/><path d="M26 7l7 0 0 7"/><path d="M10 24l-4 6 6-4"/>`,
  cleave: (c) =>
    `<path d="M6 31C9 15 21 6 35 7 25 12 17 21 15 34z" fill="${c}"/><path d="M9 25c4-8 10-13 18-15" stroke-width="1.4"/><path d="M27 30l6 4M30 26l5 2" stroke="${RED}"/>`,
  shield: (c) =>
    `<path d="M20 5l12 4v9c0 9-6 14-12 17C14 32 8 27 8 18V9z" fill="${c}"/><path d="M20 9v22M12 17h16" stroke-width="1.4"/>`,
  charge: (c) =>
    `<path d="M6 20h18l-5-7M24 20l-5 7" stroke-width="3" stroke="${c}"/><path d="M6 20h18l-5-7M24 20l-5 7"/><path d="M28 12v16M33 14v12" stroke="${RED}"/>`,
  heart: (c) =>
    `<path d="M20 34C8 25 6 18 9 13c3-5 9-4 11 0 2-4 8-5 11 0 3 5 1 12-11 21z" fill="${c}"/><path d="M20 15v10M15 20h10" stroke="${PAPER}" stroke-width="3.2"/>`,
  drop: (c) =>
    `<path d="M20 5c6 9 11 15 11 21a11 11 0 0 1-22 0c0-6 5-12 11-21z" fill="${c === '#e2bc82' ? '#d8584a' : c}"/><path d="M15 26a5 5 0 0 0 4 5" stroke="${PAPER}" stroke-width="2.4"/>`,
  orb: (c) =>
    `<circle cx="20" cy="20" r="13" fill="${c}"/><path d="M14 16a7 7 0 0 1 7-5" stroke="${PAPER}" stroke-width="3"/>`,
  star: (c) => `<path d="M20 4l5 10 11 2-8 8 2 11-10-5-10 5 2-11-8-8 11-2z" fill="${c}"/>`,
  flask: (c) =>
    `<path d="M12.5 24h15l3.5 6a3 3 0 0 1-3 5H12a3 3 0 0 1-3-5z" fill="${c}" stroke="none"/><path d="M16 8v7L9 27a5 5 0 0 0 4 8h14a5 5 0 0 0 4-8l-7-12V8"/><rect x="15" y="4" width="10" height="4" rx="1.5" fill="#b08054"/>`,
};

export function glyph(name: string, color: string, cls = ''): string {
  const draw = GLYPHS[name] ?? GLYPHS['star'];
  return svg(draw ? draw(color) : '', cls);
}

export const MENU_ICONS: Record<string, string> = {
  character: svg(
    `<circle cx="20" cy="13" r="7" fill="${PAPER}"/><path d="M7 35c0-9 6-13 13-13s13 4 13 13z" fill="#d64634"/>`,
  ),
  inventory: svg(
    `<path d="M9 16h22l2 17a3 3 0 0 1-3 3H10a3 3 0 0 1-3-3z" fill="#e2bc82"/><path d="M14 16v-3a6 6 0 0 1 12 0v3"/>`,
  ),
  skills: svg(
    `<path d="M20 35V20M20 20l-9-9M20 20l9-9M20 27l-7-4M20 27l7-4" stroke-width="2.2"/><circle cx="11" cy="10" r="4" fill="#f4be3e"/><circle cx="29" cy="10" r="4" fill="#f4be3e"/><circle cx="20" cy="20" r="4" fill="#d64634"/>`,
  ),
  journal: svg(
    `<path d="M9 6h20a2 2 0 0 1 2 2v26H11a2 2 0 0 1-2-2z" fill="#e2bc82"/><path d="M14 13h12M14 19h12M14 25h8" stroke-width="1.6"/>`,
  ),
  menu: svg(`<path d="M8 12h24M8 20h24M8 28h24" stroke-width="3"/>`),
};

export const EVADE_ICON = svg(
  `<path d="M6 28c8 2 16-2 22-12" stroke-dasharray="3 3"/><path d="M24 10l8 4-4 8" stroke-width="2.6"/><circle cx="10" cy="26" r="4" fill="#88b4d8"/>`,
);
