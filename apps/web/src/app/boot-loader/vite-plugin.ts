// Writes the first-load screen (client.md §12.3) into `play/index.html`: its markup in place of `<!--boot-loader-->`,
// `inline.css` minified in the head and `inline.ts` compiled to a small ES2017 script after the markup, with the
// lines of every language (`app.title` and `boot.*` from the locales: the page has no bundle yet to read them from)
// and, in a build, the bytes of each file the boot loads and the hashed fonts the screen is drawn in. Runs in the dev
// server and the build alike; the dev server has no file list, so there the bar eases on the app's reports only.
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import { transformWithEsbuild, type Plugin, type Rollup } from 'vite';

import { en } from '../../shared/i18n/locales/en.ts';
import { vi } from '../../shared/i18n/locales/vi.ts';

const HERE = dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);
type OutputAsset = Rollup.OutputAsset;
type OutputBundle = Rollup.OutputBundle;
type OutputChunk = Rollup.OutputChunk;

const PLACEHOLDER = '<!--boot-loader-->';
/** The boot chunk of `/play/` (app/start.ts imports it): its files load before the title. */
const BOOT_CHUNK = /\/features\/mmo\/mmo-boot\.tsx$/;
/** The game's text, one chunk a language (shared/i18n/content-text.ts). */
const WORLD_CHUNK = /\/content\/gen\/text\/(\w+)\.json$/;
/** The faces the screen is drawn in, the title's own: the browser fetches each file once for both. */
/** An entry stylesheet up to this many bytes goes in the page. */
const INLINE_CSS_MAX = 8192;
const FONTS = ['@fontsource/patrick-hand/400.css', '@fontsource/alegreya/700.css'];

const MARKUP = `<div id="boot" role="status" aria-live="polite" data-testid="boot-loader">
  <div class="boot-card">
    <img class="boot-mark" src="/icons/icon.svg" alt="" width="72" height="72" />
    <h1 class="boot-name"></h1>
    <div class="boot-track">
      <div class="boot-bar" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0">
        <div class="boot-fill"><div class="boot-ink"></div></div>
      </div>
      <div class="boot-head" aria-hidden="true"><span class="boot-pencil"><svg viewBox="0 0 44 44"><g transform="rotate(-50 6 38)" stroke="#623c1e" stroke-linejoin="round"><path d="M6 38l7-3.2v6.4z" fill="#f3d9b1" stroke-width="1.4"/><path d="M6 38l2.6-1.2v2.4z" fill="#3a2a1e" stroke="none"/><path d="M13 34.8h22v6.4H13z" fill="#e2b034" stroke-width="1.4"/><path d="M13 38h22" stroke-width=".8" opacity=".5"/><path d="M35 34.8h3v6.4h-3z" fill="#b9b2a2" stroke-width="1.2"/><rect x="38" y="34.8" width="4" height="6.4" rx="1.5" fill="#d8584a" stroke-width="1.2"/></g></svg></span></div>
    </div>
    <p class="boot-line"><span class="boot-step"></span><span class="boot-pct">0%</span></p>
    <p class="boot-hint" hidden></p>
    <div class="boot-help" role="alert" hidden>
      <p class="boot-help-title"></p>
      <p class="boot-help-body"></p>
      <pre class="boot-help-detail" hidden></pre>
      <button type="button" class="boot-reload" data-testid="boot-reload"></button>
    </div>
  </div>
</div>`;

/** `app.title` and the `boot.*` lines of a locale table. */
function lines(table: Record<string, unknown>): Record<string, string> {
  const out: Record<string, string> = {};
  for (const [k, v] of Object.entries(table))
    if ((k === 'app.title' || k.startsWith('boot.')) && typeof v === 'string') out[k] = v;
  return out;
}

/** Path → bytes of each chunk and stylesheet `from` loads before it runs (its static imports, depth first). */
function staticFiles(bundle: OutputBundle, from: OutputChunk[], base: string): Record<string, number> {
  const out: Record<string, number> = {};
  const visit = (c: OutputChunk): void => {
    const path = base + c.fileName;
    if (out[path] !== undefined) return;
    out[path] = Buffer.byteLength(c.code);
    for (const css of c.viteMetadata?.importedCss ?? []) {
      const a = bundle[css] as OutputAsset | undefined;
      if (a) out[base + a.fileName] = typeof a.source === 'string' ? Buffer.byteLength(a.source) : a.source.length;
    }
    for (const dep of c.imports) {
      const d = bundle[dep];
      if (d?.type === 'chunk') visit(d);
    }
  };
  from.forEach(visit);
  return out;
}

/** The fontsource faces with their files' hashed names and the woff2 only (a browser with the screen has woff2). */
function fontFaces(bundle: OutputBundle, base: string): string {
  const assets = Object.values(bundle).filter((f): f is OutputAsset => f.type === 'asset');
  return FONTS.map((spec) =>
    readFileSync(require.resolve(spec), 'utf8').replace(
      /src: url\(\.\/files\/([\w-]+)\.woff2\) format\('woff2'\)[^;]*;/g,
      (all, name: string) => {
        const file = assets.find((a) => a.fileName.startsWith(`assets/${name}-`) && a.fileName.endsWith('.woff2'));
        return file ? `src: url(${base}${file.fileName}) format('woff2');` : all;
      },
    ),
  )
    .join('\n')
    .replace(/\/\*[^*]*\*\//g, '');
}

export function bootLoader(): Plugin {
  let base = '/';
  return {
    name: 'boot-loader',
    configResolved(config) {
      base = config.base;
    },
    transformIndexHtml: {
      order: 'post',
      async handler(html, ctx) {
        if (!html.includes(PLACEHOLDER)) return html;
        const code: Record<string, number> = {};
        const world: Record<string, [string, number]> = {};
        let fonts = '';
        let page = html;
        const inlined: string[] = [];
        if (ctx.bundle && ctx.chunk) {
          // The entry's own small stylesheet (the cookie notice) in the page: as a file it would hold the first paint, and
          // with it the screen, a round trip (slow 4G: over half a second).
          for (const css of ctx.chunk.viteMetadata?.importedCss ?? []) {
            const a = ctx.bundle[css] as OutputAsset | undefined;
            const src = a && typeof a.source === 'string' ? a.source : '';
            const link = `<link rel="stylesheet" crossorigin href="${base}${css}">`;
            if (src && src.length < INLINE_CSS_MAX && page.includes(link)) {
              page = page.replace(link, `<style>${src.replace(/<\/style/gi, '<\\/style')}</style>`);
              inlined.push(base + css);
            }
          }
          const chunks = Object.values(ctx.bundle).filter((f): f is OutputChunk => f.type === 'chunk');
          // By its modules: a dynamic entry that shares its module with another chunk has no facade.
          const boot = chunks.filter((c) => c.isDynamicEntry && c.moduleIds.some((id) => BOOT_CHUNK.test(id)));
          Object.assign(code, staticFiles(ctx.bundle, [ctx.chunk, ...boot], base));
          for (const path of inlined) delete code[path];
          for (const c of chunks) {
            const m = WORLD_CHUNK.exec(c.facadeModuleId ?? '');
            if (m?.[1]) world[m[1]] = [base + c.fileName, Buffer.byteLength(c.code)];
          }
          // Missing faces are a build change to look at, not a reason to fail it: the screen falls back to system fonts.
          if (Object.keys(world).length === 0 || boot.length === 0)
            this.warn('boot-loader: the boot or text chunks were not found; the bar counts no bytes');
          fonts = fontFaces(ctx.bundle, base);
        }
        const data = { text: { en: lines(en), vi: lines(vi) }, code, world };
        const script = await transformWithEsbuild(readFileSync(join(HERE, 'inline.ts'), 'utf8'), 'inline.ts', {
          loader: 'ts',
          format: 'iife',
          target: 'es2017',
          minify: true,
          // `<` escaped: no line can close the script element.
          define: { __BOOT_DATA__: JSON.stringify(data).replace(/</g, '\\u003c') },
        });
        const style = await transformWithEsbuild(fonts + readFileSync(join(HERE, 'inline.css'), 'utf8'), 'inline.css', {
          loader: 'css',
          minify: true,
        });
        return page
          .replace('</head>', `<style id="boot-style">${style.code.trim()}</style>\n  </head>`)
          .replace(PLACEHOLDER, `${MARKUP}\n    <script>${script.code.trim()}</script>`);
      },
    },
  };
}
