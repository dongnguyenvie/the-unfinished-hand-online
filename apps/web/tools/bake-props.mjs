// `pnpm bake:props [options]`: bakes the world's props (issue 338, phase P4b) from their SDFs (vendor/world/props.js
// and endgame-props.js: the shapes the world pass marches) into one .glb per kind, with the numbers for the PR.
//
// It serves bake-props.html (apps/web/src/dev/bake-props.ts, the GPU half) and drives it in headless Chrome on the
// machine's GPU. For each kind, and for each of its variants (seeds where the SDF's shape depends on the seed; the
// chest's and the delve's `pal` states), it:
//   1. evaluates the SDF at rest (the clock is 0: no sway) on a voxel grid in the prop's own space (one draw per slice);
//   2. extracts the surface with Surface Nets (tools/bake/surface-nets.mjs);
//   3. puts the vertices on the prop's edges, gives each triangle one material and doubles the vertices where two
//      materials meet (tools/bake/prop-mesh.mjs);
//   4. simplifies it with meshoptimizer into three levels, each within an absolute error (a share of the prop's size),
//      the materials' borders kept;
//   5. gives each corner its face's normal and `open` (the world pass's ao term), from the SDF;
// then writes <out>/props.bin, the one file the game loads (its format: prop-mesh.mjs pack), and for a look in other
// tools <out>/<kind>.glb (a node per variant and level), with the numbers in bake.json and bake.md. Scale, turn, seed
// and tint of an instance are not baked: they are the instance's attributes (mesh-props/pass.ts).
//   --ship=1        also writes props.bin to apps/web/src/assets/models, where the game's build takes it from
//   --out=<dir>     where the files go (default .local/bake/props at the repository root)
//   --only=a,b      only these kinds
//   --headed=1      a visible Chrome window       --angle=<backend>  Chrome's ANGLE backend (default metal on macOS)
// No `pnpm generate` needed. Nothing here is part of a build.
/* global window -- the callbacks handed to the page run in it */
import { createHash } from 'node:crypto';
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, gzipSync } from 'node:zlib';

import { Document, NodeIO } from '@gltf-transform/core';
import { ALL_EXTENSIONS, EXTMeshoptCompression } from '@gltf-transform/extensions';
import { quantize } from '@gltf-transform/functions';
import { chromium } from '@playwright/test';
import { MeshoptEncoder, MeshoptSimplifier } from 'meshoptimizer';
import { createServer } from 'vite';

import { dropDoubles, dropIslands, kb } from './bake/mesh-util.mjs';
import { corners, dropFloor, openOf, pack, refine, splitMaterials } from './bake/prop-mesh.mjs';
import { surfaceNets } from './bake/surface-nets.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const out = resolve(repo, args.out ?? '.local/bake/props');
const only = args.only ? args.only.split(',') : null;

/** Everything the shapes depend on besides the shader: part of the shape hash. */
const SETTINGS = {
  version: 2,
  // The grid: the voxel is the prop's size over `voxelDiv`, kept in [voxelMin, voxelMax] (prop units).
  voxelDiv: 170,
  voxelMin: 0.012,
  voxelMax: 0.05,
  // Voxels of margin round the box a prop's `reach` and `height` give.
  margin: 3,
  // The levels' simplifier error, as a share of the prop's size (the larger of its height and twice its reach).
  lod: [0.0025, 0.008, 0.022],
  // ... and at least this (prop units): at the nearest zoom a pixel of a 900 px high picture is about 5 mm.
  lodMin: [0.006, 0.014, 0.034],
  // How far `open` (0 to 1) may stray at the first level.
  openError: 0.12,
  // A kind whose surface is rich in small ripples gets the levels' error times this (the willow's canopy is 2 to 3 times any other kind's triangles at the same error).
  lodScale: { willow: 2.4 },
  // Kinds of thin parts: their coarser levels take this share of the error, or the stems and twigs are simplified away.
  thin: ['reeds', 'deadtree', 'palm', 'lamp', 'torch', 'fence', 'scarecrow', 'signpost'],
  thinScale: 0.4,
  // Shells smaller than this many voxels across are dropped before the simplifier (specks of the noisy fields).
  minIsland: 2.5,
  // Seeds of the kinds whose shape depends on the seed (two or more uses in the SDF, not in the sway); the others bake one.
  seeds: [0.19, 0.52, 0.84],
  seeded: ['tree', 'pine', 'bush', 'rock', 'birch', 'willow', 'reeds', 'cairn'],
  // Kinds whose shape depends on `pal`, and the values baked (chest: shut, open).
  paled: { chest: [0, 1], delve: [0, 1] },
};

/** How far under the base a prop's mesh goes (prop units): the ground hides it, a slope shows a little of it. */
const FLOOR = 0.5;

/** The levels' simplifier errors for a kind (prop units): also what the game picks a level by. */
const errorsOf = (id, size) =>
  SETTINGS.lod.map((s, i) => {
    const error = Math.max(s * size * (SETTINGS.lodScale[id] ?? 1), SETTINGS.lodMin[i]);
    return i > 0 && SETTINGS.thin.includes(id) ? Math.max(error * SETTINGS.thinScale, SETTINGS.lodMin[0]) : error;
  });

/** The longest side of the box round `positions`. */
const side = (positions) => {
  const lo = [Infinity, Infinity, Infinity];
  const hi = [-Infinity, -Infinity, -Infinity];
  positions.forEach((x, i) => {
    lo[i % 3] = Math.min(lo[i % 3], x);
    hi[i % 3] = Math.max(hi[i % 3], x);
  });
  return Math.max(...hi.map((x, a) => x - lo[a]));
};

const f32 = (b64) => {
  const b = Buffer.from(b64, 'base64');
  return new Float32Array(new Uint8Array(b).buffer);
};
const b64 = (a) => Buffer.from(a.buffer, a.byteOffset, a.byteLength).toString('base64');
const now = () => performance.now();

const variantsOf = (id) => {
  if (SETTINGS.paled[id]) return SETTINGS.paled[id].map((pal) => ({ seed: 0.5, pal }));
  if (SETTINGS.seeded.includes(id)) return SETTINGS.seeds.map((seed) => ({ seed, pal: 0 }));
  return [{ seed: 0.5, pal: 0 }];
};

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
    if (m.type() === 'error' && !/Failed to load resource/.test(m.text())) errors.push(m.text());
  });
  page.on('response', (r) => {
    if (r.status() >= 400 && !r.url().endsWith('favicon.ico')) errors.push(`${r.status()} ${r.url()}`);
  });
  await page.goto(`${base}bake-props.html`);
  await page.waitForFunction(() => window.__bakeReady || window.__bakeError || null, null, { timeout: 120_000 });
  if (errors.length) throw new Error(errors.join('\n'));
  const info = await page.evaluate(() => {
    const b = window.__bake;
    return { kinds: b.kinds, linkMs: b.linkMs, renderer: b.renderer, source: b.source };
  });
  console.log(
    `${browser.version()}; ${info.renderer}; ${flags.join(' ')}; bake shaders linked in ${info.linkMs.toFixed(0)} ms`,
  );
  if (/swiftshader|llvmpipe/i.test(info.renderer)) console.warn('warning: software GL, the GPU times mean nothing');
  const hash = (extra) =>
    createHash('sha256').update(info.source).update(JSON.stringify({ SETTINGS, extra })).digest('hex').slice(0, 12);

  await MeshoptSimplifier.ready;
  await MeshoptEncoder.ready;
  const io = new NodeIO()
    .registerExtensions(ALL_EXTENSIONS)
    .registerDependencies({ 'meshopt.encoder': MeshoptEncoder });
  mkdirSync(out, { recursive: true });

  /** One variant: its levels' vertex arrays and numbers. */
  const bakeVariant = async (kind, v, size) => {
    const step = Math.min(SETTINGS.voxelMax, Math.max(SETTINGS.voxelMin, size / SETTINGS.voxelDiv));
    let r = kind.reach * 1.25 + 0.3;
    let top = kind.height * 1.15 + 0.3;
    const ms = { voxelizeGpu: 0, unpack: 0, surfaceNets: 0, probeGpu: 0, build: 0, transfer: 0 };
    for (let attempt = 0; ; attempt++) {
      const min = [-r, -FLOOR, -r].map((x) => Math.floor(x / step) * step);
      const dim = [2 * r, top + FLOOR, 2 * r].map((x) => Math.ceil(x / step) + 1);
      let t = now();
      const res = await page.evaluate((a) => window.__bake.voxelize(...a), [kind.type, v.seed, v.pal, min, step, dim]);
      ms.transfer += now() - t - res.gpuMs - res.unpackMs;
      ms.voxelizeGpu += res.gpuMs;
      ms.unpack += res.unpackMs;
      t = now();
      const field = f32(res.data);
      // Underground (the base of a rock, a tree's roots) ends in a flat floor: the two lowest layers are outside (a crossed edge needs its cells).
      for (let z = 0; z < dim[2]; z++) field.fill(step * 0.5, z * dim[1] * dim[0], z * dim[1] * dim[0] + 2 * dim[0]);
      const sn = surfaceNets(field, dim, min, step, -9);
      ms.surfaceNets += now() - t;
      if (sn.borderInside) {
        if (attempt >= 3)
          throw new Error(`${kind.id}: the surface reaches the grid's edge (${sn.borderInside} voxels)`);
        r *= 1.3;
        top *= 1.3;
        continue;
      }
      if (!sn.positions.length) throw new Error(`${kind.id}: empty surface, grid ${dim} from ${min} step ${step}`);
      t = now();
      const probe = async (points) => {
        const from = now();
        const pr = await page.evaluate((a) => window.__bake.probe(...a), [kind.type, v.seed, v.pal, b64(points)]);
        ms.transfer += now() - from - pr.gpuMs;
        ms.probeGpu += pr.gpuMs;
        return f32(pr.data);
      };
      const floor = min[1] + 2.6 * step;
      const islands = dropIslands(sn.indices, sn.positions, SETTINGS.minIsland * step);
      const refined = await refine(sn.positions, step, floor, probe);
      const split = await splitMaterials(refined, dropFloor(refined, islands.indices, floor), probe);
      const open = await openOf(split.positions, probe);
      const errors = errorsOf(kind.id, size);
      // The simplifier works in shares of the mesh's largest side: `open` off by openError counts as the first level's
      // error does, and as less at the coarser ones.
      const weight = errors[0] / side(split.positions) / SETTINGS.openError;
      const levels = [];
      for (const error of errors) {
        const from = levels.length ? levels[levels.length - 1].simplified : split.indices;
        const [indices, got] = MeshoptSimplifier.simplifyWithAttributes(
          from,
          split.positions,
          3,
          open,
          1,
          [weight],
          null,
          0,
          error,
          ['ErrorAbsolute'],
        );
        const idx = dropDoubles(indices);
        const c = await corners(split.positions, split.mats, idx, step, probe);
        // Vertices in the order the triangles use them, the triangles in the order the vertex cache likes.
        const [remap, count] = MeshoptEncoder.reorderMesh(c.indices, true, false);
        const level = {
          positions: new Float32Array(count * 3),
          normals: new Float32Array(count * 3),
          mat: new Uint8Array(count),
          open: new Uint8Array(count),
        };
        for (let i = 0; i < remap.length; i++) {
          const o = remap[i];
          if (o === 0xffffffff) continue;
          level.positions.set(c.positions.subarray(i * 3, i * 3 + 3), o * 3);
          level.normals.set(c.normals.subarray(i * 3, i * 3 + 3), o * 3);
          level.mat[o] = c.mat[i];
          level.open[o] = c.open[i];
        }
        levels.push({
          ...level,
          indices: Uint16Array.from(c.indices),
          simplified: indices,
          tris: idx.length / 3,
          vertices: count,
          simplifierError: got,
          slope: c.slope,
        });
      }
      ms.build += now() - t;
      return { levels, step, dim, surfaceTris: sn.indices.length / 3, islands, ms };
    }
  };

  const packed = [];
  const bakeKind = async (kind) => {
    const size = Math.max(kind.height, kind.reach * 2);
    const variants = variantsOf(kind.id);
    const t0 = now();
    const baked = [];
    for (const v of variants) baked.push({ ...v, ...(await bakeVariant(kind, v, size)) });
    const bounds = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    for (const b of baked)
      for (let i = 0; i < b.levels[0].positions.length; i++) {
        const a = i % 3;
        bounds[a] = Math.min(bounds[a], b.levels[0].positions[i]);
        bounds[a + 3] = Math.max(bounds[a + 3], b.levels[0].positions[i]);
      }
    const extras = {
      id: kind.id,
      type: kind.type,
      reach: kind.reach,
      height: kind.height,
      size,
      bounds,
      errors: errorsOf(kind.id, size),
      variants: variants.map((v) => ({ seed: v.seed, pal: v.pal })),
      select: SETTINGS.paled[kind.id] ? 'pal' : SETTINGS.seeded.includes(kind.id) ? 'seed' : 'none',
      shapeHash: hash(kind.id),
    };
    const doc = glbDocument(extras, baked);
    await doc.transform(
      quantize({
        pattern: /^(POSITION|NORMAL)$/,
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
    const encodeMs = now() - t0;
    writeFileSync(resolve(out, `${kind.id}.glb`), glb);
    const ms = baked.reduce((s, b) => Object.fromEntries(Object.keys(s).map((k) => [k, s[k] + b.ms[k]])), {
      voxelizeGpu: 0,
      unpack: 0,
      surfaceNets: 0,
      probeGpu: 0,
      build: 0,
      transfer: 0,
    });
    packed.push({ ...extras, levels: baked.map((b) => b.levels) });
    return {
      id: kind.id,
      type: kind.type,
      size,
      voxel: baked[0].step,
      grid: baked[0].dim,
      variants: variants.length,
      surfaceTris: baked.map((b) => b.surfaceTris),
      shells: baked.map((b) => b.islands.shells),
      islandsDropped: baked.map((b) => b.islands.dropped),
      islandTris: baked.map((b) => b.islands.droppedTris),
      lods: SETTINGS.lod.map((_, li) => ({
        tris: baked.map((b) => b.levels[li].tris),
        vertices: baked.map((b) => b.levels[li].vertices),
        simplifierError: baked[0].levels[li].simplifierError,
      })),
      ms: { ...ms, bake: encodeMs },
      bytes: glb.byteLength,
      gzip: gzipSync(glb, { level: 9 }).byteLength,
      brotli: brotliCompressSync(glb).byteLength,
    };
  };

  const list = info.kinds.filter((k) => !only || only.includes(k.id));
  if (!list.length) throw new Error('no such kind');
  // The first kind once more before the timed run: JIT warm-up of the JS steps and the GPU's first draws.
  const warm = await bakeKind(list[0]);
  packed.length = 0;
  const report = [];
  for (const k of list) {
    const r = await bakeKind(k);
    console.log(
      `${k.id.padEnd(13)} ${String(r.lods[0].tris.reduce((s, x) => s + x, 0)).padStart(7)} tris L0 ` +
        `${String(r.bytes).padStart(8)} B ${r.ms.bake.toFixed(0)} ms ` +
        `shells ${r.shells.join('/')} dropped ${r.islandsDropped.join('/')} (${r.islandTris.join('/')} tris)`,
    );
    report.push(r);
  }
  if (errors.length) throw new Error(errors.join('\n'));

  const file = pack(packed, hash('all'));
  const result = {
    machine: process.platform,
    browser: `chrome ${browser.version()}`,
    renderer: info.renderer,
    settings: SETTINGS,
    warmUpMs: warm.ms.bake,
    packBytes: file.byteLength,
    kinds: report,
  };
  if (!only) {
    writeFileSync(resolve(out, 'props.bin'), file);
    if (args.ship) writeFileSync(resolve(root, 'src/assets/models/props.bin'), file);
  }
  writeFileSync(resolve(out, 'bake.json'), JSON.stringify(result, null, 2));
  const md = markdown(result);
  writeFileSync(resolve(out, 'bake.md'), md);
  console.log(md);
  console.log(`wrote ${relative(repo, out)}/props.bin, <kind>.glb, bake.json, bake.md`);
} finally {
  await browser.close();
  await server.close();
}

/** The glTF document of a kind: a root node with its extras, then a node per variant and level. */
function glbDocument(extras, baked) {
  const doc = new Document();
  const buffer = doc.createBuffer();
  const scene = doc.createScene(extras.id);
  const top = doc.createNode(extras.id).setExtras(extras);
  scene.addChild(top);
  const accessor = (array, type) => doc.createAccessor().setArray(array).setType(type).setBuffer(buffer);
  baked.forEach((b, vi) =>
    b.levels.forEach((l, li) => {
      const label = `v${vi}_lod${li}`;
      const prim = doc
        .createPrimitive()
        .setAttribute('POSITION', accessor(l.positions, 'VEC3'))
        .setAttribute('NORMAL', accessor(l.normals, 'VEC3'))
        .setAttribute('_MATERIAL', accessor(l.mat, 'SCALAR'))
        .setAttribute('_OPEN', accessor(l.open, 'SCALAR').setNormalized(true))
        .setIndices(accessor(l.indices, 'SCALAR'));
      top.addChild(
        doc.createNode(label).setMesh(doc.createMesh(label).addPrimitive(prim)).setExtras({ variant: vi, lod: li }),
      );
    }),
  );
  return doc;
}

function markdown(r) {
  const f = (x, d = 1) => x.toFixed(d);
  const sum = (a) => a.reduce((s, x) => s + x, 0);
  const lines = [
    `Bake of ${r.kinds.length} props, ${r.browser}, ${r.renderer}.`,
    '',
    `props.bin: ${r.packBytes} bytes.`,
    '',
    '| Kind | Variants | Voxel | Bake ms | GPU field ms | Surface Nets ms | Mesh ms | Tris L0 / L1 / L2 (a variant) | .glb bytes | brotli |',
    '|---|---|---|---|---|---|---|---|---|---|',
  ];
  let ms = 0;
  let bytes = 0;
  let brotli = 0;
  for (const k of r.kinds) {
    ms += k.ms.bake;
    bytes += k.bytes;
    brotli += k.brotli;
    const per = k.lods.map((l) => Math.round(sum(l.tris) / k.variants));
    lines.push(
      `| ${k.id} | ${k.variants} | ${k.voxel.toFixed(3)} | ${f(k.ms.bake)} | ${f(k.ms.voxelizeGpu)} | ` +
        `${f(k.ms.surfaceNets)} | ${f(k.ms.build)} | ${per.join(' / ')} | ${k.bytes} | ${k.brotli} |`,
    );
  }
  lines.push(
    `| **all ${r.kinds.length}** | | | **${f(ms)}** | | | | | **${bytes}** (${kb(bytes)}) | **${brotli}** (${kb(brotli)}) |`,
  );
  return lines.join('\n');
}
