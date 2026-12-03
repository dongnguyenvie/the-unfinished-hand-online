// A figure drawn only as meshes, for tests (issue 338): `dev_blot`, an archetype with no raymarched version, its model
// (three ellipsoid parts: body, head, tail) and its clips (BWC1: idle, walk, attack, hurt, death) made in code. No game
// content names it; the creature bench (`?phase=meshonly`) draws it through the figures' switch to see the stand-in,
// then the meshes. Debug only.
import type { BakedModel, BakedPart } from '@repo/renderer-three/baked';
import { writeBakedRaw } from '@repo/renderer-three/baked';
import { writeClips, type Clip } from '@repo/renderer-three/clips';
import { registerArchetype } from '@repo/renderer-three/pencil';

if (import.meta.env.VITE_DEBUG_TOOLS !== '1') throw new Error('the mesh-only test figure is debug only');

export const DEV_MESH_ONLY = 'dev_blot';

type V3 = [number, number, number];
type Q = [number, number, number, number];

const PARTS = ['body', 'head', 'tail'] as const;
/** Each part's joint at rest (figure space), its ellipsoid's radii and centre in the joint's space, its material. */
const SHAPES: Record<(typeof PARTS)[number], { joint: V3; radii: V3; centre: V3; mat: number }> = {
  body: { joint: [0, 0.52, 0], radii: [0.42, 0.36, 0.55], centre: [0, 0, 0], mat: 0 },
  head: { joint: [0, 0.82, 0.48], radii: [0.26, 0.24, 0.28], centre: [0, 0.02, 0.1], mat: 1 },
  tail: { joint: [0, 0.6, -0.5], radii: [0.08, 0.08, 0.3], centre: [0, 0, -0.26], mat: 2 },
};

/** An ellipsoid as triangles, outward wound, in the gear layout (12 floats a vertex). */
function ellipsoid(
  radii: V3,
  centre: V3,
  mat: number,
  rings: number,
  segs: number,
): { v: Float32Array; i: Uint16Array } {
  const v: number[] = [];
  const idx: number[] = [];
  for (let r = 0; r <= rings; r++) {
    const th = (Math.PI * r) / rings;
    for (let s = 0; s <= segs; s++) {
      const ph = (2 * Math.PI * s) / segs;
      const u: V3 = [Math.sin(th) * Math.cos(ph), Math.cos(th), Math.sin(th) * Math.sin(ph)];
      const n: V3 = [u[0] / radii[0], u[1] / radii[1], u[2] / radii[2]];
      const l = Math.hypot(...n);
      // The outline direction a hair off the normal: a vertex whose two are equal is read as a seam (creature-pass.ts).
      v.push(centre[0] + u[0] * radii[0], centre[1] + u[1] * radii[1], centre[2] + u[2] * radii[2]);
      v.push(n[0] / l, n[1] / l, n[2] / l, (n[0] / l) * 0.999, (n[1] / l) * 0.999, (n[2] / l) * 0.999, mat, 0, 0);
    }
  }
  const at = (r: number, s: number): number => r * (segs + 1) + s;
  const p = (k: number): V3 => [v[k * 12]!, v[k * 12 + 1]!, v[k * 12 + 2]!];
  const tri = (a: number, b: number, c: number): void => {
    const [pa, pb, pc] = [p(a), p(b), p(c)];
    const e1 = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
    const e2 = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
    const n = [e1[1]! * e2[2]! - e1[2]! * e2[1]!, e1[2]! * e2[0]! - e1[0]! * e2[2]!, e1[0]! * e2[1]! - e1[1]! * e2[0]!];
    if (Math.hypot(n[0]!, n[1]!, n[2]!) < 1e-9) return;
    const out = (pa[0] - centre[0]) * n[0]! + (pa[1] - centre[1]) * n[1]! + (pa[2] - centre[2]) * n[2]!;
    if (out >= 0) idx.push(a, b, c);
    else idx.push(a, c, b);
  };
  for (let r = 0; r < rings; r++)
    for (let s = 0; s < segs; s++) {
      tri(at(r, s), at(r + 1, s), at(r + 1, s + 1));
      tri(at(r, s), at(r + 1, s + 1), at(r, s + 1));
    }
  return { v: new Float32Array(v), i: new Uint16Array(idx) };
}

function model(): BakedModel {
  const parts: BakedPart[] = [];
  for (const [lod, rings, segs] of [
    [0, 14, 20],
    [1, 6, 9],
  ] as const)
    for (const name of PARTS) {
      const s = SHAPES[name];
      const m = ellipsoid(s.radii, s.centre, s.mat, rings, segs);
      parts.push({
        name,
        lod,
        limb: 0,
        joint: name,
        aim: '',
        origin: new Float32Array(s.joint),
        basis: new Float32Array([1, 0, 0, 0, 1, 0, 0, 0, 1]),
        vertices: m.v,
        indices: m.i,
      });
    }
  return { archetype: DEV_MESH_ONLY, look: 'dev', shapeHash: 'dev', parts };
}

const qAxis = (ax: V3, a: number): Q => [
  ax[0] * Math.sin(a / 2),
  ax[1] * Math.sin(a / 2),
  ax[2] * Math.sin(a / 2),
  Math.cos(a / 2),
];
const qMul = (a: Q, b: Q): Q => [
  a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
  a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
  a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
  a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
];
const qRot = (q: Q, v: V3): V3 => {
  const u: V3 = [q[0], q[1], q[2]];
  const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const t = cross(u, v).map((x) => 2 * x) as V3;
  const c = cross(u, t);
  return [v[0] + q[3] * t[0] + c[0], v[1] + q[3] * t[1] + c[1], v[2] + q[3] * t[2] + c[2]];
};
const X: V3 = [1, 0, 0];
const Y: V3 = [0, 1, 0];
const Z: V3 = [0, 0, 1];

/** A key: the body's rotation and lift, the head's and the tail's own turn, and the head's reach forward. */
interface Key {
  body: Q;
  lift: V3;
  head: Q;
  tail: Q;
  reach: number;
}

/** A float as a half (round to nearest, no denormals: a clip's numbers are well within range). */
function half(f: number): number {
  const b = new DataView(new ArrayBuffer(4));
  b.setFloat32(0, f);
  const x = b.getUint32(0);
  const sign = (x >>> 16) & 0x8000;
  const e = ((x >>> 23) & 0xff) - 127 + 15;
  const m = x & 0x7fffff;
  if (e <= 0) return sign;
  if (e >= 31) return sign | 0x7c00;
  return sign | (e << 10) | ((m + 0x1000) >>> 13);
}

function clips(): Uint8Array {
  const list: { clip: Omit<Clip, 'first'>; key: (f: number) => Key }[] = [
    {
      clip: { name: 'idle', count: 8, loop: true, seconds: 2.4, stride: 0 },
      key: (f) => ({
        body: qAxis(X, 0.03 * Math.sin(2 * Math.PI * f)),
        lift: [0, 0.025 * Math.sin(2 * Math.PI * f), 0],
        head: qAxis(X, 0.1 * Math.sin(2 * Math.PI * f + 1)),
        tail: qAxis(Y, 0.3 * Math.sin(2 * Math.PI * f)),
        reach: 0,
      }),
    },
    {
      clip: { name: 'walk', count: 8, loop: true, seconds: 0.8, stride: 1.4 },
      key: (f) => ({
        body: qAxis(Z, 0.08 * Math.sin(2 * Math.PI * f)),
        lift: [0, 0.06 * Math.abs(Math.sin(2 * Math.PI * f)), 0],
        head: qAxis(X, 0.12 * Math.sin(4 * Math.PI * f)),
        tail: qAxis(Y, 0.55 * Math.sin(2 * Math.PI * f)),
        reach: 0,
      }),
    },
    {
      clip: { name: 'attack', count: 6, loop: false, seconds: 0.6, stride: 0 },
      key: (f) => ({
        body: qAxis(X, 0.18 * Math.sin(Math.PI * f)),
        lift: [0, 0, 0.1 * Math.sin(Math.PI * f)],
        head: qAxis(X, 0.35 * Math.sin(Math.PI * f)),
        tail: qAxis(X, -0.4 * Math.sin(Math.PI * f)),
        reach: 0.14 * Math.sin(Math.PI * f),
      }),
    },
    {
      clip: { name: 'hurt', count: 4, loop: false, seconds: 0.3, stride: 0 },
      key: (f) => ({
        body: qAxis(X, -0.25 * Math.sin(Math.PI * f)),
        lift: [0, 0, -0.08 * Math.sin(Math.PI * f)],
        head: qAxis(X, -0.3 * Math.sin(Math.PI * f)),
        tail: qAxis(Y, 0),
        reach: 0,
      }),
    },
    {
      clip: { name: 'death', count: 6, loop: false, seconds: 0.9, stride: 0 },
      key: (f) => ({
        body: qAxis(Z, (Math.PI / 2) * f * f),
        lift: [0, -0.12 * f, 0],
        head: qAxis(X, 0.5 * f),
        tail: qAxis(Y, 0),
        reach: 0,
      }),
    },
  ];
  const width = PARTS.length * 2;
  const height = list.reduce((n, c) => n + c.clip.count, 0);
  const texels = new Uint16Array(width * height * 4);
  const head: Clip[] = [];
  let row = 0;
  const bodyAt = SHAPES.body.joint;
  for (const { clip, key } of list) {
    head.push({ ...clip, first: row });
    for (let i = 0; i < clip.count; i++, row++) {
      const k = key(clip.loop ? i / clip.count : i / (clip.count - 1));
      const place = PARTS.map((name): [Q, V3] => {
        const rest = SHAPES[name].joint;
        if (name === 'body') return [k.body, [rest[0] + k.lift[0], rest[1] + k.lift[1], rest[2] + k.lift[2]]];
        // A child turns with the body about the body's joint, then on its own.
        const rel: V3 = [
          rest[0] - bodyAt[0],
          rest[1] - bodyAt[1],
          rest[2] - bodyAt[2] + (name === 'head' ? k.reach : 0),
        ];
        const at = qRot(k.body, rel);
        const own = name === 'head' ? k.head : k.tail;
        return [
          qMul(k.body, own),
          [bodyAt[0] + k.lift[0] + at[0], bodyAt[1] + k.lift[1] + at[1], bodyAt[2] + k.lift[2] + at[2]],
        ];
      });
      place.forEach(([q, t], p) => {
        const o = (row * width + p * 2) * 4;
        for (let c = 0; c < 4; c++) texels[o + c] = half(q[c]!);
        for (let c = 0; c < 3; c++) texels[o + 4 + c] = half(t[c]!);
        texels[o + 7] = half(1);
      });
    }
  }
  return writeClips({ model: DEV_MESH_ONLY, parts: [...PARTS], width, height, clips: head }, texels);
}

let registered = false;

/** Registers `dev_blot` (once) and returns its files for `PencilViewOptions.meshFigures.files`. */
export function devMeshOnly(): Record<string, () => Promise<ArrayBuffer>> {
  if (!registered) {
    registered = true;
    registerArchetype({
      id: DEV_MESH_ONLY,
      meshOnly: true,
      boundY: 0.7,
      boundR: 1.2,
      lodR: 0.9,
      glsl: `
vec3 eLocal;
int ePart;
void entPose() {}
void entSurf(vec3 p, float mat, inout Surf s) {
  if (ePart == P_HEAD) {
    s.albedo = eColB; s.cover = 0.8; s.wrap = 0.4;
    vec2 e = vec2(abs(eLocal.x) - 0.11, eLocal.y - 0.08);
    if (eLocal.z > 0.25 && dot(e, e) < 0.0016) { s.albedo = INK_BLACK; s.cover = 1.0; s.solid = 1.0; }
    return;
  }
  if (ePart == P_TAIL) { s.albedo = eColC; s.cover = 0.85; s.ink = penLine(fract(eLocal.z * 10.0) - 0.5) * 0.5; return; }
  s.albedo = eColA; s.cover = 0.75; s.wrap = 0.5;
  s.ink = penLine(eLocal.y + 0.12) * 0.4;
}
`,
    });
  }
  const bytes = (u: Uint8Array): ArrayBuffer =>
    u.buffer.slice(u.byteOffset, u.byteOffset + u.byteLength) as ArrayBuffer;
  return {
    [`${DEV_MESH_ONLY}.glb`]: () => Promise.resolve(bytes(writeBakedRaw(model()))),
    [`${DEV_MESH_ONLY}.clips.bin`]: () => Promise.resolve(bytes(clips())),
  };
}
