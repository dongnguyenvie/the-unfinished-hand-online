// The marks of the Strider's branches (docs/content/skill-effects.md §4.10). Each branch has a shape and a colour family
// of its own, so they are told apart without reading a word: needle, thread and stitches for the Needle, folded paper and
// long open strokes for the Wind-Bow, thorned vines, cords and drops for the Bramble. They are shapes of the effect pass
// (vendor/gfx/passes/fx.js), on the page `strider` where the pass has pages (§6.5); nothing here is a program of its own.
//
// A held quad (`put`, `upright`) has no life to run, so `vParams.y` carries what its shape needs to know. `life` does not:
// the pass rounds it.
import { registerFx } from './vendor/gfx/passes/fx.js';
import type { Vec3 } from './pencil-types';

export const STRIDER_FX = [] as const;

/** Registers one of these shapes. A pass without pages takes no third argument and leaves it. */
export const striderShape = (id: (typeof STRIDER_FX)[number], glsl: string): void => {
  (registerFx as unknown as (id: string, glsl: string, page: string) => void)(id, glsl, 'strider');
};

/** The branches' pencils: dark steel and mustard thread; pale teal and paper; dark green and violet venom. */
export const STRIDER_COLORS = {
  STEEL: [0.29, 0.33, 0.41],
  THREAD: [0.85, 0.63, 0.13],
  TEAL: [0.55, 0.82, 0.77],
  PAPER: [0.95, 0.92, 0.85],
  VINE: [0.2, 0.39, 0.24],
  VENOM: [0.54, 0.31, 0.68],
} as const satisfies Record<string, Vec3>;
