// Reads the baked props' file (issue 338 P4): `pnpm bake:props` turns the world's prop SDFs
// (`vendor/world/prop-shapes.js`) into one deflated file of every kind, variant and level of detail; its layout is
// described where it is written (apps/web/tools/bake/prop-mesh.mjs `pack`). Inflated, what is left is putting the planes
// of bytes back together, a few milliseconds.
//
// A variant is a look of the SDF at one seed (or palette): an instance picks the one nearest its own seed
// (`select: 'seed'`) or palette (`'pal'`), and every other difference between instances (scale, turn, tint, the sway) is
// an instance attribute, not a mesh. Vertices are in the prop's own space: scale 1, no turn, base at the origin, at rest.

/** Bytes a vertex: position and material | open << 8 (u16 x 4), normal and push direction (octahedral i8 x 4). */
export const PROP_VERTEX_BYTES = 12;

export interface PackedProp {
  id: string;
  /** The world's prop type (`PROPS[i].type`), the number the shaders switch on. */
  type: number;
  /** The SDF's registry numbers: how far it reaches over the ground and how tall it is (scale 1). */
  reach: number;
  height: number;
  /** The mean length of the SDF's gradient: the march stops at a distance of its limit over this. */
  slope: number;
  /** How far each level may stray from the surface (scale 1). */
  errors: number[];
  select: 'seed' | 'pal' | 'none';
  /** The seeds and palettes the variants were baked at. */
  variants: { seed: number; pal: number }[];
  /** A vertex' position is `origin + value * scale`. */
  origin: [number, number, number];
  scale: number;
  /** `meshes[variant][level]`. */
  meshes: { vertices: Uint8Array; indices: Uint16Array }[][];
}

type Header = {
  vertices: number;
  indices: number;
  kinds: (Omit<PackedProp, 'meshes'> & { meshes: [number, number][][] })[];
};

/**
 * `file` inflated: off the main thread, or by a small library (a chunk of its own) where the browser cannot: Safari and
 * iOS before 16.4 have no DecompressionStream, Chrome before 103 none for a raw stream.
 */
async function inflate(file: ArrayBuffer): Promise<Uint8Array> {
  let stream: DecompressionStream;
  try {
    stream = new DecompressionStream('deflate-raw');
  } catch {
    const { inflateSync } = await import('fflate');
    return inflateSync(new Uint8Array(file));
  }
  return new Uint8Array(await new Response(new Blob([file]).stream().pipeThrough(stream)).arrayBuffer());
}

/** The kinds of a pack (`props.bin`). Throws on a file that is not one. */
export async function readPropPack(file: ArrayBuffer): Promise<PackedProp[]> {
  const bytes = await inflate(file);
  const textEnd = 4 + new DataView(bytes.buffer).getUint32(0, true);
  const head = JSON.parse(new TextDecoder().decode(bytes.subarray(4, textEnd))) as Header;
  const V = head.vertices,
    I = head.indices;
  if (bytes.length !== textEnd + 10 * V + 2 * I) throw new Error('the prop pack is cut short');
  const at = textEnd;
  const iAt = at + 10 * V;
  let v = 0;
  let k = 0;
  const step = (plane: number): number => {
    const z = (bytes[at + plane * V + v] as number) | ((bytes[at + (plane + 1) * V + v] as number) << 8);
    return (z >> 1) ^ -(z & 1);
  };
  return head.kinds.map((kind) => ({
    ...kind,
    meshes: kind.meshes.map((levels) =>
      levels.map(([count, indexCount]) => {
        const vertices = new Uint8Array(count * PROP_VERTEX_BYTES);
        const shorts = new Uint16Array(vertices.buffer);
        let x = 0,
          y = 0,
          z = 0;
        for (let i = 0; i < count; i++, v++) {
          const o = i * 6;
          shorts[o] = x += step(0);
          shorts[o + 1] = y += step(2);
          shorts[o + 2] = z += step(4);
          shorts[o + 3] = (bytes[at + 6 * V + v] as number) | ((bytes[at + 7 * V + v] as number) << 8);
          shorts[o + 4] = (bytes[at + 8 * V + v] as number) | ((bytes[at + 9 * V + v] as number) << 8);
        }
        pushNormals(vertices, shorts, count);
        const indices = new Uint16Array(indexCount);
        let next = 0;
        for (let i = 0; i < indexCount; i++, k++) {
          const a = next - ((bytes[iAt + k] as number) | ((bytes[iAt + I + k] as number) << 8));
          indices[i] = a;
          if (a === next) next++;
        }
        return { vertices, indices };
      }),
    ),
  }));
}

/**
 * Writes each vertex' push direction: the mean normal of every vertex at its place, so that a prop thickened along it
 * (the pass does, as the march's stopping distance did) does not tear where its vertices are doubled.
 */
function pushNormals(vertices: Uint8Array, shorts: Uint16Array, count: number): void {
  const signed = new Int8Array(vertices.buffer);
  const places = new Map<number, number>();
  const sums = new Float32Array(count * 3);
  const keyOf = (i: number): number =>
    (shorts[i * 6] as number) + (shorts[i * 6 + 1] as number) * 8192 + (shorts[i * 6 + 2] as number) * 67108864;
  for (let i = 0; i < count; i++) {
    const key = keyOf(i);
    let at = places.get(key);
    if (at === undefined) places.set(key, (at = i * 3));
    // The shaders' octDecode (glsl/common.js).
    const o = i * PROP_VERTEX_BYTES;
    const u = (signed[o + 8] as number) / 127,
      w = (signed[o + 9] as number) / 127;
    const y = 1 - Math.abs(u) - Math.abs(w);
    const t = Math.max(-y, 0);
    const x = u + (u >= 0 ? -t : t),
      z = w + (w >= 0 ? -t : t);
    const l = Math.hypot(x, y, z) || 1;
    sums[at] = (sums[at] as number) + x / l;
    sums[at + 1] = (sums[at + 1] as number) + y / l;
    sums[at + 2] = (sums[at + 2] as number) + z / l;
  }
  for (let i = 0; i < count; i++) {
    const at = places.get(keyOf(i)) as number;
    const x = sums[at] as number,
      y = sums[at + 1] as number,
      z = sums[at + 2] as number;
    const l = Math.abs(x) + Math.abs(y) + Math.abs(z);
    const o = i * PROP_VERTEX_BYTES;
    if (l < 0.1) {
      signed[o + 10] = signed[o + 8] as number;
      signed[o + 11] = signed[o + 9] as number;
      continue;
    }
    let u = x / l,
      w = z / l;
    if (y < 0) {
      const a = (1 - Math.abs(w)) * (u < 0 ? -1 : 1);
      w = (1 - Math.abs(u)) * (w < 0 ? -1 : 1);
      u = a;
    }
    signed[o + 10] = Math.round(u * 127);
    signed[o + 11] = Math.round(w * 127);
  }
}

/** The variant an instance of seed `seed` and palette `pal` draws: the nearest baked seed (or palette). */
export function pickVariant(prop: PackedProp, seed: number, pal: number): number {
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
