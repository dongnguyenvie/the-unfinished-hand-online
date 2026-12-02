// `pnpm bake:models [options]`: the model bake prototype (issue 338, phase P0b). Bakes the humanoid figure's SDF
// (vendor/gfx/archetypes/humanoid.js, the plain look: the sword, no hair style, no cloak, no worn gear) into rigid
// part meshes and writes them as files, with the numbers for the PR.
//
// It serves bake-models.html (apps/web/src/dev/bake-models.ts, the GPU half) and drives it in headless Chrome on the
// machine's GPU. For each part (head, chest, hip, arms, hands, legs, feet, blade; bake-models.ts PARTS) it:
//   1. evaluates the part's field on a voxel grid in the part's joint-local space (one draw per slice, one read back);
//   2. extracts the surface with Surface Nets (tools/bake/surface-nets.mjs);
//   3. simplifies it with meshoptimizer into level 0 and level 1, each within an absolute error in figure units;
//   4. probes the SDF at the vertices (normal, material) and at points on the triangles (the surface error);
// then writes, to --out (default .local/bake/models, gitignored):
//   - humanoid-sword.glb: glTF binary, quantized and EXT_meshopt_compression (the form P1 ships);
//   - humanoid-sword.plain.glb: the same, float and uncompressed (for tools that cannot decode meshopt);
//   - humanoid-sword.bin: the raw form (baked/model.ts writeBakedRaw);
//   - bake.json and bake.md: the numbers.
// It reads both forms back through packages/renderer-three/src/pencil/baked/model.ts (in Node, against the baked
// arrays) and times fetch, decode and first draw of each in the page.
//   --out=<dir>     where the files go (default .local/bake/models at the repository root)
//   --reps=<n>      bench runs per form (default 21; the first is reported as cold, the median of the rest as warm)
//   --headed=1      a visible Chrome window       --angle=<backend>  Chrome's ANGLE backend (default metal on macOS)
//   --blender=<path> also runs tools/bake/check-glb.py on the plain .glb in Blender (headless)
// No `pnpm generate` needed. Nothing here is part of a build.
/* global window -- the callbacks handed to the page run in it */
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { createServer as createHttpServer } from 'node:http';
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
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const out = resolve(repo, args.out ?? '.local/bake/models');
const reps = Number(args.reps ?? 21);

/** Everything the shapes depend on besides the shader: part of the shape hash. */
const SETTINGS = {
  version: 1,
  // The whole figure, for each part's bounds: owners on a coarse grid.
  figureMin: [-0.9, -0.1, -0.9],
  figureMax: [0.9, 1.9, 1.3],
  coarseStep: 0.02,
  // Fine voxels of margin round a part's coarse bounds.
  margin: 3,
  // Level 0 and level 1: the simplifier's absolute error (figure units, 1 = 1 world unit).
  lod: [{ error: 0.0015 }, { error: 0.006 }],
};

const VERTEX_FLOATS = 12;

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

/** Networks for the first-visit bench: a slow phone, a typical phone, broadband. */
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
  await page.goto(`${base}bake-models.html`);
  await page.waitForFunction(() => window.__bakeReady || window.__bakeError || null, null, { timeout: 120_000 });
  if (errors.length) throw new Error(errors.join('\n'));
  const info = await page.evaluate(() => {
    const b = window.__bake;
    return { parts: b.parts, look: b.look, linkMs: b.linkMs, renderer: b.renderer, source: b.source };
  });
  console.log(
    `${browser.version()}; ${info.renderer}; ${flags.join(' ')}; bake shaders linked in ${info.linkMs.toFixed(0)} ms`,
  );
  if (/swiftshader|llvmpipe/i.test(info.renderer)) console.warn('warning: software GL, the GPU times mean nothing');
  const PARTS = info.parts;
  const shapeHash = createHash('sha256')
    .update(info.source)
    .update(JSON.stringify({ PARTS, look: info.look, SETTINGS }))
    .digest('hex')
    .slice(0, 12);

  const voxelize = async (part, min, step, dim, sentinel) => {
    const t = now();
    const r = await page.evaluate((a) => window.__bake.voxelize(...a), [part, min, step, dim, sentinel]);
    const field = f32(r.data);
    return { field, gpuMs: r.gpuMs, unpackMs: r.unpackMs, wallMs: now() - t };
  };
  const probe = async (part, points) => {
    const t = now();
    const r = await page.evaluate((a) => window.__bake.probe(...a), [part, b64(points)]);
    return { hits: f32(r.data), gpuMs: r.gpuMs, wallMs: now() - t };
  };

  // Frames: origin and basis columns of each part, from the GPU (the same GLSL the shapes use).
  const fr = await page.evaluate(() => window.__bake.frames());
  const frames = PARTS.map((_, k) => ({
    origin: fr.slice(k * 12, k * 12 + 3),
    basis: fr.slice(k * 12 + 3, k * 12 + 12),
  }));
  const toLocal = (k, p) => {
    const { origin: o, basis: b } = frames[k];
    const d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    return [0, 1, 2].map((c) => d[0] * b[c * 3] + d[1] * b[c * 3 + 1] + d[2] * b[c * 3 + 2]);
  };

  // Each part's bounds in its own space, from the owners of a coarse grid of the whole figure.
  const cs = SETTINGS.coarseStep;
  const cmin = SETTINGS.figureMin;
  const cdim = [0, 1, 2].map((a) => Math.ceil((SETTINGS.figureMax[a] - cmin[a]) / cs) + 1);
  const coarse = await voxelize(-1, cmin, cs, cdim, 0);
  const lo = PARTS.map(() => [Infinity, Infinity, Infinity]);
  const hi = PARTS.map(() => [-Infinity, -Infinity, -Infinity]);
  let coarseBorder = 0;
  for (let z = 0, i = 0; z < cdim[2]; z++)
    for (let y = 0; y < cdim[1]; y++)
      for (let x = 0; x < cdim[0]; x++, i++) {
        const k = coarse.field[i];
        if (k < 0) continue;
        if (!x || !y || !z || x === cdim[0] - 1 || y === cdim[1] - 1 || z === cdim[2] - 1) coarseBorder++;
        const l = toLocal(k, [cmin[0] + x * cs, cmin[1] + y * cs, cmin[2] + z * cs]);
        for (let a = 0; a < 3; a++) {
          lo[k][a] = Math.min(lo[k][a], l[a]);
          hi[k][a] = Math.max(hi[k][a], l[a]);
        }
      }
  if (coarseBorder) console.warn(`warning: the figure reaches the edge of the coarse box (${coarseBorder} voxels)`);

  await MeshoptSimplifier.ready;
  await MeshoptEncoder.ready;
  const model = { archetype: 'humanoid', look: 'sword', shapeHash, parts: [] };
  const report = [];
  // One part's bake: its level 0 and level 1 entries for the model, and its numbers.
  const bakePart = async (k) => {
    const part = PARTS[k];
    if (!Number.isFinite(lo[k][0])) throw new Error(`part ${part.name} owns nothing`);
    const step = part.voxel;
    const pad = cs + SETTINGS.margin * step;
    const min = lo[k].map((v) => Math.floor((v - pad) / step) * step);
    const dim = hi[k].map((v, a) => Math.ceil((v + pad - min[a]) / step) + 1);
    // As the GPU writes it (float32), so the seam test is exact.
    const sentinel = Math.fround(0.5 * step);
    const v = await voxelize(k, min, step, dim, sentinel);
    let t = now();
    const sn = surfaceNets(v.field, dim, min, step, sentinel);
    const surfaceMs = now() - t;
    if (sn.borderInside) console.warn(`warning: ${part.name} reaches the edge of its grid (${sn.borderInside} voxels)`);
    t = now();
    // Each level from the one before (the error is measured against the SDF below, not against that level).
    const lods = [];
    for (const { error } of SETTINGS.lod) {
      const from = lods.length ? lods[lods.length - 1].indices : sn.indices;
      const [indices, got] = MeshoptSimplifier.simplify(from, sn.positions, 3, 0, error, ['ErrorAbsolute']);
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
    const errAt = (i) => {
      const d = hit[i * 6];
      return d > 0 || Math.round(hit[i * 6 + 2]) === k ? Math.abs(d) : -1;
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
      if (count > 65535) throw new Error(`${part.name} level ${li}: ${count} vertices do not fit Uint16 indices`);
      const vertices = new Float32Array(count * VERTEX_FLOATS);
      // The remap covers vertices up to the highest the level uses; past it, and where it says ~0, the level drops them.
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
        if (vertices[o + 11]) vertices.copyWithin(o + 3, o + 6, o + 9);
        vertices[o + 11] = 0; // cord: none on a figure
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
    vertexErr.sort((x, y) => x - y);
    const bakeMs = v.gpuMs + v.unpackMs + surfaceMs + simplifyMs + pr.gpuMs + buildMs;
    return {
      entries,
      report: {
        part: part.name,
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
          probeGpu: pr.gpuMs,
          build: buildMs,
          bake: bakeMs,
          transfer: v.wallMs - v.gpuMs - v.unpackMs + pr.wallMs - pr.gpuMs,
        },
        lods: lodReport,
      },
    };
  };
  // The first part once more before the timed run: JIT warm-up of the JS steps and the GPU's first draws.
  const warm = await bakePart(0);
  for (let k = 0; k < PARTS.length; k++) {
    const r = await bakePart(k);
    model.parts.push(...r.entries);
    report.push(r.report);
  }

  // ---- files ----
  mkdirSync(out, { recursive: true });
  const name = `${model.archetype}-${model.look}`;
  const io = new NodeIO()
    .registerExtensions(ALL_EXTENSIONS)
    .registerDependencies({ 'meshopt.encoder': MeshoptEncoder });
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
  const { writeBakedRaw, readBakedGlb, readBakedRaw } = await server.ssrLoadModule(
    resolve(repo, 'packages/renderer-three/src/pencil/baked/model.ts'),
  );
  const raw = writeBakedRaw(model);
  const written = {
    [`${name}.glb`]: glb,
    [`${name}.plain.glb`]: plain,
    [`${name}.bin`]: raw,
  };
  const sizes = {};
  for (const [file, data] of Object.entries(written)) {
    writeFileSync(join(out, file), data);
    const br = brotliCompressSync(data);
    sizes[file] = { bytes: data.byteLength, gzip: gzipSync(data, { level: 9 }).byteLength, brotli: br.byteLength };
    files.set(file, { raw: data, br });
  }

  // ---- read back in Node: both forms against the baked arrays ----
  const roundTrip = {};
  for (const [form, file, read] of [
    ['glb', `${name}.glb`, readBakedGlb],
    ['plain glb', `${name}.plain.glb`, readBakedGlb],
    ['raw', `${name}.bin`, readBakedRaw],
  ]) {
    const data = written[file];
    const back = await read(data.buffer.slice(data.byteOffset, data.byteOffset + data.byteLength));
    let pos = 0;
    let nrm = 0;
    let other = 0;
    if (back.parts.length !== model.parts.length) throw new Error(`${form}: ${back.parts.length} parts`);
    for (let i = 0; i < model.parts.length; i++) {
      const a = model.parts[i];
      const b = back.parts.find((p) => p.name === a.name && p.lod === a.lod);
      if (!b) throw new Error(`${form}: no ${a.name} level ${a.lod}`);
      // The meshopt index codec may rotate a triangle's corners (same triangle, same winding).
      const tri = (ix, f) => {
        const t = [ix[f], ix[f + 1], ix[f + 2]];
        const r = t.indexOf(Math.min(...t));
        return `${t[r]},${t[(r + 1) % 3]},${t[(r + 2) % 3]}`;
      };
      if (b.indices.length !== a.indices.length) throw new Error(`${form}: ${a.name} index counts differ`);
      for (let f = 0; f < a.indices.length; f += 3)
        if (tri(a.indices, f) !== tri(b.indices, f)) throw new Error(`${form}: ${a.name} triangle ${f / 3} differs`);
      for (let o = 0; o < a.vertices.length; o += VERTEX_FLOATS) {
        for (let e = 0; e < 3; e++) pos = Math.max(pos, Math.abs(a.vertices[o + e] - b.vertices[o + e]));
        for (const s of [3, 6]) {
          const dot =
            a.vertices[o + s] * b.vertices[o + s] +
            a.vertices[o + s + 1] * b.vertices[o + s + 1] +
            a.vertices[o + s + 2] * b.vertices[o + s + 2];
          nrm = Math.max(nrm, Math.acos(Math.min(1, dot)) * (180 / Math.PI));
        }
        for (const e of [9, 10, 11]) other = Math.max(other, Math.abs(a.vertices[o + e] - b.vertices[o + e]));
      }
    }
    if (other) throw new Error(`${form}: material, limb or cord differ`);
    roundTrip[form] = { positionErr: pos, normalDeg: nrm, parts: back.parts.length, shapeHash: back.shapeHash };
  }

  // ---- fetch, decode, first draw in the page ----
  const urls = {
    glb: `${fileBase}${name}.glb`,
    'glb br': `${fileBase}${name}.glb?enc=br`,
    raw: `${fileBase}${name}.bin`,
    'raw br': `${fileBase}${name}.bin?enc=br`,
  };
  const bench = await page.evaluate((a) => window.__bake.bench(...a), [urls, reps]);
  // A first visit: the compressed forms over a throttled network (Chrome's emulation, on the encoded bytes).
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
    const compressed = { 'glb br': urls['glb br'], 'raw br': urls['raw br'] };
    benchNet[net.name] = await page.evaluate((a) => window.__bake.bench(...a), [compressed, 6]);
  }
  await cdp.send('Network.emulateNetworkConditions', {
    offline: false,
    latency: 0,
    downloadThroughput: -1,
    uploadThroughput: -1,
  });
  if (errors.length) throw new Error(errors.join('\n'));

  let blender = null;
  if (args.blender) {
    blender = execFileSync(
      args.blender,
      [
        '-b',
        '--factory-startup',
        '--python',
        join(root, 'tools/bake/check-glb.py'),
        '--',
        join(out, `${name}.plain.glb`),
      ],
      { encoding: 'utf8' },
    );
  }

  const result = {
    machine: process.platform,
    browser: `chrome ${browser.version()}`,
    renderer: info.renderer,
    shapeHash,
    settings: SETTINGS,
    coarse: { grid: cdim, gpuMs: coarse.gpuMs, unpackMs: coarse.unpackMs },
    warmUpMs: warm.report.ms.bake,
    parts: report,
    sizes,
    roundTrip,
    bench,
    benchNet,
  };
  writeFileSync(join(out, 'bake.json'), JSON.stringify(result, null, 2));
  const md = markdown(result, name);
  writeFileSync(join(out, 'bake.md'), md);
  console.log(md);
  if (blender)
    console.log(
      blender
        .split('\n')
        .filter((l) => l.startsWith('glb'))
        .join('\n'),
    );
  console.log(`wrote ${relative(repo, out)}/${name}.{glb,plain.glb,bin}, bake.json, bake.md`);
} finally {
  await browser.close();
  await server.close();
  http.close();
}

/** The glTF document: a root node with the model's extras, then a node per part and level at its joint frame. */
function gltfDocument(model) {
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

function markdown(r, name) {
  const f = (x, d = 1) => x.toFixed(d);
  const mm = (x) => (x * 1000).toFixed(2);
  const lines = [
    `Bake of ${name} (shape ${r.shapeHash}), ${r.browser}, ${r.renderer}.`,
    '',
    '| Part | Voxel | Grid | Bake ms | GPU field ms | Surface Nets ms | Simplify ms | Tris L0 / L1 | Max err L0 / L1 (mm) | p99 L0 (mm) |',
    '|---|---|---|---|---|---|---|---|---|---|',
  ];
  let total = 0;
  let tris = [0, 0];
  for (const p of r.parts) {
    total += p.ms.bake;
    tris = [tris[0] + p.lods[0].tris, tris[1] + p.lods[1].tris];
    lines.push(
      `| ${p.part} | ${p.voxel} | ${p.grid.join('×')} | ${f(p.ms.bake)} | ${f(p.ms.voxelizeGpu)} | ${f(p.ms.surfaceNets)} | ` +
        `${f(p.ms.simplify)} | ${p.lods[0].tris} / ${p.lods[1].tris} | ${mm(p.lods[0].maxErr)} / ${mm(p.lods[1].maxErr)} | ` +
        `${mm(p.lods[0].p99Err)} |`,
    );
  }
  lines.push(`| **all ${r.parts.length}** | | | **${f(total)}** | | | | **${tris[0]} / ${tris[1]}** | | |`, '');
  lines.push('| File | Bytes | gzip | brotli |', '|---|---|---|---|');
  for (const [file, s] of Object.entries(r.sizes)) lines.push(`| ${file} | ${s.bytes} | ${s.gzip} | ${s.brotli} |`);
  lines.push(
    '',
    '| Form | Bytes on the wire | Fetch ms | Decode ms | First draw ms | Total ms (warm median) | Total ms (cold, first) |',
  );
  lines.push('|---|---|---|---|---|---|---|');
  for (const [form, b] of Object.entries(r.bench)) {
    const bytes = form.endsWith('br')
      ? r.sizes[form.startsWith('glb') ? `${name}.glb` : `${name}.bin`].brotli
      : b.bytes;
    lines.push(
      `| ${form} | ${bytes} | ${f(b.warm.fetchMs, 2)} | ${f(b.warm.decodeMs, 2)} | ${f(b.warm.drawMs, 2)} | ` +
        `${f(b.warm.totalMs, 2)} | ${f(b.cold.totalMs, 2)} |`,
    );
  }
  lines.push('', '| Network (first visit) | glb br total ms | raw br total ms |', '|---|---|---|');
  for (const [net, b] of Object.entries(r.benchNet))
    lines.push(`| ${net} | ${f(b['glb br'].warm.totalMs, 1)} | ${f(b['raw br'].warm.totalMs, 1)} |`);
  lines.push('', '| Read back | Position err | Normal err (deg) |', '|---|---|---|');
  for (const [form, t] of Object.entries(r.roundTrip))
    lines.push(`| ${form} | ${t.positionErr.toExponential(2)} | ${f(t.normalDeg, 2)} |`);
  return lines.join('\n');
}
