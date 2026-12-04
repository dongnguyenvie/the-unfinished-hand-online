// What the figures' production switch (../mesh-figures.ts) loads, one chunk of its own: a page without the switch and
// without a figure drawn only as meshes never fetches this code. For an archetype it names the files its passes are made
// from, and makes them:
//   - the humanoid: its four .glb (figure-pass.ts);
//   - `hero`, no archetype but the players' figure in the new style (PencilView.setHeroStyle): hero.bin (../hero);
//   - a creature, pet, drop or missile: a .glb a rig (creature-pass.ts), every rig of the archetype whose file is there
//     (a drop has one a kind), but those RAYMARCHED_ONLY names (the bake's posed error);
//   - a figure drawn only as meshes (`def.meshOnly`, issue 338): its .glb and its clips (`<model>.clips.bin`,
//     clips.ts), played by a rig made from the clip file's header.
// A file the build does not have leaves its rig out; an archetype with none stays raymarched.
import type { GearPass } from '../gear/pass';
import { HeroPass, readHero } from '../hero';
import type { Program } from '../vendor/gfx/gl.js';
import { ARCHETYPES } from '../vendor/gfx/passes/entities.js';
import { clipBoxes } from './clip-boxes';
import { clipRig, readClips, uploadClips } from './clips';
import { CreatureFigurePass } from './creature-pass';
import { RAYMARCHED_ONLY } from './creatures';
import { MeshFigurePass } from './figure-pass';
import { MeshFigureSet, type AnyPass } from './figure-set';
import { HUMANOID_RIG } from './humanoid-rig';
import { RAW_MAGIC, readBakedGlb, readBakedRaw, type BakedModel } from './model';
import { RIGS } from './rigs/index';

export { MeshFigureSet };

/** A model file in either form (model.ts): the bake's .glb, or the raw form (a test's, made in code). */
const readModel = (b: ArrayBuffer): Promise<BakedModel> =>
  b.byteLength >= 4 && new Uint32Array(b, 0, 1)[0] === RAW_MAGIC ? Promise.resolve(readBakedRaw(b)) : readBakedGlb(b);

const HERO_FILES = ['hero.bin'];
const HUMANOID_FILES = ['humanoid-body.glb', 'humanoid-hair.glb', 'humanoid-kits.glb', 'humanoid-cloaks.glb'];

interface MeshOnlyDef {
  meshOnly?: boolean;
  /** The model's name (`<model>.glb`, `<model>.clips.bin`); the archetype's id when not given. */
  model?: string;
  /** What its clips fill, for the sprite cache (clip-boxes.ts). */
  boxes?: Float32Array;
}

/** The model whose clips an archetype's meshes play, or null when they are baked from its raymarched figure. */
function clipModelOf(archetype: string): string | null {
  const def = ARCHETYPES.get(archetype) as MeshOnlyDef | undefined;
  return def?.meshOnly ? (def.model ?? archetype) : null;
}

/** The files an archetype's passes are made from (by base name), or null when it has none in `have`. */
export function filesOf(archetype: string, have: (name: string) => boolean): string[] | null {
  if (archetype === 'humanoid') return HUMANOID_FILES.every(have) ? HUMANOID_FILES : null;
  if (archetype === 'hero') return HERO_FILES.every(have) ? HERO_FILES : null;
  const model = clipModelOf(archetype);
  if (model) {
    const files = [`${model}.glb`, `${model}.clips.bin`];
    return files.every(have) ? files : null;
  }
  const files = RIGS.filter((r) => r.archetype === archetype && !(r.name in RAYMARCHED_ONLY))
    .map((r) => `${r.name}.glb`)
    .filter(have);
  return files.length ? files : null;
}

/**
 * The archetype's passes from its files' bytes (in `filesOf`'s order); their programs start compiling. With `share`,
 * models whose programs are the same use one (ANGLE D3D11, where each program's first draw compiles again for the GPU).
 */
export async function makePasses(
  gl: WebGL2RenderingContext,
  archetype: string,
  files: readonly string[],
  bytes: readonly ArrayBuffer[],
  gear: GearPass,
  share = false,
): Promise<AnyPass[]> {
  if (archetype === 'humanoid') return [new MeshFigurePass(gl, HUMANOID_RIG, await Promise.all(bytes.map(readModel)))];
  if (archetype === 'hero') return [new HeroPass(gl, await readHero(bytes[0]!), gear, bytes[0]!.byteLength)];
  if (clipModelOf(archetype)) {
    const clips = readClips(bytes[1]!);
    const model = await readModel(bytes[0]!);
    const pass = new CreatureFigurePass(gl, model, clipRig(clips, archetype));
    pass.clips = uploadClips(gl, clips);
    (ARCHETYPES.get(archetype) as MeshOnlyDef).boxes = clipBoxes(model, clips);
    return [pass];
  }
  const out: AnyPass[] = [];
  const shared = share ? new Map<string, Program>() : undefined;
  for (let i = 0; i < files.length; i++) {
    const name = files[i]!.replace(/\.glb$/, '');
    const rig = RIGS.find((r) => r.name === name)!;
    out.push(new CreatureFigurePass(gl, await readModel(bytes[i]!), rig, shared));
  }
  return out;
}
