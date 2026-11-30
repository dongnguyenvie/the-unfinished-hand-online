// "Play on your phone" on the landing page: the game runs in a phone's browser and goes on the Home Screen to play
// full screen like an app. The same steps and pictures as the game's own guide (features/mmo/install-guide.tsx): the
// pictures from shared/install-art.ts, each step's line from the game's web UI text (`install.*`).
import { INSTALL_ART, INSTALL_STEPS } from '../../shared/install-art.ts';
import { esc, prose } from './html.ts';
import type { Ctx } from './layout.ts';

export function phone(c: Ctx): string {
  const p = c.s.home.phone;
  const guide = (platform: 'ios' | 'android', title: string, note: string) => {
    const steps = INSTALL_STEPS[platform].map(
      (s, i) => `<li><span class="phone-art" aria-hidden="true">${INSTALL_ART[s.art]}</span>
        <p><span class="phone-n" aria-hidden="true">${i + 1}</span>${esc(c.ui(s.text))}</p></li>`,
    );
    return `<div class="plate phone-guide" data-platform="${platform}">
      <h3>${esc(title)}</h3>
      <p class="phone-note">${prose(note)}</p>
      <ol class="phone-steps">${steps.join('')}</ol>
    </div>`;
  };
  return `<section id="phone" class="phone" aria-labelledby="phone-title">
    <h2 id="phone-title">${esc(p.title)}</h2>
    <p class="lead">${prose(p.lead)}</p>
    <div class="phone-guides">
      ${guide('ios', p.ios, p.iosNote)}
      ${guide('android', p.android, p.androidNote)}
    </div>
    <p class="phone-after">${prose(p.after)}</p>
  </section>`;
}
