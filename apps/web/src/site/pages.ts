// The site's pages (`/`, `/about/`, ..., and the same under `/vi/`): static HTML written at build time by
// build/plugin.ts. The game itself is at `/play/` and boots only from there.
import { LANGS, SOURCE_LANG, type Lang } from '../shared/i18n/core.ts';

export const PAGES = ['home', 'about', 'story', 'classes', 'guide', 'rates', 'privacy'] as const;
export type PageId = (typeof PAGES)[number];

/** The page's path: `/`, `/about/`, `/vi/`, `/vi/about/`. */
export function pageUrl(lang: Lang, id: PageId): string {
  const base = lang === SOURCE_LANG ? '/' : `/${lang}/`;
  return id === 'home' ? base : `${base}${id}/`;
}

/** The file the build writes for the page: `index.html`, `vi/about/index.html`. */
export function pageFile(lang: Lang, id: PageId): string {
  return `${pageUrl(lang, id).slice(1)}index.html`;
}

/** The page a path serves (dev server), or null. A path without its last `/` matches too. */
export function pageAt(path: string): { lang: Lang; id: PageId } | null {
  const want = path.endsWith('/') ? path : `${path}/`;
  for (const lang of LANGS) {
    for (const id of PAGES) {
      if (pageUrl(lang, id) === want) return { lang, id };
    }
  }
  return null;
}

/** Where "Play now" goes: the real sign-in and realm flow, in the page's language. */
export const playUrl = (lang: Lang): string => `/play/?lang=${lang}`;

/** The privacy page in the reader's language; `?lang=` keeps it so whatever is saved. */
export const privacyUrl = (lang: Lang): string => `${pageUrl(lang, 'privacy')}?lang=${lang}`;

/** The key every page and the game keep the chosen language under (src/shared/i18n/index.ts). */
export const LANG_STORAGE_KEY = 'game.lang';
