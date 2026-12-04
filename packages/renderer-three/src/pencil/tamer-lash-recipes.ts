// The Lead-Lash's casts (docs/content/skill-effects.md §4.11): its branch skills' recipes, which take their place in
// skill-vfx.ts's table. Pewter and rust, a whip, hooks and taut lead-grey lines. What stands on a held foe or runs
// along a lead (the knot, the turned eyes, the ring of whip strokes, the cords of The Whole String, the dust where a
// reel lands) is tamer-lash.ts's, which knows the lines.
import { FX_COLORS } from './pencil-fx';
import type { SkillFxRecipe } from './skill-vfx';
import { LASH_PEWTER, LASH_RUST } from './tamer-colors';
import { DEG, WIND, dustUp, flat, line, more, scatter, under, upright, type Stamp } from './tamer-stamps';

const { CHAR } = FX_COLORS;

/** A loop of rope whirled over the caster's head until the release. */
const whirl = (size: number, spin: number): Stamp =>
  more(upright('loop', 'self', size, WIND, 2.2, LASH_PEWTER), { follow: true, spin });

export const LASH_RECIPES: Record<string, SkillFxRecipe> = {
  sketch_moth: {
    wind: { stamps: [{ ...upright('inkblot', 'self', 0.3, WIND, 1.4, LASH_PEWTER), alpha: 0.6 }] },
    release: { stamps: [], scatter: scatter('mote', 'self', 6, LASH_PEWTER, 0.5, 1.2, 0.5, 0, 0.09, 0.8) },
  },
  // The cast of the hook: the loop whirls, and the whip cracks where it goes.
  the_lead: {
    wind: { stamps: [whirl(0.38, 11)] },
    release: { stamps: [upright('spikes', 'aim', 0.6, 0.2, 1.2, LASH_RUST)] },
  },
  set_them_on: {
    wind: { stamps: [under('scrawl', 0.7, WIND, LASH_RUST)] },
    release: { stamps: [flat('dashring', 'aim', 1.1, 0.4, LASH_RUST)] },
  },
  reel_in: {
    wind: { stamps: [line('dots', 0, 0.07, WIND, LASH_PEWTER)] },
    release: { stamps: [], scatter: dustUp('self', 4) },
  },
  the_string: {
    wind: { stamps: [under('loop', 1.6, WIND, LASH_PEWTER)] },
    release: {
      stamps: [flat('shock', 'self', 2.4, 0.45, LASH_PEWTER), upright('spikes', 'self', 0.8, 0.22, 1.2, LASH_RUST)],
      scatter: scatter('bit', 'self', 8, LASH_RUST, 0.5, 1.6, 2.2, 6, 0.1, 0.5),
    },
    shake: 0.12,
  },
  // The swing itself: round the held foe, or where the lash goes without one.
  whipcrack: {
    wind: {
      stamps: [
        whirl(0.45, 14),
        { ...flat('arc', 'self', 1.2, WIND, LASH_PEWTER), turn: 70 * DEG, ahead: 0.6, alpha: 0.5 },
      ],
    },
    release: { stamps: [] },
    onHit: { stamps: [upright('asterisk', 'self', 0.25, 0.7, 2.2, CHAR)] },
    pack: { release: { stamps: [upright('burst', 'self', 0.35, 0.18, 1, LASH_RUST)] } },
  },
};
