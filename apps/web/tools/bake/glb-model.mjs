// glTF writing and mesh clean-up for the model bakes (issue 338): the same document layout as bake-models.mjs (P0b), one
// node per part and level at its joint frame, here with the part's set and the model's set name in the extras.
import { Document } from '@gltf-transform/core';

export const VERTEX_FLOATS = 12;

/**
 * The triangles without the pairs the simplifier can fold onto the same three vertices at a thin spot: both of a pair
 * wound opposite ways (a fin of no thickness), one of a pair wound the same way.
 * @param {Uint32Array} indices
 */
export function dropDoubles(indices) {
  const seen = new Map();
  const drop = new Uint8Array(indices.length / 3);
  for (let f = 0; f < indices.length; f += 3) {
    const t = [indices[f], indices[f + 1], indices[f + 2]];
    const key = [...t].sort((x, y) => x - y).join(',');
    const other = seen.get(key);
    if (other === undefined) {
      seen.set(key, f);
      continue;
    }
    // Same winding when the rotation that puts this triangle's first vertex first gives the other's order.
    const r = indices.subarray(other, other + 3);
    const k = r.indexOf(t[0]);
    const same = r[(k + 1) % 3] === t[1];
    drop[f / 3] = 1;
    if (!same) drop[other / 3] = 1;
  }
  const kept = [];
  for (let f = 0; f < indices.length; f += 3) if (!drop[f / 3]) kept.push(indices[f], indices[f + 1], indices[f + 2]);
  return Uint32Array.from(kept);
}

/** The quaternion (x, y, z, w) of a rotation given by its columns. */
export function quaternion(b) {
  const m = (r, c) => b[c * 3 + r];
  const trace = m(0, 0) + m(1, 1) + m(2, 2);
  let q;
  if (trace > 0) {
    const s = 0.5 / Math.sqrt(trace + 1);
    q = [(m(2, 1) - m(1, 2)) * s, (m(0, 2) - m(2, 0)) * s, (m(1, 0) - m(0, 1)) * s, 0.25 / s];
  } else if (m(0, 0) > m(1, 1) && m(0, 0) > m(2, 2)) {
    const s = 2 * Math.sqrt(1 + m(0, 0) - m(1, 1) - m(2, 2));
    q = [0.25 * s, (m(0, 1) + m(1, 0)) / s, (m(0, 2) + m(2, 0)) / s, (m(2, 1) - m(1, 2)) / s];
  } else if (m(1, 1) > m(2, 2)) {
    const s = 2 * Math.sqrt(1 + m(1, 1) - m(0, 0) - m(2, 2));
    q = [(m(0, 1) + m(1, 0)) / s, 0.25 * s, (m(1, 2) + m(2, 1)) / s, (m(0, 2) - m(2, 0)) / s];
  } else {
    const s = 2 * Math.sqrt(1 + m(2, 2) - m(0, 0) - m(1, 1));
    q = [(m(0, 2) + m(2, 0)) / s, (m(1, 2) + m(2, 1)) / s, 0.25 * s, (m(1, 0) - m(0, 1)) / s];
  }
  const len = Math.hypot(...q);
  return q.map((x) => x / len);
}

/** The glTF document of a model: a root node with the model's extras, then a node per part and level at its joint frame. */
export function gltfDocument(model) {
  const doc = new Document();
  const buffer = doc.createBuffer();
  const scene = doc.createScene(model.archetype);
  const top = doc
    .createNode(model.archetype)
    .setExtras({ archetype: model.archetype, look: model.look, shapeHash: model.shapeHash });
  scene.addChild(top);
  const accessor = (array, type) => doc.createAccessor().setArray(array).setType(type).setBuffer(buffer);
  for (const p of model.parts) {
    const n = p.vertices.length / VERTEX_FLOATS;
    const pos = new Float32Array(n * 3);
    const nrm = new Float32Array(n * 3);
    const outline = new Float32Array(n * 3);
    const mat = new Uint8Array(n);
    const limb = new Int8Array(n);
    const cord = new Uint8Array(n);
    for (let i = 0; i < n; i++) {
      const o = i * VERTEX_FLOATS;
      pos.set(p.vertices.subarray(o, o + 3), i * 3);
      nrm.set(p.vertices.subarray(o + 3, o + 6), i * 3);
      outline.set(p.vertices.subarray(o + 6, o + 9), i * 3);
      mat[i] = p.vertices[o + 9];
      limb[i] = p.vertices[o + 10];
      cord[i] = p.vertices[o + 11];
    }
    const label = p.lod ? `${p.name}_lod${p.lod}` : p.name;
    const prim = doc
      .createPrimitive()
      .setAttribute('POSITION', accessor(pos, 'VEC3'))
      .setAttribute('NORMAL', accessor(nrm, 'VEC3'))
      .setAttribute('_OUTLINE', accessor(outline, 'VEC3'))
      .setAttribute('_MATERIAL', accessor(mat, 'SCALAR'))
      .setAttribute('_LIMB', accessor(limb, 'SCALAR'))
      .setIndices(accessor(p.indices, 'SCALAR'));
    // A bowstring's cord: only parts that have one carry the attribute.
    if (cord.some((c) => c)) prim.setAttribute('_CORD', accessor(cord, 'SCALAR'));
    const node = doc
      .createNode(label)
      .setTranslation([...p.origin])
      .setRotation(quaternion(p.basis))
      .setMesh(doc.createMesh(label).addPrimitive(prim))
      .setExtras({
        part: p.name,
        lod: p.lod,
        limb: p.limb,
        joint: p.joint,
        aim: p.aim,
        origin: [...p.origin],
        basis: [...p.basis],
      });
    top.addChild(node);
  }
  return doc;
}

/**
 * The bytes each part's mesh takes in a .glb (its attributes' and indices' buffer views, as stored: compressed in a
 * meshopt file), by node name (`<part>` and `<part>_lod1`).
 * @param {Uint8Array} glb
 * @returns {Map<string, number>}
 */
export function partBytes(glb) {
  const view = new DataView(glb.buffer, glb.byteOffset, glb.byteLength);
  const json = JSON.parse(new TextDecoder().decode(glb.subarray(20, 20 + view.getUint32(12, true))));
  const out = new Map();
  for (const node of json.nodes) {
    if (node.mesh === undefined) continue;
    const prim = json.meshes[node.mesh].primitives[0];
    const accessors = [...Object.values(prim.attributes), prim.indices];
    let bytes = 0;
    for (const a of accessors) {
      const bv = json.bufferViews[json.accessors[a].bufferView];
      bytes += bv.extensions?.EXT_meshopt_compression?.byteLength ?? bv.byteLength;
    }
    out.set(node.name, bytes);
  }
  return out;
}
