// The about page: what this project built, the hobby note, then our repo beside the Brushwild credit it is built on, and who made it.
import { playUrl } from '../pages.ts';
import { esc, fill, prose } from './html.ts';
import { type Ctx, pic } from './layout.ts';

/** A picture beside some of the "built" cards, by index in `about.built`. */
const BUILT_PICS: Record<number, string> = { 1: 'panel-map', 2: 'panel-pk', 4: 'panel-market', 6: 'panel-tier' };

const MAKER_LINK =
  '<a href="https://github.com/dongnguyenvie" rel="noopener" target="_blank"><strong>github.com/dongnguyenvie</strong></a>';

const REPO_URL = 'https://github.com/dongnguyenvie/the-unfinished-hand-online';

const REPO_LINK = `<a href="${REPO_URL}" rel="noopener" target="_blank"><strong>github.com/dongnguyenvie/the-unfinished-hand-online</strong></a>`;

const MAKER_EMAIL = '<a href="mailto:dongnguyenvie@gmail.com"><strong>dongnguyenvie@gmail.com</strong></a>';

export function about(c: Ctx): string {
  const a = c.s.about;
  const link = `<a href="https://github.com/kevintngo/procedural-rpg" rel="noopener"><strong>${esc(c.s.footer.creditLink)}</strong></a>`;
  const credit = a.credit.map((p) => `<p>${fill(prose(p), { link })}</p>`);
  const built = a.built.map((b, i) => {
    const shot = BUILT_PICS[i];
    const img = shot
      ? pic(c, shot, fill(c.s.alt.panel, { name: c.s.shots[shot] ?? '' }), {
          sizes: '(min-width: 900px) 440px, 100vw',
        })
      : '';
    return `<article class="plate built">${img}<h3>${esc(b.title)}</h3><p>${prose(b.body)}</p></article>`;
  });
  return `<div class="wrap narrow">
  <header class="page-head">
    <h1>${esc(a.title)}</h1>
    <p class="lead">${prose(a.lead)}</p>
  </header>
</div>
<div class="wrap">
  <section aria-labelledby="built-title">
    <h2 id="built-title">${esc(a.builtTitle)}</h2>
    <div class="cards">${built.join('')}</div>
  </section>
</div>
<div class="wrap narrow">
  <section aria-labelledby="hobby-title">
    <h2 id="hobby-title">${esc(a.hobbyTitle)}</h2>
    ${a.hobby.map((p) => `<p>${prose(p)}</p>`).join('\n    ')}
  </section>
</div>
<div class="wrap">
  <div class="repo-row">
    <section class="plate open-source" aria-labelledby="open-title">
      <h2 id="open-title">${esc(a.openTitle)}</h2>
      ${a.open.map((p) => `<p>${fill(prose(p), { repo: REPO_LINK })}</p>`).join('\n    ')}
      <p class="license">MIT License · Copyright (c) 2026 Dong Nguyen · <a href="${REPO_URL}/blob/main/LICENSE" rel="noopener" target="_blank">LICENSE</a></p>
    </section>
    <section class="plate credit-box" aria-labelledby="credit-title">
      <h2 id="credit-title">${esc(a.creditTitle)}</h2>
      ${credit.join('\n    ')}
      <p class="license">MIT License · Copyright (c) 2026 kevintngo · <a href="/third-party-notices.txt">${esc(c.s.footer.notices)}</a></p>
    </section>
  </div>
</div>
<div class="wrap narrow">
  <section class="plate maker" aria-labelledby="maker-title">
    <h2 id="maker-title">${esc(a.makerTitle)}</h2>
    ${a.maker.map((p) => `<p>${fill(prose(p), { github: MAKER_LINK, email: MAKER_EMAIL })}</p>`).join('\n    ')}
  </section>
  <p class="cta"><a class="btn primary big" href="${esc(playUrl(c.lang))}" target="_blank" rel="noopener">${esc(a.play)}</a></p>
</div>`;
}
