// Pencil-styled Settings panel (account, language, sound, graphics quality, frame rate, dark nights, fullscreen, the
// keys) used from the title and Esc menu.
import { MIX_KEYS, type MixKey } from '../../shared/audio/mix';
import { canFullscreen, fullscreenOn, setFullscreen } from '../../shared/fullscreen';
import { LANG_NAMES, LANGS, lang, t, type Lang } from '../../shared/i18n';
import { KeyList } from './key-list';
import {
  FRAME_RATES,
  GRAPHICS_QUALITIES,
  type FrameRate,
  type GraphicsQuality,
  type MmoSettings,
} from './mmo-settings';

const QUALITY_LABEL = {
  auto: 'mmo.settings.qualityAuto',
  high: 'mmo.settings.qualityHigh',
  medium: 'mmo.settings.qualityMedium',
  low: 'mmo.settings.qualityLow',
} as const satisfies Record<GraphicsQuality, string>;

const FPS_LABEL = {
  30: 'mmo.settings.fps30',
  60: 'mmo.settings.fps60',
  0: 'mmo.settings.fpsUnlimited',
} as const satisfies Record<FrameRate, string>;

const MIX_LABEL = {
  master: 'mmo.settings.volume.master',
  music: 'mmo.settings.volume.music',
  sfx: 'mmo.settings.volume.sfx',
  ambience: 'mmo.settings.volume.ambience',
  ui: 'mmo.settings.volume.ui',
} as const satisfies Record<MixKey, string>;

export interface SettingsPanelProps {
  settings: MmoSettings;
  onChange(next: MmoSettings): void;
  onChangeLang(next: Lang): void;
  /** Opens the Account panel; absent while signed out. */
  onOpenAccount?: () => void;
  onClose(): void;
}

export function SettingsPanel({ settings, onChange, onChangeLang, onOpenAccount, onClose }: SettingsPanelProps) {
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
          {onOpenAccount && (
            <div class="setting">
              <div>
                <strong>{t('auth.account.title')}</strong>
                <small>{t('auth.account.hint')}</small>
              </div>
              <button type="button" class="btn small" data-testid="open-account" onClick={onOpenAccount}>
                {t('auth.account.open')}
              </button>
            </div>
          )}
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

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.sound')}</strong>
              <small>{t('mmo.settings.soundHint')}</small>
            </div>
            <div class="chips">
              <button
                type="button"
                class={`chip ${settings.audio.muted ? 'on' : ''}`}
                aria-pressed={settings.audio.muted}
                data-testid="audio-mute"
                onClick={() => onChange({ ...settings, audio: { ...settings.audio, muted: !settings.audio.muted } })}
              >
                {t('mmo.settings.mute')}
              </button>
            </div>
          </div>
          {MIX_KEYS.map((key) => (
            <div key={key} class="setting slider">
              <div>
                <strong>{t(MIX_LABEL[key])}</strong>
              </div>
              <input
                type="range"
                min={0}
                max={100}
                value={settings.audio[key]}
                aria-label={t(MIX_LABEL[key])}
                data-testid={`audio-${key}`}
                onInput={(e) =>
                  onChange({ ...settings, audio: { ...settings.audio, [key]: Number(e.currentTarget.value) } })
                }
              />
              <output>{settings.audio[key]}%</output>
            </div>
          ))}

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.quality')}</strong>
              <small>{t('mmo.settings.qualityHint')}</small>
            </div>
            <div class="chips">
              {GRAPHICS_QUALITIES.map((q) => (
                <button
                  key={q}
                  type="button"
                  class={`chip ${settings.graphics === q ? 'on' : ''}`}
                  onClick={() => onChange({ ...settings, graphics: q })}
                >
                  {t(QUALITY_LABEL[q])}
                </button>
              ))}
            </div>
          </div>

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.fps')}</strong>
              <small>{t('mmo.settings.fpsHint')}</small>
            </div>
            <div class="chips">
              {FRAME_RATES.map((f) => (
                <button
                  key={f}
                  type="button"
                  class={`chip ${settings.frameRate === f ? 'on' : ''}`}
                  aria-pressed={settings.frameRate === f}
                  data-testid={`fps-${f}`}
                  onClick={() => onChange({ ...settings, frameRate: f })}
                >
                  {t(FPS_LABEL[f])}
                </button>
              ))}
            </div>
          </div>

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.darkNights')}</strong>
              <small>{t('mmo.settings.darkNightsHint')}</small>
            </div>
            <div class="chips">
              {[true, false].map((on) => (
                <button
                  key={String(on)}
                  type="button"
                  class={`chip ${settings.darkNights === on ? 'on' : ''}`}
                  aria-pressed={settings.darkNights === on}
                  data-testid={on ? 'dark-nights-on' : 'dark-nights-off'}
                  onClick={() => onChange({ ...settings, darkNights: on })}
                >
                  {t(on ? 'mmo.settings.darkNightsOn' : 'mmo.settings.darkNightsOff')}
                </button>
              ))}
            </div>
          </div>

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.healthBars')}</strong>
              <small>{t('mmo.settings.healthBarsHint')}</small>
            </div>
            <div class="chips">
              {[true, false].map((on) => (
                <button
                  key={String(on)}
                  type="button"
                  class={`chip ${settings.healthBars === on ? 'on' : ''}`}
                  aria-pressed={settings.healthBars === on}
                  data-testid={on ? 'health-bars-on' : 'health-bars-off'}
                  onClick={() => onChange({ ...settings, healthBars: on })}
                >
                  {t(on ? 'mmo.settings.healthBarsOn' : 'mmo.settings.healthBarsOff')}
                </button>
              ))}
            </div>
          </div>

          {canFullscreen() && (
            <div class="setting choice">
              <div>
                <strong>{t('mmo.settings.fullscreen')}</strong>
                <small>{t('mmo.settings.fullscreenHint')}</small>
              </div>
              <div class="chips">
                {[true, false].map((on) => (
                  <button
                    key={String(on)}
                    type="button"
                    class={`chip ${fullscreenOn.value === on ? 'on' : ''}`}
                    aria-pressed={fullscreenOn.value === on}
                    data-testid={on ? 'fullscreen-on' : 'fullscreen-off'}
                    onClick={() => {
                      // The click is the gesture the browser asks for; fullscreenchange saves the choice.
                      setFullscreen(on);
                      onChange({ ...settings, fullscreen: on });
                    }}
                  >
                    {t(on ? 'mmo.settings.fullscreenOn' : 'mmo.settings.fullscreenOff')}
                  </button>
                ))}
              </div>
            </div>
          )}

          <div class="setting keys">
            <div>
              <strong>{t('mmo.settings.keys')}</strong>
            </div>
            <KeyList />
          </div>
        </div>
      </div>
    </div>
  );
}
