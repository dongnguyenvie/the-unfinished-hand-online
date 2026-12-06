// The landing page (`/`, `/vi/`): the title over a slow loop of scenes, the big Play button, the intro video, three
// steps to start, how to play on a phone, what the game holds and links to the other pages.
import { FACEBOOK_GROUP_URL, SOURCE_REPO_URL } from '../../shared/community.ts';
import { pageUrl, playUrl } from '../pages.ts';
import { esc, prose } from './html.ts';
import { type Ctx, pic } from './layout.ts';
import { phone } from './phone.ts';
import { introVideo } from './video.ts';

/** The scenes behind the title, in the order they fade in (client/site.ts). */
export const HERO_SCENES = ['scene-hearthmere', 'scene-overdraw', 'scene-redfield', 'scene-atelier'];

/** A picture for each feature card, in the order of `home.features`. */
const FEATURE_PICS = ['scene-market', 'class-glossator', 'scene-fight', 'panel-rift'];

export function home(c: Ctx): string {
  const h = c.s.home;
  const scenes = HERO_SCENES.map((name, i) =>
    pic(c, name, i === 0 ? c.s.alt.hero : '', { eager: i === 0, cls: i === 0 ? 'on' : '' }),
  );
  const steps = h.steps.map(
    (step, i) => `<li class="plate step"><span class="step-n" aria-hidden="true">${i + 1}</span>
      <h3>${esc(step.title)}</h3><p>${prose(step.body)}</p></li>`,
  );
  const features = h.features.map(
    (f, i) => `<article class="plate feature">
      ${pic(c, FEATURE_PICS[i] ?? 'scene-hearthmere', '', { sizes: '(min-width: 900px) 440px, 100vw' })}
      <h3>${esc(f.title)}</h3><p>${prose(f.body)}</p></article>`,
  );
  const more = (['story', 'classes', 'guide', 'rates'] as const).map(
    (id) => `<li><a class="plate more-link" href="${pageUrl(c.lang, id)}"><strong>${esc(c.s.nav[id])}</strong>
      <span>${esc(h.more[id])}</span></a></li>`,
  );
  return `<section class="hero" aria-labelledby="hero-title">
  <div class="hero-scenes" data-scenes>${scenes.join('')}</div>
  <div class="hero-card title-card">
    <p class="kicker">${esc(h.kicker)}</p>
    <h1 id="hero-title">${esc(c.s.meta.siteName)}</h1>
    <p class="tag">${prose(h.tagline)}</p>
    <div class="title-actions">
      <a class="primary" href="${esc(playUrl(c.lang))}" target="_blank" rel="noopener">${esc(h.play)}</a>
      <a href="${pageUrl(c.lang, 'story')}">${esc(h.readStory)}</a>
    </div>
    <p class="play-note">${esc(h.playNote)} <a href="${SOURCE_REPO_URL}" rel="noopener" target="_blank">${esc(h.sourceLink)}</a> · <a href="#phone">${esc(h.phoneLink)}</a></p>
  </div>
</section>
<div class="wrap">
  ${introVideo(c, 'video', 'narrow')}
  <section aria-labelledby="steps-title">
    <h2 id="steps-title">${esc(h.stepsTitle)}</h2>
    <ol class="steps">${steps.join('')}</ol>
  </section>
  ${phone(c)}
  <section aria-labelledby="features-title">
    <h2 id="features-title">${esc(h.featuresTitle)}</h2>
    <div class="features">${features.join('')}</div>
  </section>
  <section aria-labelledby="more-title">
    <h2 id="more-title">${esc(h.moreTitle)}</h2>
    <ul class="more">${more.join('')}</ul>
  </section>
  <p class="cta"><a class="btn primary big" href="${esc(playUrl(c.lang))}" target="_blank" rel="noopener">${esc(h.play)}</a></p>
  <p class="note community">${esc(h.community.text)} <a href="${FACEBOOK_GROUP_URL}" target="_blank" rel="noopener noreferrer">${esc(h.community.link)}</a></p>
</div>`;
}
