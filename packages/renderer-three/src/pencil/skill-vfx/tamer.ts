// Tamer skill VFX recipes: ochre and charcoal. Companions draw themselves (pet-archetypes.js); these are the strokes
// around them. Branch skills live in ../tamer-*-recipes.ts.
import { FX_COLORS } from '../pencil-fx';
import { TAMER_RECIPES } from '../tamer-recipes';
import { flat, line, more, UNTIL_RELEASE, upright, type SkillFxRecipe, type Stamp } from './core';

const { OCHRE, CHAR } = FX_COLORS;

const lash = (len: number): SkillFxRecipe => ({
  wind: { stamps: [upright('loop', 'self', 0.3, UNTIL_RELEASE, 1.2, CHAR)] },
  release: { stamps: [line('strike', len, 0.1, 0.22, OCHRE)] },
  // Pointed.
  onHit: { stamps: [upright('caret', 'self', 0.3, 1.2, 2.4, CHAR)] },
});
const sketching = (...stamps: Stamp[]): SkillFxRecipe => ({ wind: { stamps }, release: { stamps: [] } });
/** A stroke from a companion toward the pack's aim. */
const tug = line('streak', 1.2, 0.15, 0.3, OCHRE);

export const TAMER_FX: Record<string, SkillFxRecipe> = {
  lash: lash(3.6),
  // Crack: the longer reach.
  'lash:a': lash(4.4),
  sic: {
    wind: { stamps: [upright('loop', 'self', 0.2, UNTIL_RELEASE, 1.6, OCHRE)] },
    release: { stamps: [flat('ring', 'aim', 0.9, 0.4, OCHRE)] },
    pack: { release: { stamps: [tug] } },
  },
  sketch_mastiff: sketching(flat('inkblot', 'self', 0.6, UNTIL_RELEASE, CHAR)),
  heel: {
    wind: { stamps: [more(flat('ring', 'self', 1, UNTIL_RELEASE, CHAR), { grow: -0.5 })] },
    release: { stamps: [flat('ring', 'self', 1.4, 0.6, OCHRE)] },
    pack: { home: true, release: { stamps: [tug, flat('ring', 'self', 0.8, 0.6, OCHRE)] } },
  },
  // The Tamer's branch skills: tamer-*-recipes.ts.
  ...TAMER_RECIPES,
};
