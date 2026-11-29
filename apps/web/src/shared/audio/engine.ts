// The page's one sound engine over the vendored synth (docs/audio.md): the AudioContext is made on the first user
// gesture, the tab going hidden mutes it, and a 120 ms timer schedules music and ambience (nothing runs per frame).
// A hidden tab or the mute suspends the AudioContext once the fade is out, so the audio thread (the reverb, the music
// and ambience voices) stops working for silence (docs/performance.md "Heat").
// The owner writes the listener and the place into `state` in place.
import { parseAudio, type AudioSettings } from './mix';
import { TITLE_SCAPE } from './scapes';
import { GAME_SOUNDS, SKILLS } from './sounds';
import { createAudio, type AudioApi, type AudioGame, type SoundPayload } from './vendor/audio';

/** The synth schedules 500 ms ahead and updates at most every 100 ms. */
const TIMER_MS = 120;
/** The master fades out over 0.3 s (`remix`), then the context suspends. */
const SUSPEND_MS = 400;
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
  private suspendTimer = 0;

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
    this.sleepOrWake();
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
    // Muted with the context made: a gesture must not wake it (setMix does on unmute).
    if (this.settings.muted && this.synth.kit) return;
    this.synth.boot();
    if (!this.timer && this.synth.kit) this.timer = window.setInterval(this.synth.tick, TIMER_MS);
    // A gesture resumes the context (`boot`); muted, it goes back to sleep.
    if (this.settings.muted) this.sleepOrWake();
  };

  private readonly onVisibility = (): void => {
    this.synth.remix(0.3);
    this.sleepOrWake();
  };

  /** Nothing can sound (hidden or muted): suspend after the fade. Otherwise resume. */
  private sleepOrWake(): void {
    window.clearTimeout(this.suspendTimer);
    this.suspendTimer = 0;
    const ctx = this.synth.kit?.ctx;
    if (!ctx) return;
    if (!document.hidden && !this.settings.muted) {
      this.synth.wake();
      return;
    }
    this.suspendTimer = window.setTimeout(() => {
      this.suspendTimer = 0;
      if ((document.hidden || this.settings.muted) && ctx.state === 'running') ctx.suspend().catch(() => {});
    }, SUSPEND_MS);
  }
}

export const gameAudio = new GameAudio();
