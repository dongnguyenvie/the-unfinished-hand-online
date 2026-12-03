// The shapes of the Emberwright's branches (docs/content/skill-effects.md §4.10): the Kiln is fired clay and crackled
// glaze, Frost-Ink chalk lines and cold ink, the Storm-Nib iron pen nibs with lightning between them. They join the one
// effect program (vendor/gfx/passes/fx.js); nothing here is a program of its own. All of them are in this file.
//
// A held quad (`put`, `upright`) has no life to run, so `vParams.y` carries what its shape needs to know. `life` does not:
// the pass rounds it.

export const EMBER_FX = [] as const;
