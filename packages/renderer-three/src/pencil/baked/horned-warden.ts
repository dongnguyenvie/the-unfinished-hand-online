// The Ink-Horned Warden, the boss `overdrawn_colossus` (its archetype keeps the content's name, `colossus`): drawn only
// as meshes (`def.meshOnly`, issue 338). Its model and clips are made from Cethiel's Dragon 3D (CC0 1.0,
// THIRD_PARTY_NOTICES.md) by apps/web/tools/monsters; its moves are ../horned-warden-moves.ts.
import { registerArchetype } from '../vendor/gfx/passes/entities.js';
import { beastSurface, crossed, laid, pressed } from './beast-surface';

/** The bit of `PencilEntity.extra` that sets the wire horn burning (1, 2 and 4 are other monsters' states). */
export const HORN_BURNS = 8;

registerArchetype({
  id: 'colossus',
  meshOnly: true,
  model: 'ink_horned_warden',
  // The sphere round every clip, and the standing body's for the level.
  boundY: 0.75,
  boundR: 1.99,
  lodR: 1.15,
  standIn: { body: 'winged', height: 1.5, radius: 0.55, stride: 2.45, horns: 0.6, tail: -0.9 },
  // Lilac graphite, wing paper and sanguine: the surface's own and not the row's, which would change the content's hash.
  pencils: [
    [0.371, 0.314, 0.468],
    [0.807, 0.731, 0.617],
    [0.617, 0.098, 0.076],
  ],
  glsl: beastSurface({
    body: crossed(12, 9, 0.3, 0.9),
    second: laid(15),
    accent: pressed(0.5),
    line: `if (ePart == P_WIRE && mod(eExtra, ${HORN_BURNS * 2}.0) > ${HORN_BURNS - 1}.5) { s.albedo = eColC; s.cover = 1.0; s.solid = 0.8; s.glow = 0.8; }`,
  }),
});
