// The Lead-Lash's casts (docs/content/skill-effects.md §4.11): its branch skills' recipes, which take their place in
// skill-vfx.ts's table. Pewter and rust, a whip, hooks and taut lead-grey lines.
import { FX_COLORS } from './pencil-fx';
import type { SkillFxRecipe } from './skill-vfx';
import { LASH_PEWTER, LASH_RUST } from './tamer-colors';
import { WIND, flat, upright } from './tamer-stamps';

const { CHAR } = FX_COLORS;

export const LASH_RECIPES: Record<string, SkillFxRecipe> = {
  sketch_moth: {
    wind: { stamps: [{ ...upright('inkblot', 'self', 0.3, WIND, 1.4, LASH_PEWTER), alpha: 0.6 }] },
    release: { stamps: [] },
  },
  whipcrack: {
    wind: { stamps: [{ ...flat('arc', 'self', 3.4, WIND, LASH_PEWTER), alpha: 0.5 }] },
    release: { stamps: [flat('slash', 'self', 3.4, 0.28, LASH_RUST)] },
    onHit: { stamps: [upright('asterisk', 'self', 0.25, 0.7, 2.2, CHAR)] },
    pack: { release: { stamps: [upright('burst', 'self', 0.35, 0.18, 1, LASH_RUST)] } },
  },
};
