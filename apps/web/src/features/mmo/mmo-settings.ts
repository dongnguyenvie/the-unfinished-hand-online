// Per-device and per-account settings (sound, graphics quality, frame rate, dark nights, fullscreen; language is in shared/i18n + /me/locale).
import { DEFAULT_AUDIO, parseAudio, type AudioSettings } from '../../shared/audio/mix.ts';

/**
 * The Graphics setting (PencilView.setGraphics): 'auto' adapts the resolution to the frame time. 'low' by default on
 * every device (docs/decisions.md, "Graphics default Low"): the smoothest, and the coolest machine.
 */
export type GraphicsQuality = 'auto' | 'high' | 'medium' | 'low';
export const GRAPHICS_QUALITIES: readonly GraphicsQuality[] = ['auto', 'high', 'medium', 'low'];

/**
 * The Frame rate setting: the most frames drawn a second (`Engine.setFrameRate`), 0 for every display refresh. 60
 * by default: a 120 Hz screen would otherwise draw twice the frames for the same game.
 */
export type FrameRate = 30 | 60 | 0;
export const FRAME_RATES: readonly FrameRate[] = [30, 60, 0];

/**
 * The Hero style setting (docs/decisions.md "The heroes are modelled" and "The new strokes are on every figure"): how every
 * player's figure is drawn, at once, and with which pencil strokes everything is, from the next load. Shown where the
 * figures are drawn as meshes (mesh-figures.ts `meshFiguresOn`); elsewhere there are the old figures in the new strokes.
 */
export type HeroStyle = 'new' | 'classic';
export const HERO_STYLES: readonly HeroStyle[] = ['new', 'classic'];

export interface MmoSettings {
  audio: AudioSettings;
  graphics: GraphicsQuality;
  frameRate: FrameRate;
  /** New by default. The link's `?hero=old` or `?hero=new` (for support) goes before what is saved, and is saved with the next change. */
  heroStyle: HeroStyle;
  /**
   * Play fullscreen. A wish, not a state: browsers enter fullscreen only from a user gesture, so the game enters at the
   * first click or key after it starts (`armFullscreen`), and Esc leaving it turns the wish off.
   */
  fullscreen: boolean;
  /** The full dark night outdoors (issue 106). Off by default: the drawn night stops at `READABLE_NIGHT`. */
  darkNights: boolean;
  /** A health bar over every hero, ours included, also at full HP (issue 110). On by default. */
  healthBars: boolean;
  /**
   * Camera shake and hit pause (docs/content/skill-effects.md §4.3). On by default, off on a device that asks for
   * reduced motion and has no saved choice.
   */
  impactMotion: boolean;
  /**
   * Hide Scrapers' taunts (mmo.md §11.9): what a Scraper says nearby is left out of the chat and gets no bubble. Off
   * by default. The hunt warning is the client's own line, and always shows.
   */
  hideScraperTaunts: boolean;
  /**
   * Show short non-blocking banners for server news (boss kills and rare finds, mmo.md §11.1). On by default.
   * Turning it off keeps the lines in World chat.
   */
  newsToasts: boolean;
}

const DEVICE_SETTINGS_KEY = 'mmo.settings.v1';
/**
 * Written with every save: the default the stored Graphics was chosen under. A setting saved without it was saved
 * while 'auto' was the default, so its 'auto' is the old default, not a choice, and loads as 'low' (once: the next
 * save writes the mark, and a later Auto or High stays).
 */
const GRAPHICS_DEFAULT_MARK = 2;
const ACCOUNT_SETTINGS_PREFIX = 'mmo.settings.acct.';

const DEFAULT_SETTINGS: MmoSettings = {
  audio: { ...DEFAULT_AUDIO },
  graphics: 'low',
  frameRate: 60,
  heroStyle: 'new',
  fullscreen: false,
  darkNights: false,
  healthBars: true,
  impactMotion: true,
  hideScraperTaunts: false,
  newsToasts: true,
};

function reducedMotion(): boolean {
  return globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
}

function freshSettings(): MmoSettings {
  return { ...DEFAULT_SETTINGS, impactMotion: !reducedMotion() };
}

function parseSettings(raw: string | null): MmoSettings | null {
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as {
      audio?: unknown;
      audioVolume?: unknown;
      graphics?: unknown;
      graphicsDefault?: unknown;
      quality?: unknown;
      frameRate?: unknown;
      heroStyle?: unknown;
      fullscreen?: unknown;
      darkNights?: unknown;
      healthBars?: unknown;
      impactMotion?: unknown;
      hideScraperTaunts?: unknown;
      newsToasts?: unknown;
    };
    const audio = parseAudio(parsed.audio, parsed.audioVolume);
    const graphics = readGraphics(parsed.graphics, parsed.quality, parsed.graphicsDefault === GRAPHICS_DEFAULT_MARK);
    const frameRate = FRAME_RATES.includes(parsed.frameRate as FrameRate)
      ? (parsed.frameRate as FrameRate)
      : DEFAULT_SETTINGS.frameRate;
    return {
      audio,
      graphics,
      frameRate,
      heroStyle: parsed.heroStyle === 'classic' ? 'classic' : 'new',
      fullscreen: parsed.fullscreen === true,
      darkNights: parsed.darkNights === true,
      healthBars: parsed.healthBars !== false,
      impactMotion: typeof parsed.impactMotion === 'boolean' ? parsed.impactMotion : !reducedMotion(),
      hideScraperTaunts: parsed.hideScraperTaunts === true,
      newsToasts: parsed.newsToasts !== false,
    };
  } catch {
    return null;
  }
}

/**
 * The stored Graphics setting. Without the mark, 'auto' was the old default and is now 'low'. Settings saved before
 * Graphics have `quality` instead ('lite' or 'high', the old default): both are 'low' now.
 */
function readGraphics(v: unknown, old: unknown, marked: boolean): GraphicsQuality {
  if (!GRAPHICS_QUALITIES.includes(v as GraphicsQuality)) return old === 'lite' ? 'low' : DEFAULT_SETTINGS.graphics;
  return v === 'auto' && !marked ? 'low' : (v as GraphicsQuality);
}

/** The link's `?hero=old` (or `classic`) or `?hero=new`. */
function linkedHero(): HeroStyle | null {
  const asked = new URLSearchParams(globalThis.location?.search ?? '').get('hero');
  return asked === 'old' || asked === 'classic' ? 'classic' : asked === 'new' ? 'new' : null;
}

export function loadSettings(userId?: string): MmoSettings {
  const s = savedSettings(userId);
  s.heroStyle = linkedHero() ?? s.heroStyle;
  return s;
}

function savedSettings(userId?: string): MmoSettings {
  try {
    if (userId) {
      const acct = parseSettings(localStorage.getItem(`${ACCOUNT_SETTINGS_PREFIX}${userId}`));
      if (acct) return acct;
    }
    return parseSettings(localStorage.getItem(DEVICE_SETTINGS_KEY)) ?? freshSettings();
  } catch {
    return freshSettings();
  }
}

export function saveSettings(s: MmoSettings, userId?: string): void {
  const json = JSON.stringify({ ...s, graphicsDefault: GRAPHICS_DEFAULT_MARK });
  try {
    localStorage.setItem(DEVICE_SETTINGS_KEY, json);
    if (userId) localStorage.setItem(`${ACCOUNT_SETTINGS_PREFIX}${userId}`, json);
  } catch {
    // Private mode
  }
}

/**
 * The touch-screen settings (client.md §9.5): per device, never per account and never sent to the server, so a phone
 * and a desktop on one account keep their own. They change nothing outside touch mode. A new switch
 * is a field here, a default, a line in `parseTouch` and a row in the settings panel's `TOUCH_ROWS`.
 */
export type SkillButtonCount = 3 | 4 | 5;
export const SKILL_BUTTON_COUNTS: readonly SkillButtonCount[] = [3, 4, 5];
export type BigButtonChoice = 'attack' | 1 | 2 | 3 | 4 | 5;

export interface TouchSettings {
  /** The compact phone HUD: a slim player strip, three icon buttons, the tracker as one line. On by default. */
  compactHud: boolean;
  /** No player frame at all; the hero's own health bar shows over its head instead. Off by default. */
  hideFrame: boolean;
  /** The camera view in touch mode: Tự do, unlocked, by default (the owner's choice, as on the mouse and keys). */
  camera: CameraView;
  /** How many small skill buttons show around the big button (3, 4 or 5; default 5). */
  skillButtons: SkillButtonCount;
  /** What the big button casts: Attack (default) or a bar slot (1..5); that slot's small button becomes Attack. */
  bigButton: BigButtonChoice;
}

const TOUCH_SETTINGS_KEY = 'mmo.touch.v1';
const DEFAULT_TOUCH: TouchSettings = {
  compactHud: true,
  hideFrame: false,
  camera: { preset: 'free', lockYaw: false, mapNorth: true, zoom: { default: 0, top: 0, free: 0 }, tilt: 0 },
  skillButtons: 5,
  bigButton: 'attack',
};

function parseSkillButtons(v: unknown): SkillButtonCount {
  return v === 3 || v === 4 || v === 5 ? v : DEFAULT_TOUCH.skillButtons;
}

function parseBigButton(v: unknown): BigButtonChoice {
  if (v === 'attack') return 'attack';
  if (typeof v === 'number' && Number.isInteger(v) && v >= 1 && v <= 5) return v as BigButtonChoice;
  return DEFAULT_TOUCH.bigButton;
}

function parseTouch(raw: string | null): TouchSettings {
  if (!raw) return { ...DEFAULT_TOUCH, camera: copyView(DEFAULT_TOUCH.camera) };
  try {
    const p = JSON.parse(raw) as Partial<Record<keyof TouchSettings, unknown>>;
    return {
      compactHud: typeof p.compactHud === 'boolean' ? p.compactHud : DEFAULT_TOUCH.compactHud,
      hideFrame: typeof p.hideFrame === 'boolean' ? p.hideFrame : DEFAULT_TOUCH.hideFrame,
      camera: parseCameraView(p.camera, DEFAULT_TOUCH.camera),
      skillButtons: parseSkillButtons(p.skillButtons),
      bigButton: parseBigButton(p.bigButton),
    };
  } catch {
    return { ...DEFAULT_TOUCH, camera: copyView(DEFAULT_TOUCH.camera) };
  }
}

export function loadTouchSettings(): TouchSettings {
  try {
    return parseTouch(localStorage.getItem(TOUCH_SETTINGS_KEY));
  } catch {
    return parseTouch(null);
  }
}

export function saveTouchSettings(s: TouchSettings): void {
  try {
    localStorage.setItem(TOUCH_SETTINGS_KEY, JSON.stringify(s));
  } catch {
    // Private mode
  }
}

/**
 * The camera view (client.md §9.7): a preset, whether the view keeps north up, whether the minimap does, and the
 * zoom last left in each preset.
 * Per device and per input: touch mode keeps it in `mmo.touch.v1`, the mouse and keys in `mmo.camera.v1`, so a phone
 * and a desktop never change each other. Never per account, never sent.
 */
export type CameraPreset = 'default' | 'top' | 'free';
export const CAMERA_PRESETS: readonly CameraPreset[] = ['default', 'top', 'free'];

export interface CameraView {
  /** 'default': the usual view, a drag turns and tilts it; 'top': high above, a drag only turns it; 'free': as
   * 'default', and the tilt is kept too. */
  preset: CameraPreset;
  /** North up: a drag no longer turns the view (zoom, and the tilt where the preset has one, stay). */
  lockYaw: boolean;
  /** The minimap keeps north up, as the zone map; off: it turns with the camera, the view's way at the top. */
  mapNorth: boolean;
  /** The camera distance (m) last zoomed to in each preset; 0: the preset's own. */
  zoom: Record<CameraPreset, number>;
  /** The tilt (rad) last left in 'free'; 0: the preset's own. */
  tilt: number;
}

const CAMERA_KEY = 'mmo.camera.v1';
/**
 * The mouse-and-keys view: Tự do, unlocked, by default (docs/decisions.md 2026-11-30). A device that stored a view
 * keeps it: nothing is migrated.
 */
export const DEFAULT_CAMERA: CameraView = {
  preset: 'free',
  lockYaw: false,
  mapNorth: true,
  zoom: { default: 0, top: 0, free: 0 },
  tilt: 0,
};

function copyView(v: CameraView): CameraView {
  return { ...v, zoom: { ...v.zoom } };
}

const metres = (v: unknown): number => (typeof v === 'number' && Number.isFinite(v) && v > 0 && v < 100 ? v : 0);

function parseCameraView(raw: unknown, def: CameraView): CameraView {
  if (!raw || typeof raw !== 'object') return copyView(def);
  const p = raw as { preset?: unknown; lockYaw?: unknown; mapNorth?: unknown; zoom?: unknown; tilt?: unknown };
  const z = (p.zoom && typeof p.zoom === 'object' ? p.zoom : {}) as Partial<Record<CameraPreset, unknown>>;
  return {
    preset: CAMERA_PRESETS.includes(p.preset as CameraPreset) ? (p.preset as CameraPreset) : def.preset,
    lockYaw: typeof p.lockYaw === 'boolean' ? p.lockYaw : def.lockYaw,
    mapNorth: typeof p.mapNorth === 'boolean' ? p.mapNorth : def.mapNorth,
    zoom: { default: metres(z.default), top: metres(z.top), free: metres(z.free) },
    tilt: typeof p.tilt === 'number' && p.tilt >= 0.2 && p.tilt <= 1.35 ? p.tilt : 0,
  };
}

export function loadDesktopCamera(): CameraView {
  try {
    const raw = localStorage.getItem(CAMERA_KEY);
    return raw ? parseCameraView(JSON.parse(raw), DEFAULT_CAMERA) : copyView(DEFAULT_CAMERA);
  } catch {
    return copyView(DEFAULT_CAMERA);
  }
}

export function saveDesktopCamera(v: CameraView): void {
  try {
    localStorage.setItem(CAMERA_KEY, JSON.stringify(v));
  } catch {
    // Private mode
  }
}
