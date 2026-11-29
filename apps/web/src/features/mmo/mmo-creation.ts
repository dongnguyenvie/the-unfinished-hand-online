// What the character creation screen offers, read from the compiled content: every class, and the looks a new hero
// may pick. House cloaks are not offered; a house's member wears one in the world.
import { content } from '@repo/contract';

import { LOOK_KIND, LOOK_RGB } from './mmo-looks';

export interface ClassChoice {
  id: string;
  /** False for a class that must be unlocked in play first. */
  creatable: boolean;
  /** `SKILL_KEYS` rows of the starting skills. */
  start: readonly number[];
  /** The level a hero of the class begins at (1 for most). */
  startLevel: number;
}

export interface LookChoice {
  key: string;
  css: string;
}

export const CLASS_CHOICES: readonly ClassChoice[] = content.CLASS_KEYS.map((id, row) => ({
  id,
  creatable: content.CLASS_INFO[row]?.creatable ?? false,
  start: content.CLASS_INFO[row]?.start ?? [],
  startLevel: Math.max(1, content.CLASS_INFO[row]?.startLevel ?? 1),
}));

function looksOf(kind: number): readonly LookChoice[] {
  const out: LookChoice[] = [];
  content.LOOK_KEYS.forEach((key, row) => {
    const info = content.LOOK_INFO[row];
    if (!info || info[0] !== kind || info[5] !== 0) return;
    const [r, g, b] = LOOK_RGB[row] ?? [0, 0, 0];
    const css = kind === LOOK_KIND.face || kind === LOOK_KIND.hairStyle ? '' : cssRgb(r, g, b);
    out.push({ key, css });
  });
  return out;
}

const cssRgb = (r: number, g: number, b: number): string =>
  `rgb(${Math.round(r * 255)}, ${Math.round(g * 255)}, ${Math.round(b * 255)})`;

export const LOOK_CHOICES = {
  tunic: looksOf(LOOK_KIND.tunic),
  hair: looksOf(LOOK_KIND.hair),
  face: looksOf(LOOK_KIND.face),
  hairStyle: looksOf(LOOK_KIND.hairStyle),
  cloak: looksOf(LOOK_KIND.cloak),
} as const;
