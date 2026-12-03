// `pnpm bake:humanoid [options]`: bakes every humanoid look into part meshes (issue 338, phase P2 part 1). P0b
// (`pnpm bake:models`, bake-models.mjs) baked one look; this bakes the variants as parts of their own, so a figure is
// drawn from the parts its look wears and never from one mesh per combination.
//
// It serves bake-humanoid.html (apps/web/src/dev/bake-humanoid.ts, the GPU half; the part table is
// src/dev/bake/humanoid-parts.ts) and drives it in headless Chrome on the machine's GPU. For each part, as in P0b:
//   1. its extent in its own space, from a coarse grid of the figure;
//   2. its field on a voxel grid in the part's joint-local space (one draw per slice, one read back);
//   3. Surface Nets (tools/bake/surface-nets.mjs), then meshoptimizer into level 0 and level 1, each within an absolute
//      error in figure units;
//   4. a probe of the field at the vertices (normal, material) and at points on the triangles (the surface error).
// The parts are written as four files, one per set (body, hair, kits, cloaks: what a zone loads first, and what it can
// load later), each glTF binary, quantized and EXT_meshopt_compression (`humanoid-<set>.glb`), plus the same as float
// and uncompressed (`.plain.glb`, for tools that cannot decode meshopt). It reads the .glb back through
// packages/renderer-three/src/pencil/baked/model.ts and times fetch, decode and first draw.
//
// Then the check that the look table (baked/humanoid-looks.ts) is right: for a list of looks, the parts it names are
// taken together and compared with the figure the SDF makes in that look (tools/bake/union-check.mjs: excess and
// coverage). The bake fails if a part the table names was not baked, and reports when a look's meshes miss the figure.
//   --out=<dir>       where the files and bake.json, bake.md go (default .local/bake-humanoid at the repository root)
//   --ship=1          also copy the .glb files to apps/web/src/assets/models/ (where the game's build takes them)
//   --sets=a,b        only these sets (default all; the look check needs all)
//   --check=0         skip the look check
//   --reps=<n>        bench runs per file (default 11; the first is reported as cold, the median of the rest as warm)
//   --headed=1        a visible Chrome window       --angle=<backend>  Chrome's ANGLE backend (default metal on macOS)
//   --blender=<path>  also runs tools/bake/check-glb.py on every file in Blender (headless)
// No `pnpm generate` needed. Nothing here is part of a build.
/* global window -- the callbacks handed to the page run in it */
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { createServer as createHttpServer } from 'node:http';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, gzipSync } from 'node:zlib';

import { NodeIO } from '@gltf-transform/core';
import { ALL_EXTENSIONS, EXTMeshoptCompression } from '@gltf-transform/extensions';
import { quantize } from '@gltf-transform/functions';
import { chromium } from '@playwright/test';
import { MeshoptEncoder, MeshoptSimplifier } from 'meshoptimizer';
import { createServer } from 'vite';

import { dropDoubles, gltfDocument, partBytes, VERTEX_FLOATS } from './bake/glb-model.mjs';
import { surfaceNets } from './bake/surface-nets.mjs';
import { crossings, pct, triGrid } from './bake/union-check.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const out = resolve(repo, args.out ?? '.local/bake-humanoid');
const reps = Number(args.reps ?? 11);

/** Everything the shapes depend on besides the shader and the part table: part of each file's shape hash. */
const SETTINGS = {
  version: 1,
  // Each part's extent: owners on a coarse grid of the figure (page `bounds`).
  coarseStep: 0.02,
  // Fine voxels of margin round a part's coarse bounds.
  margin: 3,
  // Level 0 and level 1: the simplifier's absolute error (figure units, 1 = 1 world unit).
  lod: [{ error: 0.0015 }, { error: 0.006 }],
  // The simplifier's cost of moving a material across the surface, in figure units of shape error.
  matWeight: 0.01,
};

const NETWORKS = [
  { name: '5 Mbit/s, 80 ms', mbps: 5, rttMs: 80 },
  { name: '20 Mbit/s, 40 ms', mbps: 20, rttMs: 40 },
  { name: '100 Mbit/s, 10 ms', mbps: 100, rttMs: 10 },
];

const f32 = (b64) => {
  const b = Buffer.from(b64, 'base64');
  return new Float32Array(new Uint8Array(b).buffer);
};
const b64 = (a) => Buffer.from(a.buffer, a.byteOffset, a.byteLength).toString('base64');
const now = () => performance.now();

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
const files = new Map();
const http = createHttpServer((req, res) => {
  const url = new URL(req.url, 'http://x');
  const body = files.get(url.pathname.slice(1));
  if (!body) return res.writeHead(404).end();
  const br = url.searchParams.get('enc') === 'br';
  res.writeHead(200, {
    'access-control-allow-origin': '*',
    'cache-control': 'no-store',
    'content-type': 'application/octet-stream',
    ...(br ? { 'content-encoding': 'br' } : {}),
  });
  res.end(br ? body.br : body.raw);
});
await new Promise((r) => http.listen(0, '127.0.0.1', r));
const fileBase = `http://127.0.0.1:${http.address().port}/`;

try {
  const page = await browser.newPage();
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  page.on('response', (r) => {
    if (r.status() >= 400 && !r.url().endsWith('favicon.ico')) errors.push(`${r.status()} ${r.url()}`);
  });
  await page.goto(`${base}bake-humanoid.html`);
  await page.waitForFunction(() => window.__bakeReady || window.__bakeError || null, null, { timeout: 120_000 });
  if (errors.length) throw new Error(errors.join('\n'));
  const info = await page.evaluate(() => {
    const b = window.__bake;
    return { parts: b.parts, linkMs: b.linkMs, renderer: b.renderer, source: b.source, box: b.figureBox };
  });
  console.log(
    `${browser.version()}; ${info.renderer}; ${flags.join(' ')}; bake shaders linked in ${info.linkMs.toFixed(0)} ms`,
  );
  if (/swiftshader|llvmpipe/i.test(info.renderer)) console.warn('warning: software GL, the GPU times mean nothing');
  const PARTS = info.parts;
  const SETS = (args.sets ?? 'body,hair,kits,cloaks').split(',');
  const { humanoidLookParts, humanoidSpare, HUMANOID_SETS } = await server.ssrLoadModule(
    resolve(repo, 'packages/renderer-three/src/pencil/baked/humanoid-looks.ts'),
  );
  if (SETS.some((s) => !HUMANOID_SETS.includes(s))) throw new Error(`sets are ${HUMANOID_SETS.join(', ')}`);
  const shapeHash = (set) =>
    createHash('sha256')
      .update(info.source)
      .update(JSON.stringify({ parts: PARTS.filter((p) => p.set === set), SETTINGS }))
      .digest('hex')
      .slice(0, 12);

  const voxelize = async (part, min, step, dim, sentinel) => {
    const t = now();
    const r = await page.evaluate((a) => window.__bake.voxelize(...a), [part, min, step, dim, sentinel]);
    return { field: f32(r.data), gpuMs: r.gpuMs, unpackMs: r.unpackMs, wallMs: now() - t };
  };
  const probe = async (part, points, look, eps) => {
    const t = now();
    const r = await page.evaluate((a) => window.__bake.probe(...a), [part, b64(points), look, eps]);
    return { hits: f32(r.data), gpuMs: r.gpuMs, wallMs: now() - t };
  };

  // Frames and each part's extent in its own space.
  const bounded = await page.evaluate((s) => window.__bake.bounds(s), SETTINGS.coarseStep);
  const fr = bounded.frames;
  const frames = PARTS.map((_, k) => ({
    origin: Float32Array.from(fr.slice(k * 12, k * 12 + 3)),
    basis: Float32Array.from(fr.slice(k * 12 + 3, k * 12 + 12)),
  }));
  const cs = SETTINGS.coarseStep;
  for (const [k, b] of bounded.bounds.entries())
    if (b?.border) console.warn(`warning: ${PARTS[k].name} reaches the edge of the coarse box (${b.border} voxels)`);

  await MeshoptSimplifier.ready;
  await MeshoptEncoder.ready;
  const models = {};
  const report = {};
  const VOXEL_LIMIT = 40e6;

  // One part's bake: its level 0 and level 1 entries for the model, and its numbers.
  const bakePart = async (k) => {
    const part = PARTS[k];
    const b = bounded.bounds[k];
    if (!b) throw new Error(`part ${part.name} owns nothing`);
    const step = part.voxel;
    const pad = cs + SETTINGS.margin * step;
    const min = b.lo.map((v) => Math.floor((v - pad) / step) * step);
    const dim = b.hi.map((v, a) => Math.ceil((v + pad - min[a]) / step) + 1);
    if (dim[0] * dim[1] * dim[2] > VOXEL_LIMIT) throw new Error(`${part.name}: grid ${dim.join('x')} is too large`);
    // As the GPU writes it (float32), so the seam test is exact.
    const sentinel = Math.fround(0.5 * step);
    const v = await voxelize(k, min, step, dim, sentinel);
    let t = now();
    const sn = surfaceNets(v.field, dim, min, step, sentinel);
    const surfaceMs = now() - t;
    if (sn.borderInside) console.warn(`warning: ${part.name} reaches the edge of its grid (${sn.borderInside} voxels)`);
    // Each vertex's material, before the simplifier, as one weight per material of the part: a collapse that moves a
    // material across the surface costs as much as `matWeight` of shape error, so a border between materials keeps its
    // place and only its own length simplifies. Simplified on shape alone, a long thin part kept no vertex between its
    // ends and took one end's material along its length (kit 2's staff, white from the orb down to the hand).
    const nv = sn.positions.length / 3;
    const pm = await probe(k, sn.positions, null, part.eps ?? 0.006);
    const nm = part.mats.length;
    const matW = new Float32Array(nv * nm);
    for (let i = 0; i < nv; i++) {
      const s = part.mats.indexOf(Math.round(pm.hits[i * 6 + 1]));
      matW[i * nm + (s < 0 ? 0 : s)] = 1;
    }
    const matWeights = new Array(nm).fill(SETTINGS.matWeight);
    t = now();
    // Each level from the one before (the error is measured against the field below, not against that level).
    const lods = [];
    for (const { error } of SETTINGS.lod) {
      const from = lods.length ? lods[lods.length - 1].indices : sn.indices;
      const [indices, got] = MeshoptSimplifier.simplifyWithAttributes(
        from,
        sn.positions,
        3,
        matW,
        nm,
        matWeights,
        null,
        0,
        error,
        ['ErrorAbsolute'],
      );
      lods.push({ indices, error: got });
    }
    const simplifyMs = now() - t;
    // Probe the vertices, then the centroid and edge midpoints of every triangle of both levels.
    const samples = [sn.positions];
    for (const l of lods) {
      const s = new Float32Array((l.indices.length / 3) * 12);
      for (let f = 0; f < l.indices.length; f += 3) {
        const a = l.indices[f];
        const bb = l.indices[f + 1];
        const c = l.indices[f + 2];
        for (let e = 0; e < 3; e++) {
          const pa = sn.positions[a * 3 + e];
          const pb = sn.positions[bb * 3 + e];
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
    const pr = await probe(k, all, null, part.eps ?? 0.006);
    const hit = pr.hits;
    t = now();
    // The surface error: |d| at points the part shows (outside the figure or where it is), away from its caps.
    const errAt = (i) => {
      const d = hit[i * 6];
      return d > 0 || hit[i * 6 + 2] > 0.5 ? Math.abs(d) : -1;
    };
    const vertexErr = [];
    for (let i = 0; i < nv; i++) {
      const e = sn.seam[i] ? -1 : errAt(i);
      if (e >= 0) vertexErr.push(e);
    }
    let at = nv;
    const lodReport = [];
    const entries = [];
    for (let li = 0; li < lods.length; li++) {
      const { indices, error } = lods[li];
      const errs = [];
      const used = new Uint8Array(nv);
      for (let f = 0; f < indices.length; f += 3) {
        const a = indices[f];
        const bb = indices[f + 1];
        const c = indices[f + 2];
        used[a] = used[bb] = used[c] = 1;
        if (!sn.seam[a] && !sn.seam[bb] && !sn.seam[c])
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
      if (count > 65535) throw new Error(`${part.name} level ${li}: ${count} vertices do not fit Uint16 indices`);
      const vertices = new Float32Array(count * VERTEX_FLOATS);
      for (let i = 0; i < remap.length; i++) {
        const r = remap[i];
        if (r === 0xffffffff) continue;
        const o = r * VERTEX_FLOATS;
        vertices.set(sn.positions.subarray(i * 3, i * 3 + 3), o);
        vertices.set(hit.subarray(i * 6 + 3, i * 6 + 6), o + 3);
        const m = Math.round(hit[i * 6 + 1]);
        vertices[o + 9] = part.mats.includes(m) ? m : part.mats[0];
        vertices[o + 10] = part.limb;
        vertices[o + 11] = sn.seam[i] ? 1 : 0; // a cap vertex: its normal comes from the mesh (below)
      }
      for (let o = 0; o < vertices.length; o += VERTEX_FLOATS)
        for (let a = 0; a < 3; a++)
          if (!(vertices[o + a] >= min[a] && vertices[o + a] <= min[a] + dim[a] * step))
            throw new Error(`${part.name} level ${li}: vertex ${o / VERTEX_FLOATS} lies outside the part's grid`);
      // _OUTLINE: the area-weighted normal of the level's own triangles (continuous, so the hull does not crack).
      for (let f = 0; f < idx.length; f += 3) {
        const a = idx[f] * VERTEX_FLOATS;
        const bb = idx[f + 1] * VERTEX_FLOATS;
        const c = idx[f + 2] * VERTEX_FLOATS;
        const ux = vertices[bb] - vertices[a];
        const uy = vertices[bb + 1] - vertices[a + 1];
        const uz = vertices[bb + 2] - vertices[a + 2];
        const wx = vertices[c] - vertices[a];
        const wy = vertices[c + 1] - vertices[a + 1];
        const wz = vertices[c + 2] - vertices[a + 2];
        const nx = uy * wz - uz * wy;
        const ny = uz * wx - ux * wz;
        const nz = ux * wy - uy * wx;
        for (const o of [a + 6, bb + 6, c + 6]) {
          vertices[o] += nx;
          vertices[o + 1] += ny;
          vertices[o + 2] += nz;
        }
      }
      for (let o = 0; o < vertices.length; o += VERTEX_FLOATS) {
        const len = Math.hypot(vertices[o + 6], vertices[o + 7], vertices[o + 8]) || 1;
        for (let e = 6; e < 9; e++) vertices[o + e] /= len;
        if (vertices[o + 11]) vertices.copyWithin(o + 3, o + 6, o + 9);
        vertices[o + 11] = part.cord ? 1 : 0; // cord: a bowstring only
      }
      entries.push({
        name: part.name,
        lod: li,
        limb: part.limb,
        joint: part.joint,
        aim: part.aim,
        origin: new Float32Array(frames[k].origin),
        basis: new Float32Array(frames[k].basis),
        vertices,
        indices: Uint16Array.from(idx),
      });
      const q = (x) => errs[Math.min(errs.length - 1, Math.floor(x * errs.length))] ?? 0;
      lodReport.push({
        tris: idx.length / 3,
        doublesDropped: (indices.length - idx.length) / 3,
        vertices: count,
        simplifierError: error,
        maxErr: errs[errs.length - 1] ?? 0,
        p99Err: q(0.99),
        meanErr: errs.reduce((s, e) => s + e, 0) / Math.max(1, errs.length),
        samples: errs.length,
      });
    }
    const buildMs = now() - t;
    vertexErr.sort((x, y) => x - y);
    const bakeMs = v.gpuMs + v.unpackMs + surfaceMs + simplifyMs + pm.gpuMs + pr.gpuMs + buildMs;
    return {
      entries,
      report: {
        part: part.name,
        set: part.set,
        voxel: step,
        grid: dim,
        surfaceTris: sn.indices.length / 3,
        seamVertices: sn.seam.reduce((s, x) => s + x, 0),
        gridErrMax: vertexErr[vertexErr.length - 1] ?? 0,
        ms: {
          voxelizeGpu: v.gpuMs,
          unpack: v.unpackMs,
          surfaceNets: surfaceMs,
          simplify: simplifyMs,
          probeGpu: pm.gpuMs + pr.gpuMs,
          build: buildMs,
          bake: bakeMs,
          transfer: v.wallMs - v.gpuMs - v.unpackMs + pr.wallMs - pr.gpuMs,
        },
        lods: lodReport,
      },
    };
  };

  // Parts of the sets asked for, once each. One part is baked once before the timed run: JIT warm-up of the JS steps
  // and the GPU's first draws.
  const todo = PARTS.map((p, k) => [p, k]).filter(([p]) => SETS.includes(p.set));
  const warm = await bakePart(todo[0][1]);
  const bakeAll = now();
  for (const [p, k] of todo) {
    const r = await bakePart(k);
    (models[p.set] ??= { archetype: 'humanoid', look: p.set, shapeHash: shapeHash(p.set), parts: [] }).parts.push(
      ...r.entries,
    );
    report[p.name] = r.report;
    process.stdout.write(`\r${Object.keys(report).length}/${todo.length} ${p.name}                `);
  }
  console.log(`\nbaked ${todo.length} parts in ${((now() - bakeAll) / 1000).toFixed(1)} s`);

  // ---- files ----
  mkdirSync(out, { recursive: true });
  const io = new NodeIO()
    .registerExtensions(ALL_EXTENSIONS)
    .registerDependencies({ 'meshopt.encoder': MeshoptEncoder });
  const { readBakedGlb } = await server.ssrLoadModule(
    resolve(repo, 'packages/renderer-three/src/pencil/baked/model.ts'),
  );
  /** The shipped form: quantized, meshopt-compressed. */
  const encodeGlb = async (doc) => {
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
    return io.writeBinary(doc);
  };
  const written = {};
  const sizes = {};
  const roundTrip = {};
  for (const set of SETS) {
    const model = models[set];
    const name = `humanoid-${set}`;
    const doc = gltfDocument(model);
    const plain = await io.writeBinary(doc);
    const glb = await encodeGlb(doc);
    // Each part's own bytes: the part and level alone in a file of its own (the files share buffer views).
    for (const entry of model.parts) {
      const alone = partBytes(await encodeGlb(gltfDocument({ ...model, parts: [entry] })));
      const row = report[entry.name];
      (row.bytes ??= [0, 0])[entry.lod] = [...alone.values()][0];
    }
    for (const [file, data] of [
      [`${name}.glb`, glb],
      [`${name}.plain.glb`, plain],
    ]) {
      written[file] = data;
      writeFileSync(join(out, file), data);
      const br = brotliCompressSync(data);
      sizes[file] = { bytes: data.byteLength, gzip: gzipSync(data, { level: 9 }).byteLength, brotli: br.byteLength };
      files.set(file, { raw: data, br });
    }
    // Read back in Node: both forms against the baked arrays.
    for (const [form, file] of [
      ['glb', `${name}.glb`],
      ['plain glb', `${name}.plain.glb`],
    ]) {
      const data = written[file];
      const back = await readBakedGlb(data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength));
      let pos = 0;
      let nrm = 0;
      if (back.parts.length !== model.parts.length) throw new Error(`${file}: ${back.parts.length} parts`);
      for (const a of model.parts) {
        const bk = back.parts.find((p) => p.name === a.name && p.lod === a.lod);
        if (!bk) throw new Error(`${file}: no ${a.name} level ${a.lod}`);
        // The meshopt index codec may rotate a triangle's corners (same triangle, same winding).
        const tri = (ix, f) => {
          const t = [ix[f], ix[f + 1], ix[f + 2]];
          const r = t.indexOf(Math.min(...t));
          return `${t[r]},${t[(r + 1) % 3]},${t[(r + 2) % 3]}`;
        };
        if (bk.indices.length !== a.indices.length) throw new Error(`${file}: ${a.name} index counts differ`);
        for (let f = 0; f < a.indices.length; f += 3)
          if (tri(a.indices, f) !== tri(bk.indices, f)) throw new Error(`${file}: ${a.name} triangle ${f / 3} differs`);
        for (let o = 0; o < a.vertices.length; o += VERTEX_FLOATS) {
          for (let e = 0; e < 3; e++) pos = Math.max(pos, Math.abs(a.vertices[o + e] - bk.vertices[o + e]));
          for (const s of [3, 6]) {
            const dot =
              a.vertices[o + s] * bk.vertices[o + s] +
              a.vertices[o + s + 1] * bk.vertices[o + s + 1] +
              a.vertices[o + s + 2] * bk.vertices[o + s + 2];
            nrm = Math.max(nrm, Math.acos(Math.min(1, dot)) * (180 / Math.PI));
          }
          for (const e of [9, 10, 11])
            if (a.vertices[o + e] !== bk.vertices[o + e]) throw new Error(`${file}: ${a.name} material, limb or cord`);
        }
      }
      roundTrip[file] = { form, positionErr: pos, normalDeg: nrm, parts: back.parts.length, shapeHash: back.shapeHash };
    }
  }
  if (args.ship) {
    const dest = join(root, 'src/assets/models');
    mkdirSync(dest, { recursive: true });
    for (const set of SETS) copyFileSync(join(out, `humanoid-${set}.glb`), join(dest, `humanoid-${set}.glb`));
    console.log(`shipped ${SETS.length} files to ${relative(repo, dest)}`);
  }

  // ---- fetch, decode, first draw in the page ----
  const bench = {};
  for (const set of SETS) {
    const name = `humanoid-${set}.glb`;
    bench[set] = await page.evaluate(
      (a) => window.__bake.bench(...a),
      [{ glb: `${fileBase}${name}`, 'glb br': `${fileBase}${name}?enc=br` }, reps],
    );
  }
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Network.enable');
  const benchNet = {};
  for (const net of NETWORKS) {
    await cdp.send('Network.emulateNetworkConditions', {
      offline: false,
      latency: net.rttMs,
      downloadThroughput: (net.mbps * 1e6) / 8,
      uploadThroughput: (net.mbps * 1e6) / 8,
    });
    // All the files at once, as a zone's first load would ask for them.
    const t = now();
    const urls = Object.fromEntries(SETS.map((s) => [s, `${fileBase}humanoid-${s}.glb?enc=br`]));
    const r = await page.evaluate((a) => window.__bake.bench(...a), [urls, 4]);
    benchNet[net.name] = {
      perFile: Object.fromEntries(Object.entries(r).map(([k, v]) => [k, v.warm.totalMs])),
      wallMs: now() - t,
    };
  }
  await cdp.send('Network.emulateNetworkConditions', {
    offline: false,
    latency: 0,
    downloadThroughput: -1,
    uploadThroughput: -1,
  });
  if (errors.length) throw new Error(errors.join('\n'));

  // ---- the look check: the parts a look wears against the figure of that look ----
  let looks = null;
  if (args.check !== '0' && SETS.length === HUMANOID_SETS.length) {
    looks = await checkLooks();
  }

  // ---- Blender ----
  let blender = null;
  if (args.blender) {
    blender = [];
    for (const set of SETS)
      for (const file of [`humanoid-${set}.plain.glb`, `humanoid-${set}.glb`]) {
        const text = execFileSync(
          args.blender,
          ['-b', '--factory-startup', '--python', join(root, 'tools/bake/check-glb.py'), '--', join(out, file)],
          { encoding: 'utf8' },
        );
        const lines = text.split('\n').filter((l) => l.startsWith('glb'));
        blender.push({ file, lines });
      }
  }

  const result = {
    machine: process.platform,
    browser: `chrome ${browser.version()}`,
    renderer: info.renderer,
    sets: Object.fromEntries(SETS.map((s) => [s, models[s].shapeHash])),
    settings: SETTINGS,
    coarse: { step: cs, ms: bounded.ms },
    warmUpMs: warm.report.ms.bake,
    parts: Object.values(report),
    sizes,
    roundTrip,
    bench,
    benchNet,
    looks,
    blender,
  };
  writeFileSync(join(out, 'bake.json'), JSON.stringify(result, null, 2));
  const md = markdown(result);
  writeFileSync(join(out, 'bake.md'), md);
  console.log(md);
  console.log(`wrote ${relative(repo, out)}: humanoid-<set>.{glb,plain.glb}, bake.json, bake.md`);

  /** The parts of every look in a list, in figure space, against the figure the SDF makes in that look. */
  async function checkLooks() {
    const byName = new Map(PARTS.map((p, k) => [p.name, k]));
    const lod = (name, level) => {
      const set = PARTS[byName.get(name)].set;
      const p = models[set].parts.find((x) => x.name === name && x.lod === level);
      if (!p) throw new Error(`the look table names ${name}, which was not baked`);
      return p;
    };
    const list = lookList();
    // The figure's own surface of each look, then the parts' triangles against it.
    const step = 0.015;
    const min = info.box.min;
    const dim = [0, 1, 2].map((a) => Math.ceil((info.box.max[a] - min[a]) / step) + 1);
    const rows = [];
    for (const look of list) {
      const parts = humanoidLookParts(look);
      const cfg = { kit: look.kit, spare: humanoidSpare(look), mask: 4095 };
      const row = { id: lookId(look), parts: parts.length, levels: [] };
      const f = await page.evaluate((a) => window.__bake.figureField(...a), [cfg, min, step, dim]);
      const pts = crossings(f32(f.data), dim, min, step);
      for (const level of [0, 1]) {
        const tris = [];
        const samples = [];
        const ranges = [];
        for (const name of parts) {
          const m = lod(name, level);
          const o = m.origin;
          const b = m.basis;
          const at = samples.length / 3;
          const world = new Float64Array((m.vertices.length / VERTEX_FLOATS) * 3);
          for (let i = 0; i < m.vertices.length / VERTEX_FLOATS; i++) {
            const x = m.vertices[i * VERTEX_FLOATS];
            const y = m.vertices[i * VERTEX_FLOATS + 1];
            const z = m.vertices[i * VERTEX_FLOATS + 2];
            for (let c = 0; c < 3; c++) world[i * 3 + c] = o[c] + x * b[c] + y * b[3 + c] + z * b[6 + c];
          }
          for (let i = 0; i < m.indices.length; i += 3) {
            const t = new Float64Array(9);
            for (let v = 0; v < 3; v++) for (let c = 0; c < 3; c++) t[v * 3 + c] = world[m.indices[i + v] * 3 + c];
            tris.push(t);
            samples.push((t[0] + t[3] + t[6]) / 3, (t[1] + t[4] + t[7]) / 3, (t[2] + t[5] + t[8]) / 3);
          }
          for (let i = 0; i < world.length; i++) samples.push(world[i]);
          ranges.push([name, at, samples.length / 3]);
        }
        // Excess: the figure's distance at the meshes' own points.
        const pr = await probe(-1, Float32Array.from(samples), cfg, 0.006);
        const out2 = [];
        for (let i = 0; i < samples.length / 3; i++) if (pr.hits[i * 6] > 0) out2.push(pr.hits[i * 6]);
        out2.sort((x, y) => x - y);
        // The part that reaches furthest out of the figure.
        let worst = ['', 0];
        for (const [name, a, z] of ranges) {
          let mx = 0;
          for (let i = a; i < z; i++) mx = Math.max(mx, pr.hits[i * 6]);
          if (mx > worst[1]) worst = [name, mx];
        }
        // Coverage: the figure's surface points against the triangles.
        const grid = triGrid(tris, 0.04);
        const cov = [];
        const far = [];
        for (let i = 0; i < pts.length; i += 3) {
          const d = grid.nearest(pts[i], pts[i + 1], pts[i + 2]);
          cov.push(d);
          if (d > 0.006) far.push(pts[i], pts[i + 1], pts[i + 2]);
        }
        cov.sort((x, y) => x - y);
        // Where the surface is missing: its box, and the materials there.
        let missing = null;
        if (level === 0 && far.length / 3 > 0.002 * cov.length) {
          const fp = await probe(-1, Float32Array.from(far), cfg, 0.006);
          const lo = [Infinity, Infinity, Infinity];
          const hi = [-Infinity, -Infinity, -Infinity];
          const mats = {};
          for (let i = 0; i < far.length / 3; i++) {
            for (let a = 0; a < 3; a++) {
              lo[a] = Math.min(lo[a], far[i * 3 + a]);
              hi[a] = Math.max(hi[a], far[i * 3 + a]);
            }
            const mt = Math.round(fp.hits[i * 6 + 1]);
            mats[mt] = (mats[mt] ?? 0) + 1;
          }
          missing = { points: far.length / 3, lo, hi, mats };
        }
        row.levels.push({
          tris: tris.length,
          excessMax: out2[out2.length - 1] ?? 0,
          excessP99: pct(out2, 0.99),
          excessPart: worst,
          coverageMax: cov[cov.length - 1] ?? 0,
          coverageP99: pct(cov, 0.99),
          coverageMean: cov.reduce((s, x) => s + x, 0) / Math.max(1, cov.length),
          surfacePoints: cov.length,
          // The share of the figure's surface more than 5 mm from any triangle.
          missing5mm: cov.filter((x) => x > 0.005).length / Math.max(1, cov.length),
          missing,
        });
      }
      if (row.levels[0].missing) console.log(`\n${row.id}: missing ${JSON.stringify(row.levels[0].missing)}`);
      rows.push(row);
      process.stdout.write(`\rlook check ${rows.length}/${list.length}    `);
    }
    console.log('');
    return rows;
  }
} finally {
  await browser.close();
  await server.close();
  http.close();
}

/** A stable name for a look in the report. */
function lookId(l) {
  return `k${l.kit} g${l.gear ?? 0}${l.geared ? ' geared' : ''}${l.helm ? ' helm' : ''} h${l.hairStyle ?? 0} c${l.cloak ?? 0}`;
}

/** The looks the check walks: every kit with and without a helm and gear, every hair style, every cloak, the flags. */
function lookList() {
  const out = [];
  const kits = [0, 1, 2, 3, 5, 6];
  for (const kit of kits)
    for (const helm of [false, true])
      for (const geared of [false, true]) out.push({ kit, helm, geared, hairStyle: (kit + (helm ? 3 : 0)) % 8 });
  for (let h = 0; h < 8; h++) {
    out.push({ kit: 1, hairStyle: h });
    out.push({ kit: 0, hairStyle: h, helm: true });
    out.push({ kit: 5, hairStyle: h });
  }
  for (const kit of [0, 2, 5]) for (let c = 1; c <= 4; c++) out.push({ kit, cloak: c, hairStyle: c });
  for (const [kit, gear] of [
    [0, 1],
    [0, 2],
    [0, 3],
    [1, 1],
    [1, 2],
    [1, 4],
    [1, 5],
    [1, 7],
    [2, 1],
    [3, 4],
    [4, 0],
  ])
    out.push({ kit, gear });
  const seen = new Set();
  return out.filter((l) => !seen.has(lookId(l)) && seen.add(lookId(l)));
}

function markdown(r) {
  const f = (x, d = 1) => x.toFixed(d);
  const mm = (x) => (x * 1000).toFixed(2);
  const lines = [
    `Bake of the humanoid looks (shapes ${Object.entries(r.sets)
      .map(([s, h]) => `${s} ${h}`)
      .join(', ')}), ${r.browser}, ${r.renderer}.`,
    '',
    '| Part | Set | Voxel | Grid | Bake ms | Tris L0 / L1 | Bytes L0 / L1 (meshopt) | Max err L0 / L1 (mm) | p99 L0 (mm) |',
    '|---|---|---|---|---|---|---|---|---|',
  ];
  const totals = {};
  for (const p of r.parts) {
    const t = (totals[p.set] ??= { ms: 0, tris0: 0, tris1: 0, n: 0, maxErr: 0 });
    t.ms += p.ms.bake;
    t.tris0 += p.lods[0].tris;
    t.tris1 += p.lods[1].tris;
    t.n++;
    t.maxErr = Math.max(t.maxErr, p.lods[0].maxErr);
    lines.push(
      `| ${p.part} | ${p.set} | ${p.voxel} | ${p.grid.join('×')} | ${f(p.ms.bake)} | ${p.lods[0].tris} / ${p.lods[1].tris} | ${p.bytes?.join(' / ')} | ` +
        `${mm(p.lods[0].maxErr)} / ${mm(p.lods[1].maxErr)} | ${mm(p.lods[0].p99Err)} |`,
    );
  }
  lines.push(
    '',
    '| Set | Parts | Bake ms | Tris L0 / L1 | Worst max err L0 (mm) | .glb bytes | gzip | brotli | .plain.glb bytes |',
  );
  lines.push('|---|---|---|---|---|---|---|---|---|');
  let sum = { bytes: 0, gzip: 0, brotli: 0, plain: 0 };
  for (const [set, t] of Object.entries(totals)) {
    const s = r.sizes[`humanoid-${set}.glb`];
    const pl = r.sizes[`humanoid-${set}.plain.glb`];
    sum = {
      bytes: sum.bytes + s.bytes,
      gzip: sum.gzip + s.gzip,
      brotli: sum.brotli + s.brotli,
      plain: sum.plain + pl.bytes,
    };
    lines.push(
      `| ${set} | ${t.n} | ${f(t.ms)} | ${t.tris0} / ${t.tris1} | ${mm(t.maxErr)} | ${s.bytes} | ${s.gzip} | ${s.brotli} | ${pl.bytes} |`,
    );
  }
  lines.push(`| **all** | | | | | **${sum.bytes}** | **${sum.gzip}** | **${sum.brotli}** | ${sum.plain} |`, '');
  lines.push('| Set, local server | Fetch ms | Decode ms | First draw ms | Total ms (warm) | Total ms (first run) |');
  lines.push('|---|---|---|---|---|---|');
  for (const [set, b] of Object.entries(r.bench)) {
    const w = b['glb br'];
    lines.push(
      `| ${set} (glb, brotli) | ${f(w.warm.fetchMs, 2)} | ${f(w.warm.decodeMs, 2)} | ${f(w.warm.drawMs, 2)} | ${f(w.warm.totalMs, 2)} | ${f(w.cold.totalMs, 2)} |`,
    );
  }
  lines.push('', '| Network (first visit), every file | Per file ms (brotli) |', '|---|---|');
  for (const [net, b] of Object.entries(r.benchNet))
    lines.push(
      `| ${net} | ${Object.entries(b.perFile)
        .map(([s, ms]) => `${s} ${f(ms, 0)}`)
        .join(', ')} |`,
    );
  lines.push('', '| Read back | Position err | Normal err (deg) |', '|---|---|---|');
  for (const [file, t] of Object.entries(r.roundTrip))
    lines.push(`| ${file} | ${t.positionErr.toExponential(2)} | ${f(t.normalDeg, 2)} |`);
  if (r.looks) {
    lines.push(
      '',
      "Look check (level 0 / level 1): the parts a look wears against the SDF figure. Excess: the meshes' own points outside the figure, mm (max, p99). Coverage: the figure's surface from the nearest triangle, mm (max, p99). Share: of the surface more than 5 mm from a triangle.",
      '',
      '| Look | Parts | Tris L0 | Excess max / p99 L0 | Furthest out | Coverage max / p99 L0 | Share >5 mm L0 | Excess max L1 | Coverage max / p99 L1 |',
      '|---|---|---|---|---|---|---|---|---|',
    );
    for (const l of r.looks) {
      const [a, b] = l.levels;
      lines.push(
        `| ${l.id} | ${l.parts} | ${a.tris} | ${mm(a.excessMax)} / ${mm(a.excessP99)} | ${a.excessPart[0]} | ${mm(a.coverageMax)} / ${mm(a.coverageP99)} | ${(a.missing5mm * 100).toFixed(2)} % | ${mm(b.excessMax)} | ${mm(b.coverageMax)} / ${mm(b.coverageP99)} |`,
      );
    }
  }
  if (r.blender) {
    lines.push('', 'Blender:');
    for (const b of r.blender) lines.push(`- ${b.file}: ${b.lines.at(-1) ?? '(no output)'}`);
  }
  return lines.join('\n');
}
