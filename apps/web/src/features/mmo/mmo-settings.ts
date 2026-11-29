// Per-device and per-account settings (sound, graphics quality, fullscreen; language is in shared/i18n + /me/locale).
import { DEFAULT_AUDIO, parseAudio, type AudioSettings } from '../../shared/audio/mix';

/** The Graphics setting (PencilView.setGraphics): 'auto' adapts the resolution to the frame time. */
export type GraphicsQuality = 'auto' | 'high' | 'medium' | 'low';
export const GRAPHICS_QUALITIES: readonly GraphicsQuality[] = ['auto', 'high', 'medium', 'low'];

export interface MmoSettings {
  audio: AudioSettings;
  graphics: GraphicsQuality;
  /**
   * Play fullscreen. A wish, not a state: browsers enter fullscreen only from a user gesture, so the game enters at the
   * first click or key after it starts (`armFullscreen`), and Esc leaving it turns the wish off.
   */
  fullscreen: boolean;
}

const DEVICE_SETTINGS_KEY = 'mmo.settings.v1';
const ACCOUNT_SETTINGS_PREFIX = 'mmo.settings.acct.';

const DEFAULT_SETTINGS: MmoSettings = {
  audio: { ...DEFAULT_AUDIO },
  graphics: 'auto',
  fullscreen: false,
};

function parseSettings(raw: string | null): MmoSettings | null {
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as {
      audio?: unknown;
      audioVolume?: unknown;
      graphics?: unknown;
      quality?: unknown;
      fullscreen?: unknown;
    };
    const audio = parseAudio(parsed.audio, parsed.audioVolume);
    const graphics = readGraphics(parsed.graphics, parsed.quality);
    return { audio, graphics, fullscreen: parsed.fullscreen === true };
  } catch {
    return null;
  }
}

/**
 * The stored Graphics setting. Settings saved before it have `quality` instead: 'lite' is now 'low', and 'high' (the
 * old default, which adapted the resolution) is 'auto'.
 */
function readGraphics(v: unknown, old: unknown): GraphicsQuality {
  if (GRAPHICS_QUALITIES.includes(v as GraphicsQuality)) return v as GraphicsQuality;
  return old === 'lite' ? 'low' : DEFAULT_SETTINGS.graphics;
}

export function loadSettings(userId?: string): MmoSettings {
  try {
    if (userId) {
      const acct = parseSettings(localStorage.getItem(`${ACCOUNT_SETTINGS_PREFIX}${userId}`));
      if (acct) return acct;
    }
    return parseSettings(localStorage.getItem(DEVICE_SETTINGS_KEY)) ?? { ...DEFAULT_SETTINGS };
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

export function saveSettings(s: MmoSettings, userId?: string): void {
  const json = JSON.stringify(s);
  try {
    localStorage.setItem(DEVICE_SETTINGS_KEY, json);
    if (userId) localStorage.setItem(`${ACCOUNT_SETTINGS_PREFIX}${userId}`, json);
  } catch {
    // Private mode
  }
}
