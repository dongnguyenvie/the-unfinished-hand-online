// The "entering zone" state of a zone change (client.md §12.3): what the loading overlay shows, and when. It is shown at
// once when the zone has figures to build (on ANGLE D3D11 their first draws hold the page for up to a second each, so the
// overlay must be on the screen before them), else only when the change takes longer than `SHOW_AFTER_MS` (a slow ticket
// or room, a slow network): a quick change keeps its plain fade through paper.
import { signal } from '@preact/signals';

export interface ZoneLoadingState {
  title: string;
  /** The share done, 0 to 1. */
  share: number;
}

const SHOW_AFTER_MS = 400;
/** Frames waited after showing, for the browser to put the overlay on the screen. */
const PAINT_FRAMES = 3;

export const nextFrame = (): Promise<void> => new Promise((r) => requestAnimationFrame(() => r()));

export class ZoneLoading {
  /** What the overlay shows; null: no overlay. */
  readonly state = signal<ZoneLoadingState | null>(null);
  private now: ZoneLoadingState | null = null;
  private timer = 0;
  private begun = 0;

  /** Which load this is: a new number at every `begin`, so a finished one never ends the next. */
  get load(): number {
    return this.begun;
  }

  /** A zone change starts (or the one under way starts over). An overlay already up stays up. */
  begin(title: string): void {
    window.clearTimeout(this.timer);
    this.begun++;
    this.now = { title, share: 0 };
    if (this.state.peek()) this.state.value = this.now;
    else this.timer = window.setTimeout(() => (this.state.value = this.now), SHOW_AFTER_MS);
  }

  /** Puts the overlay up now and resolves once it should be on the screen. Nothing between `end` and `begin`. */
  async show(): Promise<void> {
    if (!this.now || this.state.peek()) return;
    window.clearTimeout(this.timer);
    this.state.value = this.now;
    for (let i = 0; i < PAINT_FRAMES; i++) await nextFrame();
  }

  /** The new zone is in view: an overlay not up yet stays down, rather than flash over it. One that is up stays. */
  holdBack(): void {
    window.clearTimeout(this.timer);
  }

  /** The zone's name once the ticket tells it. */
  title(title: string): void {
    this.update(title, this.now?.share ?? 0);
  }

  /** The share done, 0 to 1; the bar never goes back. */
  progress(share: number): void {
    const now = this.now;
    if (now && share > now.share) this.update(now.title, Math.min(1, share));
  }

  /** The zone is on the screen, or the change is over some other way: the overlay goes. */
  end(): void {
    window.clearTimeout(this.timer);
    this.now = null;
    this.state.value = null;
  }

  private update(title: string, share: number): void {
    if (!this.now) return;
    this.now = { title, share };
    if (this.state.peek()) this.state.value = this.now;
  }
}
