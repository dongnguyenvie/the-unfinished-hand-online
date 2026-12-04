// `pnpm --filter web test:site`: the site's language rules and its privacy page. It runs the pre-paint script of the
// rendered pages against a fake browser, reads the head's canonical and hreflang links, and checks that every storage
// key the web client uses is on the privacy page. Needs `pnpm generate` (content/gen) first.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

import { LANGS, type Lang } from '../src/shared/i18n/core.ts';
import { loadSiteData } from '../src/site/build/data.ts';
import { PAGES, type PageId, pageAt, pageUrl } from '../src/site/pages.ts';
import { renderPage } from '../src/site/render/index.ts';
import { STORAGE_ENTRIES } from '../src/site/render/privacy.ts';
import { INTRO_VIDEO } from '../src/site/render/video.ts';

const data = loadSiteData();
const ORIGIN = 'https://example.test';
const render = (lang: Lang, id: PageId): string =>
  renderPage(lang, id, data, { script: '/site.js', css: [], origin: ORIGIN });

type Click = (e: { target: unknown }) => void;

/** One visit to `url`: the page's pre-paint script, then where it sent the reader and what it saved. */
function visit(url: string, store: Map<string, string>, blocked = false) {
  const at = new URL(url, ORIGIN);
  const page = pageAt(at.pathname);
  assert.ok(page, url);
  const script = /<script>([\s\S]*?)<\/script>/.exec(render(page.lang, page.id))?.[1];
  assert.ok(script, 'no pre-paint script');
  let moved: string | null = null;
  const clicks: Click[] = [];
  const guard = (): void => {
    if (blocked) throw new Error('storage is off');
  };
  runInNewContext(script, {
    URLSearchParams,
    location: { search: at.search, hash: at.hash, replace: (to: string) => (moved = to) },
    localStorage: {
      getItem: (k: string) => (guard(), store.get(k) ?? null),
      setItem: (k: string, v: string) => (guard(), void store.set(k, v)),
    },
    document: { addEventListener: (type: string, f: Click) => type === 'click' && clicks.push(f) },
  });
  const choose = (lang: Lang): void => {
    const link = { getAttribute: () => lang };
    for (const f of clicks) f({ target: { closest: () => link } });
  };
  return { moved: moved as string | null, choose };
}

/** Follows redirects from `url` to the page that stays; fails on a loop. */
function land(url: string, store: Map<string, string>, blocked = false): string {
  for (let i = 0; i < 3; i++) {
    const { moved } = visit(url, store, blocked);
    if (moved === null) return url;
    url = moved;
  }
  assert.fail(`redirect loop at ${url}`);
}

const saved = (lang?: string): Map<string, string> => new Map(lang ? [['game.lang', lang]] : []);

test('with nothing saved an English page goes to its Vietnamese twin, and a Vietnamese page stays', () => {
  for (const id of PAGES) {
    assert.equal(land(pageUrl('en', id), saved()), pageUrl('vi', id));
    assert.equal(land(pageUrl('vi', id), saved()), pageUrl('vi', id));
  }
});

test('?lang= wins over the saved choice, which wins over the page', () => {
  assert.equal(land('/about/?lang=en', saved()), '/about/?lang=en');
  assert.equal(land('/about/?lang=en', saved('vi')), '/about/?lang=en');
  assert.equal(land('/about/', saved('en')), '/about/');
  assert.equal(land('/vi/about/', saved('en')), '/about/');
  assert.equal(land('/vi/about/?lang=en', saved()), '/about/?lang=en');
  assert.equal(land('/about/?lang=vi#top', saved('en')), '/vi/about/?lang=vi#top');
  assert.equal(land('/about/', saved('vi')), '/vi/about/');
  assert.equal(land('/about/?lang=xx', saved()), '/vi/about/?lang=xx');
  assert.equal(land('/about/', saved('yy')), '/vi/about/');
});

test('a reader who picks English stays English, and the switcher saves the choice', () => {
  const store = saved();
  const vi = visit('/vi/', store);
  assert.equal(vi.moved, null);
  assert.match(render('vi', 'home'), /<a class="lang-switch" href="\/\?lang=en"[^>]* data-lang="en"/);
  vi.choose('en');
  assert.equal(store.get('game.lang'), 'en');
  assert.equal(land('/story/', store), '/story/');
  const en = visit('/', store);
  en.choose('vi');
  assert.equal(land('/story/', store), '/vi/story/');
});

test('a ?lang= link is remembered only when nothing is saved', () => {
  const fresh = saved();
  land('/?lang=en', fresh);
  assert.equal(land('/classes/', fresh), '/classes/');
  const chosen = saved('vi');
  land('/?lang=en', chosen);
  assert.equal(chosen.get('game.lang'), 'vi');
});

test('with storage blocked the switcher link still reaches English', () => {
  assert.equal(land('/?lang=en', saved(), true), '/?lang=en');
  assert.equal(land('/', saved(), true), '/vi/');
});

test('canonical, hreflang and x-default', () => {
  for (const lang of LANGS) {
    for (const id of PAGES) {
      const html = render(lang, id);
      assert.ok(html.includes(`<link rel="canonical" href="${ORIGIN}${pageUrl(lang, id)}">`));
      for (const other of LANGS) {
        assert.ok(html.includes(`hreflang="${other}" href="${ORIGIN}${pageUrl(other, id)}">`));
      }
      assert.ok(html.includes(`hreflang="x-default" href="${ORIGIN}${pageUrl('vi', id)}">`));
      assert.ok(html.startsWith(`<!doctype html>\n<html lang="${lang}"`));
    }
  }
  assert.equal(pageUrl('en', 'home'), '/');
  assert.equal(pageUrl('vi', 'home'), '/vi/');
});

test('every page has the notice and a footer link to the privacy page', () => {
  for (const lang of LANGS) {
    for (const id of PAGES) {
      const html = render(lang, id);
      assert.match(html, /<section class="notice plate" data-notice[^>]* hidden>/);
      assert.match(html, new RegExp(`<p class="foot-links"><a href="${pageUrl(lang, 'privacy')}">`));
    }
  }
});

test('the home and guide pages carry the intro video: nothing loads before play, captions burned in, English track optional', () => {
  const site = join(import.meta.dirname, '../public/site');
  for (const file of [INTRO_VIDEO.webm, INTRO_VIDEO.mp4, INTRO_VIDEO.poster, INTRO_VIDEO.captionsEn]) {
    assert.ok(statSync(join(site, file)).size > 0, `${file} is missing: pnpm e2e intro-video writes it`);
  }
  for (const lang of LANGS) {
    for (const id of ['home', 'guide'] as const) {
      const html = render(lang, id);
      const video = /<video [^>]*>/.exec(html)?.[0] ?? '';
      assert.match(video, / controls /, `${lang} ${id}`);
      assert.match(video, / preload="none" /);
      // Every file carries its content hash: the names stay when the video is cut again, and the CDN keeps them a day.
      assert.match(video, / poster="\/site\/intro-poster\.webp\?v=[0-9a-f]{10}" /);
      for (const s of html.match(/<source [^>]*>/g) ?? [])
        assert.match(s, /src="\/site\/intro-vi\.(webm|mp4)\?v=[0-9a-f]{10}"/);
      assert.match(video, / aria-label="[^"]+" /);
      assert.doesNotMatch(video, /autoplay|muted|loop/);
      // The Vietnamese captions are in the picture: no track is on by default, and only English pages offer English.
      const tracks = html.match(/<track [^>]*>/g) ?? [];
      assert.equal(tracks.length, lang === 'en' ? 1 : 0, `${lang} ${id} tracks`);
      for (const t of tracks) assert.doesNotMatch(t, / default/);
      if (lang === 'en') assert.match(tracks[0], /srclang="en" [^>]*src="\/site\/intro\.en\.vtt\?v=[0-9a-f]{10}"/);
    }
  }
});

/** Every `.ts` and `.tsx` file under `dir`, except the site's own page code. */
function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((f) => {
    const path = join(dir, f.name);
    if (f.isDirectory()) return f.name === 'site' || f.name === 'locales' ? [] : sources(path);
    return /\.tsx?$/.test(f.name) ? [path] : [];
  });
}

test('the privacy page lists every storage key the web client uses', () => {
  const listed = Object.values(STORAGE_ENTRIES)
    .flat()
    .map((k) => k.replace(/<\w+>$/, ''));
  const files = sources(join(import.meta.dirname, '../src'));
  // A key is a quoted `game.…` or `respec-hint:…`, or `mmo.…` in a storage-key constant or call (`mmo.` also starts
  // text keys).
  const KEY =
    /(?:KEY|PREFIX|[kK]ey|localStorage\.\w+\()[\w]*\s*(?:=\s*|\(?)[`'](?:(mmo\.[\w.-]*)|(game\.[\w.-]*)|(respec-hint:))/g;
  const used = new Set<string>();
  for (const file of files) {
    for (const m of readFileSync(file, 'utf8').matchAll(KEY)) used.add(m[1] ?? m[2] ?? m[3] ?? '');
  }
  assert.ok(used.size >= 10, `found only ${[...used].join(' ')}`);
  // Read, never written: the debug kit's class unlock.
  used.delete('mmo.cyborg_unlocked');
  // Removed, never written: the old rotated mode's key, cleared at start (app/legacy-rotated.ts).
  used.delete('mmo.rotated');
  // The same: the switch to the raymarched world (app/legacy-mesh-switch.ts).
  used.delete('mmo.mesh_world');
  for (const key of used) {
    assert.ok(
      listed.some((l) => key === l || (/[.:]$/.test(l) && key.startsWith(l))),
      `${key} is not on the privacy page (site/render/privacy.ts, docs/privacy.md)`,
    );
  }
  for (const lang of LANGS) {
    const html = render(lang, 'privacy');
    for (const key of Object.values(STORAGE_ENTRIES).flat()) {
      assert.ok(html.includes(`<code>${key.replace('<', '&lt;').replace('>', '&gt;')}</code>`), key);
    }
  }
});
