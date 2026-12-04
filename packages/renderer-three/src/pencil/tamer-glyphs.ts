// Every shape of the Tamer's branches, in the order they register (docs/content/skill-effects.md §4.11).
import { TAMER_BEAST_FX } from './tamer-beast-glyphs';
import { TAMER_LASH_FX } from './tamer-lash-glyphs';
import { TAMER_PACK_FX } from './tamer-pack-glyphs';
import { TAMER_SHARED_FX } from './tamer-shared-glyphs';

export const TAMER_FX = [...TAMER_SHARED_FX, ...TAMER_PACK_FX, ...TAMER_BEAST_FX, ...TAMER_LASH_FX] as const;
