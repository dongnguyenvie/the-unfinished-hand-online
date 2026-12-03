// Bakes the monsters made from outside models (THIRD_PARTY_NOTICES.md): node bake-monsters.mjs [--only=a,b] [--out=<dir>] [--blender=<path>] [--stats=<dir>]
// (`pnpm bake:monsters`; it needs Blender 5 or later on the machine, and its files are not in `pnpm check`).
// For each <name>.py beside this file it runs the builder in headless Blender (sources/<name>.json.gz in, parts and clips out), then writes
//   <out>/<name>.glb         the model in P3's form: a node a part and level, quantized, EXT_meshopt_compression
//   <out>/<name>.clips.bin   its motion, ready to fill a texture (below)
//   <stats>/<name>.blend     the same for people, and <stats>/monsters.json, the numbers
// Both shipped files are the same bytes on every run. No network, no downloads: extract.py and extract_beasts.py made the sources once.
//
// <name>.clips.bin, little-endian: u32 magic "BWC1" (0x31435742), u32 header bytes, the header (JSON, UTF-8, padded with spaces to 4), then
// `width * height` RGBA half floats (Uint16), the rows of an RGBA16F texture from the top: texImage2D(TEXTURE_2D, 0, RGBA16F, width, height, 0,
// RGBA, HALF_FLOAT, new Uint16Array(...)), NEAREST, read with texelFetch. A row is a key. A part has two texels in it, at x = 2 * part and
// x + 1: its turn (quaternion x, y, z, w) and its joint's place (x, y, z, 0), in figure space: p = place + turn * local. The rest turn is none.
// Header: { model, parts: [name], width: 2 * parts, height: keys, clips: [{ name, first, count, loop, seconds, stride }] }. A clip's keys are the rows
// first .. first + count - 1, evenly spaced: a loop's last key leads back to its first (key i is at i / count), else key i is at i / (count - 1). Signs
// are chosen so that neighbours mix the short way (a loop's seam and a blend of two clips still test the dot product).
// `stride` (gaits, else 0): the metres the figure covers in one cycle. Played at metres / stride its standing feet do not slide.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync, copyFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync } from 'node:zlib';

import { NodeIO } from '@gltf-transform/core';
import { ALL_EXTENSIONS, EXTMeshoptCompression } from '@gltf-transform/extensions';
import { quantize } from '@gltf-transform/functions';
import { MeshoptEncoder, MeshoptSimplifier } from 'meshoptimizer';

import { dropDoubles, gltfDocument, VERTEX_FLOATS as F } from '../bake/glb-model.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const names = args.only
  ? args.only.split(',')
  : [
      'ink_horned_warden',
      'plumb_knight',
      'charcoal_hound',
      'lock_box',
      'blot_ogre',
      'sketch_wyvern',
      'charcoal_manticore',
      'ink_drake',
      'crosshatch_fiend',
      'tatter_cloak',
    ];
const out = resolve(args.out ?? join(here, '../../src/assets/models'));
const stats = resolve(args.stats ?? join(here, '../../../../.local/bake-monsters'));
const blender =
  args.blender ?? ['/opt/homebrew/bin/blender', '/usr/bin/blender'].find((p) => existsSync(p)) ?? 'blender';

/** Level 0's error (metres, P3's), and how far a skin may go to reach its part's triangle count (level 1's, and level 0's where the builder gives one). */
const ERROR0 = 0.0015;
const ERROR1 = 0.05;
/** By model, where it may go another way: level 0's (for a part whose builder gives it a triangle count there too) and level 1's. */
const BEAST = [0.035, 0.07];
const ERRORS = {
  ink_horned_warden: BEAST,
  sketch_wyvern: BEAST,
  charcoal_manticore: BEAST,
  ink_drake: BEAST,
  crosshatch_fiend: BEAST,
  tatter_cloak: BEAST,
};

const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (u, w) => [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];

/** One level of a part as P3's vertices: triangles `[a, b, c, material, cap]` over welded `points`. */
function vertices(points, tris) {
  const normals = new Float32Array(points.length);
  const at = (i) => points.slice(i * 3, i * 3 + 3);
  for (const [a, b, c, , cap] of tris) {
    const n = cross(sub(at(b), at(a)), sub(at(c), at(a)));
    for (const i of [a, b, c]) for (let k = 0; k < 3; k++) normals[i * 3 + k] += n[k] * (cap ? 1e-4 : 1);
  }
  for (let i = 0; i < normals.length; i += 3) {
    const l = Math.hypot(normals[i], normals[i + 1], normals[i + 2]) || 1;
    for (let k = 0; k < 3; k++) normals[i + k] /= l;
  }
  // A vertex a (point, material, cap): the material is flat in the shader, the contour's direction is the point's.
  const ids = new Map();
  const list = [];
  const index = [];
  for (const t of tris)
    for (const i of t.slice(0, 3)) {
      const key = `${i}|${t[3]}|${t[4]}`;
      if (!ids.has(key)) ids.set(key, list.push([i, t[3], t[4]]) - 1);
      index.push(ids.get(key));
    }
  const order = dropDoubles(Uint32Array.from(index));
  const [remap, count] = MeshoptEncoder.reorderMesh(order, true, false);
  const v = new Float32Array(count * F);
  remap.forEach((r, j) => {
    if (r === 0xffffffff) return;
    const [i, mat, cap] = list[j];
    const n = normals.subarray(i * 3, i * 3 + 3);
    v.set(points.slice(i * 3, i * 3 + 3), r * F);
    // creature-pass.ts reads "normal equals outline" as a cap, which draws no contour: a drawn vertex's normal is turned a little off.
    const e = cap ? 0 : 0.06;
    const s = [n[0] + e * (n[1] >= 0 ? 1 : -1), n[1] + e * (n[2] >= 0 ? -1 : 1), n[2] - e * (n[0] >= 0 ? 1 : -1)];
    const l = Math.hypot(...s) || 1;
    v.set(cap ? n : s.map((x) => x / l), r * F + 3);
    v.set(n, r * F + 6);
    v[r * F + 9] = mat;
  });
  return { vertices: v, indices: Uint16Array.from(order) };
}

/** A part's two levels; `error0` and `error1` are the metres its skin may go to reach its triangle counts. */
function levels(p, [error0, error1]) {
  const ids = new Map();
  const points = [];
  const weld = [];
  for (let i = 0; i < p.verts.length; i += 3) {
    const v = p.verts.slice(i, i + 3);
    const key = v.map((x) => Math.round(x * 1e4)).join(',');
    if (!ids.has(key)) {
      ids.set(key, points.length / 3);
      points.push(...v);
    }
    weld.push(ids.get(key));
  }
  const sets = [[], [], [], []];
  p.mats.forEach((mat, f) => {
    const t = [0, 1, 2].map((k) => weld[p.tris[f * 3 + k]]);
    if (new Set(t).size === 3) sets[p.mode[f]].push([...t, mat, p.caps[f]]);
  });
  const P = Float32Array.from(points);
  const centre = (t) => [0, 1, 2].map((k) => (P[t[0] * 3 + k] + P[t[1] * 3 + k] + P[t[2] * 3 + k]) / 3);
  // The simplifier sees the bare shape; a new triangle takes the paint of the old one nearest to its middle that faces its way.
  const simplify = (tris, target, error) => {
    if (!tris.length) return [];
    const [index] = MeshoptSimplifier.simplify(
      Uint32Array.from(tris.flatMap((t) => t.slice(0, 3))),
      P,
      3,
      Math.min(target, tris.length) * 3,
      error,
      ['ErrorAbsolute', ...(target ? ['Prune'] : [])],
    );
    const unit = (t) => {
      const n = cross(
        sub(points.slice(t[1] * 3, t[1] * 3 + 3), points.slice(t[0] * 3, t[0] * 3 + 3)),
        sub(points.slice(t[2] * 3, t[2] * 3 + 3), points.slice(t[0] * 3, t[0] * 3 + 3)),
      );
      const l = Math.hypot(...n) || 1;
      return n.map((x) => x / l);
    };
    const old = tris.map((t) => ({ t, c: centre(t), n: unit(t) }));
    const made = [];
    for (let f = 0; f < index.length; f += 3) {
      const t = [...index.subarray(f, f + 3)];
      const c = centre(t);
      const n = unit(t);
      let best = old[0];
      let near = Infinity;
      for (const o of old) {
        const d =
          (o.c[0] - c[0]) ** 2 +
          (o.c[1] - c[1]) ** 2 +
          (o.c[2] - c[2]) ** 2 +
          (n[0] * o.n[0] + n[1] * o.n[1] + n[2] * o.n[2] < 0 ? 1 : 0);
        if (d < near) [near, best] = [d, o];
      }
      made.push([...t, best.t[3], best.t[4]]);
    }
    return made;
  };
  return [
    vertices(points, [...simplify([...sets[2], ...sets[3]], p.level0, p.level0 ? error0 : ERROR0), ...sets[0]]),
    vertices(points, [...simplify(sets[2], p.level1, error1), ...sets[1]]),
  ];
}

const f32 = new Float32Array(1);
const u32 = new Uint32Array(f32.buffer);
/** A number as a half float, rounded to nearest (values here are within -100 to 100). */
function half(x) {
  f32[0] = x;
  const b = u32[0];
  const sign = (b >>> 16) & 0x8000;
  const e = ((b >>> 23) & 0xff) - 112;
  if (e <= 0) return e < -10 ? sign : sign | ((((b & 0x7fffff) | 0x800000) + (1 << (13 - e))) >> (14 - e));
  return (sign | (e << 10) | ((b & 0x7fffff) >> 13)) + ((b >>> 12) & 1);
}

/** The motion file (the form is at the top of this file). */
function clipFile(m) {
  const width = m.parts.length * 2;
  const rows = m.clips.flatMap((c) => c.keys);
  let first = 0;
  const clips = m.clips.map((c) => {
    const row = { name: c.name, first, count: c.keys.length, loop: c.loop, seconds: c.seconds, stride: c.stride };
    first += c.keys.length;
    return row;
  });
  let head = JSON.stringify({ model: m.name, parts: m.parts.map((p) => p.name), width, height: rows.length, clips });
  head = head.padEnd((head.length + 3) & ~3);
  const data = new Uint16Array(width * rows.length * 4);
  rows.forEach((row, y) =>
    row.forEach((k, x) => [...k, 0].forEach((v, i) => (data[(y * width + x * 2) * 4 + i] = half(v)))),
  );
  const file = new Uint8Array(8 + head.length + data.byteLength);
  new Uint32Array(file.buffer, 0, 2).set([0x31435742, head.length]);
  file.set(new TextEncoder().encode(head), 8);
  file.set(new Uint8Array(data.buffer), 8 + head.length);
  return file;
}

await MeshoptSimplifier.ready;
await MeshoptEncoder.ready;
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({ 'meshopt.encoder': MeshoptEncoder });
mkdirSync(out, { recursive: true });
mkdirSync(stats, { recursive: true });
const report = {};
const tmp = mkdtempSync(join(tmpdir(), 'bake-monsters-'));
try {
  for (const name of names) {
    const log = execFileSync(
      blender,
      ['-b', '--factory-startup', '-Y', '--python-exit-code', '1', '-P', join(here, `${name}.py`), '--', tmp],
      { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] },
    );
    const m = JSON.parse(readFileSync(join(tmp, `${name}.json`), 'utf8'));
    const shapeHash = createHash('sha256').update(JSON.stringify(m.parts)).digest('hex').slice(0, 12);
    const model = { archetype: name, look: '', shapeHash, parts: [] };
    const n = { parts: m.parts.length, triangles: [0, 0], vertices: [0, 0] };
    for (const p of m.parts)
      levels(p, ERRORS[name] ?? [ERROR1, ERROR1]).forEach((l, lod) => {
        if (!l.indices.length) return;
        n.triangles[lod] += l.indices.length / 3;
        n.vertices[lod] += l.vertices.length / F;
        model.parts.push({
          name: p.name,
          lod,
          limb: 0,
          joint: p.name,
          aim: '',
          origin: new Float32Array(p.joint),
          basis: new Float32Array([1, 0, 0, 0, 1, 0, 0, 0, 1]),
          ...l,
        });
      });
    const doc = gltfDocument(model);
    writeFileSync(join(stats, `${name}.plain.glb`), await io.writeBinary(doc));
    await doc.transform(
      quantize({
        pattern: /^(POSITION|NORMAL|_OUTLINE)$/,
        quantizePosition: 14,
        quantizeNormal: 8,
        quantizeGeneric: 8,
      }),
    );
    doc
      .createExtension(EXTMeshoptCompression)
      .setRequired(true)
      .setEncoderOptions({ method: EXTMeshoptCompression.EncoderMethod.QUANTIZE });
    const glb = await io.writeBinary(doc);
    const bin = clipFile(m);
    writeFileSync(join(out, `${name}.glb`), glb);
    writeFileSync(join(out, `${name}.clips.bin`), bin);
    copyFileSync(join(tmp, `${name}.blend`), join(stats, `${name}.blend`));
    const br = (x) => brotliCompressSync(x).byteLength;
    report[name] = {
      ...n,
      glb: glb.byteLength,
      glbBrotli: br(glb),
      clips: bin.byteLength,
      clipsBrotli: br(bin),
      keys: m.clips.reduce((s, c) => s + c.keys.length, 0),
      clipList: m.clips.map(
        (c) => `${c.name} ${c.keys.length} keys, ${c.seconds} s${c.stride ? `, ${c.stride} m a cycle` : ''}`,
      ),
      bounds: m.info,
      note: log
        .split('\n')
        .filter((l) => l.startsWith('REACH'))
        .join(' '),
      sha256: [glb, bin].map((x) => createHash('sha256').update(x).digest('hex').slice(0, 16)),
    };
    console.log(name, JSON.stringify(report[name], null, 1));
  }
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
writeFileSync(join(stats, 'monsters.json'), JSON.stringify(report, null, 1));
