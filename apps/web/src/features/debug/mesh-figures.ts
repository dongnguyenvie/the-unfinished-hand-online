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
type Creature = import('@repo/renderer-three/mesh-creatures').CreatureFigurePass;
const passes = new Map<WebGL2RenderingContext, Map<string, Promise<Pass>>>();
const creaturePasses = new Map<WebGL2RenderingContext, Map<string, Promise<Creature>>>();

// The creature, pet, drop and arrow models (`pnpm bake:creatures`, issue 338 P3): one .glb a rig, by the rig's name.
// Behind the flag, so a production build (no VITE_DEBUG_TOOLS) does not copy the 51 files into its assets.
const CREATURE_FILES: Record<string, () => Promise<string>> =
  import.meta.env.VITE_DEBUG_TOOLS === '1'
    ? import.meta.glob<string>('../../assets/models/*.glb', { query: '?url', import: 'default' })
    : {};
const creatureFile = (name: string): (() => Promise<string>) | undefined =>
  CREATURE_FILES[`../../assets/models/${name}.glb`];

/** The archetypes `meshFigures` can draw: the humanoid and every baked creature, pet, drop and missile. */
export const MESH_ARCHETYPES = [
  ...Object.keys(MODELS),
  ...Object.keys(CREATURE_FILES).map((f) => /([^/]+)\.glb$/.exec(f)![1]!),
].filter((a) => !a.startsWith('humanoid-'));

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

async function loadCreature(gl: WebGL2RenderingContext, name: string): Promise<Creature> {
  const file = creatureFile(name);
  if (!file) throw new Error(`no baked model ${name}`);
  const url = await file();
  const [{ CreatureFigurePass, RIGS }, { readBakedGlb }, data] = await Promise.all([
    import('@repo/renderer-three/mesh-creatures'),
    import('@repo/renderer-three/baked'),
    fetch(url).then((r) => {
      if (!r.ok) throw new Error(`${url}: ${r.status}`);
      return r.arrayBuffer();
    }),
  ]);
  const rig = RIGS.find((r) => r.name === name);
  if (!rig) throw new Error(`no rig ${name}`);
  return new CreatureFigurePass(gl, await readBakedGlb(data), rig);
}

/** The model names a request names: an archetype's (a drop's are `drop-<kind>`, all of them for 'drop'). */
async function creatureNames(wanted: readonly string[]): Promise<string[]> {
  const { RIGS } = await import('@repo/renderer-three/mesh-creatures');
  const out: string[] = [];
  for (const w of wanted)
    for (const r of RIGS) if ((r.name === w || r.archetype === w) && creatureFile(r.name)) out.push(r.name);
  return out;
}

/**
 * Draws the figures of `archetypes` as baked meshes from now on (those with a model: `MESH_ARCHETYPES`; 'creatures'
 * stands for every baked creature, pet, drop and missile); null or an empty list goes back to raymarching all.
 * Returns the archetypes drawn as meshes. A pass is made once per context. `lod`: every pass' level 0 or 1 always
 * (default: level 1 for a figure under 300 px across).
 */
export async function useMeshFigures(
  view: PencilView,
  archetypes: readonly string[] | null,
  options: { lod?: 0 | 1 } = {},
): Promise<string[]> {
  let wanted = archetypes ?? [];
  if (wanted.includes('creatures')) {
    // Every baked model the bake's posed error lets the mesh path draw (RAYMARCHED_ONLY leaves the rest).
    const { RAYMARCHED_ONLY } = await import('@repo/renderer-three/mesh-creatures');
    wanted = [
      ...wanted.filter((a) => a !== 'creatures'),
      ...(await creatureNames(MESH_ARCHETYPES)).filter((n) => !(n in RAYMARCHED_ONLY)),
    ];
  }
  const humanoid = wanted.includes('humanoid') ? 'humanoid' : undefined;
  const names = await creatureNames(wanted.filter((a) => a !== 'humanoid'));
  if (!humanoid && !names.length) {
    view.useMeshFigures(null);
    return [];
  }
  const gl = view.renderer.gl as WebGL2RenderingContext;
  const list: (Pass | Creature)[] = [];
  if (humanoid) {
    let byArchetype = passes.get(gl);
    if (!byArchetype) passes.set(gl, (byArchetype = new Map()));
    let pass = byArchetype.get(humanoid);
    if (!pass) byArchetype.set(humanoid, (pass = load(gl, humanoid)));
    const made = await pass;
    made.level1Across = options.lod === 0 ? 0 : options.lod === 1 ? Infinity : 300;
    list.push(made);
  }
  let byName = creaturePasses.get(gl);
  if (!byName) creaturePasses.set(gl, (byName = new Map()));
  for (const name of names) {
    let pass = byName.get(name);
    if (!pass) byName.set(name, (pass = loadCreature(gl, name)));
    const made = await pass;
    // Level 0 always, level 1 always, or by on-screen size (the pass' default, 300 px).
    made.level1Across = options.lod === 0 ? 0 : options.lod === 1 ? Infinity : 300;
    list.push(made);
  }
  const { MeshFigureSet } = await import('@repo/renderer-three/mesh-creatures');
  view.useMeshFigures(new MeshFigureSet(gl, list));
  return [...new Set([...(humanoid ? [humanoid] : []), ...names])];
}

/** The pass's level-0 mesh numbers (and, for the humanoid, last frame's draws), when one is made. */
export async function meshFigureStats(
  view: PencilView,
  archetype = 'humanoid',
): Promise<Pass['stats'] | Creature['stats'] | null> {
  const gl = view.renderer.gl as WebGL2RenderingContext;
  const pass = passes.get(gl)?.get(archetype) ?? creaturePasses.get(gl)?.get(archetype);
  return pass ? (await pass).stats : null;
}
