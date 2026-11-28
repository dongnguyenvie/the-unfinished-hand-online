// Pencil-styled Settings panel (language, audio volume, graphics quality) used from the title and Esc menu.
import { LANG_NAMES, LANGS, lang, t, type Lang } from '../../shared/i18n';
import type { GraphicsQuality, MmoSettings } from './mmo-settings';

export interface SettingsPanelProps {
  settings: MmoSettings;
  onChange(next: MmoSettings): void;
  onChangeLang(next: Lang): void;
  onClose(): void;
}

export function SettingsPanel({ settings, onChange, onChangeLang, onClose }: SettingsPanelProps) {
  return (
    <div class="scrim" role="dialog" aria-modal="true" aria-label={t('mmo.settings.title')}>
      <div class="plate panel">
        <header>
          <h2>{t('mmo.settings.title')}</h2>
          <button type="button" class="x" aria-label={t('mmo.settings.close')} onClick={onClose}>
            ×
          </button>
        </header>
        <div class="body">
          <div class="setting choice">
            <div>
              <strong>{t('lang.label')}</strong>
              <small>{t('mmo.settings.langHint')}</small>
            </div>
            <div class="chips">
              {LANGS.map((l) => (
                <button
                  key={l}
                  type="button"
                  class={`chip ${lang === l ? 'on' : ''}`}
                  lang={l}
                  onClick={() => {
                    if (l !== lang) onChangeLang(l);
                  }}
                >
                  {LANG_NAMES[l]}
                </button>
              ))}
            </div>
          </div>

          <div class="setting slider">
            <div>
              <strong>{t('mmo.settings.audio')}</strong>
              <small>{t('mmo.settings.audioHint')}</small>
            </div>
            <input
              type="range"
              min={0}
              max={100}
              value={settings.audioVolume}
              aria-label={t('mmo.settings.audio')}
              onInput={(e) => onChange({ ...settings, audioVolume: Number(e.currentTarget.value) })}
            />
            <output>{settings.audioVolume}%</output>
          </div>

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.quality')}</strong>
              <small>{t('mmo.settings.qualityHint')}</small>
            </div>
            <div class="chips">
              {(['high', 'lite'] as readonly GraphicsQuality[]).map((q) => (
                <button
                  key={q}
                  type="button"
                  class={`chip ${settings.quality === q ? 'on' : ''}`}
                  onClick={() => onChange({ ...settings, quality: q })}
                >
                  {t(q === 'high' ? 'mmo.settings.qualityHigh' : 'mmo.settings.qualityLite')}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
