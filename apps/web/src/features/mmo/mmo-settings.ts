// Per-device and per-account settings (audio volume, graphics quality; language is in shared/i18n + /me/locale).

export type GraphicsQuality = 'high' | 'lite';

export interface MmoSettings {
  audioVolume: number;
  quality: GraphicsQuality;
}

const DEVICE_SETTINGS_KEY = 'mmo.settings.v1';
const ACCOUNT_SETTINGS_PREFIX = 'mmo.settings.acct.';

const DEFAULT_SETTINGS: MmoSettings = {
  audioVolume: 80,
  quality: 'high',
};

function parseSettings(raw: string | null): MmoSettings | null {
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as Partial<MmoSettings>;
    const audioVolume =
      typeof parsed.audioVolume === 'number' && Number.isFinite(parsed.audioVolume)
        ? Math.max(0, Math.min(100, Math.round(parsed.audioVolume)))
        : DEFAULT_SETTINGS.audioVolume;
    const quality: GraphicsQuality = parsed.quality === 'lite' ? 'lite' : 'high';
    return { audioVolume, quality };
  } catch {
    return null;
  }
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
