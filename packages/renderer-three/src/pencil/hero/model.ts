// The modelled hero's file (`hero.bin`, `pnpm bake:hero`: apps/web/tools/hero makes it with Blender): skinned parts at two
// levels. Deflated (raw); inflated, little-endian: u32 magic "BWH2", u32 header bytes, the header (JSON, padded with spaces to 4), then all parts'
// vertices as byte planes and their indices, each a difference from the one before (a third smaller compressed than
// plain vertices; lib.py `packed`).
// A vertex: position x, y, z and outline weight (i16, of 2), normal (i8; the 4th is 1 where the stroke coordinates are the
// model's own, 0 where the shader slices the form), outline direction (i8, 4th unused), three bones and the material (u8),
// their weights and the baked shade (u8, of 1), the stroke coordinates across and along in metres (i16, of 4).
import { inflate } from '../inflate';

export const HERO_MAGIC = 0x32485742;
export const HERO_VERTEX_BYTES = 28;
/** The byte offsets of a vertex' 16-bit values; every other byte is a value of its own. */
const WIDE = new Set([0, 2, 4, 6, 24, 26]);

export interface HeroPart {
  name: string;
  lod: number;
  vertices: number;
  indices: number;
}

export interface HeroModel {
  bones: string[];
  /** The joints at rest, figure space. */
  joints: Record<string, [number, number, number]>;
  info: { skull: [number, number, number]; eye: [number, number, number, number] };
  parts: HeroPart[];
  /** Every part's vertices and indices (from its own first vertex), one part after the other. */
  vertices: Uint8Array;
  indices: Uint16Array;
}

/** Reads a hero file. */
export async function readHero(file: ArrayBuffer): Promise<HeroModel> {
  const data = (await inflate(file)).buffer as ArrayBuffer;
  const [magic, len] = new Uint32Array(data, 0, 2) as unknown as [number, number];
  if (magic !== HERO_MAGIC) throw new Error('not a hero file');
  const head = JSON.parse(new TextDecoder().decode(new Uint8Array(data, 8, len))) as Omit<
    HeroModel,
    'vertices' | 'indices'
  >;
  const from = new Uint8Array(data, 8 + len);
  let nv = 0;
  let ni = 0;
  for (const p of head.parts) {
    nv += p.vertices;
    ni += p.indices;
  }
  const vertices = new Uint8Array(nv * HERO_VERTEX_BYTES);
  if (from.length < vertices.length + 2 * ni) throw new Error('the hero file is cut off');
  let at = 0;
  for (let c = 0; c < HERO_VERTEX_BYTES; c++) {
    let x = 0;
    if (WIDE.has(c)) {
      for (let i = 0; i < nv; i++) {
        const z = from[at + i]! | (from[at + nv + i]! << 8);
        x += (z >>> 1) ^ -(z & 1);
        vertices[i * HERO_VERTEX_BYTES + c] = x;
        vertices[i * HERO_VERTEX_BYTES + c + 1] = x >> 8;
      }
      at += 2 * nv;
      c++;
    } else {
      for (let i = 0; i < nv; i++) vertices[i * HERO_VERTEX_BYTES + c] = x += from[at + i]!;
      at += nv;
    }
  }
  const indices = new Uint16Array(ni);
  let o = 0;
  for (const p of head.parts) {
    let top = 0;
    for (let i = 0; i < p.indices; i++, o++) {
      const v = top - (from[at + o]! | (from[at + ni + o]! << 8));
      indices[o] = v;
      if (v === top) top++;
    }
  }
  return { ...head, vertices, indices };
}
