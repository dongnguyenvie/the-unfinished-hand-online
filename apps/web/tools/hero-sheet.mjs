// The hero's pictures (docs/decisions.md "The heroes are modelled"): serves hero-sheet.html with VITE_DEBUG_TOOLS=1, drives
// it in headless Chrome, and lays the new style and the classic one out in labelled sheets (hero/sheets.mjs).
// "Classic" there is the old figure in the new strokes; `pnpm strokes:bench --sheets=<dir>` has those against the old ones.
//   pnpm hero:sheet [sheet ...] [--out=<dir>]      (default: every sheet, .local/hero-redesign)
// Needs `pnpm generate`; the model is committed (`pnpm bake:hero` makes it).
/* global document, window -- the callbacks handed to the page run in it */
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { chromium } from '@playwright/test';
import { createServer } from 'vite';

import { composeSheet } from './compose-sheet.mjs';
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
  const compose = (name, sheet) => page.evaluate(composeSheet, sheet).then((url) => save(name, url));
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
