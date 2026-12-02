// What the debug loader needs of the creature mesh path (issue 338, P3 drawing), one module: the pass, the rigs it is
// made from and the set that holds it beside the humanoid's. `@repo/renderer-three/mesh-creatures`.
export { CreatureFigurePass, rigCovers } from './creature-pass';
export { MeshFigureSet } from './figure-set';
export { RIGS } from './rigs/index';
export type { Rig } from './rig';

/**
 * The baked models the 'creatures' group leaves raymarched, and why (the bake's posed error, bake.json: docs/performance.md).
 * Asked for by name they are still drawn, for the compare harness.
 */
export const RAYMARCHED_ONLY: Readonly<Record<string, string>> = {
  cragling: 'its facets depend on the entity seed (baked with seed 0)',
  rubworm: 'its segments undulate with the walk (89 mm off while walking)',
  amber_matron: 'legs written out by hand, not rigged (116 mm off walking)',
  undermarker: 'legs written out by hand, not rigged (98 mm off walking)',
  thread_widow: 'legs written out by hand, not rigged (90 mm off walking)',
  inkwell: 'the blob on its head sways with the clock (51 mm off idle)',
  cellar_heart: 'the heart pulses (111 mm off walking)',
  varnam_shroud: 'the hem ripples with the clock (75 mm off idle)',
  gilt_kite: 'its tail and body sway with the clock (686 mm off idle)',
  blot_grandmother: 'its blob wobbles with the clock (173 mm off idle)',
  study_flood: 'water and bits that move with the clock (95 mm off walking)',
  study_fire: 'flames that rise with the clock (779 mm off)',
  study_grief: 'tears that fall with the clock (73 mm off idle)',
  blot_thief: 'its satchel swings with the stride (144 mm off walking)',
  rasp_mother: 'its arm and fingers reach on an attack (362 mm off)',
  draftsword: 'its sword arm swings on an attack (628 mm off)',
  last_frame:
    'its thin frame and panel shade wrong: a large flat face takes the normals of its edge vertices (the boss rim paints it whole)',
};
