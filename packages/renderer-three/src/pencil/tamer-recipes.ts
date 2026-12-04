// The Tamer's branch skills' recipes, a file a branch (docs/content/skill-effects.md §4.11); skill-vfx.ts has the trunk's.
import type { SkillFxRecipe } from './skill-vfx';
import { BEAST_RECIPES } from './tamer-beast-recipes';
import { LASH_RECIPES } from './tamer-lash-recipes';
import { PACK_RECIPES } from './tamer-pack-recipes';

export const TAMER_RECIPES: Record<string, SkillFxRecipe> = { ...PACK_RECIPES, ...BEAST_RECIPES, ...LASH_RECIPES };
