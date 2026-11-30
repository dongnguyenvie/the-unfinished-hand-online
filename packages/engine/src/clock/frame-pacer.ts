// Frame-rate cap for rAF loops (docs/specs/client.md §8.6, docs/performance.md "Heat"): draws on the display's rAF
// ticks that fall nearest a steady `1000 / fps` cadence, skipping the others. No allocation.

/** Ignored as a display period: a hidden tab, a debugger pause or a long task, not the refresh rate. */
const PERIOD_MAX_MS = 100;
/**
 * A cap whose interval is a whole number of display ticks, give or take this many, draws every that many ticks,
 * counted, instead of following the clock (issue 169): a 60 cap on a panel at 60.05 or 61 Hz, or a 30 cap at 59.94 Hz,
 * would drift against the ticks and now and then skip one more, a 33 ms frame among 16.7 ms ones (or 50 among 33).
 */
const WHOLE_TICKS = 0.1;

export class FramePacer {
  private intervalMs = 0;
  private next = -1;
  private last = -1;
  /** EMA of the rAF interval: the display's refresh period (16.7 ms at 60 Hz, 8.3 at 120 Hz). */
  private periodMs = 1000 / 60;
  /** Ticks since the last drawn one, for a cap of whole ticks. */
  private ticks = 0;

  /** `fps <= 0`: every rAF tick is drawn. */
  constructor(fps = 0) {
    this.setFps(fps);
  }

  setFps(fps: number): void {
    const iv = fps > 0 ? 1000 / fps : 0;
    if (iv !== this.intervalMs) {
      this.intervalMs = iv;
      this.next = -1;
    }
  }

  get fps(): number {
    return this.intervalMs > 0 ? 1000 / this.intervalMs : 0;
  }

  /** The display's refresh period seen so far (ms). */
  get displayPeriodMs(): number {
    return this.periodMs;
  }

  /**
   * True when the rAF tick at `now` should draw. A cap of a whole number of display ticks (60 on 60 Hz, 60 on 120 Hz,
   * 30 on 60 Hz, within `WHOLE_TICKS`) draws every that many ticks; a cap at or above the display's rate draws every
   * tick. Otherwise it follows a steady clock with half a display period of slack: a 60 cap on 144 Hz draws every 2nd
   * or 3rd tick (13.9 and 20.8 ms, 60 a second), on 75 Hz skips one tick in five. A frame
   * late by more than a whole interval (a hitch, the tab coming back) restarts the cadence, with no burst to catch up.
   */
  due(now: number): boolean {
    const last = this.last;
    this.last = now;
    if (last >= 0) {
      const d = now - last;
      if (d > 0 && d < PERIOD_MAX_MS) this.periodMs += (d - this.periodMs) * 0.1;
    }
    const iv = this.intervalMs;
    if (iv <= 0) return true;
    const ratio = iv / this.periodMs;
    const k = Math.round(ratio);
    if (k <= 1 ? ratio < 1 + WHOLE_TICKS : Math.abs(ratio - k) < WHOLE_TICKS) {
      // Whole ticks (or a cap at or above the display's rate): every k-th tick, the first one at once.
      this.next = -1;
      if (++this.ticks < k && last >= 0 && now - last < PERIOD_MAX_MS) return false;
      this.ticks = 0;
      return true;
    }
    this.ticks = 0;
    const next = this.next;
    if (next >= 0 && now < next - this.periodMs * 0.5) return false;
    this.next = next < 0 || now - next > iv ? now + iv : next + iv;
    return true;
  }

  /** Forget the cadence (the next tick draws), e.g. when the page is shown again. */
  reset(): void {
    this.next = -1;
    this.last = -1;
    this.ticks = 0;
  }
}
