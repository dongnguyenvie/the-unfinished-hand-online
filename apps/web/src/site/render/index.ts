// One site page as a whole HTML document. build/plugin.ts calls it for every page and language at build time, and
// per request in dev.
import type { Lang } from '../../shared/i18n/core.ts';
import type { SiteData } from '../build/data.ts';
import type { PageId } from '../pages.ts';
import { about } from './about.ts';
import { classes } from './classes.ts';
import { guide } from './guide.ts';
import { HERO_SCENES, home } from './home.ts';
import { type Assets, type Ctx, layout, makeCtx } from './layout.ts';
import { privacy } from './privacy.ts';
import { rates } from './rates.ts';
import { story } from './story.ts';

/** Each page's `<main>` and the picture its link previews show. */
const PAGES: Record<PageId, { main: (c: Ctx) => string; og: string }> = {
  home: { main: home, og: HERO_SCENES[0] ?? 'scene-hearthmere' },
  about: { main: about, og: 'scene-atelier' },
  story: { main: story, og: 'scene-studies' },
  classes: { main: classes, og: 'scene-fight' },
  guide: { main: guide, og: 'hud-fight' },
  rates: { main: rates, og: 'panel-bag' },
  privacy: { main: privacy, og: 'scene-atelier' },
};

export function renderPage(lang: Lang, id: PageId, data: SiteData, assets: Assets): string {
  const c = makeCtx(lang, id, data, assets);
  const page = PAGES[id];
  return layout(c, page.main(c), page.og);
}

export type { Assets };
