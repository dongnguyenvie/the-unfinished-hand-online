// `pnpm compare:mesh [options]`: the mesh compare harness (issue #338, phase P0a). Serves compare-harness.html with
// `VITE_DEBUG_TOOLS=1`, drives it in headless Chrome, and compares the raymarched pictures of fixed scenes (a figure
// turntable, poses, look axes, town / field / boss / crowd / dungeon views) against a second render of themselves, a
// deliberately perturbed copy (proves the metrics bite), the stored baseline of this CONTENT_HASH, and a mesh path
// (`src/dev/compare/mesh-path.ts`: P1's figures, P4a's terrain). With the figures path a figure the meshes do not
// cover stays raymarched, and the report says how many figures each mesh render drew as meshes. Figure cases also
// compare the figures' depth. Needs `pnpm generate`.
//   --subset=smoke|full   which cases (default smoke; src/dev/compare/cases.ts)     --only=hair,view-town   filter
//   --update-baseline     store this run's raymarched pictures as the baseline of the CONTENT_HASH
//   --out=<dir>           default .local/compare-mesh (gitignored): runs/<stamp> (rows.jsonl as it goes), latest/ and
//                         baselines/<hash>/
//   --headed              show the browser                                          --list   print the case ids
//   --meshlod=<px>        the figures path: a mesh figure less than this across draws level 1 (0: never)
//   --path=<name>         the mesh path compared: 'figures' (P1, the default) or 'terrain' (P4a)
//                         ('terrain' also draws the props row on the mesh terrain: P4a with P4b)
// Exit code 1 when a comparison does not behave as expected: self or baseline fail, the perturbed copy passes, the
// mesh path (once registered) fails.
/* global document, window -- the callbacks handed to the page run in it */
import { appendFileSync, mkdirSync, readFileSync, writeFileSync, existsSync, rmSync, cpSync } from 'node:fs';
import { deflateSync, inflateSync } from 'node:zlib';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium } from '@playwright/test';
import { createServer } from 'vite';

import { serveBake } from '../src/dev/serve-bake.ts';

import { buildCases, filterCases } from '../src/dev/compare/cases.ts';
import {
  compareImages,
  coverageMask,
  cropImg,
  cropMask,
  cropPlane,
  DEFAULT_THRESHOLDS,
  heatImage,
  judge,
  perturb,
} from '../src/dev/compare/metrics.ts';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = Object.fromEntries(
  process.argv.slice(2).map((a) => {
    const [k, ...v] = a.replace(/^--/, '').split('=');
    return [k, v.length ? v.join('=') : '1'];
  }),
);
const subset = args.subset === 'full' ? 'full' : 'smoke';
const cases = filterCases(buildCases(subset), args.only);
if (args.list) {
  for (const c of cases) console.log(`${c.id}\t${c.group}`);
  process.exit(0);
}
if (!cases.length) throw new Error('no case matches --only');

const contentHash = (() => {
  const file = join(repo, 'packages/contract/src/gen/content-ids.ts');
  if (!existsSync(file)) throw new Error('content-ids.ts is missing: run `pnpm generate`');
  const m = /export const CONTENT_HASH = '([0-9a-f]{16})'/.exec(readFileSync(file, 'utf8'));
  if (!m) throw new Error('CONTENT_HASH not found in content-ids.ts');
  return m[1];
})();

const outDir = resolve(repo, args.out ?? '.local/compare-mesh');
const stamp = new Date().toISOString().replace(/[:.]/g, '-');
const runDir = join(outDir, 'runs', stamp);
const imgDir = join(runDir, 'img');
const baseDir = join(outDir, 'baselines', contentHash);
mkdirSync(imgDir, { recursive: true });
mkdirSync(baseDir, { recursive: true });

// ---- PNG and baseline files ---------------------------------------------------------------------------------------

const crcTable = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
const crc32 = (buf) => {
  let c = 0xffffffff;
  for (const b of buf) c = (crcTable[(c ^ b) & 255] ^ (c >>> 8)) >>> 0;
  return (c ^ 0xffffffff) >>> 0;
};
function chunk(type, data) {
  const out = Buffer.alloc(12 + data.length);
  out.writeUInt32BE(data.length, 0);
  out.write(type, 4, 'ascii');
  data.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, 8 + data.length)), 8 + data.length);
  return out;
}
function png(img) {
  const raw = Buffer.alloc((img.w * 4 + 1) * img.h);
  for (let y = 0; y < img.h; y++) {
    raw[y * (img.w * 4 + 1)] = 0;
    Buffer.from(img.data.buffer, img.data.byteOffset + y * img.w * 4, img.w * 4).copy(raw, y * (img.w * 4 + 1) + 1);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(img.w, 0);
  ihdr.writeUInt32BE(img.h, 4);
  ihdr.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}
const saveBaseline = (id, img) => {
  const head = Buffer.alloc(8);
  head.writeUInt32LE(img.w, 0);
  head.writeUInt32LE(img.h, 4);
  writeFileSync(join(baseDir, `${id}.rgba.z`), Buffer.concat([head, deflateSync(Buffer.from(img.data))]));
};
const loadBaseline = (id) => {
  const f = join(baseDir, `${id}.rgba.z`);
  if (!existsSync(f)) return null;
  const b = readFileSync(f);
  return { w: b.readUInt32LE(0), h: b.readUInt32LE(4), data: new Uint8Array(inflateSync(b.subarray(8))) };
};
const fromResult = (r) => ({ w: r.w, h: r.h, data: new Uint8Array(Buffer.from(r.rgba, 'base64')) });
const depthOf = (r) => {
  if (!r.depth) return null;
  const b = Buffer.from(r.depth, 'base64');
  return { w: r.w, h: r.h, data: new Float32Array(b.buffer, b.byteOffset, b.byteLength / 4) };
};

// ---- run ----------------------------------------------------------------------------------------------------------

process.env.VITE_DEBUG_TOOLS = '1';
const server = await createServer({
  root,
  plugins: [serveBake(repo)],
  logLevel: 'error',
  server: { port: 0 },
  optimizeDeps: { entries: ['compare-harness.html'] },
});
await server.listen();
const base = server.resolvedUrls.local[0];
const browser = await chromium.launch({
  channel: args.browser ?? 'chrome',
  headless: !args.headed,
  args: [
    '--use-angle=swiftshader',
    '--enable-unsafe-swiftshader',
    '--ignore-gpu-blocklist',
    '--disable-background-timer-throttling',
  ],
});

/** @type {any[]} */
const rows = [];
let flushed = 0;
const firstOfGroup = new Set();
let bad = 0;
try {
  const page = await browser.newPage({ viewport: { width: 1200, height: 1200 } });
  const errors = [];
  page.on('pageerror', (e) => errors.push(e.message));
  // Shader compile errors come to the console, not as page errors.
  page.on('console', (m) => m.type() === 'error' && errors.push(m.text().slice(0, 1500)));
  if (args.meshlod !== undefined) await page.addInitScript((px) => (window.__meshLod = px), Number(args.meshlod));
  await page.goto(`${base}compare-harness.html`);
  await page.waitForFunction(() => document.title === 'ready' || document.title === 'failed', null, {
    timeout: 300_000,
  });
  if ((await page.title()) === 'failed') throw new Error(await page.evaluate(() => window.__compareError));
  const render = (spec, mode) =>
    page.evaluate(([s, m, p]) => window.__compare.render(s, m, p), [spec, mode, args.path ?? '']);
  const rendererName = await page.evaluate(() => {
    const gl = document.createElement('canvas').getContext('webgl2');
    const ext = gl?.getExtension('WEBGL_debug_renderer_info');
    return gl && ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : 'unknown';
  });

  const t0 = Date.now();
  for (const [n, spec] of cases.entries()) {
    const first = await render(spec, 'figure');
    const a = fromResult(first);
    const depthA = depthOf(first);
    const figure = spec.kind === 'figure';
    const empty = figure ? fromResult(await render(spec, 'empty')) : null;
    // The figure's box (projected by the page) bounds the mask: ambient pollen and flickers elsewhere are not the figure.
    const rect = figure ? (first.crop ?? { x: 0, y: 0, w: a.w, h: a.h }) : null;
    const inBox = (m) => {
      if (!rect || !m) return m;
      for (let y = 0; y < a.h; y++)
        for (let x = 0; x < a.w; x++)
          if (y < rect.y || y >= rect.y + rect.h || x < rect.x || x >= rect.x + rect.w) m[y * a.w + x] = 0;
      return m;
    };
    const maskFull = empty ? inBox(coverageMask(a, empty, 16)) : null;

    /** Compares `a` against `b` (the other path's full frame, and its empty frame) and files the row. */
    const compare = (pair, expected, b, bEmpty, depthB = null, meshed = null, meshLevel1 = null) => {
      const maskB = bEmpty ? inBox(coverageMask(b, bEmpty, 16)) : null;
      const ca = rect ? cropImg(a, rect) : a;
      const cb = rect ? cropImg(b, rect) : b;
      const out = compareImages({
        a: ca,
        b: cb,
        maskA: rect && maskFull ? cropMask(maskFull, a.w, rect) : undefined,
        maskB: rect && maskB ? cropMask(maskB, a.w, rect) : undefined,
        depthA: rect && depthA && depthB ? cropPlane(depthA, rect) : undefined,
        depthB: rect && depthA && depthB ? cropPlane(depthB, rect) : undefined,
      });
      const { verdict, pass } = judge(out.metrics);
      // The frame as a whole too (figure cases: the crop is the figure, this is everything around it).
      const frame = rect ? judge(compareImages({ a, b }).metrics) : null;
      const id = `${spec.id}.${pair}`;
      writeFileSync(join(imgDir, `${id}.old.png`), png(ca));
      writeFileSync(join(imgDir, `${id}.new.png`), png(cb));
      writeFileSync(join(imgDir, `${id}.heat.png`), png(heatImage(out.flipMap)));
      const ok = expected === 'report' ? true : expected === 'pass' ? pass : !pass;
      if (!ok) bad++;
      rows.push({
        case: spec.id,
        group: spec.group,
        pair,
        expected,
        pass,
        ok,
        verdict,
        frameOk: frame?.pass ?? null,
        meshed,
        meshLevel1,
        metrics: out.metrics,
        crop: rect,
      });
    };

    // The same renderer drawn again: a render that is not reproducible would make every other number meaningless.
    const again = await render(spec, 'figure');
    compare('self', 'pass', fromResult(again), empty, depthOf(again));
    // The deliberately wrong copy: a 2 px shift and a tint. It must fail, or the metrics are blind.
    if (!firstOfGroup.has(spec.group)) {
      firstOfGroup.add(spec.group);
      compare('perturbed', 'fail', perturb(a), empty ? perturb(empty) : null);
    }
    // The baseline of this content hash.
    if (args['update-baseline']) saveBaseline(spec.id, a);
    else {
      const stored = loadBaseline(spec.id);
      if (stored && stored.w === a.w && stored.h === a.h)
        compare('baseline', 'pass', stored, empty ? (loadBaseline(`${spec.id}.empty`) ?? empty) : null);
    }
    if (args['update-baseline'] && empty) saveBaseline(`${spec.id}.empty`, empty);
    // The props path (P4b): the same frame with the props drawn as baked, instanced meshes. Whole frames, reported not judged.
    if (spec.kind === 'view') {
      const props = await render(spec, 'props');
      compare('props', 'report', fromResult(props), null);
    }
    // The mesh path: nothing until P1 registers one.
    const mesh = await render(spec, 'mesh');
    if ('skipped' in mesh)
      rows.push({
        case: spec.id,
        group: spec.group,
        pair: 'mesh',
        expected: 'pass',
        pass: null,
        ok: true,
        pending: true,
      });
    else compare('mesh', 'pass', fromResult(mesh), empty, depthOf(mesh), mesh.meshed, mesh.meshLevel1);
    // Each case's rows as it ends (rows.jsonl), so a run stopped part way keeps what it measured.
    appendFileSync(
      join(runDir, 'rows.jsonl'),
      rows
        .slice(flushed)
        .map((r) => JSON.stringify(r) + '\n')
        .join(''),
    );
    flushed = rows.length;
    if ((n + 1) % 10 === 0 || n + 1 === cases.length)
      console.log(`${n + 1}/${cases.length} cases (${((Date.now() - t0) / 1000).toFixed(0)} s)`);
  }

  const summary = {
    contentHash,
    subset,
    renderer: rendererName,
    browser: `chromium ${browser.version()}`,
    thresholds: DEFAULT_THRESHOLDS,
    cases: cases.length,
    unexpected: bad,
    meshPending: rows.filter((r) => r.pending).length,
    path: args.path ?? null,
    pageErrors: errors,
    rows,
  };
  writeFileSync(join(runDir, 'report.json'), JSON.stringify(summary, null, 1));
  writeFileSync(join(runDir, 'report.html'), gallery(summary));
  const latest = join(outDir, 'latest');
  rmSync(latest, { recursive: true, force: true });
  cpSync(runDir, latest, { recursive: true });
  const n = (p) => rows.filter((r) => r.pair === p && r.pass !== null);
  console.log(
    `content ${contentHash}, ${rendererName}\n` +
      `self ${n('self').filter((r) => r.ok).length}/${n('self').length} as expected, perturbed fails ` +
      `${n('perturbed').filter((r) => r.ok).length}/${n('perturbed').length}, baseline ${n('baseline').length ? `${n('baseline').filter((r) => r.ok).length}/${n('baseline').length}` : 'none stored (--update-baseline)'}, ` +
      `mesh ${summary.meshPending === cases.length ? 'pending (no mesh path)' : `${n('mesh').filter((r) => r.ok).length}/${n('mesh').length} (${n('mesh').filter((r) => r.meshed).length} drawn as meshes, ${n('mesh').filter((r) => r.meshed && r.ok).length} of them pass)`}\n` +
      `report: ${join(latest, 'report.html')}`,
  );
  if (errors.length) console.log('page errors:', errors.slice(0, 3));
} finally {
  await browser.close();
  await server.close();
}
process.exit(bad ? 1 : 0);

// ---- the gallery --------------------------------------------------------------------------------------------------

function gallery(s) {
  const f = (v, d = 3) => (v === null || v === undefined ? '–' : Number.isFinite(v) ? v.toFixed(d) : '∞');
  const cell = (verdict, name, text) => `<td class="${verdict[name]}">${text}</td>`;
  const byGroup = new Map();
  for (const r of s.rows) {
    if (!byGroup.has(r.group)) byGroup.set(r.group, []);
    byGroup.get(r.group).push(r);
  }
  let body = '';
  for (const [group, rows] of byGroup) {
    body += `<h2>${group}</h2><table><tr><th>case</th><th>old (raymarched)</th><th>new</th><th>diff (FLIP-style)</th><th>numbers</th></tr>`;
    for (const r of rows) {
      const id = `${r.case}.${r.pair}`;
      if (r.pending) {
        body += `<tr class="pending"><td>${r.case}<br><b>mesh</b></td><td colspan="4">pending (no mesh path registered)</td></tr>`;
        continue;
      }
      const m = r.metrics;
      const tag = `${r.pair}: ${r.pass ? 'PASS' : 'FAIL'}${r.ok ? '' : ' (UNEXPECTED)'}`;
      const meshNote =
        r.meshed === null || r.meshed === undefined
          ? ''
          : `<br><small>${r.meshed ? `${r.meshed} figure(s) as meshes${r.meshLevel1 ? `, ${r.meshLevel1} at level 1` : ''}` : 'not covered: raymarched'}</small>`;
      body +=
        `<tr class="${r.ok ? '' : 'unexpected'}"><td>${r.case}<br><b class="${r.pass ? 'pass' : 'fail'}">${tag}</b>` +
        `${r.pair === 'perturbed' ? '<br>(should fail)' : ''}${meshNote}</td>` +
        `<td><img src="img/${id}.old.png"></td><td><img src="img/${id}.new.png"></td><td><img src="img/${id}.heat.png"></td>` +
        `<td><table class="n">` +
        `<tr>${cell(r.verdict, 'iou', `IoU ${f(m.iou)}`)}${cell(r.verdict, 'ssim', `SSIM ${f(m.ssim)}`)}</tr>` +
        `<tr>${cell(r.verdict, 'flip', `FLIP ${f(m.flip, 4)}`)}${cell(r.verdict, 'chamfer', `chamfer ${f(m.chamfer, 2)} px`)}</tr>` +
        `<tr>${cell(r.verdict, 'deltaE', `ΔE ${f(m.deltaE, 2)}`)}${cell(r.verdict, 'depth', `depth ${f(m.depth)}`)}</tr>` +
        `</table>${r.frameOk === null ? '' : `<small>whole frame ${r.frameOk ? 'pass' : 'fail'}</small>`}</td></tr>`;
    }
    body += '</table>';
  }
  const t = s.thresholds;
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Mesh compare ${s.contentHash}</title><style>
body{font:14px system-ui,sans-serif;margin:16px;background:#f4f0e6;color:#222}table{border-collapse:collapse;margin-bottom:24px}
td,th{border:1px solid #cbc3ae;padding:4px 8px;vertical-align:top;text-align:left}img{display:block;image-rendering:pixelated;max-width:320px}
.n td{border:0;padding:1px 8px}.pass{color:#1b6e2f}.fail{color:#a4262c}.n td.fail{background:#f6d6d6}.n td.pass{background:#dcefdc}
tr.unexpected{background:#fbd5d5}tr.pending{color:#777}small{color:#666}</style></head><body>
<h1>Mesh compare (#338)</h1>
<p>content ${s.contentHash} · ${s.renderer} · ${s.browser} · ${s.cases} cases (${s.subset}) · unexpected ${s.unexpected} · mesh pending ${s.meshPending}</p>
<p>Bars: IoU ≥ ${t.iou}, SSIM ≥ ${t.ssim}, FLIP-style mean ≤ ${t.flip}, chamfer ≤ ${t.chamfer} px, ΔE ≤ ${t.deltaE}, depth ≤ ${t.depth} m (figure cases).
<code>self</code> must pass, <code>perturbed</code> must fail, <code>baseline</code> compares with the stored raymarched picture, <code>mesh</code> is the mesh path${s.path ? ` <code>${s.path}</code>` : ''} (pending while none is registered), <code>props</code> (P4b) is reported, not judged.</p>
${body}</body></html>`;
}
