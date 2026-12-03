// The box a figure drawn only as meshes fills, by what it does: the sprite cache (../sprite-cache.ts measure) makes its
// cell from it. The archetype's sphere holds every clip, so the one blow that reaches far ahead made the standing
// figure's cell as large, and a wide monster's (the Blot-Ogre's) was past the largest cell and drawn live every frame.
// Made once, as the figure's files load.
import { VERTEX_FLOATS } from '../gear/mesh';
import { MOVE_POSES, type ClipFile } from './clips';
import type { BakedModel } from './model';

/** Floats a box: x, y, z from and to, in the figure's space at scale 1. */
export const BOX_FLOATS = 6;

/** The poses (`e.action`) that play a clip, by the clip's name (clips.ts clipRig). */
const POSES: readonly (readonly [number, string])[] = [
  [1, 'attack'],
  [3, 'attack'],
  [5, 'death'],
  [7, 'hurt'],
  ...Object.entries(MOVE_POSES).map(([name, id]) => [id, name] as const),
];
/** What a figure does besides its poses; a pose blends in and out of it. */
const ALWAYS = ['idle', 'wild', 'walk', 'run'];
/** For the line round the body (direct.ts lineWidth, a boss's second stroke) and the way between two clips. */
const SPARE = 0.09;

function fromHalf(h: number): number {
  const e = (h >> 10) & 31;
  const f = h & 1023;
  const v = e ? 2 ** (e - 15) * (1 + f / 1024) : (2 ** -14 * f) / 1024;
  return h & 0x8000 ? -v : v;
}

/** Directions in which a part's outermost vertices are taken: about 12 degrees apart, 1 to 2 cm of a part's round side. */
const DIRECTIONS = 96;

/** The vertices (x, y, z) of part `name` that are its outermost in one of the directions: its hull, near enough. */
function outermost(model: BakedModel, name: string): number[] {
  const found = new Set<string>();
  const out: number[] = [];
  for (let i = 0; i < DIRECTIONS; i++) {
    const y = 1 - (2 * i + 1) / DIRECTIONS;
    const r = Math.sqrt(1 - y * y);
    const x = r * Math.cos(i * 2.399963);
    const z = r * Math.sin(i * 2.399963);
    let far = -Infinity;
    let at: Float32Array | null = null;
    let o = 0;
    for (const p of model.parts) {
      if (p.name !== name) continue;
      const v = p.vertices;
      for (let k = 0; k < v.length; k += VERTEX_FLOATS) {
        const d = v[k]! * x + v[k + 1]! * y + v[k + 2]! * z;
        if (d <= far) continue;
        far = d;
        at = v;
        o = k;
      }
    }
    if (!at) break;
    const key = `${at[o]} ${at[o + 1]} ${at[o + 2]}`;
    if (found.has(key)) continue;
    found.add(key);
    out.push(at[o]!, at[o + 1]!, at[o + 2]!);
  }
  return out;
}

/** The boxes: `BOX_FLOATS` a pose from pose 0 (no action), up to the last pose a clip plays. */
export function clipBoxes(model: BakedModel, c: ClipFile): Float32Array {
  const points = c.parts.map((name) => outermost(model, name));
  const empty = (): number[] => [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  const add = (box: number[], name: string): void => {
    const clip = c.clips.find((x) => x.name === name);
    if (!clip) return;
    for (let row = clip.first; row < clip.first + clip.count; row++)
      for (let part = 0; part < points.length; part++) {
        const at = (row * c.width + part * 2) * 4;
        const v = (k: number): number => fromHalf(c.texels[at + k]!);
        const len = Math.hypot(v(0), v(1), v(2), v(3)) || 1;
        const x = v(0) / len;
        const y = v(1) / len;
        const z = v(2) / len;
        const w = v(3) / len;
        const m = [
          [1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
          [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
          [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)],
        ];
        const own = points[part]!;
        for (let k = 0; k < 3; k++) {
          const [a, b, d] = m[k] as [number, number, number];
          const move = v(4 + k);
          for (let o = 0; o < own.length; o += 3) {
            const q = move + a * own[o]! + b * own[o + 1]! + d * own[o + 2]!;
            if (q < box[k]!) box[k] = q;
            if (q > box[3 + k]!) box[3 + k] = q;
          }
        }
      }
  };
  const stand = empty();
  for (const name of ALWAYS) add(stand, name);
  const out = new Float32Array((Math.max(...POSES.map(([id]) => id)) + 1) * BOX_FLOATS);
  for (let pose = 0; pose * BOX_FLOATS < out.length; pose++) {
    const box = [...stand];
    const clip = POSES.find(([id]) => id === pose);
    if (clip) add(box, clip[1]);
    for (let k = 0; k < 3; k++) {
      out[pose * BOX_FLOATS + k] = box[k]! - SPARE;
      out[pose * BOX_FLOATS + 3 + k] = box[3 + k]! + SPARE;
    }
  }
  return out;
}
