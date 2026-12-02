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
/**
 * The events iOS WebKit counts as a user activation. `pointerdown` and `touchstart` are not: an AudioContext made or
 * resumed there stays suspended on iOS, so they are not listened to.
 */
const GESTURES = ['pointerup', 'touchend', 'click', 'keydown'] as const;
/** The events that say the page is back (a home-screen app is resumed without a `visibilitychange` at times). */
const RETURNS = ['pageshow', 'focus'] as const;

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
  private stateBound = false;

  /** Listens for the first gesture (which starts the sound) and for the tab hiding. Safe to call again. */
  install(): void {
    if (this.installed) return;
    this.installed = true;
    // Safari 16.4+: play like media (the ring/silent switch does not mute it). Nowhere else it does anything.
    try {
      const session = (navigator as Navigator & { audioSession?: { type: string } }).audioSession;
      if (session) session.type = 'playback';
    } catch {
      // A refused value leaves the default.
    }
    // Capture, so a handler that stops the event does not keep the sound locked. The listeners stay for good: while
    // the context runs, a gesture costs one state check; after an iOS interruption the next one resumes it.
    for (const type of GESTURES) addEventListener(type, this.unlock, { capture: true, passive: true });
    for (const type of RETURNS) addEventListener(type, this.onVisibility);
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

  /**
   * Runs inside an activating gesture. The first one makes the context (`boot`); every later one retries `resume`
   * while the context is not running (iOS refuses it outside a gesture, and `interrupted` after a call, Siri, the app
   * switcher or a screen lock needs one).
   */
  private readonly unlock = (): void => {
    const live = this.synth.kit;
    if (live) {
      const state: string = live.ctx.state;
      // Running or closed: nothing to do. Muted with the context made: a gesture must not wake it (setMix does on unmute).
      if (state === 'running' || state === 'closed' || this.settings.muted) return;
    }
    this.synth.boot();
    const kit = this.synth.kit;
    if (!kit) return;
    if (!this.timer) this.timer = window.setInterval(this.synth.tick, TIMER_MS);
    if (!this.stateBound) {
      this.stateBound = true;
      kit.ctx.addEventListener('statechange', this.onState);
    }
    if (kit.ctx.state !== 'running') startSilence(kit.ctx);
    // Resumes when visible and not muted (also clears a suspend the launch may have scheduled); otherwise sleeps.
    this.onVisibility();
  };

  /** iOS only: `interrupted` (call, Siri, app switcher, lock) and a `suspended` we did not ask for. */
  private readonly onState = (): void => {
    const kit = this.synth.kit;
    if (!kit || document.hidden || this.settings.muted) return;
    const state: string = kit.ctx.state;
    // May be refused outside a gesture; `unlock` then retries on the next one.
    if (state === 'interrupted' || state === 'suspended') this.synth.wake();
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

/**
 * Some iOS versions only unlock Web Audio once a sound has started inside the gesture: one silent sample, started now.
 */
function startSilence(ctx: AudioContext): void {
  try {
    const source = ctx.createBufferSource();
    source.buffer = ctx.createBuffer(1, 1, ctx.sampleRate);
    source.connect(ctx.destination);
    source.start(0);
  } catch {
    // The context is closed or the browser refuses: nothing to unlock.
  }
}

export const gameAudio = new GameAudio();
