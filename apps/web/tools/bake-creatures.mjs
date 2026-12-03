// `pnpm bake:creatures [options]`: bakes the creatures, pets and missiles into rigid part meshes (issue 338, phase P3).
// It is `pnpm bake:models` (phase P0b, the humanoid) for every rig in packages/renderer-three/src/pencil/baked/rigs: the
// critters (vendor/gfx/archetypes/critters.js), the arrow (missiles.js), the tamer's pets (pet-archetypes.js) and the
// monster and boss figures (variety-archetypes.js).
//
// It serves bake-creatures.html (apps/web/src/dev/bake-creatures.ts, the GPU half) and drives it in headless Chrome on the
// machine's GPU. For each rig, and each of its parts (the rig's table: a hop, a leg, a wing, ...) it:
//   1. evaluates the part's field on a voxel grid in the part's joint-local space (one draw per slice, one read back);
//   2. extracts the surface with Surface Nets (tools/bake/surface-nets.mjs);
//   3. simplifies it with meshoptimizer into level 0 and level 1, each within an absolute error in figure units; a figure
//      over its triangle budget (`budgetOf`) is done again at the smallest errors that bring it under;
//   4. probes the SDF at the vertices (normal, material), at points on the triangles (the surface error) and, under each
//      of the rig's check poses, at the points where the part's frame puts the level 0 vertices (the posed error: how far
//      a rigid mesh strays from the SDF when the creature moves; a vertex on a cap must stay inside the figure);
// then writes:
//   --ship (default apps/web/src/assets/models): <name>.glb, glTF binary, quantized and EXT_meshopt_compression, the form
//     the drawing loads (baked/model.ts `readBakedGlb`);
//   --out (default .local/bake-creatures): <name>.plain.glb (float, no compression, for tools without meshopt),
//     bake.json and bake.md, the numbers.
//   --only=<a,b>     bake only these rigs (names; a family: critters, pets, missiles, variety)
//   --budget=<a,b>   the triangle budget of level 0 and level 1 for every rig baked, instead of its own
//   --reps=<n>       bake each part n times and keep the median time (default 1; a warm-up part is baked first)
//   --blender=<path> also opens every plain .glb in Blender (headless, tools/bake/check-glb.py) and compares its triangles
//   --no-ship        do not write the shipped .glb files
//   --headed=1       a visible Chrome window       --angle=<backend>  Chrome's ANGLE backend (default metal on macOS)
// No `pnpm generate` needed. Nothing here is part of a build.
/* global window -- the callbacks handed to the page run in it */
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, gzipSync } from 'node:zlib';

import { Document, NodeIO } from '@gltf-transform/core';
import { ALL_EXTENSIONS, EXTMeshoptCompression } from '@gltf-transform/extensions';
import { quantize } from '@gltf-transform/functions';
import { chromium } from '@playwright/test';
import { MeshoptEncoder, MeshoptSimplifier } from 'meshoptimizer';
import { createServer } from 'vite';

import { surfaceNets } from './bake/surface-nets.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = Object.fromEntries(
  process.argv.slice(2).map((a) => {
    const [k, ...v] = a.replace(/^--/, '').split('=');
    return [k, v.length ? v.join('=') : '1'];
  }),
);
const out = resolve(repo, args.out ?? '.local/bake-creatures');
const ship = args['no-ship'] ? null : resolve(repo, args.ship ?? 'apps/web/src/assets/models');
const reps = Math.max(1, Number(args.reps ?? 1));

/** Everything the shapes depend on besides the shader: part of the shape hash. */
const SETTINGS = {
  version: 1,
  // The bounding sphere of the figure (archetype boundR, widened by the entity pass's 1.1) bounds the coarse grid.
  coarseSteps: 200,
  coarseMin: 0.02,
  // Fine voxels of margin round a part's coarse bounds.
  margin: 3,
  // A part's grid step: its longest side over `voxelDiv`, between the two bounds (figure units; a rig may set its own).
  voxelDiv: 150,
  voxelBounds: [0.004, 0.008],
  // Level 0 and level 1: the simplifier's absolute error (figure units, 1 = 1 world unit).
  lod: [{ error: 0.0015 }, { error: 0.006 }],
};
/**
 * A figure over its budget: the largest error the search tries, and what a vertex of another material costs the
 * simplifier (figure units), so the border between two pencils (an eye, a spine) keeps its place. Part of the shape
 * hash of those figures only: the others stay the same files.
 */
const FIT = { errorMax: 0.12, materialWeight: 0.1 };

/** The figures of ordinary size (monsters, pets, companions). The others in the 'variety' family are bosses. */
const ORDINARY = new Set(
  (
    'sproutling puffcap bristlehog wisp shellsnap cragling scrawlhorn wickmoth midge mantlet needlewife rubworm ' +
    'gilt_kite blot_thief blotmastiff quillfinch hatchbeetle smudgemoth draftsword draftbow'
  ).split(' '),
);
/**
 * The triangles a whole figure may have at level 0 and level 1.
 * The colossus has none: a new model replaces it (issue 338). The drops and the arrow are small as they are.
 */
function budgetOf({ name, family }) {
  if (args.budget) return args.budget.split(',').map(Number);
  if (ORDINARY.has(name)) return [3000, 800];
  return family === 'variety' && name !== 'colossus' ? [6000, 2000] : [Infinity, Infinity];
}

const VERTEX_FLOATS = 12;
/** Floats a probe returns per point: distance, material, owner, normal (3), slope of the field. */
const H = 7;
const now = () => performance.now();
const f32 = (b64) => new Float32Array(new Uint8Array(Buffer.from(b64, 'base64')).buffer);
const b64 = (a) => Buffer.from(a.buffer, a.byteOffset, a.byteLength).toString('base64');

/**
 * The triangles without the pairs the simplifier can fold onto the same three vertices at a thin spot: both of a pair
 * wound opposite ways (a fin of no thickness), one of a pair wound the same way.
 * @param {Uint32Array} indices
 */
function dropDoubles(indices) {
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

const median = (v) => {
  const s = [...v].sort((a, b) => a - b);
  return s[Math.floor(s.length / 2)];
};

// ---- the page ----

const server = await createServer({
  root,
  configFile: false,
  logLevel: 'error',
  server: { port: 0 },
  optimizeDeps: { noDiscovery: true, include: [] },
});
await server.listen();
const base = server.resolvedUrls.local[0];
const flags = ['--enable-gpu', '--ignore-gpu-blocklist', '--disable-background-timer-throttling'];
const angle = args.angle ?? (process.platform === 'darwin' ? 'metal' : '');
if (angle) flags.push(`--use-angle=${angle}`);
const browser = await chromium.launch({ channel: 'chrome', headless: !args.headed, args: flags });

try {
  const page = await browser.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('console', (m) => {
    if (m.type() === 'error' && !m.text().startsWith('Failed to load resource')) errors.push(m.text());
  });
  page.on('response', (r) => {
    if (r.status() >= 400 && !r.url().endsWith('favicon.ico')) errors.push(`${r.status()} ${r.url()}`);
  });
  await page.goto(`${base}bake-creatures.html`);
  await page.waitForFunction(() => window.__bakeReady || window.__bakeError || null, null, { timeout: 120_000 });
  if (errors.length) throw new Error(errors.join('\n'));
  const info = await page.evaluate(() => {
    const b = window.__bake;
    return { rigs: b.rigs, poses: b.poses, renderer: b.renderer };
  });
  const machine = `${browser.version()}; ${info.renderer}; ${flags.join(' ')}`;
  console.log(machine);
  if (/swiftshader|llvmpipe/i.test(info.renderer)) console.warn('warning: software GL, the GPU times mean nothing');
  const wanted = args.only ? args.only.split(',') : null;
  const rigs = info.rigs.filter(
    (r) => !wanted || wanted.some((w) => r.name === w || r.archetype === w || r.family === w),
  );
  if (!rigs.length) throw new Error('no rig matches --only');

  const voxelize = async (part, min, step, dim, sentinel, restPart = -1) => {
    const t = now();
    const r = await page.evaluate((a) => window.__bake.voxelize(...a), [part, min, step, dim, sentinel, restPart]);
    return { field: f32(r.data), gpuMs: r.gpuMs, unpackMs: r.unpackMs, wallMs: now() - t };
  };
  const probe = async (part, points, pose = -1) => {
    const t = now();
    const r = await page.evaluate((a) => window.__bake.probe(...a), [part, b64(points), pose]);
    return { hits: f32(r.data), gpuMs: r.gpuMs, wallMs: now() - t };
  };

  await MeshoptSimplifier.ready;
  await MeshoptEncoder.ready;
  const io = new NodeIO()
    .registerExtensions(ALL_EXTENSIONS)
    .registerDependencies({ 'meshopt.encoder': MeshoptEncoder });
  const { readBakedGlb } = await server.ssrLoadModule(
    resolve(repo, 'packages/renderer-three/src/pencil/baked/model.ts'),
  );
  mkdirSync(out, { recursive: true });
  if (ship) mkdirSync(ship, { recursive: true });

  const results = [];
  let warmed = false;
  for (const rigInfo of rigs) {
    const loaded = await page.evaluate((n) => window.__bake.load(n), rigInfo.name);
    const poses = rigInfo.poses;
    const PARTS = loaded.parts;
    const hashOf = (settings) =>
      createHash('sha256').update(loaded.source).update(JSON.stringify(settings)).digest('hex').slice(0, 12);

    // Frames: origin and basis columns of each part at rest, from the GPU (the same GLSL the drawing will use).
    const fr = await page.evaluate(() => window.__bake.frames());
    const frames = PARTS.map((_, k) => ({
      origin: fr.slice(k * 12, k * 12 + 3),
      basis: fr.slice(k * 12 + 3, k * 12 + 12),
    }));
    frames.forEach((f, k) => {
      // A rest frame is a rotation: local = transpose(basis) * (p - origin).
      const b = f.basis;
      for (let i = 0; i < 3; i++)
        for (let j = 0; j < 3; j++) {
          const dot = b[i * 3] * b[j * 3] + b[i * 3 + 1] * b[j * 3 + 1] + b[i * 3 + 2] * b[j * 3 + 2];
          if (Math.abs(dot - (i === j ? 1 : 0)) > 1e-3)
            throw new Error(`${rigInfo.name}.${PARTS[k].name}: the rest frame is not a rotation`);
        }
    });
    const toLocal = (k, p) => {
      const { origin: o, basis: b } = frames[k];
      const d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
      return [0, 1, 2].map((c) => d[0] * b[c * 3] + d[1] * b[c * 3 + 1] + d[2] * b[c * 3 + 2]);
    };

    // Each part's bounds in its own space, from the owners of a coarse grid of the figure's bounding sphere.
    const [boundY, boundR] = loaded.bound;
    // The figure should sit in the entity pass's sphere (boundR widened by 1.1); a few reach past it, so look further.
    const reach = boundR * 1.5;
    const cs = Math.max(SETTINGS.coarseMin, (reach * 2) / SETTINGS.coarseSteps);
    const cmin = [-reach, Math.max(-0.5, boundY - reach), -reach];
    const cmax = [reach, boundY + reach, reach];
    const cdim = [0, 1, 2].map((a) => Math.ceil((cmax[a] - cmin[a]) / cs) + 1);
    const lo = PARTS.map(() => [Infinity, Infinity, Infinity]);
    const hi = PARTS.map(() => [-Infinity, -Infinity, -Infinity]);
    let coarseBorder = 0;
    // The rest pose's owners, then each part the rest pose does not show (`rest`) under its own bake pose.
    for (const only of [-1, ...PARTS.flatMap((p, k) => (p.rest ? [k] : []))]) {
      const coarse = await voxelize(-1, cmin, cs, cdim, 0, only);
      for (let z = 0, i = 0; z < cdim[2]; z++)
        for (let y = 0; y < cdim[1]; y++)
          for (let x = 0; x < cdim[0]; x++, i++) {
            const k = coarse.field[i];
            if (k < 0 || (only < 0 ? PARTS[k]?.rest : k !== only)) continue;
            if (!x || (!y && cmin[1] > -0.5) || !z || x === cdim[0] - 1 || y === cdim[1] - 1 || z === cdim[2] - 1)
              coarseBorder++;
            if (k >= PARTS.length) throw new Error(`${rigInfo.name}: ownerOf gave part ${k}`);
            const l = toLocal(k, [cmin[0] + x * cs, cmin[1] + y * cs, cmin[2] + z * cs]);
            for (let a = 0; a < 3; a++) {
              lo[k][a] = Math.min(lo[k][a], l[a]);
              hi[k][a] = Math.max(hi[k][a], l[a]);
            }
          }
    }
    if (coarseBorder)
      console.warn(`warning: ${rigInfo.name} reaches the edge of the coarse box (${coarseBorder} voxels)`);

    const model = {
      archetype: rigInfo.archetype,
      name: rigInfo.name,
      extra: rigInfo.extra,
      shapeHash: hashOf({ PARTS, SETTINGS }),
      moves: rigInfo.moves,
      still: rigInfo.still,
      parts: [],
    };
    const partReports = [];

    // A part the figure hides at rest wherever it owns a voxel (a quill of a raised side row inside the body): one
    // empty triangle a level at `at`, so the part ids stay those of the rig.
    const emptyPart = (k, at) => {
      const part = PARTS[k];
      console.warn(`warning: ${rigInfo.name}.${part.name} shows nothing at rest: an empty part`);
      const vertices = new Float32Array(3 * VERTEX_FLOATS);
      for (let i = 0; i < 3; i++) {
        const o = i * VERTEX_FLOATS;
        vertices.set(at, o);
        vertices[o + 4] = vertices[o + 7] = 1;
        vertices[o + 9] = part.mats?.[0] ?? 0;
      }
      const entries = SETTINGS.lod.map((_, li) => ({
        name: part.name,
        lod: li,
        limb: 0,
        joint: part.name,
        aim: '',
        origin: new Float32Array(frames[k].origin),
        basis: new Float32Array(frames[k].basis),
        vertices,
        indices: Uint16Array.from([0, 1, 2]),
      }));
      const zero = { max: 0, p99: 0, buried: 0, poke: 0 };
      return {
        entries,
        report: {
          part: part.name,
          empty: true,
          ms: { bake: 0 },
          lods: SETTINGS.lod.map(() => ({ tris: 0, vertices: 0, maxErr: 0, p99Err: 0, meanErr: 0, samples: 0 })),
          posed: poses.map((p) => ({ pose: p.name, ...zero })),
        },
      };
    };
    // The levels' errors, and by part its surface and its vertices' materials (`fitBudget` changes the errors and sets
    // the materials: a figure within its budget is simplified on its shape alone).
    let lodNow = SETTINGS.lod;
    const surfaces = new Map();
    const materials = new Map();
    const simplify = (k, from, positions, levelError) => {
      const error = levelError * (PARTS[k].error ?? 1);
      const m = materials.get(k);
      if (!m) return MeshoptSimplifier.simplify(from, positions, 3, 0, error, ['ErrorAbsolute']);
      const weights = new Array(m.kinds).fill(FIT.materialWeight);
      return MeshoptSimplifier.simplifyWithAttributes(from, positions, 3, m.oneHot, m.kinds, weights, null, 0, error, [
        'ErrorAbsolute',
      ]);
    };
    // One part's bake: its level 0 and level 1 entries for the model, and its numbers.
    const bakePart = async (k) => {
      const part = PARTS[k];
      if (!Number.isFinite(lo[k][0])) return emptyPart(k, [0, 0, 0]);
      const extent = Math.max(...[0, 1, 2].map((a) => hi[k][a] - lo[k][a]));
      const step =
        part.voxel ?? Math.min(SETTINGS.voxelBounds[1], Math.max(SETTINGS.voxelBounds[0], extent / SETTINGS.voxelDiv));
      // The part's bounds come from a coarse grid, so a thin sliver of it can stick out by a coarse step: if its surface
      // reaches the grid's face (Surface Nets throws), the grid is done again with more margin.
      let min;
      let dim;
      let sentinel;
      let v;
      let sn;
      let t;
      for (let grow = 1; ; grow *= 2) {
        const pad = (cs + SETTINGS.margin * step) * grow;
        min = lo[k].map((x) => Math.floor((x - pad) / step) * step);
        dim = hi[k].map((x, a) => Math.ceil((x + pad - min[a]) / step) + 1);
        // As the GPU writes it (float32), so the seam test is exact.
        sentinel = Math.fround(0.5 * step);
        v = await voxelize(k, min, step, dim, sentinel);
        t = now();
        try {
          // The skip of far cells assumes the field does not overestimate the distance by more than 4 steps; some terms
          // (lumps, cones, ellipsoids) do, so a part that fails is done again without the skip.
          try {
            sn = surfaceNets(v.field, dim, min, step, sentinel);
          } catch {
            sn = surfaceNets(v.field, dim, min, step, sentinel, Infinity);
          }
          break;
        } catch (e) {
          if (grow >= 8)
            throw new Error(
              `${rigInfo.name}.${part.name}: ${e.message} (grid ${dim}, step ${step}, bounds ${lo[k]} to ${hi[k]})`,
            );
        }
      }
      const surfaceMs = now() - t;
      if (sn.borderInside) {
        console.warn(`warning: ${rigInfo.name}.${part.name} reaches the edge of its grid (${sn.borderInside} voxels)`);
        if (args.why === `${rigInfo.name}.${part.name}`) {
          const faces = {};
          for (let z = 0, i = 0; z < dim[2]; z++)
            for (let y = 0; y < dim[1]; y++)
              for (let x = 0; x < dim[0]; x++, i++)
                if (v.field[i] < 0) {
                  for (const [n, c, m] of [
                    ['x0', x, 0],
                    ['x1', x, dim[0] - 1],
                    ['y0', y, 0],
                    ['y1', y, dim[1] - 1],
                    ['z0', z, 0],
                    ['z1', z, dim[2] - 1],
                  ])
                    if (c === m) faces[n] = (faces[n] ?? 0) + 1;
                }
          console.log(
            '  why edge',
            faces,
            'min',
            min.map((x) => x.toFixed(3)),
            'dim',
            dim,
            'step',
            step,
            'lo',
            lo[k],
            'hi',
            hi[k],
          );
        }
      }
      if (!sn.positions.length)
        return emptyPart(
          k,
          [0, 1, 2].map((a) => (lo[k][a] + hi[k][a]) / 2),
        );
      surfaces.set(k, sn);
      t = now();
      // Each level from the one before (the error is measured against the SDF below, not against that level).
      const lods = [];
      for (const { error } of lodNow) {
        const from = lods.length ? lods[lods.length - 1].indices : sn.indices;
        const [indices, got] = simplify(k, from, sn.positions, error);
        lods.push({ indices, error: got });
      }
      const simplifyMs = now() - t;
      // Probe the vertices, then the centroid and edge midpoints of every triangle of both levels.
      const nv = sn.positions.length / 3;
      const samples = [sn.positions];
      for (const l of lods) {
        const s = new Float32Array((l.indices.length / 3) * 12);
        for (let f = 0; f < l.indices.length; f += 3) {
          const a = l.indices[f];
          const b = l.indices[f + 1];
          const c = l.indices[f + 2];
          for (let e = 0; e < 3; e++) {
            const pa = sn.positions[a * 3 + e];
            const pb = sn.positions[b * 3 + e];
            const pc = sn.positions[c * 3 + e];
            const o = (f / 3) * 12 + e;
            s[o] = (pa + pb + pc) / 3;
            s[o + 3] = (pa + pb) / 2;
            s[o + 6] = (pb + pc) / 2;
            s[o + 9] = (pc + pa) / 2;
          }
        }
        samples.push(s);
      }
      const all = new Float32Array(samples.reduce((n, s) => n + s.length, 0));
      samples.reduce((at, s) => (all.set(s, at), at + s.length), 0);
      const pr = await probe(k, all);
      const hit = pr.hits;
      t = now();
      // The surface error: |d| at points the part shows (outside the figure or in what it owns), away from its caps.
      // The field's slope divides |d| (an SDF scaled by 0.8 or 0.9, or a cone's, is not a distance: the error is the
      // distance to the surface to first order).
      const errAt = (i) => {
        const d = hit[i * H];
        return d > 0 || Math.round(hit[i * H + 2]) === k ? Math.abs(d) / Math.max(hit[i * H + 6], 0.25) : -1;
      };
      let at = nv;
      const lodReport = [];
      const entries = [];
      let level0Seam = null;
      for (let li = 0; li < lods.length; li++) {
        const { indices, error } = lods[li];
        const errs = [];
        const used = new Uint8Array(nv);
        for (let f = 0; f < indices.length; f += 3) {
          const a = indices[f];
          const b = indices[f + 1];
          const c = indices[f + 2];
          used[a] = used[b] = used[c] = 1;
          if (!sn.seam[a] && !sn.seam[b] && !sn.seam[c])
            for (let s = 0; s < 4; s++) {
              const e = errAt(at + (f / 3) * 4 + s);
              if (e >= 0) errs.push(e);
            }
        }
        at += (indices.length / 3) * 4;
        for (let i = 0; i < nv; i++) {
          const e = used[i] && !sn.seam[i] ? errAt(i) : -1;
          if (e >= 0) errs.push(e);
        }
        errs.sort((x, y) => x - y);
        // The level's own vertices, cache-ordered, in the gear layout.
        const idx = dropDoubles(indices);
        const [remap, count] = MeshoptEncoder.reorderMesh(idx, true, false);
        if (count > 65535) throw new Error(`${rigInfo.name}.${part.name} level ${li}: ${count} vertices, no Uint16`);
        const vertices = new Float32Array(count * VERTEX_FLOATS);
        const seam = new Uint8Array(count);
        const rawMat = new Int8Array(count);
        for (let i = 0; i < remap.length; i++) {
          const r = remap[i];
          if (r === 0xffffffff) continue;
          const o = r * VERTEX_FLOATS;
          vertices.set(sn.positions.subarray(i * 3, i * 3 + 3), o);
          vertices.set(hit.subarray(i * H + 3, i * H + 6), o + 3);
          rawMat[r] = Math.round(hit[i * H + 1]);
          vertices[o + 10] = 0;
          seam[r] = sn.seam[i];
        }
        // A vertex's material is the SDF's where the part shows. Where it meets a neighbour (a cap) the SDF says the
        // neighbour's: take the part's own (the rig's list, or its most common).
        const hist = new Map();
        for (let r = 0; r < count; r++) if (!seam[r]) hist.set(rawMat[r], (hist.get(rawMat[r]) ?? 0) + 1);
        const dominant = part.mats?.[0] ?? [...hist.entries()].sort((a, b) => b[1] - a[1])[0]?.[0] ?? 0;
        for (let r = 0; r < count; r++) {
          const m = rawMat[r];
          vertices[r * VERTEX_FLOATS + 9] = seam[r] || (part.mats?.length && !part.mats.includes(m)) ? dominant : m;
        }
        for (let o = 0; o < vertices.length; o += VERTEX_FLOATS)
          for (let a = 0; a < 3; a++)
            if (!(vertices[o + a] >= min[a] && vertices[o + a] <= min[a] + dim[a] * step))
              throw new Error(`${part.name} level ${li}: vertex ${o / VERTEX_FLOATS} lies outside the part's grid`);
        // _OUTLINE: the area-weighted normal of the level's own triangles (continuous, so the hull does not crack).
        for (let f = 0; f < idx.length; f += 3) {
          const a = idx[f] * VERTEX_FLOATS;
          const b = idx[f + 1] * VERTEX_FLOATS;
          const c = idx[f + 2] * VERTEX_FLOATS;
          const ux = vertices[b] - vertices[a];
          const uy = vertices[b + 1] - vertices[a + 1];
          const uz = vertices[b + 2] - vertices[a + 2];
          const wx = vertices[c] - vertices[a];
          const wy = vertices[c + 1] - vertices[a + 1];
          const wz = vertices[c + 2] - vertices[a + 2];
          const nx = uy * wz - uz * wy;
          const ny = uz * wx - ux * wz;
          const nz = ux * wy - uy * wx;
          for (const o of [a + 6, b + 6, c + 6]) {
            vertices[o] += nx;
            vertices[o + 1] += ny;
            vertices[o + 2] += nz;
          }
        }
        for (let o = 0; o < vertices.length; o += VERTEX_FLOATS) {
          const len = Math.hypot(vertices[o + 6], vertices[o + 7], vertices[o + 8]) || 1;
          for (let e = 6; e < 9; e++) vertices[o + e] /= len;
          // A cap vertex's normal comes from the mesh: the SDF's gradient there belongs to the neighbour.
          if (seam[o / VERTEX_FLOATS]) vertices.copyWithin(o + 3, o + 6, o + 9);
          vertices[o + 11] = 0; // cord: none on a figure
        }
        if (li === 0) level0Seam = seam;
        entries.push({
          name: part.name,
          lod: li,
          limb: 0,
          joint: part.name,
          aim: '',
          origin: new Float32Array(frames[k].origin),
          basis: new Float32Array(frames[k].basis),
          vertices,
          indices: Uint16Array.from(idx),
        });
        const pct = (q) => errs[Math.min(errs.length - 1, Math.floor(q * errs.length))] ?? 0;
        lodReport.push({
          tris: idx.length / 3,
          doublesDropped: (indices.length - idx.length) / 3,
          vertices: count,
          simplifierError: error,
          maxErr: errs[errs.length - 1] ?? 0,
          p99Err: pct(0.99),
          meanErr: errs.reduce((s, e) => s + e, 0) / Math.max(1, errs.length),
          samples: errs.length,
        });
      }
      const buildMs = now() - t;
      // The posed error: level 0's vertices where the part's frame puts them under each pose, against the posed SDF.
      const l0 = entries[0];
      const l0Positions = new Float32Array((l0.vertices.length / VERTEX_FLOATS) * 3);
      for (let i = 0; i < l0Positions.length / 3; i++)
        l0Positions.set(l0.vertices.subarray(i * VERTEX_FLOATS, i * VERTEX_FLOATS + 3), i * 3);
      const posed = [];
      let posedMs = 0;
      for (let pi = 0; pi < poses.length; pi++) {
        const pp = await probe(k, l0Positions, pi);
        posedMs += pp.gpuMs;
        const errs = [];
        let poke = 0;
        // A vertex outside the posed figure floats off its surface (an error); inside it is hidden by what covers it.
        for (let i = 0; i < l0Positions.length / 3; i++) {
          const slope = Math.max(pp.hits[i * H + 6], 0.25);
          const d = pp.hits[i * H] / slope;
          if (level0Seam[i]) poke = Math.max(poke, d);
          else errs.push([Math.max(0, d), i, Math.max(0, -d)]);
        }
        errs.sort((x, y) => x[0] - y[0]);
        posed.push({
          pose: poses[pi].name,
          max: errs[errs.length - 1]?.[0] ?? 0,
          p99: errs[Math.min(errs.length - 1, Math.floor(0.99 * errs.length))]?.[0] ?? 0,
          buried: Math.max(0, ...errs.map((e) => e[2])),
          poke,
        });
        if (args.why === `${rigInfo.name}.${part.name}`)
          for (const [e, i] of errs.slice(-4))
            console.log(
              `  why ${poses[pi].name}: out ${(e * 1000).toFixed(1)} mm at local ${[0, 1, 2].map((a) => l0Positions[i * 3 + a].toFixed(3))} (mat ${l0.vertices[i * VERTEX_FLOATS + 9]})`,
            );
      }
      const bakeMs = v.gpuMs + v.unpackMs + surfaceMs + simplifyMs + pr.gpuMs + buildMs;
      return {
        entries,
        report: {
          part: part.name,
          voxel: step,
          grid: dim,
          surfaceTris: sn.indices.length / 3,
          seamVertices: sn.seam.reduce((s, x) => s + x, 0),
          ms: {
            voxelizeGpu: v.gpuMs,
            unpack: v.unpackMs,
            surfaceNets: surfaceMs,
            simplify: simplifyMs,
            probeGpu: pr.gpuMs,
            build: buildMs,
            bake: bakeMs,
            posedProbe: posedMs,
          },
          lods: lodReport,
          posed,
        },
      };
    };
    // Sets `lodNow` to the smallest errors (one for the whole figure a level) that bring the figure under `budget`.
    const fitBudget = async (budget) => {
      for (const [k, sn] of surfaces) {
        const { hits } = await probe(k, sn.positions);
        const nv = sn.positions.length / 3;
        const at = (i) => Math.round(hits[i * H + 1]);
        const kinds = [...new Set(Array.from({ length: nv }, (_, i) => at(i)))];
        if (kinds.length < 2) continue;
        // A seam's vertex shows its neighbour's material: it weighs nothing.
        const oneHot = new Float32Array(nv * kinds.length);
        for (let i = 0; i < nv; i++) if (!sn.seam[i]) oneHot[i * kinds.length + kinds.indexOf(at(i))] = 1;
        materials.set(k, { kinds: kinds.length, oneHot });
      }
      let from = new Map([...surfaces].map(([k, sn]) => [k, sn.indices]));
      const level = (error) => {
        const indices = new Map();
        let tris = 0;
        for (const [k, sn] of surfaces) {
          const got = simplify(k, from.get(k), sn.positions, error)[0];
          indices.set(k, got);
          tris += dropDoubles(got).length / 3;
        }
        return { indices, tris };
      };
      lodNow = SETTINGS.lod.map(({ error }, li) => {
        if (level(error).tris > budget[li]) {
          let low = error;
          let high = FIT.errorMax;
          for (let i = 0; i < 14; i++) {
            const mid = Math.sqrt(low * high);
            if (level(mid).tris > budget[li]) low = mid;
            else high = mid;
          }
          error = high;
        }
        from = level(error).indices;
        return { error };
      });
    };
    // The first part of the first rig once more before the timed run: JIT warm-up of the JS steps and the GPU's first draws.
    if (!warmed) {
      await bakePart(0);
      warmed = true;
    }
    const budget = budgetOf(rigInfo);
    const over = (li) => partReports.reduce((s, p) => s + p.lods[li].tris, 0) > budget[li];
    const bakeAll = async () => {
      for (let k = 0; k < PARTS.length; k++) {
        // The bake is deterministic: the median of the runs' times, the (identical) mesh of the last.
        const runs = [];
        for (let r = 0; r < reps; r++) runs.push(await bakePart(k));
        const r = runs[runs.length - 1];
        r.report.ms.bake = median(runs.map((x) => x.report.ms.bake));
        model.parts.push(...r.entries);
        partReports.push(r.report);
      }
    };
    await bakeAll();
    if (over(0) || over(1)) {
      await fitBudget(budget);
      model.shapeHash = hashOf({ PARTS, SETTINGS, FIT, budget });
      model.parts.length = 0;
      partReports.length = 0;
      await bakeAll();
    }

    // ---- files ----
    const doc = gltfDocument(model);
    const plain = await io.writeBinary(doc);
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
    writeFileSync(join(out, `${rigInfo.name}.plain.glb`), plain);
    if (ship) writeFileSync(join(ship, `${rigInfo.name}.glb`), glb);

    // ---- read back in Node: the shipped form against the baked arrays ----
    const back = await readBakedGlb(glb.buffer.slice(glb.byteOffset, glb.byteOffset + glb.byteLength));
    let pos = 0;
    let nrm = 0;
    if (back.parts.length !== model.parts.length) throw new Error(`${rigInfo.name}: ${back.parts.length} parts back`);
    for (const a of model.parts) {
      const b = back.parts.find((p) => p.name === a.name && p.lod === a.lod);
      if (!b) throw new Error(`${rigInfo.name}: no ${a.name} level ${a.lod} back`);
      if (b.indices.length !== a.indices.length) throw new Error(`${rigInfo.name}: ${a.name} index counts differ`);
      for (let o = 0; o < a.vertices.length; o += VERTEX_FLOATS) {
        for (let e = 0; e < 3; e++) pos = Math.max(pos, Math.abs(a.vertices[o + e] - b.vertices[o + e]));
        const dot =
          a.vertices[o + 3] * b.vertices[o + 3] +
          a.vertices[o + 4] * b.vertices[o + 4] +
          a.vertices[o + 5] * b.vertices[o + 5];
        nrm = Math.max(nrm, Math.acos(Math.min(1, dot)) * (180 / Math.PI));
      }
    }

    const level = (li) => partReports.reduce((s, p) => s + p.lods[li].tris, 0);
    const posedAll = poses.map((pose, pi) => ({
      pose: pose.name,
      max: Math.max(...partReports.map((p) => p.posed[pi].max)),
      poke: Math.max(...partReports.map((p) => p.posed[pi].poke)),
    }));
    const result = {
      name: rigInfo.name,
      archetype: rigInfo.archetype,
      family: rigInfo.family,
      shapeHash: model.shapeHash,
      moves: rigInfo.moves,
      still: rigInfo.still,
      parts: partReports,
      tris: [level(0), level(1)],
      errors: lodNow.map((l) => l.error),
      vertices: partReports.reduce((s, p) => s + p.lods[0].vertices, 0),
      bakeMs: partReports.reduce((s, p) => s + p.ms.bake, 0),
      maxMs: Math.max(...partReports.map((p) => p.ms.bake)),
      maxErr: Math.max(...partReports.map((p) => p.lods[0].maxErr)),
      maxErr1: Math.max(...partReports.map((p) => p.lods[1].maxErr)),
      p99Err: Math.max(...partReports.map((p) => p.lods[0].p99Err)),
      posed: posedAll,
      posedMax: Math.max(...posedAll.map((p) => p.max)),
      pokeMax: Math.max(...posedAll.map((p) => p.poke)),
      linkMs: loaded.linkMs,
      size: {
        glb: glb.byteLength,
        gzip: gzipSync(glb, { level: 9 }).byteLength,
        brotli: brotliCompressSync(glb).byteLength,
        plain: plain.byteLength,
      },
      roundTrip: { positionErr: pos, normalDeg: nrm },
      blender: null,
    };
    results.push(result);
    console.log(
      `${rigInfo.name.padEnd(18)} ${String(result.parts.length).padStart(2)} parts ${String(result.tris[0]).padStart(6)} / ` +
        `${String(result.tris[1]).padStart(5)} tris ${(result.size.glb / 1024).toFixed(1).padStart(6)} KB ` +
        `bake ${result.bakeMs.toFixed(0).padStart(5)} ms (max part ${result.maxMs.toFixed(0)}) ` +
        `err ${(result.maxErr * 1000).toFixed(2)} mm, posed ${(result.posedMax * 1000).toFixed(1)} mm, poke ${(result.pokeMax * 1000).toFixed(1)} mm`,
    );
  }
  if (errors.length) throw new Error(errors.join('\n'));

  // ---- Blender, headless: the plain .glb of every rig opens, with the triangles the bake wrote ----
  if (args.blender) {
    for (const r of results) {
      const text = execFileSync(
        args.blender,
        [
          '-b',
          '--factory-startup',
          '--python',
          join(root, 'tools/bake/check-glb.py'),
          '--',
          join(out, `${r.name}.plain.glb`),
        ],
        { encoding: 'utf8' },
      );
      const lines = text.split('\n').filter((l) => l.startsWith('glb'));
      const total = /glb total: level 0 (\d+) tris, figure bounds (.*)$/.exec(
        lines.find((l) => l.startsWith('glb total')) ?? '',
      );
      const meshes = lines.filter((l) => l.startsWith('glb part')).length;
      r.blender = {
        ok: !!total && Number(total[1]) === r.tris[0] && meshes === r.parts.length * 2,
        tris: total ? Number(total[1]) : null,
        meshes,
        bounds: total?.[2] ?? null,
        error: lines.find((l) => l.startsWith('glb error')) ?? null,
      };
      console.log(`blender ${r.name}: ${r.blender.ok ? 'ok' : 'MISMATCH'} (${r.blender.tris} tris, ${meshes} meshes)`);
    }
  }

  writeFileSync(
    join(out, 'bake.json'),
    JSON.stringify(
      { machine: `${process.platform}, ${machine}`, settings: SETTINGS, poses: info.poses, results },
      null,
      2,
    ),
  );
  const md = markdown(results, machine);
  writeFileSync(join(out, 'bake.md'), md);
  console.log(md);
  console.log(
    `wrote ${relative(repo, out)}/{*.plain.glb,bake.json,bake.md}${ship ? ` and ${relative(repo, ship)}/*.glb` : ''}`,
  );
} finally {
  await browser.close();
  await server.close();
}

/** The glTF document: a root node with the model's extras, then a node per part and level at its joint frame. */
function gltfDocument(model) {
  const doc = new Document();
  const buffer = doc.createBuffer();
  const scene = doc.createScene(model.name);
  const top = doc.createNode(model.name).setExtras({
    archetype: model.archetype,
    look: String(model.extra),
    shapeHash: model.shapeHash,
    moves: model.moves,
    still: model.still,
  });
  scene.addChild(top);
  const accessor = (array, type) => doc.createAccessor().setArray(array).setType(type).setBuffer(buffer);
  for (const p of model.parts) {
    const n = p.vertices.length / VERTEX_FLOATS;
    const pos = new Float32Array(n * 3);
    const nrm = new Float32Array(n * 3);
    const outline = new Float32Array(n * 3);
    const mat = new Uint8Array(n);
    const limb = new Int8Array(n);
    for (let i = 0; i < n; i++) {
      const o = i * VERTEX_FLOATS;
      pos.set(p.vertices.subarray(o, o + 3), i * 3);
      nrm.set(p.vertices.subarray(o + 3, o + 6), i * 3);
      outline.set(p.vertices.subarray(o + 6, o + 9), i * 3);
      mat[i] = p.vertices[o + 9];
      limb[i] = p.vertices[o + 10];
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

/** The quaternion (x, y, z, w) of a rotation given by its columns. */
function quaternion(b) {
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

function markdown(results, machine) {
  const f = (x, d = 1) => x.toFixed(d);
  const mm = (x) => (x * 1000).toFixed(2);
  const lines = [
    `Bake of ${results.length} rigs, ${machine}.`,
    '',
    '| Model | Parts | Tris L0 / L1 | .glb KB (gzip / brotli) | Bake ms (worst part) | Max err L0 (mm) | p99 L0 (mm) | Posed max (mm) | Cap poke (mm) | Blender |',
    '|---|---|---|---|---|---|---|---|---|---|',
  ];
  for (const r of results)
    lines.push(
      `| ${r.name} | ${r.parts.length} | ${r.tris[0]} / ${r.tris[1]} | ${f(r.size.glb / 1024)} (${f(r.size.gzip / 1024)} / ${f(r.size.brotli / 1024)}) | ` +
        `${f(r.bakeMs)} (${f(r.maxMs)}) | ${mm(r.maxErr)} | ${mm(r.p99Err)} | ${mm(r.posedMax)} | ${mm(r.pokeMax)} | ` +
        `${r.blender ? (r.blender.ok ? 'ok' : 'MISMATCH') : '-'} |`,
    );
  const sum = (k) => results.reduce((s, r) => s + k(r), 0);
  lines.push(
    `| **all ${results.length}** | ${sum((r) => r.parts.length)} | **${sum((r) => r.tris[0])} / ${sum((r) => r.tris[1])}** | ` +
      `**${f(sum((r) => r.size.glb) / 1024)}** | **${f(sum((r) => r.bakeMs))}** | | | | | |`,
    '',
  );
  lines.push(
    'Posed error by pose (max over the model, mm):',
    '',
    `| Model | ${results[0].posed.map((p) => p.pose).join(' | ')} |`,
    `|---|${results[0].posed.map(() => '---').join('|')}|`,
  );
  for (const r of results) lines.push(`| ${r.name} | ${r.posed.map((p) => mm(p.max)).join(' | ')} |`);
  return lines.join('\n');
}
