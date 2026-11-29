// The title card over the slowly turning world. Port of `Title` in procedural-rpg src/ui/screens.tsx (MIT,
// THIRD_PARTY_NOTICES.md), without the hero list: the demo has one hero. Enter also begins (world-input.ts). The
// language picker is ours, styled apart from the vendored sheets (title-lang.css).
import { chooseLang, lang, LANG_NAMES, LANGS, t, type Lang } from '../../shared/i18n';

const KEYS = [t('title.keys.move'), t('title.keys.walk'), t('title.keys.skills'), t('title.keys.turn')].join(
  ' \u00a0·\u00a0 ',
);

export function Title({ onBegin }: { onBegin: () => void }) {
  return (
    <div id="title">
      <div class="title-card">
        <h1>{t('app.title')}</h1>
        <p class="tag">{t('title.tagline')}</p>
        <div class="title-actions">
          <button type="button" class="primary" onClick={onBegin}>
            {t('title.begin')}
          </button>
        </div>
        <p class="keys">{KEYS}</p>
        <label class="title-lang">
          {t('lang.label')}
          <select value={lang} onChange={(e) => chooseLang(e.currentTarget.value as Lang)}>
            {LANGS.map((l) => (
              <option key={l} value={l} lang={l}>
                {LANG_NAMES[l]}
              </option>
            ))}
          </select>
        </label>
      </div>
    </div>
  );
}
