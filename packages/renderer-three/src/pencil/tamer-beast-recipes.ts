// The Great Beast's casts (docs/content/skill-effects.md §4.11): its branch skills' recipes, which take their place in
// skill-vfx.ts's table. Dark brown and amber, one heavy hand with thick charcoal. The ram's skid marks and splashes, Back
// to Back's half-rings and the beast that falls in its Tamer's place are not casts' own: apps/web tamer-beast.ts.
import { FX_COLORS } from './pencil-fx';
import type { SkillFxRecipe } from './skill-vfx';
import { BEAST_AMBER, BEAST_BROWN } from './tamer-colors';
import { WIND, dustUp, flat, held, line, more, scatter, under, upright, type At, type Stamp } from './tamer-stamps';

const { CHAR } = FX_COLORS;

/** Three heavy ticks at one end of a swap. */
const swapTicks = (at: At): Stamp[] =>
  [-0.45, 0, 0.45].map((side) => ({ ...upright('streak', at, 0.3, 0.28, 1, BEAST_AMBER), side }));

export const BEAST_RECIPES: Record<string, SkillFxRecipe> = {
  // A drum under the beast while it gathers itself, and the earth it throws up as it sets off.
  ram: {
    release: { stamps: [] },
    pack: {
      solo: true,
      wind: {
        stamps: [
          flat('ripple', 'self', 1.5, WIND, BEAST_BROWN),
          { ...flat('ring', 'self', 1.7, WIND, BEAST_AMBER), grow: -2 },
        ],
      },
      release: { stamps: [flat('shock', 'self', 1.4, 0.35, BEAST_BROWN)], scatter: dustUp('self', 5) },
    },
    shake: 0.08,
  },
  back_to_back: {
    wind: { stamps: [{ ...flat('ring', 'self', 1.2, WIND, BEAST_BROWN), grow: -1.5 }] },
    release: { stamps: [flat('shock', 'self', 1.2, 0.35, BEAST_AMBER)] },
    pack: { solo: true, release: { stamps: [flat('shock', 'self', 1.7, 0.4, BEAST_AMBER)] } },
  },
  // Heavy charcoal drawn over the beast again.
  redraw: {
    wind: { stamps: [flat('scrawl', 'self', 1.2, WIND, CHAR)] },
    release: { stamps: [] },
    pack: {
      release: {
        stamps: [
          flat('ring', 'self', 1.2, 0.6, BEAST_AMBER),
          upright('scrawl', 'self', 0.9, 0.6, 0.9, BEAST_BROWN),
          upright('heal', 'self', 0.22, 0.8, 1.5, BEAST_AMBER),
        ],
        scatter: scatter('heal', 'self', 3, BEAST_AMBER, 0.6, 1.1, 0, 0, 0.14, 0.8),
      },
    },
  },
  scamper: {
    release: {
      stamps: [
        line('links', 0, 0.16, 0.35, BEAST_BROWN),
        flat('tmbskid', 'self', 0.8, 0.9, BEAST_AMBER),
        flat('tmbskid', 'aim', 0.8, 0.9, BEAST_AMBER),
        flat('ripple', 'aim', 1.7, 0.4, CHAR),
        ...swapTicks('self'),
        ...swapTicks('aim'),
      ],
    },
  },
  // The pawprints on the Tamer's own hero rush in with the wind-up (resource-fx.ts).
  bold_strokes: {
    wind: { stamps: [{ ...flat('ring', 'self', 1.4, WIND, BEAST_AMBER), grow: -1.2 }] },
    release: { stamps: [flat('shock', 'self', 1.7, 0.35, BEAST_BROWN)] },
    pack: {
      release: {
        stamps: [
          held(under('ring', 1.2, 8, BEAST_BROWN)),
          flat('tmbskid', 'self', 1.3, 0.9, BEAST_AMBER),
          more(upright('strike', 'self', 0.8, 0.4, 1.2, BEAST_AMBER), { rot: 0.7 }),
        ],
      },
    },
  },
  // One companion, drawn great: a charcoal seal, then a splash of ink as large as it is.
  great_sketch: {
    release: { stamps: [] },
    pack: {
      solo: true,
      wind: {
        stamps: [flat('sigil', 'self', 1.9, WIND, CHAR), flat('scrawl', 'self', 1.4, WIND, BEAST_BROWN)],
      },
      release: {
        stamps: [
          flat('tmbsplat', 'self', 2.6, 1.3, BEAST_AMBER),
          { ...flat('shock', 'self', 2.6, 0.55, BEAST_AMBER), light: true },
        ],
        scatter: scatter('bit', 'self', 8, BEAST_BROWN, 0.7, 2.6, 1.8, 5, 0.18, 0.7),
      },
    },
    shake: 0.15,
  },
};
