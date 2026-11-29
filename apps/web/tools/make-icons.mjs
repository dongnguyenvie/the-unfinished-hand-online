// `node apps/web/tools/make-icons.mjs`: draws the installable app's icons (docs/decisions.md "Installable web app")
// from tools/icon/glyph.svg into public/icons with the installed Chrome (Playwright). The PNGs are committed; run it again only
// when the glyph changes.
//
//   icon.svg              the page icon (favicon)
//   icon-192.png, -512    "any": a paper tile with rounded corners and a pen border
//   maskable-512.png      "maskable": full-bleed paper, the glyph inside the 80 % safe circle
//   apple-touch-icon.png  180 x 180, full-bleed paper (iOS rounds the corners itself)
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const out = join(root, 'public/icons');
const require = createRequire(join(root, 'package.json'));
const { chromium } = require('@playwright/test');

const glyph = readFileSync(join(root, 'tools/icon/glyph.svg'), 'utf8').replace(/<!--[\s\S]*?-->\s*/g, '');
const PAPER = '#f1ebdc';
const PEN = '#623c1e';
/** The paper's faint hatching, as the HUD's plates have it. */
const hatch = (id) =>
  `<defs><pattern id="${id}" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(28)">` +
  `<path d="M0 0 V6" stroke="${PEN}" stroke-width="0.5" opacity="0.08"/></pattern></defs>`;

/** `tile`: rounded paper with a border; `bleed`: paper to the edges. `scale`: the glyph's share of the side. */
function svg(kind, scale) {
  const g = `<g transform="translate(${50 - 50 * scale} ${50 - 50 * scale}) scale(${scale})">${glyph}</g>`;
  const paper =
    kind === 'tile'
      ? `<rect x="3" y="3" width="94" height="94" rx="20" fill="${PAPER}"/><rect x="3" y="3" width="94" height="94" rx="20" fill="url(#h)"/>` +
        `<rect x="3" y="3" width="94" height="94" rx="20" fill="none" stroke="${PEN}" stroke-width="2.2"/>`
      : `<rect width="100" height="100" fill="${PAPER}"/><rect width="100" height="100" fill="url(#h)"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">${hatch('h')}${paper}${g}</svg>`;
}

const ICONS = [
  { file: 'icon-192.png', size: 192, svg: svg('tile', 0.8) },
  { file: 'icon-512.png', size: 512, svg: svg('tile', 0.8) },
  { file: 'maskable-512.png', size: 512, svg: svg('bleed', 0.64) },
  { file: 'apple-touch-icon.png', size: 180, svg: svg('bleed', 0.78) },
];

writeFileSync(join(out, 'icon.svg'), `${svg('tile', 0.8)}\n`);
// The installed Chrome, as the e2e runner uses (scripts/e2e/lib/browser.mjs).
const browser = await chromium.launch({ channel: process.env.E2E_CHANNEL ?? 'chrome' });
try {
  for (const icon of ICONS) {
    const page = await browser.newPage({ viewport: { width: icon.size, height: icon.size } });
    await page.setContent(
      `<style>html,body{margin:0;background:transparent}svg{display:block;width:${icon.size}px;height:${icon.size}px}</style>${icon.svg}`,
    );
    await page.screenshot({ path: join(out, icon.file), omitBackground: true });
    await page.close();
    console.log(`${icon.file} ${icon.size}x${icon.size}`);
  }
} finally {
  await browser.close();
}
