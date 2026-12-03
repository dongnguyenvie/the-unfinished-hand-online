// What an archetype is drawn from as baked meshes when its model is not its own raymarched figure's (figure-load.ts).
import { ARCHETYPES } from '../vendor/gfx/passes/entities.js';

/** An archetype's other figure (`def.mesh`): its model and clips, its surface in part space and its bounds. */
export interface MeshDef {
  /** `<model>.glb` and `<model>.clips.bin`. */
  model: string;
  glsl: string;
  boundY: number;
  boundR: number;
  outline?: number;
  again?: number;
  lodR?: number;
}

export const meshDefOf = (archetype: string): MeshDef | undefined =>
  (ARCHETYPES.get(archetype) as { mesh?: MeshDef } | undefined)?.mesh;
