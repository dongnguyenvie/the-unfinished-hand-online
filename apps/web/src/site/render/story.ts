// The story page: the saga as eleven chapters, a contents list, and a picture of the place each chapter happens.
import { playUrl } from '../pages.ts';
import { type Chapter, storyEn } from '../text/story-en.ts';
import { storyVi } from '../text/story-vi.ts';
import { esc, fill, prose } from './html.ts';
import { type Ctx, pic } from './layout.ts';

/** The picture for each chapter, in order: where it happens. */
export const CHAPTER_PICS = [
  'scene-studies',
  'scene-hearthmere',
  'scene-cellar',
  'scene-larkmeadow',
  'scene-shallows',
  'scene-winter',
  'scene-ashfall',
  'scene-margin',
  'scene-fight',
  'scene-amber',
  'scene-market',
];

export const STORY: Record<Ctx['lang'], Chapter[]> = { en: storyEn, vi: storyVi };

export function story(c: Ctx): string {
  const t = c.s.story;
  const chapters = STORY[c.lang];
  const contents = chapters.map(
    (ch, i) => `<li><a href="#chapter-${i + 1}">${esc(fill(t.chapter, { n: i + 1 }))}: ${esc(ch.title)}</a></li>`,
  );
  const body = chapters.map((ch, i) => {
    const n = i + 1;
    const img = pic(c, CHAPTER_PICS[i] ?? 'scene-hearthmere', fill(c.s.alt.chapter, { n, title: ch.title }), {
      sizes: '(min-width: 820px) 760px, 100vw',
    });
    return `<section class="chapter" id="chapter-${n}" aria-labelledby="chapter-${n}-title">
  <figure class="chapter-pic">${img}</figure>
  <p class="chapter-n">${esc(fill(t.chapter, { n }))}</p>
  <h2 id="chapter-${n}-title">${esc(ch.title)}</h2>
  <p class="chapter-lead">${prose(ch.lead)}</p>
  ${ch.paras.map((p) => `<p>${prose(p)}</p>`).join('\n  ')}
</section>`;
  });
  return `<div class="wrap narrow story">
  <header class="page-head">
    <h1>${esc(t.title)}</h1>
    <p class="lead">${prose(t.lead)}</p>
    <p class="note">${prose(t.spoiler)}</p>
  </header>
  <nav class="plate contents" aria-labelledby="contents-title">
    <h2 id="contents-title">${esc(t.contents)}</h2>
    <ol>${contents.join('')}</ol>
  </nav>
  ${body.join('\n')}
  <p class="story-end">${prose(t.end)}</p>
  <p class="cta"><a class="btn primary big" href="${esc(playUrl(c.lang))}" target="_blank" rel="noopener">${esc(t.play)}</a></p>
</div>`;
}
