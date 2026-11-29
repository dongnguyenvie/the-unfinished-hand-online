// The sound settings as the page stores them: percentages and a mute. No browser or audio imports.

export const MIX_KEYS = ['master', 'music', 'sfx', 'ambience', 'ui'] as const;
export type MixKey = (typeof MIX_KEYS)[number];

export type AudioSettings = Record<MixKey, number> & { muted: boolean };

export const DEFAULT_AUDIO: Readonly<AudioSettings> = {
  master: 80,
  music: 100,
  sfx: 100,
  ambience: 100,
  ui: 100,
  muted: false,
};

const percent = (v: unknown, fallback: number): number =>
  typeof v === 'number' && Number.isFinite(v) ? Math.max(0, Math.min(100, Math.round(v))) : fallback;

/**
 * Reads stored settings, a field at a time. Settings saved before there was sound have one `audioVolume`
 * (`legacyMaster`) instead.
 */
export function parseAudio(v: unknown, legacyMaster?: unknown): AudioSettings {
  const from = (typeof v === 'object' && v !== null ? v : {}) as Partial<Record<MixKey | 'muted', unknown>>;
  const out: AudioSettings = { ...DEFAULT_AUDIO };
  out.master = percent(from.master, percent(legacyMaster, DEFAULT_AUDIO.master));
  for (const key of MIX_KEYS) if (key !== 'master') out[key] = percent(from[key], DEFAULT_AUDIO[key]);
  out.muted = from.muted === true;
  return out;
}
