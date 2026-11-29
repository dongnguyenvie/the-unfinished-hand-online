// Burned-in captions for the intro video (lib/intro-cut.mjs). The local ffmpeg has no libass and no drawtext, so each
// caption line is drawn to a transparent PNG with the headless Chrome the flow already uses: the game's paper plate
// and ink (the same look as the labels the flow draws over the picture), Vietnamese set by the browser so every
// diacritic is right. The cut overlays each PNG for the cue's time (`overlay=enable='between(t,a,b)'`).
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { launchBrowser } from './browser.mjs';

/**
 * The picture's size and the caption's safe area: nothing closer than `MARGIN_X` to a side, and `MARGIN_BOTTOM` from the foot:
 * the game's hotbar and skill bar start 86 px above the foot (y 634 of 720), so a plate sits above them, below the quest
 * tracker (ends y 480) and the chat box (ends y 480).
 */
export const FRAME = { width: 1280, height: 720 };
export const MARGIN_X = 110;
export const MARGIN_BOTTOM = 96;

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/** The page one caption is drawn on: paper plate, pen border, ink text (contrast about 11:1), on nothing. */
const html = (text) => `<!doctype html><meta charset="utf-8"><style>
html,body{margin:0;background:transparent}
body{width:${FRAME.width}px;display:flex;justify-content:center}
#cap{box-sizing:border-box;max-width:${FRAME.width - 2 * MARGIN_X}px;margin:6px;padding:9px 26px 12px;text-align:center;
font:600 30px/1.28 'Alegreya','Iowan Old Style',Georgia,'Times New Roman',serif;color:#2b1a0c;text-wrap:balance;
background:#f4eedf;border:2px solid #623c1e;border-radius:6px;box-shadow:3px 4px 0 rgba(98,60,30,.28)}
</style><div id="cap" lang="vi">${esc(text)}</div>`;

/**
 * Draws each text to `<dir>/cap-<n>.png` (transparent around the plate). Returns `{file, width, height}` for each, in
 * order, sized to the plate.
 */
export async function renderCaptions(texts, dir) {
  const browser = await launchBrowser();
  try {
    const page = await (await browser.newContext({ viewport: FRAME, deviceScaleFactor: 1 })).newPage();
    const out = [];
    for (const [i, text] of texts.entries()) {
      await page.setContent(html(text));
      await page.evaluate(() => globalThis.document.fonts.ready);
      // Balanced lines leave the plate as wide as its limit: shrink it to the widest line.
      await page.evaluate(() => {
        const el = globalThis.document.getElementById('cap');
        const range = globalThis.document.createRange();
        range.selectNodeContents(el);
        const widest = Math.max(...[...range.getClientRects()].map((r) => r.width));
        el.style.width = `${Math.ceil(widest) + 2 * 26 + 4 + 2}px`;
      });
      const el = page.locator('#cap');
      const box = await el.boundingBox();
      const png = await page.screenshot({
        omitBackground: true,
        clip: { x: box.x - 6, y: box.y - 6, width: box.width + 12, height: box.height + 12 },
      });
      const file = join(dir, `cap-${i}.png`);
      writeFileSync(file, png);
      out.push({ file, width: Math.round(box.width + 12), height: Math.round(box.height + 12) });
    }
    return out;
  } finally {
    await browser.close();
  }
}
