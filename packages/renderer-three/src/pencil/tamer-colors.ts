// The three colour families of the Tamer's branches (docs/content/skill-effects.md §4.12), apart from the shapes so that
// both the shapes and the recipes can name them. The Pack is warm grass green, the Great Beast dark brown and amber, the
// Lead-Lash pewter and rust. An enemy's is always the same dark red.
import type { Vec3 } from './pencil-types';

export const PACK_GREEN: Vec3 = [0.35, 0.55, 0.13];
export const PACK_LIGHT: Vec3 = [0.62, 0.76, 0.27];
export const BEAST_BROWN: Vec3 = [0.34, 0.19, 0.07];
export const BEAST_AMBER: Vec3 = [0.91, 0.58, 0.09];
export const LASH_PEWTER: Vec3 = [0.44, 0.47, 0.54];
export const LASH_RUST: Vec3 = [0.72, 0.3, 0.09];
export const TAMER_FOE: Vec3 = [0.5, 0.06, 0.05];
/** The Tamer's own ochre, for the trunk's skills and for a Tamer whose branch is not known. */
export const TAMER_OCHRE: Vec3 = [0.7, 0.51, 0.22];

/** A Tamer's look: its branch, or none known. The index of `TAMER_MAIN` and `TAMER_SECOND`. */
export const STYLE_PACK = 0;
export const STYLE_BEAST = 1;
export const STYLE_LASH = 2;
export const STYLE_NONE = 3;
export const TAMER_MAIN: readonly Vec3[] = [PACK_GREEN, BEAST_AMBER, LASH_RUST, TAMER_OCHRE];
export const TAMER_SECOND: readonly Vec3[] = [PACK_LIGHT, BEAST_BROWN, LASH_PEWTER, TAMER_OCHRE];
