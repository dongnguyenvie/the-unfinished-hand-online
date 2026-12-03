// Rigs of the missiles (vendor/gfx/archetypes/missiles.js).
import type { Rig } from '../rig';

/**
 * The arrow: shaft, head and fletching are one rigid piece, pitched about x by `ePose.x` (`aTilt`). It is thin (a
 * 17 mm shaft, 8 mm fletching), so its grid is fine.
 */
export const ARROW: Rig = {
  name: 'arrow',
  archetype: 'arrow',
  family: 'missiles',
  extra: 0,
  parts: [{ name: 'arrow', mats: [0, 1, 2], voxel: 0.003, error: 0.15 }],
  moves: 'the whole arrow, pitched by ePose.x',
  still: '',
  glsl: `
void partFrame(int part, out vec3 o, out mat3 b) {
  o = vec3(0.0);
  b = transpose(myz(-ePose.x));
}
int ownerOf(vec3 p, float mat, float d) { return P_ARROW; }
`,
};

export const MISSILE_RIGS: readonly Rig[] = [ARROW];
