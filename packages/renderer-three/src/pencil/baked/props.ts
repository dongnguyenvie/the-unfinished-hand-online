// Baked prop meshes (issue 338, P4b): the prop SDFs of the world (`vendor/world/props.js`, `endgame-props.js`) baked
// offline into one .glb a kind (`pnpm bake:props`, apps/web/tools/bake-props.mjs), read back here for the instanced
// props pass (mesh-props/pass.ts).
//
// A file holds a root node with the kind's extras and a child node `v{variant}_lod{level}` for each baked variant and
// level of detail. A variant is a look of the SDF at one seed (or palette): an instance picks the one nearest its own
// seed (`select: 'seed'`) or palette (`'pal'`), and every other difference between instances (scale, turn, tint, the
// sway) is an instance attribute, not a mesh. Vertices are in the prop's own space: scale 1, no turn, base at the origin,
// at rest (the sway is the vertex shader's).
import { Mesh, Matrix3, Vector3, type BufferAttribute, type InterleavedBufferAttribute } from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { MeshoptDecoder } from 'three/examples/jsm/libs/meshopt_decoder.module.js';

/** Floats a vertex: position (3), normal (3), the SDF's material, "open" (the ao term of the world pass' prop branch). */
export const PROP_VERTEX_FLOATS = 8;

export interface BakedPropMesh {
  /** `PROP_VERTEX_FLOATS` a vertex. */
  vertices: Float32Array;
  indices: Uint16Array | Uint32Array;
}

export interface BakedProp {
  id: string;
  /** The world's prop type (`PROPS[i].type`), the number the shaders switch on. */
  type: number;
  /** The SDF's registry numbers: how far it reaches over the ground and how tall it is (scale 1). */
  reach: number;
  height: number;
  /** Largest of the height and twice the reach: what the level of detail is chosen against. */
  size: number;
  /** The seeds and palettes the variants were baked at. */
  variants: { seed: number; pal: number }[];
  select: 'seed' | 'pal' | 'none';
  /** Hash of the SDF source and bake settings the file was made from. */
  shapeHash: string;
  /** `meshes[variant][level]`. */
  meshes: BakedPropMesh[][];
}

interface RootExtras {
  id?: string;
  type?: number;
  reach?: number;
  height?: number;
  size?: number;
  variants?: { seed: number; pal: number }[];
  select?: 'seed' | 'pal' | 'none';
  shapeHash?: string;
}

type Attr = BufferAttribute | InterleavedBufferAttribute;

/** Reads a baked prop from its .glb (meshopt-compressed and quantized, or plain). */
export async function readBakedProp(data: ArrayBuffer): Promise<BakedProp> {
  const loader = new GLTFLoader();
  loader.setMeshoptDecoder(MeshoptDecoder);
  const gltf = await loader.parseAsync(data, '');
  const scene = gltf.scene;
  scene.updateMatrixWorld(true);
  const root = (scene.children[0]?.userData ?? {}) as RootExtras;
  const variants = root.variants ?? [{ seed: 0.5, pal: 0 }];
  const meshes: BakedPropMesh[][] = variants.map(() => []);
  const p = new Vector3();
  const n = new Vector3();
  const normalMatrix = new Matrix3();
  scene.traverse((object) => {
    if (!(object instanceof Mesh)) return;
    const extras = object.userData as { variant?: number; lod?: number };
    const geometry = object.geometry;
    const position = geometry.getAttribute('position') as Attr;
    const normal = geometry.getAttribute('normal') as Attr;
    const material = geometry.getAttribute('_material') as Attr | undefined;
    const open = geometry.getAttribute('_open') as Attr | undefined;
    // The mesh's matrix holds the quantization's scale and offset.
    const world = object.matrixWorld;
    normalMatrix.getNormalMatrix(world);
    const count = position.count;
    const vertices = new Float32Array(count * PROP_VERTEX_FLOATS);
    for (let i = 0; i < count; i++) {
      const o = i * PROP_VERTEX_FLOATS;
      p.fromBufferAttribute(position, i).applyMatrix4(world);
      n.fromBufferAttribute(normal, i).applyMatrix3(normalMatrix).normalize();
      vertices[o] = p.x;
      vertices[o + 1] = p.y;
      vertices[o + 2] = p.z;
      vertices[o + 3] = n.x;
      vertices[o + 4] = n.y;
      vertices[o + 5] = n.z;
      vertices[o + 6] = material ? material.getX(i) : 0;
      vertices[o + 7] = open ? open.getX(i) : 1;
    }
    const index = geometry.index;
    if (!index) throw new Error(`baked prop ${object.name} has no indices`);
    const array = index.array;
    const indices =
      array instanceof Uint16Array || array instanceof Uint32Array
        ? array
        : Uint32Array.from(array as ArrayLike<number>);
    const variant = meshes[extras.variant ?? 0];
    if (variant) variant[extras.lod ?? 0] = { vertices, indices };
  });
  return {
    id: String(root.id ?? ''),
    type: root.type ?? 0,
    reach: root.reach ?? 1,
    height: root.height ?? 1,
    size: root.size ?? Math.max(root.height ?? 1, 2 * (root.reach ?? 1)),
    variants,
    select: root.select ?? 'none',
    shapeHash: String(root.shapeHash ?? ''),
    meshes,
  };
}

/** The variant an instance of seed `seed` and palette `pal` draws: the nearest baked seed (or palette). */
export function pickVariant(prop: BakedProp, seed: number, pal: number): number {
  const v = prop.variants;
  if (prop.select === 'none' || v.length === 1) return 0;
  const want = prop.select === 'seed' ? seed : pal;
  let best = 0;
  let bestD = Infinity;
  for (let i = 0; i < v.length; i++) {
    const d = Math.abs((prop.select === 'seed' ? v[i]!.seed : v[i]!.pal) - want);
    if (d < bestD) {
      bestD = d;
      best = i;
    }
  }
  return best;
}
