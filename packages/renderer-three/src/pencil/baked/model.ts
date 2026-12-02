// Baked figure meshes (issue 338): the figure SDFs, baked offline into rigid part meshes (`pnpm bake:models`,
// apps/web/tools/bake-models.mjs), read back into the vertex layout of the gear pass (gear/mesh.ts VERTEX_FLOATS), so
// one instanced mesh path can draw them. Phase P0b: read only, not drawn yet (P1 places the parts from SKELETON).
//
// Two file forms of the same model, compared in the P0b PR:
// - glTF binary (.glb), meshopt-compressed and quantized: one node per part and level of detail, POSITION, NORMAL and
//   the custom attributes _OUTLINE (hull direction), _MATERIAL (the SDF's material) and _LIMB (-1, 0, 1). Node extras
//   hold the part, its joint frame and its level. Blender and other tools open it.
// - raw (.bin, `RAW_MAGIC`): the same parts as Float32 vertices already in the gear layout and Uint16 indices, read
//   with no decoding.
// A part's vertices are in its joint-local space: figure = origin + basis * local, with the frame from the same
// SKELETON joints at rest (origin, basis columns).
import { Matrix3, Mesh, Vector3, type BufferAttribute, type InterleavedBufferAttribute } from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { MeshoptDecoder } from 'three/examples/jsm/libs/meshopt_decoder.module.js';

import { VERTEX_FLOATS } from '../gear/mesh';

export interface BakedPart {
  /** The part (`head`, `armL`, `blade`, ...): the node name of level 0. */
  name: string;
  /** Level of detail: 0 full, 1 far. */
  lod: number;
  /** -1 left, 1 right, 0 middle (the gear layout's limb). */
  limb: number;
  /** The SKELETON joint the part hangs from, and the one its y axis points to ('' for the figure's axes). */
  joint: string;
  aim: string;
  /** The joint frame at rest, in figure space: origin (3) and basis columns (9). */
  origin: Float32Array;
  basis: Float32Array;
  /** `VERTEX_FLOATS` a vertex, joint-local. */
  vertices: Float32Array;
  indices: Uint16Array;
}

export interface BakedModel {
  archetype: string;
  look: string;
  /** Hash of the SDF source and bake settings the model was made from. */
  shapeHash: string;
  parts: BakedPart[];
}

interface PartExtras {
  part?: string;
  lod?: number;
  limb?: number;
  joint?: string;
  aim?: string;
  origin?: number[];
  basis?: number[];
}

type Attr = BufferAttribute | InterleavedBufferAttribute;

/** Reads a baked model from a .glb (meshopt-compressed or plain). */
export async function readBakedGlb(data: ArrayBuffer): Promise<BakedModel> {
  const loader = new GLTFLoader();
  loader.setMeshoptDecoder(MeshoptDecoder);
  const gltf = await loader.parseAsync(data, '');
  const scene = gltf.scene;
  scene.updateMatrixWorld(true);
  const root = (scene.children[0]?.userData ?? {}) as Record<string, unknown>;
  const parts: BakedPart[] = [];
  const p = new Vector3();
  const n = new Vector3();
  const normalMatrix = new Matrix3();
  scene.traverse((object) => {
    if (!(object instanceof Mesh)) return;
    const extras = object.userData as PartExtras;
    const geometry = object.geometry;
    const position = geometry.getAttribute('position') as Attr;
    const normal = geometry.getAttribute('normal') as Attr;
    const outline = geometry.getAttribute('_outline') as Attr | undefined;
    const material = geometry.getAttribute('_material') as Attr | undefined;
    const limbs = geometry.getAttribute('_limb') as Attr | undefined;
    const cord = geometry.getAttribute('_cord') as Attr | undefined;
    const origin = new Float32Array(extras.origin ?? [0, 0, 0]);
    const basis = new Float32Array(extras.basis ?? [1, 0, 0, 0, 1, 0, 0, 0, 1]);
    // The mesh's matrix holds its joint frame and the quantization's scale and offset: take it to figure space, then
    // back through the joint frame (transposed basis: it is a rotation).
    const world = object.matrixWorld;
    normalMatrix.getNormalMatrix(world);
    const count = position.count;
    const vertices = new Float32Array(count * VERTEX_FLOATS);
    const toLocal = (v: Vector3, shift: boolean, at: number): void => {
      if (shift) v.set(v.x - origin[0]!, v.y - origin[1]!, v.z - origin[2]!);
      vertices[at] = v.x * basis[0]! + v.y * basis[1]! + v.z * basis[2]!;
      vertices[at + 1] = v.x * basis[3]! + v.y * basis[4]! + v.z * basis[5]!;
      vertices[at + 2] = v.x * basis[6]! + v.y * basis[7]! + v.z * basis[8]!;
    };
    for (let i = 0; i < count; i++) {
      const o = i * VERTEX_FLOATS;
      toLocal(p.fromBufferAttribute(position, i).applyMatrix4(world), true, o);
      toLocal(n.fromBufferAttribute(normal, i).applyMatrix3(normalMatrix).normalize(), false, o + 3);
      if (outline) toLocal(n.fromBufferAttribute(outline, i).applyMatrix3(normalMatrix).normalize(), false, o + 6);
      else vertices.copyWithin(o + 6, o + 3, o + 6);
      vertices[o + 9] = material ? material.getX(i) : 0;
      vertices[o + 10] = limbs ? limbs.getX(i) : (extras.limb ?? 0);
      vertices[o + 11] = cord ? cord.getX(i) : 0;
    }
    const index = geometry.index;
    if (!index) throw new Error(`baked part ${object.name} has no indices`);
    parts.push({
      name: extras.part ?? object.name,
      lod: extras.lod ?? 0,
      limb: extras.limb ?? 0,
      joint: extras.joint ?? '',
      aim: extras.aim ?? '',
      origin,
      basis,
      vertices,
      indices: index.array instanceof Uint16Array ? index.array : Uint16Array.from(index.array as ArrayLike<number>),
    });
  });
  return {
    archetype: String(root['archetype'] ?? ''),
    look: String(root['look'] ?? ''),
    shapeHash: String(root['shapeHash'] ?? ''),
    parts,
  };
}

/** "BWM1": the raw form's first word, little-endian. */
export const RAW_MAGIC = 0x314d5742;

// Raw layout, little-endian: u32 magic, u32 header bytes, then a JSON header (UTF-8, padded with spaces to 4 bytes)
// `{ archetype, look, shapeHash, parts: [{ name, lod, limb, joint, aim, origin, basis, vertices, indices }] }` with
// vertex and index counts, then for each part its Float32 vertices and Uint16 indices (padded to 4 bytes), in order.

interface RawHeader extends Omit<BakedModel, 'parts'> {
  parts: (Omit<BakedPart, 'origin' | 'basis' | 'vertices' | 'indices'> & {
    origin: number[];
    basis: number[];
    vertices: number;
    indices: number;
  })[];
}

/** Reads a baked model from its raw form: the arrays are views on `data`, nothing is copied. */
export function readBakedRaw(data: ArrayBuffer): BakedModel {
  const head = new Uint32Array(data, 0, 2);
  if (head[0] !== RAW_MAGIC) throw new Error('not a baked model');
  const json = JSON.parse(new TextDecoder().decode(new Uint8Array(data, 8, head[1]))) as RawHeader;
  let at = 8 + head[1]!;
  const parts = json.parts.map((part) => {
    const vertices = new Float32Array(data, at, part.vertices * VERTEX_FLOATS);
    at += vertices.byteLength;
    const indices = new Uint16Array(data, at, part.indices);
    at += (indices.byteLength + 3) & ~3;
    return { ...part, origin: new Float32Array(part.origin), basis: new Float32Array(part.basis), vertices, indices };
  });
  return { archetype: json.archetype, look: json.look, shapeHash: json.shapeHash, parts };
}

/** Writes a baked model in its raw form (the bake tool). */
export function writeBakedRaw(model: BakedModel): Uint8Array {
  const header: RawHeader = {
    archetype: model.archetype,
    look: model.look,
    shapeHash: model.shapeHash,
    parts: model.parts.map((p) => ({
      name: p.name,
      lod: p.lod,
      limb: p.limb,
      joint: p.joint,
      aim: p.aim,
      origin: [...p.origin],
      basis: [...p.basis],
      vertices: p.vertices.length / VERTEX_FLOATS,
      indices: p.indices.length,
    })),
  };
  let text = new TextEncoder().encode(JSON.stringify(header));
  const padded = (text.length + 3) & ~3;
  if (padded !== text.length) {
    const t = new Uint8Array(padded).fill(0x20);
    t.set(text);
    text = t;
  }
  let size = 8 + text.length;
  for (const p of model.parts) size += p.vertices.byteLength + ((p.indices.byteLength + 3) & ~3);
  const out = new Uint8Array(size);
  const words = new Uint32Array(out.buffer, 0, 2);
  words[0] = RAW_MAGIC;
  words[1] = text.length;
  out.set(text, 8);
  let at = 8 + text.length;
  for (const p of model.parts) {
    out.set(new Uint8Array(p.vertices.buffer, p.vertices.byteOffset, p.vertices.byteLength), at);
    at += p.vertices.byteLength;
    out.set(new Uint8Array(p.indices.buffer, p.indices.byteOffset, p.indices.byteLength), at);
    at += (p.indices.byteLength + 3) & ~3;
  }
  return out;
}
