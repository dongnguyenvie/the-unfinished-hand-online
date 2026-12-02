// The page's one sound engine over the vendored synth (docs/audio.md): the AudioContext is made on the first user
// gesture, the tab going hidden mutes it, and a 120 ms timer schedules music and ambience (nothing runs per frame).
// A hidden tab or the mute suspends the AudioContext once the fade is out, so the audio thread (the reverb, the music
// and ambience voices) stops working for silence (docs/performance.md "Heat").
// iOS can hand back a context that says `running` with a clock that stands still, or whose `resume` never settles, so
// the same timer also watches the clock and repairs the sound (`beat`): suspend and resume, then a new context.
// The owner writes the listener and the place into `state` in place.
import { parseAudio, type AudioSettings } from './mix';
import { TITLE_SCAPE } from './scapes';
import { GAME_SOUNDS, SKILLS } from './sounds';
import { createAudio, type AudioApi, type AudioGame, type SoundPayload } from './vendor/audio';

/** The synth schedules 500 ms ahead and updates at most every 100 ms. */
const TIMER_MS = 120;
/** The master fades out over 0.3 s (`remix`), then the context suspends. */
const SUSPEND_MS = 400;
/** Away this long and still `running`: the page was frozen before it could suspend (iOS). */
const FROZEN_MS = 2000;
/** Timer ticks the clock may stand still while `running`, and the ticks a resume may take, before a repair. */
const STILL_TICKS = 4;
const RESUME_TICKS = 12;
/** Ticks between the suspend and the resume of a repair (the WebKit reports that work wait about 0.2 s). */
const PAUSE_TICKS = 2;
/** New contexts made per return to the page: past that the fault is not ours to fix. */
const MAX_REBUILDS = 3;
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
  /** Whether sound was wanted when the context was last told to sleep or wake. */
  private awake = false;
  /** A `suspend` that has not settled: the state may still read `running`. */
  private suspending = false;
  private hiddenAt = 0;
  /** The system took the sound away: cycle the context once it runs, it may be silent although its clock moves. */
  private suspect = false;
  /**
   * The repair: `watch` (healthy, or still hoping) → `pause` (suspended on purpose) → `cycled` (resumed again) → `ask`
   * (nothing more to try without a gesture). Any tick with a moving clock goes back to `watch`.
   */
  private step: 'watch' | 'pause' | 'cycled' | 'ask' = 'watch';
  /** Ticks in this step without a moving clock. */
  private still = 0;
  private clock = -1;
  /** The clock stands still: a sound started now would pile up and play in one burst later. */
  private frozen = false;
  /** A gesture has asked for `resume` since the clock last moved. */
  private tapped = false;
  private rebuilds = 0;

  /** Listens for the first gesture (which starts the sound) and for the tab hiding. Safe to call again. */
  install(): void {
    if (this.installed) return;
    this.installed = true;
    claimSession();
    // Capture, so a handler that stops the event does not keep the sound locked. The listeners stay for good: while
    // the context runs, a gesture costs a few checks; after an iOS interruption the next one resumes or replaces it.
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
    const voices = this.frozen ? -1 : this.synth.trigger(name, payload);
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

  private wanted(): boolean {
    return !document.hidden && !this.settings.muted;
  }

  /**
   * Runs inside an activating gesture. The first one makes the context (`boot`); every later one retries `resume`
   * while the context is not running (iOS refuses it outside a gesture at times, and `interrupted` after a call, Siri,
   * the app switcher or a screen lock may need one), and replaces a context that no repair revived.
   */
  private readonly unlock = (): void => {
    const live = this.synth.kit?.ctx;
    if (!live) {
      this.synth.boot();
      this.start();
      return;
    }
    // Muted with the context made: a gesture must not wake it (setMix does on unmute). Paused: `beat` resumes it.
    if (this.settings.muted || this.step === 'pause') return;
    const done = live.state === 'running' || live.state === 'closed';
    if (this.step === 'ask' && (done || this.tapped) && this.rebuilds < MAX_REBUILDS) {
      this.rebuilds++;
      live.removeEventListener('statechange', this.onState);
      claimSession();
      this.synth.reboot();
      this.start();
      return;
    }
    if (done) return;
    startSilence(live);
    this.tapped = true;
    if (this.step === 'ask') this.enter('cycled');
    this.apply();
  };

  /** A context was just made, in a gesture. */
  private start(): void {
    this.suspending = false;
    this.suspect = false;
    this.frozen = false;
    this.clock = -1;
    this.enter('watch');
    const ctx = this.synth.kit?.ctx;
    if (!ctx) return;
    this.tapped = true;
    if (!this.timer) this.timer = window.setInterval(this.beat, TIMER_MS);
    ctx.addEventListener('statechange', this.onState);
    if (ctx.state !== 'running') startSilence(ctx);
    // Resumes when visible and not muted; otherwise sleeps.
    this.apply();
  }

  /**
   * The timer: music and ambience, then the check that the context's clock moves. Healthy, that is a few comparisons.
   * Not, it goes up the steps once and then waits for a gesture or a return; hidden or muted it repairs nothing.
   */
  private readonly beat = (): void => {
    this.synth.tick();
    const ctx = this.synth.kit?.ctx;
    if (!ctx) return;
    const wanted = this.wanted();
    // The page was shown or hidden without an event.
    if (wanted !== this.awake) this.onVisibility();
    if (!wanted) return;
    if (this.step === 'pause') {
      if (++this.still < PAUSE_TICKS) return;
      this.enter('cycled');
      ctx.resume().catch(() => {});
      return;
    }
    const running = ctx.state === 'running';
    const moves = running && ctx.currentTime !== this.clock;
    this.clock = ctx.currentTime;
    if (moves) {
      this.enter('watch');
      this.frozen = false;
      this.tapped = false;
      if (this.suspect) this.cycle(ctx);
      return;
    }
    if (++this.still > 1) this.frozen = true;
    if (this.step === 'ask' || this.still < (running ? STILL_TICKS : RESUME_TICKS)) return;
    if (this.step === 'watch') this.cycle(ctx);
    else this.enter('ask');
  };

  private enter(step: GameAudio['step']): void {
    this.step = step;
    this.still = 0;
  }

  /** iOS: `interrupted` (call, Siri, app switcher, lock) and a `suspended` we did not ask for. */
  private readonly onState = (): void => {
    const ctx = this.synth.kit?.ctx;
    if (!ctx) return;
    const state: string = ctx.state;
    if (state === 'interrupted') this.suspect = true;
    if (!this.wanted()) {
      // A resume that came through after the page was hidden or muted.
      if (state === 'running' && !this.suspendTimer && !this.suspending) this.sleepOrWake();
      return;
    }
    // May be refused outside a gesture; `unlock` then retries on the next one.
    if (state !== 'running' && this.step !== 'pause') this.wake(ctx);
  };

  private readonly onVisibility = (): void => {
    if (document.hidden) {
      if (!this.hiddenAt) this.hiddenAt = Date.now();
    } else {
      const away = this.hiddenAt ? Date.now() - this.hiddenAt : 0;
      this.hiddenAt = 0;
      if (away > FROZEN_MS && this.synth.kit?.ctx.state === 'running') this.suspect = true;
      // A return is a new try: the steps and the rebuilds count from the start.
      this.rebuilds = 0;
      this.tapped = false;
      if (this.step === 'ask') this.enter('watch');
      if (!this.settings.muted) claimSession();
    }
    this.apply();
  };

  private apply(): void {
    this.synth.remix(0.3);
    this.sleepOrWake();
  }

  /** Nothing can sound (hidden or muted): suspend after the fade. Otherwise resume. */
  private sleepOrWake(): void {
    window.clearTimeout(this.suspendTimer);
    this.suspendTimer = 0;
    this.awake = this.wanted();
    const ctx = this.synth.kit?.ctx;
    if (!ctx) return;
    if (this.awake) {
      // Paused for a repair: `beat` resumes it.
      if (this.step === 'pause') return;
      if (this.suspect && ctx.state === 'running') this.cycle(ctx);
      else this.wake(ctx);
      return;
    }
    this.enter('watch');
    this.frozen = false;
    this.suspendTimer = window.setTimeout(() => {
      this.suspendTimer = 0;
      // `interrupted` too: suspended by us, it comes back by a plain `resume`.
      if (!this.wanted() && ctx.state !== 'suspended') this.suspend(ctx);
    }, SUSPEND_MS);
  }

  /** The repair that needs no gesture: suspend now, `beat` resumes a moment later. */
  private cycle(ctx: AudioContext): void {
    this.suspect = false;
    this.enter('pause');
    this.suspend(ctx);
  }

  /** While a suspend is under way the state still reads `running`: the resume must be asked for all the same. */
  private wake(ctx: AudioContext): void {
    if (ctx.state !== 'closed' && (ctx.state !== 'running' || this.suspending)) ctx.resume().catch(() => {});
  }

  private suspend(ctx: AudioContext): void {
    if (ctx.state === 'closed') return;
    this.suspending = true;
    const settled = (slept: boolean): void => {
      if (ctx !== this.synth.kit?.ctx) return;
      this.suspending = false;
      if (slept) this.suspect = false;
      // It settled late, after the page came back: the last wanted state wins.
      if (this.wanted() && this.step !== 'pause') this.wake(ctx);
    };
    ctx.suspend().then(
      () => settled(true),
      () => settled(false),
    );
  }
}

/**
 * Safari 16.4+: play like media (the ring/silent switch does not mute it). Nowhere else it does anything. Asked again
 * on every return, in case the system dropped it.
 */
function claimSession(): void {
  try {
    const session = (navigator as Navigator & { audioSession?: { type: string } }).audioSession;
    if (session) session.type = 'playback';
  } catch {
    // A refused value leaves the default.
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
