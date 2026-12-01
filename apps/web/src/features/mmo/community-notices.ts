// The community group in chat (client-made lines): one welcome whisper per session, then a System line now and then.

/** First System reminder after entering the game, then every `REMIND_EVERY_MS` of play. */
export const REMIND_FIRST_MS = 10 * 60_000;
export const REMIND_EVERY_MS = 30 * 60_000;

/** `enter()` is called on every zone bind: only the first call welcomes and starts the one timer. */
export class CommunityNotices {
  private started = false;
  private timer = 0;

  private readonly welcome: () => void;
  private readonly remind: () => void;

  constructor(welcome: () => void, remind: () => void) {
    this.welcome = welcome;
    this.remind = remind;
  }

  enter(): void {
    if (this.started) return;
    this.started = true;
    this.welcome();
    this.timer = window.setTimeout(() => this.fire(), REMIND_FIRST_MS);
  }

  stop(): void {
    window.clearTimeout(this.timer);
    this.started = true; // a stopped session never restarts
  }

  private fire(): void {
    this.remind();
    this.timer = window.setTimeout(() => this.fire(), REMIND_EVERY_MS);
  }
}
