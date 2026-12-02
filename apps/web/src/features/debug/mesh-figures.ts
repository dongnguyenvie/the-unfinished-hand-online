// Debug only (issue 338, phase P1): the baked figure meshes drawn in place of the raymarched figures they cover. The
// debug kit (`__debug.meshFigures`) and the compare harness (src/dev/compare) load them from here; nothing in a
// production build imports this module. One baked model so far: the humanoid in the warden's kit
// (apps/web/src/assets/models/humanoid-sword.glb, made by `pnpm bake:models` and copied there by hand).
import type { PencilView } from '@repo/renderer-three/pencil';

if (import.meta.env.VITE_DEBUG_TOOLS !== '1') throw new Error('mesh figures are debug only (VITE_DEBUG_TOOLS=1)');

/** The archetypes a baked model exists for, and its file. */
const MODELS: Record<string, () => Promise<string>> = {
  humanoid: () => import('../../assets/models/humanoid-sword.glb?url').then((m: { default: string }) => m.default),
};

type Pass = import('@repo/renderer-three/mesh-figures').MeshFigurePass;
const passes = new Map<WebGL2RenderingContext, Map<string, Promise<Pass>>>();

/** The archetypes `meshFigures` can draw. */
export const MESH_ARCHETYPES = Object.keys(MODELS);

async function load(gl: WebGL2RenderingContext, archetype: string): Promise<Pass> {
  const url = await MODELS[archetype]!();
  const [{ MeshFigurePass }, { readBakedGlb }, data] = await Promise.all([
    import('@repo/renderer-three/mesh-figures'),
    import('@repo/renderer-three/baked'),
    fetch(url).then((r) => {
      if (!r.ok) throw new Error(`${url}: ${r.status}`);
      return r.arrayBuffer();
    }),
  ]);
  return new MeshFigurePass(gl, await readBakedGlb(data));
}

/**
 * Draws the figures of `archetypes` as baked meshes from now on (those with a model: `MESH_ARCHETYPES`); null or an
 * empty list goes back to raymarching all. Returns the archetypes drawn as meshes. A pass is made once per context.
 */
export async function useMeshFigures(view: PencilView, archetypes: readonly string[] | null): Promise<string[]> {
  const wanted = (archetypes ?? []).filter((a) => a in MODELS);
  // One pass draws one archetype for now (P1 bakes the humanoid only).
  const archetype = wanted[0];
  if (!archetype) {
    view.useMeshFigures(null);
    return [];
  }
  const gl = view.renderer.gl as WebGL2RenderingContext;
  let byArchetype = passes.get(gl);
  if (!byArchetype) passes.set(gl, (byArchetype = new Map()));
  let pass = byArchetype.get(archetype);
  if (!pass) byArchetype.set(archetype, (pass = load(gl, archetype)));
  view.useMeshFigures(await pass);
  return [archetype];
}

/** The pass's level-0 mesh numbers (vertices, triangles, seam vertices), when one is made. */
export async function meshFigureStats(view: PencilView, archetype = 'humanoid'): Promise<Pass['stats'] | null> {
  const pass = passes.get(view.renderer.gl as WebGL2RenderingContext)?.get(archetype);
  return pass ? (await pass).stats : null;
}
