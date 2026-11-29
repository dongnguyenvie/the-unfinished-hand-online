// Per-device and per-account settings (audio volume, graphics quality; language is in shared/i18n + /me/locale).

/** The Graphics setting (PencilView.setGraphics): 'auto' adapts the resolution to the frame time. */
export type GraphicsQuality = 'auto' | 'high' | 'medium' | 'low';
export const GRAPHICS_QUALITIES: readonly GraphicsQuality[] = ['auto', 'high', 'medium', 'low'];

export interface MmoSettings {
  audioVolume: number;
  graphics: GraphicsQuality;
}

const DEVICE_SETTINGS_KEY = 'mmo.settings.v1';
const ACCOUNT_SETTINGS_PREFIX = 'mmo.settings.acct.';

const DEFAULT_SETTINGS: MmoSettings = {
  audioVolume: 80,
  graphics: 'auto',
};

function parseSettings(raw: string | null): MmoSettings | null {
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as Partial<MmoSettings> & { quality?: unknown };
    const audioVolume =
      typeof parsed.audioVolume === 'number' && Number.isFinite(parsed.audioVolume)
        ? Math.max(0, Math.min(100, Math.round(parsed.audioVolume)))
        : DEFAULT_SETTINGS.audioVolume;
    const graphics = readGraphics(parsed.graphics, parsed.quality);
    return { audioVolume, graphics };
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
