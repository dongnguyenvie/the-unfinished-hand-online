// The hero's pictures (docs/decisions.md "The heroes are modelled"): serves hero-sheet.html with VITE_DEBUG_TOOLS=1, drives
// it in headless Chrome, and lays the new style and the classic one out in labelled sheets (hero/sheets.mjs).
//   pnpm hero:sheet [sheet ...] [--out=<dir>]      (default: every sheet, .local/hero-redesign)
// Needs `pnpm generate`; the model is committed (`pnpm bake:hero` makes it).
/* global document, window, Image -- the callbacks handed to the page run in it */
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium } from '@playwright/test';
import { createServer } from 'vite';

import { SHEETS } from './hero/sheets.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repo = resolve(root, '../..');
const args = process.argv.slice(2);
const named = args.filter((a) => !a.startsWith('--'));
const out = resolve(repo, args.find((a) => a.startsWith('--out='))?.slice(6) ?? '.local/hero-redesign');
mkdirSync(out, { recursive: true });

process.env.VITE_DEBUG_TOOLS = '1';
const server = await createServer({
  root,
  logLevel: 'error',
  server: { port: 0, hmr: false, watch: null },
  optimizeDeps: { entries: ['hero-sheet.html'] },
});
await server.listen();
const browser = await chromium.launch({
  channel: 'chrome',
  headless: true,
  args: ['--use-angle=metal', '--ignore-gpu-blocklist', '--disable-background-timer-throttling'],
});
try {
  const page = await browser.newPage({ viewport: { width: 1600, height: 1200 } });
  page.on('pageerror', (e) => console.error('page:', e.message));
  page.on('console', (m) => {
    if (m.type() === 'error') console.error('console:', m.text().slice(0, 3000));
  });
  await page.goto(`${server.resolvedUrls.local[0]}hero-sheet.html`);
  await page.waitForFunction(() => document.title === 'ready' || document.title === 'failed', null, {
    timeout: 300_000,
  });
  if ((await page.title()) === 'failed') throw new Error(await page.evaluate(() => window.__sheetError));
  const save = (name, url) => writeFileSync(resolve(out, name), Buffer.from(url.split(',')[1], 'base64'));
  const shot = (spec) => page.evaluate((s) => window.__sheet.shot(s), spec);
  /** Lays pictures out in rows under a title, each with its label. */
  const compose = (name, sheet) =>
    page
      .evaluate(async ({ title, cells, columns, note, scale = 1, fit = 0 }) => {
        const images = await Promise.all(
          cells.map(async (c) => {
            const i = new Image();
            i.src = c.url;
            await i.decode();
            return i;
          }),
        );
        // `fit`: every picture this wide, whatever its own size.
        const w = fit || images[0].width * scale;
        const h = fit ? (fit * images[0].height) / images[0].width : images[0].height * scale;
        const label = 26;
        const rows = Math.ceil(cells.length / columns);
        const canvas = document.createElement('canvas');
        const gap = 6;
        const head = 40 + (note ? 22 : 0);
        canvas.width = columns * (w + gap) + gap;
        canvas.height = head + rows * (h + label + gap) + gap;
        const g = canvas.getContext('2d');
        g.fillStyle = '#f5f1e6';
        g.fillRect(0, 0, canvas.width, canvas.height);
        g.fillStyle = '#2b2624';
        g.font = '600 20px system-ui';
        g.fillText(title, gap + 4, 28);
        g.font = '15px system-ui';
        if (note) g.fillText(note, gap + 4, 50);
        g.imageSmoothingEnabled = scale < 1 || fit > 0;
        g.imageSmoothingQuality = 'high';
        images.forEach((img, i) => {
          const x = gap + (i % columns) * (w + gap);
          const y = head + Math.floor(i / columns) * (h + label + gap);
          g.drawImage(img, x, y, w, h);
          g.font = '600 15px system-ui';
          g.fillText(cells[i].label, x + 4, y + h + 18);
        });
        return canvas.toDataURL('image/png');
      }, sheet)
      .then((url) => save(name, url));
  for (const [name, make] of Object.entries(SHEETS)) {
    if (named.length ? !named.includes(name) : make.debug) continue;
    const t = Date.now();
    await make.run({ shot, compose, page });
    console.log(`${name}: ${((Date.now() - t) / 1000).toFixed(1)} s`);
  }
} finally {
  await browser.close();
  await server.close();
}
