// Pencil-styled Settings panel (account, language, sound, graphics quality, frame rate, dark nights, the camera view,
// fullscreen, the keys) used from the title and Esc menu.
import { MIX_KEYS, type MixKey } from '../../shared/audio/mix';
import { FACEBOOK_GROUP_URL } from '../../shared/community';
import { canFullscreen, fullscreenOn, setFullscreen } from '../../shared/fullscreen';
import { LANG_NAMES, LANGS, lang, t, type Lang, type MessageKey } from '../../shared/i18n';
import { hud } from '../world/hud-store';
import { glyph } from '../world/icons';
import { cameraView, setCameraView } from './camera-view';
import { installed, openInstallGuide } from './install-guide';
import { KeyList } from './key-list';
import { LABEL_MODES, type LabelMode } from './drop-visibility';
import { HuntRows } from './hunt-settings-panel';
import { LOOT_SHOWS, lootSettings, setLootSettings, type LootShow } from './loot-filter';
import { osOf, perfReportsOn, setPerfReports } from './perf-report';
import {
  CAMERA_PRESETS,
  FRAME_RATES,
  GRAPHICS_QUALITIES,
  HERO_STYLES,
  SKILL_BUTTON_COUNTS,
  type BigButtonChoice,
  type CameraPreset,
  type FrameRate,
  type GraphicsQuality,
  type HeroStyle,
  type MmoSettings,
  type SkillButtonCount,
} from './mmo-settings';
import { setTouchSettings, touchMode, touchSettings } from './touch-mode';
import { activeBigSlot } from './touch-ui';

const QUALITY_LABEL = {
  auto: 'mmo.settings.qualityAuto',
  high: 'mmo.settings.qualityHigh',
  medium: 'mmo.settings.qualityMedium',
  low: 'mmo.settings.qualityLow',
} as const satisfies Record<GraphicsQuality, string>;

const HERO_LABEL = {
  new: 'mmo.settings.heroNew',
  classic: 'mmo.settings.heroClassic',
} as const satisfies Record<HeroStyle, string>;

/** Windows players get the graphics hint of issue 169: hardware acceleration, the fast GPU, Low on a weak machine. */
const ON_WINDOWS = osOf(navigator.userAgent, navigator.maxTouchPoints || 0) === 'windows';

const FPS_LABEL = {
  30: 'mmo.settings.fps30',
  60: 'mmo.settings.fps60',
  0: 'mmo.settings.fpsUnlimited',
} as const satisfies Record<FrameRate, string>;

const LOOT_SHOW_LABEL = {
  all: 'mmo.settings.loot.all',
  magic: 'mmo.settings.loot.magic',
  rare: 'mmo.settings.loot.rare',
} as const satisfies Record<LootShow, MessageKey>;

const LABEL_MODE_LABEL = {
  auto: 'mmo.settings.loot.auto',
  always: 'mmo.settings.loot.always',
  hold: 'mmo.settings.loot.hold',
} as const satisfies Record<LabelMode, MessageKey>;

const CAMERA_LABEL = {
  default: 'mmo.settings.camera.default',
  top: 'mmo.settings.camera.top',
  free: 'mmo.settings.camera.free',
} as const satisfies Record<CameraPreset, string>;

/**
 * The camera view, its north-up lock and the minimap's north up (camera-view.ts, client.md §9.7): in the touch section in touch mode, with the
 * other settings otherwise; each input keeps its own (`mmo.touch.v1`, `mmo.camera.v1`). `id` prefixes the test ids.
 */
function CameraRows({ id }: { id: string }) {
  const now = cameraView.value;
  return (
    <>
      <div class="setting choice">
        <div>
          <strong>{t('mmo.settings.camera.view')}</strong>
          <small>{t('mmo.settings.camera.viewHint')}</small>
        </div>
        <div class="chips">
          {CAMERA_PRESETS.map((p) => (
            <button
              key={p}
              type="button"
              class={`chip ${now.preset === p ? 'on' : ''}`}
              aria-pressed={now.preset === p}
              data-testid={`${id}-view-${p}`}
              onClick={() => setCameraView({ ...cameraView.peek(), preset: p })}
            >
              {t(CAMERA_LABEL[p])}
            </button>
          ))}
        </div>
      </div>
      <div class="setting choice">
        <div>
          <strong>{t('mmo.settings.camera.lock')}</strong>
          <small>{t('mmo.settings.camera.lockHint')}</small>
        </div>
        <div class="chips">
          {[true, false].map((on) => (
            <button
              key={String(on)}
              type="button"
              class={`chip ${now.lockYaw === on ? 'on' : ''}`}
              aria-pressed={now.lockYaw === on}
              data-testid={`${id}-lock-${on ? 'on' : 'off'}`}
              onClick={() => setCameraView({ ...cameraView.peek(), lockYaw: on })}
            >
              {t(on ? 'mmo.settings.camera.on' : 'mmo.settings.camera.off')}
            </button>
          ))}
        </div>
      </div>
      <div class="setting choice">
        <div>
          <strong>{t('mmo.settings.camera.mapNorth')}</strong>
          <small>{t('mmo.settings.camera.mapNorthHint')}</small>
        </div>
        <div class="chips">
          {[true, false].map((on) => (
            <button
              key={String(on)}
              type="button"
              class={`chip ${now.mapNorth === on ? 'on' : ''}`}
              aria-pressed={now.mapNorth === on}
              data-testid={`${id}-map-north-${on ? 'on' : 'off'}`}
              onClick={() => setCameraView({ ...cameraView.peek(), mapNorth: on })}
            >
              {t(on ? 'mmo.settings.camera.on' : 'mmo.settings.camera.off')}
            </button>
          ))}
        </div>
      </div>
    </>
  );
}

/** The loot filter (loot-filter.ts, client.md §10.4): per device, like the touch settings. */
function LootRows() {
  const now = lootSettings.value;
  return (
    <>
      <div class="setting choice" data-testid="loot-labels">
        <div>
          <strong>{t('mmo.settings.loot.labels')}</strong>
          <small>{t('mmo.settings.loot.labelsHint')}</small>
          {touchMode.value && <small>{t('mmo.settings.loot.labelsTouchHint')}</small>}
        </div>
        <div class="chips">
          {LABEL_MODES.map((mode) => (
            <button
              key={mode}
              type="button"
              class={`chip ${now.labels === mode ? 'on' : ''}`}
              aria-pressed={now.labels === mode}
              data-testid={`loot-labels-${mode}`}
              onClick={() => setLootSettings({ ...lootSettings.peek(), labels: mode })}
            >
              {t(LABEL_MODE_LABEL[mode])}
            </button>
          ))}
        </div>
      </div>
      <div class="setting choice" data-testid="loot-settings">
        <div>
          <strong>{t('mmo.settings.loot.show')}</strong>
          <small>{t('mmo.settings.loot.showHint')}</small>
          <small data-testid="loot-auto-hint">{t('mmo.settings.loot.autoHint')}</small>
        </div>
        <div class="chips">
          {LOOT_SHOWS.map((show) => (
            <button
              key={show}
              type="button"
              class={`chip ${now.show === show ? 'on' : ''}`}
              aria-pressed={now.show === show}
              data-testid={`loot-show-${show}`}
              onClick={() => setLootSettings({ ...lootSettings.peek(), show })}
            >
              {t(LOOT_SHOW_LABEL[show])}
            </button>
          ))}
        </div>
      </div>
      <div class="setting choice">
        <div>
          <strong>{t('mmo.settings.loot.usable')}</strong>
          <small>{t('mmo.settings.loot.usableHint')}</small>
        </div>
        <div class="chips">
          {[true, false].map((on) => (
            <button
              key={String(on)}
              type="button"
              class={`chip ${now.markUsable === on ? 'on' : ''}`}
              aria-pressed={now.markUsable === on}
              data-testid={`loot-usable-${on ? 'on' : 'off'}`}
              onClick={() => setLootSettings({ ...lootSettings.peek(), markUsable: on })}
            >
              {t(on ? 'mmo.settings.loot.on' : 'mmo.settings.loot.off')}
            </button>
          ))}
        </div>
      </div>
    </>
  );
}

const MIX_LABEL = {
  master: 'mmo.settings.volume.master',
  music: 'mmo.settings.volume.music',
  sfx: 'mmo.settings.volume.sfx',
  ambience: 'mmo.settings.volume.ambience',
  ui: 'mmo.settings.volume.ui',
} as const satisfies Record<MixKey, string>;

/**
 * The touch-screen section (client.md §9.5), shown in touch mode only: per-device switches kept apart from the account
 * settings (mmo-settings.ts `TouchSettings`). A new switch is one more row here.
 */
const TOUCH_ROWS = [
  { key: 'compactHud', name: 'mmo.settings.touch.compactHud', hint: 'mmo.settings.touch.compactHudHint' },
  { key: 'hideFrame', name: 'mmo.settings.touch.hideFrame', hint: 'mmo.settings.touch.hideFrameHint' },
] as const satisfies readonly {
  key: 'compactHud' | 'hideFrame';
  name: MessageKey;
  hint: MessageKey;
}[];

const ATTACK_SVG = glyph('sword', '#d64634', 'i-attack');

/** Preview positions (right, bottom in `--u` units) matching mmo.css / ui.css for each skill button count. */
const PREVIEW_POS: Record<SkillButtonCount, readonly [number, number][]> = {
  3: [
    [31.4, 9.5],
    [24, 24.2],
    [8.6, 30],
  ],
  4: [
    [31.5, 7.5],
    [27.2, 20.7],
    [15.95, 28.9],
    [2.05, 28.9],
  ],
  5: [
    [31.5, 7.5],
    [27.2, 20.7],
    [15.95, 28.9],
    [2.05, 28.9],
    [16.5, 44],
  ],
};

function ClusterPreview({ count, big }: { count: SkillButtonCount; big: BigButtonChoice }) {
  const slots = hud.slots.value;
  const bigSlot = activeBigSlot(big, count);
  const bigEntry = bigSlot >= 0 ? slots[bigSlot] : null;
  return (
    <div class="touch-cluster-preview" data-testid="touch-cluster-preview" aria-label={t('mmo.settings.touch.preview')}>
      <span
        class={`pv-slot pv-act ${bigEntry ? 'is-skill' : 'is-attack'}`}
        title={bigEntry ? bigEntry.title : t('mmo.settings.touch.attackChip')}
        dangerouslySetInnerHTML={{ __html: bigEntry ? bigEntry.icon : ATTACK_SVG }}
      />
      {PREVIEW_POS[count].map(([r, b], idx) => {
        const slot = idx + 1;
        const isAtk = bigSlot === slot;
        const entry = !isAtk ? slots[slot] : null;
        return (
          <span
            key={slot}
            class={`pv-slot ${isAtk ? 'is-attack' : 'is-skill'}`}
            style={{ right: `${r * 2.1}px`, bottom: `${b * 2.1}px` }}
            title={isAtk ? t('mmo.settings.touch.attackChip') : (entry?.title ?? String(slot + 1))}
          >
            {isAtk ? (
              <i aria-hidden="true" dangerouslySetInnerHTML={{ __html: ATTACK_SVG }} />
            ) : entry && !entry.locked ? (
              <i aria-hidden="true" dangerouslySetInnerHTML={{ __html: entry.icon }} />
            ) : (
              <b>{slot + 1}</b>
            )}
          </span>
        );
      })}
    </div>
  );
}

function TouchSection() {
  const now = touchSettings.value;
  const slots = hud.slots.value;
  const isDefault = now.skillButtons === 5 && now.bigButton === 'attack';
  return (
    <>
      <div class="setting mmo-settings-group" data-testid="touch-settings">
        <div>
          <strong>{t('mmo.settings.touch.title')}</strong>
          <small>{t('mmo.settings.touch.hint')}</small>
        </div>
      </div>
      {TOUCH_ROWS.map((row) => (
        <div key={row.key} class="setting choice">
          <div>
            <strong>{t(row.name)}</strong>
            <small>{t(row.hint)}</small>
          </div>
          <div class="chips">
            {[true, false].map((on) => (
              <button
                key={String(on)}
                type="button"
                class={`chip ${now[row.key] === on ? 'on' : ''}`}
                aria-pressed={now[row.key] === on}
                data-testid={`touch-${row.key}-${on ? 'on' : 'off'}`}
                onClick={() => setTouchSettings({ ...touchSettings.peek(), [row.key]: on })}
              >
                {t(on ? 'mmo.settings.touch.on' : 'mmo.settings.touch.off')}
              </button>
            ))}
          </div>
        </div>
      ))}
      <div class="setting choice">
        <div>
          <strong>{t('mmo.settings.touch.skillButtons')}</strong>
          <small>{t('mmo.settings.touch.skillButtonsHint')}</small>
        </div>
        <div class="chips">
          {SKILL_BUTTON_COUNTS.map((n) => (
            <button
              key={n}
              type="button"
              class={`chip ${now.skillButtons === n ? 'on' : ''}`}
              aria-pressed={now.skillButtons === n}
              data-testid={`touch-skillButtons-${n}`}
              onClick={() => setTouchSettings({ ...touchSettings.peek(), skillButtons: n })}
            >
              {n}
            </button>
          ))}
        </div>
      </div>
      <div class="setting choice">
        <div>
          <strong>{t('mmo.settings.touch.bigButton')}</strong>
          <small>{t('mmo.settings.touch.bigButtonHint')}</small>
        </div>
        <div class="chips">
          <button
            type="button"
            class={`chip ${now.bigButton === 'attack' ? 'on' : ''}`}
            aria-pressed={now.bigButton === 'attack'}
            data-testid="touch-bigButton-attack"
            onClick={() => setTouchSettings({ ...touchSettings.peek(), bigButton: 'attack' })}
          >
            {t('mmo.settings.touch.attackChip')}
          </button>
          {Array.from({ length: now.skillButtons }, (_, idx) => {
            const slot = idx + 1;
            const entry = slots[slot];
            const active = now.bigButton === slot;
            return (
              <button
                key={slot}
                type="button"
                class={`chip touch-big-chip ${active ? 'on' : ''} ${entry?.locked ? 'dim' : ''}`}
                aria-pressed={active}
                title={entry && !entry.locked ? entry.title : String(slot + 1)}
                data-testid={`touch-bigButton-${slot}`}
                onClick={() => setTouchSettings({ ...touchSettings.peek(), bigButton: slot as BigButtonChoice })}
              >
                {entry && !entry.locked && <i aria-hidden="true" dangerouslySetInnerHTML={{ __html: entry.icon }} />}
                <span>{slot + 1}</span>
              </button>
            );
          })}
        </div>
      </div>
      <div class="setting choice touch-preview-row">
        <div>
          <strong>{t('mmo.settings.touch.preview')}</strong>
          <button
            type="button"
            class="btn small"
            disabled={isDefault}
            data-testid="touch-reset-defaults"
            onClick={() => setTouchSettings({ ...touchSettings.peek(), skillButtons: 5, bigButton: 'attack' })}
          >
            {t('mmo.settings.touch.reset')}
          </button>
        </div>
        <ClusterPreview count={now.skillButtons} big={now.bigButton} />
      </div>
      <CameraRows id="touch-camera" />
      {!installed() && (
        <div class="setting">
          <div>
            <strong>{t('install.open')}</strong>
            <small>{t('install.openHint')}</small>
          </div>
          <button type="button" class="btn small" data-testid="touch-install-guide" onClick={openInstallGuide}>
            {t('install.openButton')}
          </button>
        </div>
      )}
    </>
  );
}

export interface SettingsPanelProps {
  settings: MmoSettings;
  /** Graphics Low is drawn whatever the setting says (PencilView.onDroppedToLow). */
  onlyLow: boolean;
  /** The Hero style setting is shown: the figures are drawn as meshes here (not on iPhones and iPads for now). */
  heroStyles: boolean;
  onChange(next: MmoSettings): void;
  onChangeLang(next: Lang): void;
  /** Opens the Account panel; absent while signed out. */
  onOpenAccount?: () => void;
  onClose(): void;
}

export function SettingsPanel(props: SettingsPanelProps) {
  const { settings, onlyLow, heroStyles, onChange, onChangeLang, onOpenAccount, onClose } = props;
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
          {touchMode.value && <TouchSection />}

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
              {onlyLow && <small data-testid="quality-only-low">{t('mmo.settings.qualityOnlyLow')}</small>}
              {ON_WINDOWS && <small data-testid="quality-windows">{t('mmo.settings.qualityWindows')}</small>}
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

          {heroStyles && (
            <div class="setting choice">
              <div>
                <strong>{t('mmo.settings.hero')}</strong>
                <small>{t('mmo.settings.heroHint')}</small>
              </div>
              <div class="chips">
                {HERO_STYLES.map((h) => (
                  <button
                    key={h}
                    type="button"
                    class={`chip ${settings.heroStyle === h ? 'on' : ''}`}
                    aria-pressed={settings.heroStyle === h}
                    data-testid={`hero-style-${h}`}
                    onClick={() => onChange({ ...settings, heroStyle: h })}
                  >
                    {t(HERO_LABEL[h])}
                  </button>
                ))}
              </div>
            </div>
          )}

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.impactMotion')}</strong>
              <small>{t('mmo.settings.impactMotionHint')}</small>
            </div>
            <div class="chips">
              {[true, false].map((on) => (
                <button
                  key={String(on)}
                  type="button"
                  class={`chip ${settings.impactMotion === on ? 'on' : ''}`}
                  aria-pressed={settings.impactMotion === on}
                  data-testid={on ? 'impact-motion-on' : 'impact-motion-off'}
                  onClick={() => onChange({ ...settings, impactMotion: on })}
                >
                  {t(on ? 'mmo.settings.impactMotionOn' : 'mmo.settings.impactMotionOff')}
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

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.scraperTaunts')}</strong>
              <small>{t('mmo.settings.scraperTauntsHint')}</small>
            </div>
            <div class="chips">
              {[true, false].map((on) => (
                <button
                  key={String(on)}
                  type="button"
                  class={`chip ${settings.hideScraperTaunts === on ? 'on' : ''}`}
                  aria-pressed={settings.hideScraperTaunts === on}
                  data-testid={on ? 'scraper-taunts-on' : 'scraper-taunts-off'}
                  onClick={() => onChange({ ...settings, hideScraperTaunts: on })}
                >
                  {t(on ? 'mmo.settings.scraperTauntsOn' : 'mmo.settings.scraperTauntsOff')}
                </button>
              ))}
            </div>
          </div>

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.newsToasts')}</strong>
              <small>{t('mmo.settings.newsToastsHint')}</small>
            </div>
            <div class="chips">
              {[true, false].map((on) => (
                <button
                  key={String(on)}
                  type="button"
                  class={`chip ${settings.newsToasts === on ? 'on' : ''}`}
                  aria-pressed={settings.newsToasts === on}
                  data-testid={on ? 'news-toasts-on' : 'news-toasts-off'}
                  onClick={() => onChange({ ...settings, newsToasts: on })}
                >
                  {t(on ? 'mmo.settings.newsToastsOn' : 'mmo.settings.newsToastsOff')}
                </button>
              ))}
            </div>
          </div>

          <LootRows />

          <HuntRows />

          {!touchMode.value && <CameraRows id="camera" />}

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

          <div class="setting choice">
            <div>
              <strong>{t('mmo.settings.perfReports')}</strong>
              <small>{t('mmo.settings.perfReportsHint')}</small>
            </div>
            <div class="chips">
              {[true, false].map((on) => (
                <button
                  key={String(on)}
                  type="button"
                  class={`chip ${perfReportsOn.value === on ? 'on' : ''}`}
                  aria-pressed={perfReportsOn.value === on}
                  data-testid={on ? 'perf-reports-on' : 'perf-reports-off'}
                  onClick={() => setPerfReports(on)}
                >
                  {t(on ? 'mmo.settings.perfReportsOn' : 'mmo.settings.perfReportsOff')}
                </button>
              ))}
            </div>
          </div>

          <div class="setting">
            <div>
              <strong>{t('community.title')}</strong>
              <small>{t('community.hint')}</small>
            </div>
            <a
              class="btn small"
              href={FACEBOOK_GROUP_URL}
              target="_blank"
              rel="noopener noreferrer"
              data-testid="community-link"
            >
              {t('community.open')}
            </a>
          </div>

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
