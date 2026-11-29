// Frame-rate cap for rAF loops (docs/specs/client.md §8.6, docs/performance.md "Heat"): draws on the display's rAF
// ticks that fall nearest a steady `1000 / fps` cadence, skipping the others. No allocation.

/** Ignored as a display period: a hidden tab, a debugger pause or a long task, not the refresh rate. */
const PERIOD_MAX_MS = 100;

export class FramePacer {
  private intervalMs = 0;
  private next = -1;
  private last = -1;
  /** EMA of the rAF interval: the display's refresh period (16.7 ms at 60 Hz, 8.3 at 120 Hz). */
  private periodMs = 1000 / 60;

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
   * True when the rAF tick at `now` should draw. Half a display period of slack: a cap at the refresh rate (60 on a
   * 60 Hz screen) draws every tick though rAF times jitter, and a 60 cap on 120 Hz draws every other tick. A frame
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
    const next = this.next;
    if (next >= 0 && now < next - this.periodMs * 0.5) return false;
    this.next = next < 0 || now - next > iv ? now + iv : next + iv;
    return true;
  }

  /** Forget the cadence (the next tick draws), e.g. when the page is shown again. */
  reset(): void {
    this.next = -1;
    this.last = -1;
  }
}
