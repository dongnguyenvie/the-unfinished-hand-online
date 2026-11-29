// The frame every site page shares: the head (title, description, canonical and hreflang links, Open Graph), the
// language redirect, the header with its nav, language switch and Play button, and the credit footer.
import { LANGS, type Lang } from '../../shared/i18n/core.ts';
import { en as uiEn } from '../../shared/i18n/locales/en.ts';
import { vi as uiVi } from '../../shared/i18n/locales/vi.ts';
import type { SiteData } from '../build/data.ts';
import { LANG_STORAGE_KEY, PAGES, type PageId, pageUrl, playUrl } from '../pages.ts';
import { en } from '../text/en.ts';
import type { SiteText } from '../text/en.ts';
import { vi } from '../text/vi.ts';
import { esc, fill, lines } from './html.ts';

export const SITE_TEXT: Record<Lang, SiteText> = { en, vi };

/** The built client: its script and stylesheets (hashed names in a build), and the site's origin if known. */
export interface Assets {
  script: string;
  css: readonly string[];
  /** `https://example.org` (VITE_SITE_URL) for absolute canonical and og URLs; empty keeps them relative. */
  origin: string;
}

/** What a page renderer gets. */
export interface Ctx {
  lang: Lang;
  id: PageId;
  s: SiteText;
  data: SiteData;
  assets: Assets;
  /** Compiled content text (`class.warden.name`), English when the language lacks it. */
  ct(key: string): string;
  /** Web UI text (`economy.rarity.0`) from the game's own locale, English when the language lacks it. */
  ui(key: keyof typeof uiEn): string;
}

export function makeCtx(lang: Lang, id: PageId, data: SiteData, assets: Assets): Ctx {
  return {
    lang,
    id,
    s: SITE_TEXT[lang],
    data,
    assets,
    ct: (key) => data.text[lang][key] ?? data.text.en[key] ?? key,
    ui: (key) => {
      const m = (lang === 'vi' ? uiVi[key] : undefined) ?? uiEn[key];
      return typeof m === 'string' ? m : m.other;
    },
  };
}

/** A picture from public/site: `name` without `.webp`. A `-sm` twin, when there is one, serves narrow screens. */
export function pic(
  c: Ctx,
  name: string,
  alt: string,
  opts: { eager?: boolean; sizes?: string; cls?: string } = {},
): string {
  const file = `${name}.webp`;
  const size = c.data.shots[file];
  const small = c.data.shots[`${name}-sm.webp`];
  const attrs = [
    `src="/site/${file}"`,
    small && size ? `srcset="/site/${name}-sm.webp ${small.w}w, /site/${file} ${size.w}w"` : '',
    small ? `sizes="${opts.sizes ?? '100vw'}"` : '',
    size ? `width="${size.w}" height="${size.h}"` : '',
    opts.eager ? 'fetchpriority="high"' : 'loading="lazy"',
    'decoding="async"',
    `alt="${esc(alt)}"`,
    opts.cls ? `class="${opts.cls}"` : '',
  ];
  return `<img ${attrs.filter(Boolean).join(' ')}>`;
}

const abs = (c: Ctx, path: string): string => `${c.assets.origin}${path}`;

/**
 * Runs before the page paints. On `/`, a link from before the site (`/?mmo`, `/?world`) goes on to the game. An
 * English page moves to its Vietnamese twin when `?lang=vi` asks, or the saved choice is Vietnamese, or nothing is
 * saved and the browser prefers Vietnamese (the game's own rule, shared/i18n/core.ts `pickLang`). A Vietnamese page
 * moves back only on `?lang=en`: a /vi/ link is a choice.
 */
function redirectScript(c: Ctx): string {
  const twin = pageUrl(c.lang === 'en' ? 'vi' : 'en', c.id);
  const home = c.lang === 'en' && c.id === 'home';
  const langs = JSON.stringify(LANGS);
  return `(function(){var l=location,q=new URLSearchParams(l.search),a=q.get('lang'),k=0;
q.forEach(function(v,n){if(n!=='lang')k=1});
${home ? "if(k){l.replace('/play/'+l.search+l.hash);return}" : ''}
var s=null;try{s=localStorage.getItem('${LANG_STORAGE_KEY}')}catch(e){}
var L=${langs},ok=function(x){return L.indexOf(x)>=0?x:null},b=null,p=navigator.languages||[navigator.language||''];
for(var i=0;i<p.length&&!b;i++)b=ok(String(p[i]).toLowerCase().split('-')[0]);
var w=${c.lang === 'en' ? 'ok(a)||ok(s)||b' : 'ok(a)'};
if(w&&w!=='${c.lang}'){q.delete('lang');var r=q.toString();l.replace('${twin}'+(r?'?'+r:'')+l.hash)}})();`.replace(
    /\n/g,
    '',
  );
}

function head(c: Ctx, ogImage: string): string {
  const m = c.s.meta[c.id];
  const og = c.data.shots[`${ogImage}.webp`];
  const alternates = LANGS.map(
    (l) => `<link rel="alternate" hreflang="${l}" href="${esc(abs(c, pageUrl(l, c.id)))}">`,
  );
  return lines([
    '<meta charset="utf-8">',
    '<meta name="viewport" content="width=device-width, initial-scale=1">',
    `<title>${esc(m.title)}</title>`,
    `<meta name="description" content="${esc(m.description)}">`,
    '<meta name="theme-color" content="#e8e2d4">',
    '<link rel="icon" href="data:,">',
    `<link rel="canonical" href="${esc(abs(c, pageUrl(c.lang, c.id)))}">`,
    ...alternates,
    `<link rel="alternate" hreflang="x-default" href="${esc(abs(c, pageUrl('en', c.id)))}">`,
    `<meta property="og:type" content="${c.id === 'home' ? 'website' : 'article'}">`,
    `<meta property="og:site_name" content="${esc(c.s.meta.siteName)}">`,
    `<meta property="og:title" content="${esc(m.title)}">`,
    `<meta property="og:description" content="${esc(m.description)}">`,
    `<meta property="og:url" content="${esc(abs(c, pageUrl(c.lang, c.id)))}">`,
    `<meta property="og:locale" content="${c.lang === 'vi' ? 'vi_VN' : 'en_US'}">`,
    `<meta property="og:image" content="${esc(abs(c, `/site/${ogImage}.webp`))}">`,
    og && `<meta property="og:image:width" content="${og.w}">`,
    og && `<meta property="og:image:height" content="${og.h}">`,
    `<meta property="og:image:alt" content="${esc(c.s.alt.hero)}">`,
    '<meta name="twitter:card" content="summary_large_image">',
    `<script>${redirectScript(c)}</script>`,
    ...c.assets.css.map((href) => `<link rel="stylesheet" href="${esc(href)}">`),
    `<script type="module" src="${esc(c.assets.script)}"></script>`,
  ]);
}

function header(c: Ctx): string {
  const other: Lang = c.lang === 'en' ? 'vi' : 'en';
  const nav = PAGES.filter((id) => id !== 'home').map((id) => {
    const current = id === c.id ? ' aria-current="page"' : '';
    return `<li><a href="${pageUrl(c.lang, id)}"${current}>${esc(c.s.nav[id])}</a></li>`;
  });
  return `<a class="skip" href="#main">${esc(c.s.skip)}</a>
<header class="site-head" id="top">
  <div class="wrap head-row">
    <a class="brand" href="${pageUrl(c.lang, 'home')}"${c.id === 'home' ? ' aria-current="page"' : ''}>${esc(c.s.meta.siteName)}</a>
    <nav class="site-nav" aria-label="${esc(c.s.menu)}"><ul>${nav.join('')}</ul></nav>
    <div class="head-end">
      <a class="lang-switch" href="${pageUrl(other, c.id)}" hreflang="${other}" lang="${other}" data-lang="${other}" title="${esc(c.s.langSwitchLabel)}">${esc(c.s.langSwitch)}</a>
      <a class="btn primary play" href="${esc(playUrl(c.lang))}">${esc(c.s.nav.play)}</a>
    </div>
  </div>
</header>`;
}

function footer(c: Ctx): string {
  const f = c.s.footer;
  const link = `<a href="https://github.com/kevintngo/procedural-rpg" rel="noopener">${esc(f.creditLink)}</a>`;
  return `<footer class="site-foot">
  <div class="wrap">
    <p class="credit">${fill(esc(f.credit), { link })}</p>
    <p>${esc(f.hobby)}</p>
    <p class="foot-links"><a href="/third-party-notices.txt">${esc(f.notices)}</a> · <a href="#top">${esc(f.top)}</a></p>
  </div>
</footer>`;
}

/** The whole document around a page's `<main>` content. `ogImage` is a picture name in public/site. */
export function layout(c: Ctx, main: string, ogImage: string): string {
  return `<!doctype html>
<html lang="${c.lang}" class="site">
<head>
${head(c, ogImage)}
</head>
<body class="site page-${c.id}">
${header(c)}
<main id="main">
${main}
</main>
${footer(c)}
</body>
</html>
`;
}
