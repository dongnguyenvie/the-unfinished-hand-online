// Per-device and per-account settings (sound, graphics quality, frame rate, dark nights, fullscreen; language is in shared/i18n + /me/locale).
import { DEFAULT_AUDIO, parseAudio, type AudioSettings } from '../../shared/audio/mix';

/** The Graphics setting (PencilView.setGraphics): 'auto' adapts the resolution to the frame time. */
export type GraphicsQuality = 'auto' | 'high' | 'medium' | 'low';
export const GRAPHICS_QUALITIES: readonly GraphicsQuality[] = ['auto', 'high', 'medium', 'low'];

/**
 * The Frame rate setting: the most frames drawn a second (`Engine.setFrameRate`), 0 for every display refresh. 60
 * by default: a 120 Hz screen would otherwise draw twice the frames for the same game.
 */
export type FrameRate = 30 | 60 | 0;
export const FRAME_RATES: readonly FrameRate[] = [30, 60, 0];

export interface MmoSettings {
  audio: AudioSettings;
  graphics: GraphicsQuality;
  frameRate: FrameRate;
  /**
   * Play fullscreen. A wish, not a state: browsers enter fullscreen only from a user gesture, so the game enters at the
   * first click or key after it starts (`armFullscreen`), and Esc leaving it turns the wish off.
   */
  fullscreen: boolean;
  /** The full dark night outdoors (issue 106). Off by default: the drawn night stops at `READABLE_NIGHT`. */
  darkNights: boolean;
  /** A health bar over every hero, ours included, also at full HP (issue 110). On by default. */
  healthBars: boolean;
}

const DEVICE_SETTINGS_KEY = 'mmo.settings.v1';
const ACCOUNT_SETTINGS_PREFIX = 'mmo.settings.acct.';

const DEFAULT_SETTINGS: MmoSettings = {
  audio: { ...DEFAULT_AUDIO },
  graphics: 'auto',
  frameRate: 60,
  fullscreen: false,
  darkNights: false,
  healthBars: true,
};

function parseSettings(raw: string | null): MmoSettings | null {
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as {
      audio?: unknown;
      audioVolume?: unknown;
      graphics?: unknown;
      quality?: unknown;
      frameRate?: unknown;
      fullscreen?: unknown;
      darkNights?: unknown;
      healthBars?: unknown;
    };
    const audio = parseAudio(parsed.audio, parsed.audioVolume);
    const graphics = readGraphics(parsed.graphics, parsed.quality);
    const frameRate = FRAME_RATES.includes(parsed.frameRate as FrameRate)
      ? (parsed.frameRate as FrameRate)
      : DEFAULT_SETTINGS.frameRate;
    return {
      audio,
      graphics,
      frameRate,
      fullscreen: parsed.fullscreen === true,
      darkNights: parsed.darkNights === true,
      healthBars: parsed.healthBars !== false,
    };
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

/**
 * The touch-screen settings (client.md §9.5): per device, never per account and never sent to the server, so a phone
 * and a desktop on one account keep their own. They change nothing outside touch mode. A new one (a camera view, say)
 * is a field here, a default, a line in `parseTouch` and a row in the settings panel's `TOUCH_ROWS`.
 */
export interface TouchSettings {
  /** The compact phone HUD: a slim player strip, three icon buttons, the tracker as one line. On by default. */
  compactHud: boolean;
  /** No player frame at all; the hero's own health bar shows over its head instead. Off by default. */
  hideFrame: boolean;
}

const TOUCH_SETTINGS_KEY = 'mmo.touch.v1';
const DEFAULT_TOUCH: TouchSettings = { compactHud: true, hideFrame: false };

function parseTouch(raw: string | null): TouchSettings {
  if (!raw) return { ...DEFAULT_TOUCH };
  try {
    const p = JSON.parse(raw) as Partial<Record<keyof TouchSettings, unknown>>;
    return {
      compactHud: typeof p.compactHud === 'boolean' ? p.compactHud : DEFAULT_TOUCH.compactHud,
      hideFrame: typeof p.hideFrame === 'boolean' ? p.hideFrame : DEFAULT_TOUCH.hideFrame,
    };
  } catch {
    return { ...DEFAULT_TOUCH };
  }
}

export function loadTouchSettings(): TouchSettings {
  try {
    return parseTouch(localStorage.getItem(TOUCH_SETTINGS_KEY));
  } catch {
    return { ...DEFAULT_TOUCH };
  }
}

export function saveTouchSettings(s: TouchSettings): void {
  try {
    localStorage.setItem(TOUCH_SETTINGS_KEY, JSON.stringify(s));
  } catch {
    // Private mode
  }
}
