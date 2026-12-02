// The typed boundary of the vendored audio.js (docs/audio.md).

/** A land's colour for the music and ambience. The first six fields are the reference's `BIOME_SOUND`. */
export interface Scape {
  /** Semitones the key moves from D. */
  shift: number;
  violin: number;
  /** Longer rests between piano phrases. */
  space: number;
  wind: number;
  birds: number;
  crickets: number;
  /** Piano note density, 1 when absent. */
  density?: number;
  /** Music level, 1 when absent. */
  gain?: number;
  /** A mood that overrides the hour. `battle` starts at once. */
  mood?: 'deep' | 'battle';
  /** A drum pulse, 0 when absent. */
  drums?: number;
  /** Water drops underground, 0 when absent. */
  drips?: number;
  /** A low rumble, 0 when absent. */
  rumble?: number;
  /** Scales the sound of water nearby, 1 when absent. */
  water?: number;
}

export const BIOME_SOUND: Readonly<Record<'meadow' | 'grove' | 'pinewood' | 'amberwood' | 'shore' | 'highland', Scape>>;

/** What the synth reads of the game, every tick (10 Hz). The owner writes the fields in place. */
export interface AudioGame {
  /** Where the sound is heard from: the camera's focus and yaw, world (x, z). */
  listener: { x: number; z: number; yaw: number };
  world: { waterDepth(x: number, z: number): number } | null;
  env: { night: number };
  hour: number;
  scape: Scape | null;
  paused: boolean;
  dead: boolean;
}

export type Bus = 'sfx' | 'chime' | 'music' | 'amb' | 'air' | 'ui' | 'pad';

export interface Note {
  bus?: Bus;
  /** Seconds after the sound starts. */
  at?: number;
  when?: number;
  freq?: number;
  to?: number;
  glide?: number;
  attack?: number;
  hold?: number;
  decay?: number;
  gain?: number;
  pan?: number;
}

export interface ToneNote extends Note {
  type?: OscillatorType;
  wave?: PeriodicWave;
  detune?: number;
  cutoff?: number;
  cutoffTo?: number;
  vibrato?: { rate: number; depth: number; delay?: number };
}

export interface NoiseNote extends Note {
  filter?: BiquadFilterType;
  q?: number;
}

/** The instruments a sound is written with. */
export interface Kit {
  readonly ctx: AudioContext;
  readonly master: GainNode;
  tone(o: ToneNote): void;
  noise(o: NoiseNote): void;
  bell(freq: number, o?: { bus?: Bus; at?: number; gain?: number; decay?: number }): void;
  piano(
    freq: number,
    o?: { bus?: Bus; at?: number; when?: number; gain?: number; ring?: number; strings?: number },
  ): void;
  /** The frequency of a pentatonic step in the land's key, folded up to `floor` (a MIDI note). */
  key(step: number, floor?: number): number;
}

/** What a sound may be told. `at`, `gain` and `delay` work for every sound. */
export interface SoundPayload {
  /** Where it happens: quieter and panned from the listener. Absent for the player's own sounds. */
  at?: { x: number; z: number } | null;
  gain?: number;
  /** Seconds from now. */
  delay?: number;
  [field: string]: unknown;
}

export type SoundFn<P = SoundPayload> = (k: Kit, payload: P) => void;

export interface Mix {
  master: number;
  music: number;
  sfx: number;
  ambience: number;
  ui: number;
  muted: boolean;
}

export interface AudioApi {
  /** Creates the AudioContext on the first call; resumes it after. Call from a user gesture. */
  boot(): void;
  /** Closes the AudioContext and starts over on a new one, with the same mix. Call from a user gesture. */
  reboot(): void;
  wake(): void;
  /** Schedules music and ambience a little ahead. Safe to call often. */
  tick(): void;
  /** Voices started; 0 when dropped (a repeat too soon, out of earshot), -1 when nothing can sound. */
  trigger(name: string, payload?: object): number;
  /** Each level 0..1. */
  setMix(mix: Mix): void;
  /** Re-applies the master level, e.g. when the tab is hidden or shown. */
  remix(seconds?: number): void;
  readonly kit: Kit | null;
}

export function createAudio(
  game: AudioGame,
  extra?: {
    sounds?: Record<string, SoundFn<never>>;
    behaviors?: Record<string, (k: Kit, element: string) => void>;
    skills?: Record<string, (k: Kit) => void>;
  },
): AudioApi;
