// The how-to-play page: the intro video, then one section per topic from the locale table, each with a picture from
// the game.
import { playUrl } from '../pages.ts';
import { esc, fill, prose } from './html.ts';
import { type Ctx, pic } from './layout.ts';
import { introVideo } from './video.ts';

/** The picture of each section, by section id. */
export const GUIDE_PICS: Record<string, string> = {
  controls: 'hud-fight',
  combat: 'panel-skills',
  quests: 'panel-journal',
  party: 'scene-market',
  pk: 'panel-pk',
  market: 'panel-market',
  crafting: 'panel-bag',
  endgame: 'panel-rift',
  tiers: 'panel-tier',
  events: 'panel-map',
  seasons: 'panel-character',
};

export function guide(c: Ctx): string {
  const g = c.s.guide;
  const contents = g.sections.map((s) => `<li><a href="#${s.id}">${esc(s.title)}</a></li>`);
  const sections = g.sections.map((s) => {
    const shot = GUIDE_PICS[s.id];
    const name = shot ? (c.s.shots[shot] ?? '') : '';
    const alt = shot === 'hud-fight' ? c.s.alt.hud : name ? fill(c.s.alt.panel, { name }) : c.s.alt.hero;
    const img = shot
      ? `<figure class="guide-pic">${pic(c, shot, alt, { sizes: '(min-width: 820px) 760px, 100vw' })}</figure>`
      : '';
    // The controls list names keys: its emphasis is drawn as keycaps.
    const item = (line: string): string =>
      s.id === 'controls' ? prose(line).replace(/<em>(.*?)<\/em>/g, '<kbd>$1</kbd>') : prose(line);
    const after = 'after' in s && s.after ? s.after : [];
    return `<section class="guide-section" id="${s.id}" aria-labelledby="${s.id}-title">
  <h2 id="${s.id}-title">${esc(s.title)}</h2>
  ${img}
  ${s.paras.map((p) => `<p>${prose(p)}</p>`).join('\n  ')}
  ${s.list.length ? `<ul class="${s.id === 'controls' ? 'keys' : 'ticks'}">${s.list.map((l) => `<li>${item(l)}</li>`).join('')}</ul>` : ''}
  ${after.map((p) => `<p>${prose(p)}</p>`).join('\n  ')}
</section>`;
  });
  return `<div class="wrap narrow guide">
  <header class="page-head">
    <h1>${esc(g.title)}</h1>
    <p class="lead">${prose(g.lead)}</p>
  </header>
  ${introVideo(c, 'video')}
  <nav class="plate contents" aria-labelledby="contents-title">
    <h2 id="contents-title">${esc(g.contents)}</h2>
    <ul class="cols">${contents.join('')}</ul>
  </nav>
  ${sections.join('\n')}
  <p class="cta"><a class="btn primary big" href="${esc(playUrl(c.lang))}" target="_blank" rel="noopener">${esc(g.play)}</a></p>
</div>`;
}
