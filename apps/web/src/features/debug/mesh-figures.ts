// Debug only (issue 338): the baked figure meshes drawn in place of the raymarched figures they cover. The debug kit
// (`__debug.meshFigures`) and the compare harness (src/dev/compare) load them from here; nothing in a production build
// imports this module. A baked archetype is its rig (packages/renderer-three/src/pencil/baked) and its baked files
// (apps/web/src/assets/models, `pnpm bake:humanoid` for the humanoid).
import type { PencilView } from '@repo/renderer-three/pencil';

if (import.meta.env.VITE_DEBUG_TOOLS !== '1') throw new Error('mesh figures are debug only (VITE_DEBUG_TOOLS=1)');

type Rig = import('@repo/renderer-three/mesh-figures').FigureRig;
type Url = Promise<{ default: string }>;

/** The archetypes baked: the rig, and the files that hold its parts. */
const MODELS: Record<string, { rig: () => Promise<Rig>; files: () => Url[] }> = {
  humanoid: {
    rig: () => import('@repo/renderer-three/humanoid-rig').then((m) => m.HUMANOID_RIG),
    files: () => [
      import('../../assets/models/humanoid-body.glb?url') as Url,
      import('../../assets/models/humanoid-hair.glb?url') as Url,
      import('../../assets/models/humanoid-kits.glb?url') as Url,
      import('../../assets/models/humanoid-cloaks.glb?url') as Url,
    ],
  },
};

type Pass = import('@repo/renderer-three/mesh-figures').MeshFigurePass;
const passes = new Map<WebGL2RenderingContext, Map<string, Promise<Pass>>>();

/** The archetypes `meshFigures` can draw. */
export const MESH_ARCHETYPES = Object.keys(MODELS);

async function fetchModel(url: Url): Promise<ArrayBuffer> {
  const { default: at } = await url;
  const r = await fetch(at);
  if (!r.ok) throw new Error(`${at}: ${r.status}`);
  return r.arrayBuffer();
}

async function load(gl: WebGL2RenderingContext, archetype: string): Promise<Pass> {
  const model = MODELS[archetype]!;
  const [{ MeshFigurePass }, { readBakedGlb }, rig, files] = await Promise.all([
    import('@repo/renderer-three/mesh-figures'),
    import('@repo/renderer-three/baked'),
    model.rig(),
    Promise.all(model.files().map(fetchModel)),
  ]);
  return new MeshFigurePass(gl, rig, await Promise.all(files.map((f) => readBakedGlb(f))));
}

/**
 * Draws the figures of `archetypes` as baked meshes from now on (those with a model: `MESH_ARCHETYPES`); null or an
 * empty list goes back to raymarching all. Returns the archetypes drawn as meshes. A pass is made once per context.
 */
export async function useMeshFigures(view: PencilView, archetypes: readonly string[] | null): Promise<string[]> {
  const wanted = (archetypes ?? []).filter((a) => a in MODELS);
  // One pass draws one archetype for now (the view takes one).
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

/** The pass's level-0 mesh numbers and last frame's draws, when one is made. */
export async function meshFigureStats(view: PencilView, archetype = 'humanoid'): Promise<Pass['stats'] | null> {
  const pass = passes.get(view.renderer.gl as WebGL2RenderingContext)?.get(archetype);
  return pass ? (await pass).stats : null;
}
