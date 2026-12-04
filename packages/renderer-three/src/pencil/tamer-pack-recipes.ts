// The Pack's casts (docs/content/skill-effects.md §4.11): its branch skills' recipes, which take their place in
// skill-vfx.ts's table. Warm grass green, many small paw prints and loose quick strokes.
import { FX_COLORS } from './pencil-fx';
import type { SkillFxRecipe } from './skill-vfx';
import { PACK_GREEN, PACK_LIGHT } from './tamer-colors';
import { WIND, dustUp, flat, line, scatter, upright, type Stamp } from './tamer-stamps';

const { CHAR, GOLD, MUSTARD, POISON } = FX_COLORS;

const sketching = (...stamps: Stamp[]): SkillFxRecipe => ({ wind: { stamps }, release: { stamps: [] } });
const featherTick = (side: number): Stamp => ({
  ...upright('strike', 'self', 0.06, WIND, 1.6, PACK_GREEN),
  side,
  tall: 3.3,
  rot: side,
});

export const PACK_RECIPES: Record<string, SkillFxRecipe> = {
  sketch_finch: sketching(...[-0.4, 0, 0.4].map(featherTick)),
  sketch_beetle: sketching(flat('scrawl', 'self', 0.6, WIND, POISON)),
  // The pack leaps as the order lands, so the ring is drawn with it.
  pounce: {
    release: { stamps: [flat('ring', 'aim', 1.4, 0.5, CHAR)], scatter: dustUp('aim', 5) },
    pack: { wind: { stamps: [line('dots', 0, 0.06, WIND, PACK_LIGHT)] } },
    shake: 0.1,
  },
  crowded_margin: {
    wind: { stamps: [flat('scrawl', 'self', 1.6, WIND, PACK_GREEN)] },
    release: { stamps: [flat('shock', 'self', 2.5, 0.5, MUSTARD)] },
    pack: { release: { stamps: [], scatter: scatter('spark', 'self', 3, GOLD, 0.4, 2, 1.4, 3, 0.14, 0.6) } },
  },
  bound: {
    release: {
      stamps: [{ ...flat('dashring', 'aim', 1.4, 0.5, PACK_GREEN) }, flat('streak', 'self', 0.35, 0.3, PACK_GREEN)],
    },
    impact: {
      stamps: [{ ...flat('ripple', 'aim', 1.6, 0.4, CHAR), t: 500 }],
      scatter: { ...dustUp('aim', 6), t: 500 },
    },
  },
  // Stampede: the stun lands with the pack.
  'bound:a': {
    release: {
      stamps: [{ ...flat('dashring', 'aim', 1.4, 0.5, PACK_GREEN) }, flat('streak', 'self', 0.35, 0.3, PACK_GREEN)],
    },
    impact: {
      stamps: [
        { ...flat('ripple', 'aim', 1.6, 0.4, CHAR), t: 500 },
        { ...flat('shock', 'aim', 2.2, 0.4, CHAR), t: 500 },
      ],
      scatter: { ...dustUp('aim', 6), t: 500 },
    },
    onHit: { stamps: [upright('asterisk', 'self', 0.3, 0.9, 2.4, PACK_LIGHT)] },
    lands: 500,
  },
};
