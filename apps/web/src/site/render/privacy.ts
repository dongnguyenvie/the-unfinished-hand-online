// The privacy and cookies page: what the browser and the server keep. The list of browser entries is the audit in
// docs/privacy.md; a new storage key in the web client gets a row there and here (test/site-pages.test.ts checks).
import { NOTICE_STORAGE_KEY } from '../../shared/cookie-notice.ts';
import { LANG_STORAGE_KEY } from '../pages.ts';
import type { SiteText } from '../text/en.ts';
import { esc, fill, prose } from './html.ts';
import type { Ctx } from './layout.ts';

type Item = keyof SiteText['privacy']['items'];

/** Every localStorage entry, by the text that explains it. `<…>` stands for an id. */
export const STORAGE_ENTRIES: Record<Item, readonly string[]> = {
  lang: [LANG_STORAGE_KEY],
  notice: [NOTICE_STORAGE_KEY],
  access: ['mmo.accessToken'],
  refresh: ['mmo.refreshToken'],
  userId: ['mmo.userId'],
  email: ['mmo.email'],
  deviceId: ['mmo.deviceId'],
  settings: ['mmo.settings.v1', 'mmo.settings.acct.<account>'],
  hints: ['mmo.hints.<hero>'],
  tracked: ['mmo.tracked.<hero>'],
  muted: ['mmo.muted.<hero>'],
  mended: ['mmo.mended.<hero>'],
  respecHint: ['respec-hint:<hero>'],
  menuHint: ['mmo.hint.player-menu'],
  install: ['mmo.install_hint'],
  touch: ['mmo.touch.v1'],
  camera: ['mmo.camera.v1'],
  loot: ['mmo.loot.v1'],
  hunt: ['mmo.hunt.v1'],
  chat: ['mmo.chat.send', 'mmo.chat.fold'],
  perfReports: ['mmo.perfReports.v1'],
  gfxWarmed: ['mmo.gfxWarmed'],
  meshFigures: ['mmo.mesh_figures'],
  versionReload: ['mmo.versionReload'],
};

const CONTACT = '<a href="mailto:dongnguyenvie@gmail.com">dongnguyenvie@gmail.com</a>';

export function privacy(c: Ctx): string {
  const p = c.s.privacy;
  const paras = (list: readonly string[]): string => list.map((x) => `<p>${prose(x)}</p>`).join('\n    ');
  const rows = (Object.keys(STORAGE_ENTRIES) as Item[]).map((item) => {
    const keys = STORAGE_ENTRIES[item].map((k) => `<code>${esc(k)}</code>`).join('<br>');
    return `<tr><th scope="row">${keys}</th><td>${esc(p.items[item])}</td></tr>`;
  });
  return `<div class="wrap narrow">
  <header class="page-head">
    <h1>${esc(p.title)}</h1>
    <p class="lead">${prose(p.lead)}</p>
  </header>
  <section aria-labelledby="cookies-title">
    <h2 id="cookies-title">${esc(p.cookiesTitle)}</h2>
    ${paras(p.cookies)}
  </section>
  <section aria-labelledby="browser-title">
    <h2 id="browser-title">${esc(p.browserTitle)}</h2>
    <p>${prose(p.browserIntro)}</p>
    <div class="plate stored">
      <table>
        <thead><tr><th scope="col">${esc(p.cols.name)}</th><th scope="col">${esc(p.cols.purpose)}</th></tr></thead>
        <tbody>
          ${rows.join('\n          ')}
        </tbody>
      </table>
    </div>
  </section>
  <section aria-labelledby="server-title">
    <h2 id="server-title">${esc(p.serverTitle)}</h2>
    <ul>${p.server.map((x) => `<li>${prose(x)}</li>`).join('')}</ul>
  </section>
  <section aria-labelledby="others-title">
    <h2 id="others-title">${esc(p.othersTitle)}</h2>
    ${paras(p.others)}
  </section>
  <section aria-labelledby="choice-title">
    <h2 id="choice-title">${esc(p.choiceTitle)}</h2>
    ${paras(p.choice)}
    <p>${fill(prose(p.contact), { email: CONTACT })}</p>
  </section>
</div>`;
}
