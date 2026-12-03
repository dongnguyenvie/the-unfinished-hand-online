// The pens of the icons drawn here (skill-icons.ts and the sets beside it): a glyph is the inside of the 40x40 frame of
// ../world/icons.ts, filled with the pencil `c` it is given or with these.
export const PEN = '#623c1e';
export const PAPER = '#f1ebdc';
export const RED = '#d64634';
export const INK = '#4a4d94';

/** Glyphs by content key (or by the icon name content gives), each from the pencil of its row. */
export type IconSet = Record<string, (c: string) => string>;
