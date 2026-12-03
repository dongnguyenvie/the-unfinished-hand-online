// `node apps/web/tools/creature-gallery.mjs [--out=<dir>] [--only=<id prefixes>] [--cell=<px>] [--acts=<move:t,...>]` (issue 338 P3): the raymarched
// figure beside the same figure drawn as meshes, for every creature, pet, drop and arrow the mesh path covers, at two angles,
// on the machine's GPU in a headed Chrome (the compare harness' page, its `figures` path): sheets of three old | new pairs
// a row in <out> (default .local/gallery), sheet-NN.png and the case ids in sheet-NN.txt. A look for what the metrics do not
// see: an extra line, a part in the wrong place, a wrong colour. Figures in RAYMARCHED_ONLY are left out.
/* global window, document -- the callbacks handed to the page run in it */
import { writeFileSync, mkdirSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from '@playwright/test';
import { createServer } from 'vite';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split('=')));
const out = resolve(repo, args.out ?? '.local/gallery');
mkdirSync(out, { recursive: true });
const only = args.only ? args.only.split(',') : null;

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
const chunk = (type, data) => {
  const o = Buffer.alloc(12 + data.length);
  o.writeUInt32BE(data.length, 0);
  o.write(type, 4, 'ascii');
  data.copy(o, 8);
  o.writeUInt32BE(crc32(o.subarray(4, 8 + data.length)), 8 + data.length);
  return o;
};
function png(w, h, data) {
  const raw = Buffer.alloc((w * 4 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 4 + 1)] = 0;
    Buffer.from(data.buffer, data.byteOffset + y * w * 4, w * 4).copy(raw, y * (w * 4 + 1) + 1);
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}
const CRITTERS = ['sproutling', 'puffcap', 'bristlehog', 'wisp', 'shellsnap'];
const PETS = ['blotmastiff', 'quillfinch', 'hatchbeetle', 'smudgemoth'];
const VARIETY = [
  'scrawlhorn',
  'wickmoth',
  'needlewife',
  'midge',
  'mantlet',
  'old_hog',
  'hush_poser',
  'lantern_mother',
  'gall',
  'pourer',
  'colossus',
  'pumice_gutter',
  'study_road',
  'study_pumice',
  'draftbow',
];
const BOSSES = new Set(['colossus', 'old_hog']);
const specs = [];
const add = (id, c, i, d) =>
  specs.push({
    id,
    group: 'g',
    kind: 'figure',
    creature: { entity: 'monster', extra: 0, rank: 0, pose: 'idle', ...c },
    yaw: Math.PI / 4 + (i * Math.PI) / 4,
    pitch: 0.8,
    distance: d,
  });
for (const a of CRITTERS) for (const i of [0, 4]) add(`${a}-a${i}`, { archetype: a }, i, 8);
for (const a of PETS) for (const i of [0, 4]) add(`${a}-a${i}`, { archetype: a }, i, 8);
for (const i of [0, 2]) add(`arrow-a${i}`, { archetype: 'arrow', entity: 'missile' }, i, 8);
for (const k of [0, 3, 4, 6, 8]) add(`drop-${k}-a0`, { archetype: 'drop', entity: 'drop', extra: k }, 0, 8);
for (const a of VARIETY)
  for (const i of [0, 4]) add(`${a}-a${i}`, { archetype: a, rank: BOSSES.has(a) ? 2 : 0 }, i, 14);
if (args.extra)
  for (const e of args.extra.split(',')) {
    const [a, i] = e.split(':');
    add(
      `${a}-a${i}`,
      { archetype: a, rank: BOSSES.has(a) ? 2 : 0 },
      Number(i),
      CRITTERS.includes(a) || PETS.includes(a) ? 8 : 14,
    );
  }
// --acts=7:0.3,8:0.3   every figure again in each of these moves (ePose.y and its time), at both angles
if (args.acts)
  for (const s of specs.slice())
    for (const m of args.acts.split(',')) {
      const [a, t] = m.split(':').map(Number);
      specs.push({ ...s, id: `${s.id}-m${a}t${t}`, creature: { ...s.creature, act: [a, t] } });
    }
const list = specs.filter((s) => !only || only.some((o) => s.id.startsWith(o)));

process.env.VITE_DEBUG_TOOLS = '1';
const server = await createServer({
  root,
  logLevel: 'error',
  server: { port: 0 },
  optimizeDeps: { entries: ['compare-harness.html'] },
});
await server.listen();
const browser = await chromium.launch({
  channel: 'chrome',
  headless: false,
  args: ['--ignore-gpu-blocklist', '--disable-background-timer-throttling'],
});
const CELL = Number(args.cell ?? 256);
function resample(img, rect) {
  // nearest, the crop into a CELL x CELL square
  const o = new Uint8Array(CELL * CELL * 4);
  const s = Math.max(rect.w, rect.h);
  for (let y = 0; y < CELL; y++)
    for (let x = 0; x < CELL; x++) {
      const sx = Math.min(img.w - 1, rect.x + Math.floor((x * s) / CELL)),
        sy = Math.min(img.h - 1, rect.y + Math.floor((y * s) / CELL));
      const si = (sy * img.w + sx) * 4,
        di = (y * CELL + x) * 4;
      o[di] = img.data[si];
      o[di + 1] = img.data[si + 1];
      o[di + 2] = img.data[si + 2];
      o[di + 3] = 255;
    }
  return o;
}
try {
  const page = await browser.newPage({ viewport: { width: 1200, height: 1200 } });
  page.on('pageerror', (e) => console.log('pageerror', e.message));
  await page.goto(`${server.resolvedUrls.local[0]}compare-harness.html`);
  await page.waitForFunction(() => document.title === 'ready' || document.title === 'failed', null, {
    timeout: 300000,
  });
  const render = (spec, mode) =>
    page.evaluate(([s, m, p]) => window.__compare.render(s, m, p), [spec, mode, mode === 'mesh' ? 'figures' : '']);
  const tiles = [];
  for (const spec of list) {
    const a = await render(spec, 'figure');
    const b = await render(spec, 'mesh');
    const A = { w: a.w, h: a.h, data: new Uint8Array(Buffer.from(a.rgba, 'base64')) };
    const B = { w: b.w, h: b.h, data: new Uint8Array(Buffer.from(b.rgba, 'base64')) };
    // The crop, tightened to the part that differs or is not paper is not needed: the harness' crop is the figure's box.
    const rect = a.crop ?? { x: 0, y: 0, w: a.w, h: a.h };
    tiles.push({ id: spec.id, old: resample(A, rect), neu: resample(B, rect), meshed: b.meshed });
    console.log(spec.id, 'meshed', b.meshed);
  }
  const perRow = 3;
  for (let s = 0; s * perRow * 1 < tiles.length; s += 1) {
    const chunkTiles = tiles.slice(s * perRow * 2, s * perRow * 2 + perRow * 2);
    if (!chunkTiles.length) break;
    const w = perRow * 2 * CELL,
      h = Math.ceil(chunkTiles.length / perRow) * 0 + CELL * Math.ceil(chunkTiles.length / perRow);
    const data = new Uint8Array(w * h * 4).fill(255);
    chunkTiles.forEach((t, k) => {
      const col = k % perRow,
        row = Math.floor(k / perRow);
      for (const [j, img] of [t.old, t.neu].entries())
        for (let y = 0; y < CELL; y++)
          data.set(img.subarray(y * CELL * 4, (y + 1) * CELL * 4), ((row * CELL + y) * w + (col * 2 + j) * CELL) * 4);
    });
    writeFileSync(join(out, `sheet-${String(s).padStart(2, '0')}.png`), png(w, h, data));
    writeFileSync(join(out, `sheet-${String(s).padStart(2, '0')}.txt`), chunkTiles.map((t) => t.id).join(' '));
  }
} finally {
  await browser.close();
  await server.close();
}
