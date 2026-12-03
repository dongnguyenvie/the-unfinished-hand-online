// Frame-rate cap for rAF loops (docs/specs/client.md §8.6, docs/performance.md "Heat"): draws on the display's rAF
// ticks that fall nearest a steady `1000 / fps` cadence, skipping the others. No allocation.

/** Ignored as a display period: a hidden tab, a debugger pause or a long task, not the refresh rate. */
const PERIOD_MAX_MS = 100;
/**
 * A cap whose interval is a whole number of display refreshes, give or take this many, draws every that many refreshes
 * after the last drawn one, instead of following the clock (issue 169): a 60 cap on a panel at 60.05 or 61 Hz, or a 30
 * cap at 59.94 Hz, would drift against the refreshes and now and then skip one more, a 33 ms frame among 16.7 ms ones
 * (or 50 among 33).
 */
const WHOLE_TICKS = 0.1;
/** Of every this many rAF intervals, `SHORT_MIN` pairs well under two periods say that the period is shorter: `measure`. */
const SHORT_OF = 32;
const SHORT_MIN = 8;
/** The period's mean is taken over about this many rAF intervals (Safari rounds its times to 1 ms). */
const MEAN_OF = 60;

export class FramePacer {
  private intervalMs = 0;
  private next = -1;
  private last = -1;
  /** The last tick that drew, for a cap of whole refreshes. */
  private drawn = -1;
  /** The display's refresh period (16.7 ms at 60 Hz, 8.3 at 120 Hz), from the rAF intervals. */
  private periodMs = 1000 / 60;
  /** How many intervals `periodMs` is the mean of, up to `MEAN_OF`. */
  private meanOf = 16;
  /** The rAF interval before, how many were looked at, how many pairs were short, and the sum of their halves (ms). */
  private before = Infinity;
  private looked = 0;
  private short = 0;
  private shortMs = 0;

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
   * The display's period from one rAF interval. A drawn frame that keeps the page or the GPU busy past a refresh makes
   * rAF miss it: that interval is two periods, not a slower display. A period taken too long (a fast display that misses
   * a refresh after some drawn frames) shows in many pairs of short intervals. A short one alone means nothing: WebKit
   * gives the callback's own time, so 25 ms and then 8 are a late tick and one on time at 60 Hz. A period taken too short
   * (the display went from 120 to 60 Hz) is a whole part of the true one, which paces the same.
   */
  private measure(d: number): void {
    const two = d + this.before;
    this.before = d;
    if (two < this.periodMs * 1.5) {
      this.short++;
      this.shortMs += two / 2;
    }
    if (++this.looked >= SHORT_OF) {
      if (this.short >= SHORT_MIN) {
        this.periodMs = this.shortMs / this.short;
        this.meanOf = 16;
      }
      this.looked = 0;
      this.short = 0;
      this.shortMs = 0;
    }
    // None for a short one after a late one: the two together then count right.
    const refreshes = Math.round(d / this.periodMs);
    if (this.meanOf < MEAN_OF) this.meanOf++;
    this.periodMs += (d - refreshes * this.periodMs) / this.meanOf;
  }

  /**
   * True when the rAF tick at `now` should draw. A cap of a whole number of display refreshes (60 on 60 Hz, 60 on
   * 120 Hz, 30 on 60 Hz, within `WHOLE_TICKS`) draws once that many have gone by since the last drawn one, those that
   * rAF missed among them: counting the callbacks made each missed refresh cost one more (a 30 cap then drew a 50 ms
   * frame, docs/performance.md "Frame pacing on phones"). A cap at or above the display's rate draws every tick.
   * Otherwise it follows a steady clock with half a display period of slack: a 60 cap on 144 Hz draws every 2nd or 3rd
   * tick (13.9 and 20.8 ms, 60 a second), on 75 Hz skips one tick in five. A frame late by more than a whole interval
   * (a hitch, the tab coming back) restarts the cadence, with no burst to catch up.
   */
  due(now: number): boolean {
    const d = now - this.last;
    if (this.last >= 0 && d > 0 && d < PERIOD_MAX_MS) this.measure(d);
    this.last = now;
    const iv = this.intervalMs;
    if (iv <= 0) return true;
    const ratio = iv / this.periodMs;
    const k = Math.round(ratio);
    if (k <= 1 ? ratio < 1 + WHOLE_TICKS : Math.abs(ratio - k) < WHOLE_TICKS) {
      this.next = -1;
      // The k-th refresh after the last drawn one, or later when rAF missed it; the first tick at once.
      if (k > 1 && this.drawn >= 0 && now - this.drawn < (k - 0.5) * this.periodMs) return false;
      this.drawn = now;
      return true;
    }
    const next = this.next;
    if (next >= 0 && now < next - this.periodMs * 0.5) return false;
    this.next = next < 0 || now - next > iv ? now + iv : next + iv;
    this.drawn = now;
    return true;
  }

  /** Forget the cadence (the next tick draws), e.g. when the page is shown again. */
  reset(): void {
    this.next = -1;
    this.last = -1;
    this.drawn = -1;
    this.before = Infinity;
  }
}
