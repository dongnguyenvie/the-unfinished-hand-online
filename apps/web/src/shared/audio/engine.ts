// The page's one sound engine over the vendored synth (docs/audio.md): the AudioContext is made on the first user
// gesture, the tab going hidden mutes it, and a 120 ms timer schedules music and ambience (nothing runs per frame).
// The owner writes the listener and the place into `state` in place.
import { parseAudio, type AudioSettings } from './mix';
import { TITLE_SCAPE } from './scapes';
import { GAME_SOUNDS, SKILLS } from './sounds';
import { createAudio, type AudioApi, type AudioGame, type SoundPayload } from './vendor/audio';

/** The synth schedules 500 ms ahead and updates at most every 100 ms. */
const TIMER_MS = 120;
const GESTURES = ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown'] as const;

/**
 * Hears of every `play`: the voices it started, 0 when dropped, -1 when nothing could sound. `skill` is the payload's
 * content key when the sound is `skill`.
 */
export type AudioTap = (name: string, voices: number, skill?: string) => void;

export class GameAudio {
  /** What the synth reads. Write the fields in place. */
  readonly state: AudioGame = {
    listener: { x: 0, z: 0, yaw: 0 },
    world: null,
    env: { night: 0 },
    hour: 12,
    scape: TITLE_SCAPE,
    paused: false,
    dead: false,
  };
  /** The debug kit's ear. */
  tap: AudioTap | null = null;

  private readonly synth: AudioApi = createAudio(this.state, {
    sounds: GAME_SOUNDS,
    skills: SKILLS,
  });
  private settings: AudioSettings = parseAudio(null);
  private installed = false;
  private timer = 0;

  /** Listens for the first gesture (which starts the sound) and for the tab hiding. Safe to call again. */
  install(): void {
    if (this.installed) return;
    this.installed = true;
    // Capture, so a handler that stops the event does not keep the sound locked.
    for (const type of GESTURES) addEventListener(type, this.unlock, { capture: true, passive: true });
    document.addEventListener('visibilitychange', this.onVisibility);
    this.setMix(this.settings);
  }

  setMix(settings: AudioSettings): void {
    this.settings = settings;
    this.synth.setMix({
      master: settings.master / 100,
      music: settings.music / 100,
      sfx: settings.sfx / 100,
      ambience: settings.ambience / 100,
      ui: settings.ui / 100,
      muted: settings.muted,
    });
  }

  get mix(): Readonly<AudioSettings> {
    return this.settings;
  }

  /** Plays the sound of event `name`. Before the first gesture, while muted or hidden, it is silently dropped. */
  play(name: string, payload?: SoundPayload): void {
    const voices = this.synth.trigger(name, payload);
    if (this.tap) this.tap(name, voices, name === 'skill' ? (payload?.id as string | undefined) : undefined);
  }

  /** `locked` until the first gesture, then the AudioContext's state. */
  status(): AudioContextState | 'locked' {
    return this.synth.kit?.ctx.state ?? 'locked';
  }

  /** The node everything mixes into, for the debug kit's level meter. */
  output(): AudioNode | null {
    return this.synth.kit?.master ?? null;
  }

  private readonly unlock = (): void => {
    this.synth.boot();
    if (!this.timer && this.synth.kit) this.timer = window.setInterval(this.synth.tick, TIMER_MS);
  };

  private readonly onVisibility = (): void => {
    this.synth.remix(0.3);
    if (!document.hidden) this.synth.wake();
  };
}

export const gameAudio = new GameAudio();
