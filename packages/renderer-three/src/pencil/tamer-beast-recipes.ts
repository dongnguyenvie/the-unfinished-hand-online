// The Great Beast's casts (docs/content/skill-effects.md §4.11): its branch skills' recipes, which take their place in
// skill-vfx.ts's table. Dark brown and amber, one heavy hand with thick charcoal.
import { FX_COLORS } from './pencil-fx';
import type { SkillFxRecipe } from './skill-vfx';
import { BEAST_AMBER, BEAST_BROWN } from './tamer-colors';
import { WIND, flat, held, line, under, upright, type At, type Stamp } from './tamer-stamps';

const { CHAR, LEAFY } = FX_COLORS;

/** Three ticks at one end of a swap. */
const swapTicks = (at: At): Stamp[] =>
  [-0.4, 0, 0.4].map((side) => ({ ...upright('streak', at, 0.2, 0.25, 1, BEAST_AMBER), side }));

export const BEAST_RECIPES: Record<string, SkillFxRecipe> = {
  redraw: {
    wind: { stamps: [flat('scrawl', 'self', 1, WIND, BEAST_BROWN)] },
    release: { stamps: [] },
    pack: {
      release: { stamps: [flat('ring', 'self', 0.8, 0.6, LEAFY), upright('heal', 'self', 0.14, 0.7, 1, LEAFY)] },
    },
  },
  scamper: {
    release: {
      stamps: [
        line('links', 0, 0.08, 0.3, CHAR),
        flat('ripple', 'aim', 1.6, 0.4, BEAST_BROWN),
        ...swapTicks('self'),
        ...swapTicks('aim'),
      ],
    },
  },
  // The pawprints on the Tamer's own hero rush in with the wind-up (resource-fx.ts).
  bold_strokes: {
    wind: { stamps: [{ ...flat('ring', 'self', 1.2, WIND, BEAST_AMBER), grow: -1 }] },
    release: { stamps: [] },
    pack: { release: { stamps: [held(under('ring', 0.9, 8, BEAST_BROWN))] } },
  },
  // One companion, drawn great.
  great_sketch: {
    release: { stamps: [] },
    pack: {
      solo: true,
      wind: { stamps: [flat('sigil', 'self', 1.6, WIND, BEAST_BROWN)] },
      release: { stamps: [{ ...flat('shock', 'self', 2, 0.5, BEAST_AMBER), light: true }] },
    },
    shake: 0.15,
  },
};
