// The drawn words of a class video, as transparent PNGs the cut lays over the picture (the local ffmpeg has no libass
// and no drawtext, as for lib/intro-captions.mjs): the opening's two plates, each branch's title card, the caption
// band over each branch's fight and the end card. In the game's display face (Alegreya, with its Vietnamese letters),
// each branch in its own pencil, with the icon the skill panel draws for it. Made for a phone held upright, where the
// 1920x1080 picture is some 390 px wide: a caption's letters are 1/18 of the height, two lines at the most.
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';

import { launchBrowser } from '../browser.mjs';
import { ROOT } from '../stack.mjs';

export const FRAME = { width: 1920, height: 1080 };
/** The caption band over the fight, and the picture under it. */
export const BAND = 180;
/** How far down a branch's title card reaches: it must end over the hero's head. */
const TITLE = 370;
/** 1/18 of the height. */
const CAPTION_PX = 60;

const require = createRequire(join(ROOT, 'apps/web/package.json'));

/** The font sheet of `@fontsource/<name>`, its files inlined: the cards are drawn on a page with no server. */
function font(name, sheet) {
  const css = require.resolve(`@fontsource/${name}/${sheet}`);
  return readFileSync(css, 'utf8').replace(/url\(\.\/(files\/[^)]+?\.woff2)\)[^;]*;/g, (_, file) => {
    const data = readFileSync(join(dirname(css), file)).toString('base64');
    return `url(data:font/woff2;base64,${data}) format('woff2');`;
  });
}

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

const CSS = `
html,body{margin:0;background:transparent;overflow:hidden}
body{font-family:'Alegreya',Georgia,serif;font-weight:700;color:#2b1a0c;-webkit-font-smoothing:antialiased}
svg{display:block;width:100%;height:100%}
.plate{box-sizing:border-box;background:#f4eedf;border:5px solid #623c1e;border-radius:18px;box-shadow:8px 10px 0 rgba(43,26,12,.32)}
.fit{text-wrap:balance}
.open{position:absolute;left:0;right:0;display:flex;justify-content:center}
.open.name{top:46px}
.open.name .plate{padding:4px 76px 26px;font-size:168px;line-height:1.12}
.open.hook{bottom:54px}
.open.hook .plate{max-width:1720px;padding:18px 56px 26px;font-size:70px;line-height:1.2;text-align:center}
.title{position:absolute;left:0;top:0;width:100%;height:${TITLE}px;display:flex;align-items:center;gap:52px;padding:0 76px;box-sizing:border-box;color:#fff;background:var(--c);border-bottom:8px solid #f4eedf}
.disc{flex:none;box-sizing:border-box;background:#f4eedf;border:5px solid #2b1a0c;border-radius:50%;display:grid;place-items:center}
.title .disc{width:264px;height:264px;padding:40px}
.title h1{margin:0;font-size:124px;line-height:1.08}
.title p{margin:8px 0 0;font-size:${CAPTION_PX + 4}px;line-height:1.18}
.band{position:absolute;left:0;top:0;width:100%;height:${BAND}px;display:flex;align-items:center;box-sizing:border-box;color:#fff;background:var(--c);border-bottom:6px solid #f4eedf}
.band .who{flex:none;width:340px;display:flex;flex-direction:column;align-items:center;gap:2px}
.band .disc{width:112px;height:112px;padding:14px;border-width:4px}
.band .who span{font-size:36px;line-height:1.15;white-space:nowrap}
.band .text{flex:1;display:flex;justify-content:center;padding:0 40px 0 8px;font-size:${CAPTION_PX}px;line-height:1.18;text-align:center}
.end{position:absolute;inset:0;display:grid;place-items:center;background:rgba(43,26,12,.5)}
.end .plate{width:1700px;padding:50px 40px 62px;text-align:center}
.end .line{margin:0 auto;max-width:1500px;font-size:68px;line-height:1.2;color:#9a2616}
.end h1{margin:30px 0 34px;font-size:150px;line-height:1.05;color:#623c1e}
.end .url{display:inline-block;padding:16px 44px 22px;font-size:76px;line-height:1.1;color:#fff8e8;background:#9a2616;border:5px solid #2b1a0c;border-radius:16px}
`;

const opening = ({ className, hook }) =>
  `<div class="open name"><div class="plate">${esc(className)}</div></div>
<div class="open hook"><div class="plate fit">${esc(hook)}</div></div>`;
const title = ({ color, icon, name, idea }) =>
  `<div class="title" style="--c:${color}"><div class="disc">${icon}</div><div><h1>${esc(name)}</h1><p class="fit">${esc(idea)}</p></div></div>`;
const band = ({ color, icon, name, text }) =>
  `<div class="band" style="--c:${color}"><div class="who"><div class="disc">${icon}</div><span>${esc(name)}</span></div><div class="text"><span class="fit">${esc(text)}</span></div></div>`;
const end = ({ line, game, url }) =>
  `<div class="end"><div class="plate"><p class="line fit">${esc(line)}</p><h1>${esc(game)}</h1><span class="url">${esc(url)}</span></div></div>`;

const KINDS = { opening, title, band, end };

/**
 * Draws each of `cards` (`{kind, ...its words}`) to `<dir>/card-<n>.png`, 1920x1080 (a band: 1920x180). A `.fit` text
 * that takes more than two lines is refused. Returns the files, in order.
 */
export async function renderCards(cards, dir) {
  const fonts = font('alegreya', '700.css');
  const browser = await launchBrowser();
  try {
    const page = await (await browser.newContext({ viewport: FRAME, deviceScaleFactor: 1 })).newPage();
    const files = [];
    for (const [i, card] of cards.entries()) {
      await page.setContent(
        `<!doctype html><meta charset="utf-8"><style>${fonts}${CSS}</style><body lang="vi">${KINDS[card.kind](card)}</body>`,
      );
      await page.evaluate(() => globalThis.document.fonts.ready);
      const long = await page.evaluate(() =>
        [...globalThis.document.querySelectorAll('.fit')]
          .filter((el) => {
            const range = globalThis.document.createRange();
            range.selectNodeContents(el);
            return new Set([...range.getClientRects()].map((r) => Math.round(r.top))).size > 2;
          })
          .map((el) => el.textContent),
      );
      if (long.length) throw new Error(`more than two lines on a ${card.kind} card: ${long.join(' | ')}`);
      const file = join(dir, `card-${i}.png`);
      const clip = { x: 0, y: 0, width: FRAME.width, height: card.kind === 'band' ? BAND : FRAME.height };
      writeFileSync(file, await page.screenshot({ omitBackground: true, clip }));
      files.push(file);
    }
    return files;
  } finally {
    await browser.close();
  }
}
