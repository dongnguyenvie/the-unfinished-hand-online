// The Vite plugin that writes the site pages (`/`, `/about/`, ..., `/vi/...`) as static HTML: at build time every page
// in every language, plus /third-party-notices.txt (THIRD_PARTY_NOTICES.md); in dev the same pages per request, from
// fresh data. The pages load only the site client (src/site/client), never the game, which is `/play/`.
import { relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

import type { Plugin, ResolvedConfig } from 'vite';

import { LANGS } from '../../shared/i18n/core.ts';
import { PAGES, pageAt, pageFile } from '../pages.ts';
import { renderPage } from '../render/index.ts';
import { loadSiteData, readNotices } from './data.ts';

/** The site client's entry: `rollupOptions.input.site` in vite.config.ts. */
export const SITE_ENTRY = fileURLToPath(new URL('../client/site.ts', import.meta.url));

const NOTICES = 'third-party-notices.txt';

/** `origin` (VITE_SITE_URL, no trailing slash) makes canonical and og URLs absolute; empty keeps them relative. */
export function sitePages(origin: string): Plugin {
  let config: ResolvedConfig;
  return {
    name: 'site-pages',
    configResolved(c) {
      config = c;
    },
    configureServer(server) {
      // The client straight from source (`/src/site/client/site.ts`); Vite injects its styles.
      const script = `${config.base}${relative(config.root, SITE_ENTRY).split(sep).join('/')}`;
      server.middlewares.use((req, res, next) => {
        const path = (req.url ?? '/').split(/[?#]/)[0] ?? '/';
        if (path === `/${NOTICES}`) {
          res.setHeader('Content-Type', 'text/plain; charset=utf-8');
          res.end(readNotices());
          return;
        }
        const page = pageAt(path);
        if (!page) {
          next();
          return;
        }
        const html = renderPage(page.lang, page.id, loadSiteData(), { script, css: [], origin });
        server
          .transformIndexHtml(req.originalUrl ?? path, html)
          .then((out) => {
            res.setHeader('Content-Type', 'text/html; charset=utf-8');
            res.end(out);
          })
          .catch(next);
      });
    },
    generateBundle(_options, bundle) {
      const entry = Object.values(bundle).find(
        // Rollup's ids use forward slashes, Windows paths backslashes.
        (f) =>
          f.type === 'chunk' && f.isEntry && f.facadeModuleId?.split(sep).join('/') === SITE_ENTRY.split(sep).join('/'),
      );
      if (!entry || entry.type !== 'chunk') this.error(`site: no chunk for ${SITE_ENTRY}`);
      // Its own styles and those of the chunks it imports (the fonts and ui.css it shares with the game), as Vite
      // links them for an HTML entry.
      const css = new Set<string>();
      const seen = new Set<string>();
      const walk = (name: string): void => {
        const chunk = bundle[name];
        if (seen.has(name) || !chunk || chunk.type !== 'chunk') return;
        seen.add(name);
        chunk.imports.forEach(walk);
        for (const f of chunk.viteMetadata?.importedCss ?? []) css.add(`${config.base}${f}`);
      };
      walk(entry.fileName);
      const assets = { script: `${config.base}${entry.fileName}`, css: [...css], origin };
      const data = loadSiteData();
      for (const lang of LANGS) {
        for (const id of PAGES) {
          this.emitFile({ type: 'asset', fileName: pageFile(lang, id), source: renderPage(lang, id, data, assets) });
        }
      }
      this.emitFile({ type: 'asset', fileName: NOTICES, source: readNotices() });
    },
  };
}
