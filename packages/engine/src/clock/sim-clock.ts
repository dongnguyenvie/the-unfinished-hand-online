// Maps main-thread time to a fractional sim tick to render (§8.5). All math in f64 (deviation 13).
import { CTRL } from '../shared/sab-layout';

const SEQLOCK_TRIES = 4;
/**
 * A worker's timer wakes a few ms late and the net clock moves the epoch by up to 2 ms, so the frame of a tick is there
 * a little after the tick was due. Drawing this much later keeps one on both sides; without it the hero stood for a
 * frame and then took a double step, about one frame in 16 on a 120 ms link (docs/performance.md "The own hero").
 */
const PUBLISH_MARGIN_MS = 10;
/**
 * How far past the newest frame the picture goes on when the next one is late, along the newest step (ticks). A phone's
 * worker wakes later than the margin now and then; the picture then stood and leapt. A hero that runs on is drawn
 * where the late tick puts it; one that stops or turns in that tick is put right by it.
 */
const MAX_AHEAD = 1.5;
/**
 * When the clock moves (a held tick, a new epoch) or a frame was later than `MAX_AHEAD`, the picture goes on from where
 * it was and takes the difference out slowly: this much of the time while it is ahead, and while it is behind.
 */
const SLOW_DOWN = 0.15;
const SPEED_UP = 0.25;
/**
 * Farther behind than about 2 ticks it goes faster, by the ticks past the first over this many: the frames it draws are
 * soon gone (the ring holds 4), and it leaps to the oldest one left.
 */
const CATCH_UP = 3;
/**
 * A picture ahead by more than this (ticks) goes back at once. One that is behind by more than `MAX_OFF`, or a page that
 * drew nothing for `MAX_GAP_MS`, starts afresh.
 */
const MAX_AHEAD_OFF = 2;
const MAX_OFF = 10;
const MAX_GAP_MS = 250;

export class SimClock {
  private readonly offsetMs: number;
  private readonly ticksPerMs: number;
  private epochMs = 0;
  private epochTick = 0;
  private hasEpoch = false;
  /** EPOCH_SEQ of the last epoch read from a control block; 0 = never published. */
  private seq = 0;
  /** What `drawTick` gave last, and when. */
  private drawn = 0;
  private drawnMs = -Infinity;

  /**
   * `offsetMs` turns main time into the sim host's time: `mainTimeOrigin - hostTimeOrigin`
   * (0 in tier D). A worker starts after the page, so its clock reads less at the same instant.
   */
  constructor(offsetMs: number, tickHz: number) {
    this.offsetMs = offsetMs;
    this.ticksPerMs = tickHz / 1000;
  }

  setEpoch(epochMs: number, epochTick: number): void {
    this.epochMs = epochMs;
    this.epochTick = epochTick;
    this.hasEpoch = true;
  }

  /** Seqlock read of EPOCH_MS / EPOCH_TICK: retries while EPOCH_SEQ is odd or changed (max 4). */
  readEpochFrom(ctrl: Int32Array, ctrlF64: Float64Array): boolean {
    for (let i = 0; i < SEQLOCK_TRIES; i++) {
      const s1 = Atomics.load(ctrl, CTRL.EPOCH_SEQ);
      if ((s1 & 1) !== 0 || s1 === 0) continue;
      const ms = ctrlF64[CTRL.EPOCH_MS_F64] as number;
      const tick = Atomics.load(ctrl, CTRL.EPOCH_TICK) >>> 0;
      if (Atomics.load(ctrl, CTRL.EPOCH_SEQ) !== s1) continue;
      this.setEpoch(ms, tick);
      this.seq = s1;
      return true;
    }
    return false;
  }

  /** Re-reads the epoch only when the host published a new one (one Atomics.load otherwise). */
  syncFrom(ctrl: Int32Array, ctrlF64: Float64Array): void {
    if (Atomics.load(ctrl, CTRL.EPOCH_SEQ) !== this.seq) this.readEpochFrom(ctrl, ctrlF64);
  }

  /**
   * Fractional sim tick to render: one tick and `PUBLISH_MARGIN_MS` behind the newest due tick, so there is a frame
   * on both sides. +Infinity (always the newest frame) until an epoch is known.
   */
  renderTick(nowMs: number): number {
    if (!this.hasEpoch) return Infinity;
    return (nowMs - PUBLISH_MARGIN_MS + this.offsetMs - this.epochMs) * this.ticksPerMs + this.epochTick - 1;
  }

  /**
   * The tick to draw at `nowMs` when there are frames from `oldest` to `newest`: `renderTick`, without its jumps. Called
   * once a drawn frame, it goes on evenly from the last one.
   */
  drawTick(nowMs: number, oldest: number, newest: number): number {
    const due = this.renderTick(nowMs);
    if (due === Infinity) return due;
    const gap = nowMs - this.drawnMs;
    let at = due;
    if (gap >= 0 && gap < MAX_GAP_MS) {
      const step = gap * this.ticksPerMs;
      const off = this.drawn + step - due;
      if (off > 0 && off <= MAX_AHEAD_OFF) at = due + Math.max(0, off - step * SLOW_DOWN);
      else if (off < 0 && off >= -MAX_OFF) {
        const faster = Math.max(SPEED_UP, (-off - 1) / CATCH_UP);
        at = Math.min(due, Math.max(oldest, due + off + step * faster));
      }
    }
    if (at > newest + MAX_AHEAD) at = newest + MAX_AHEAD;
    this.drawn = at;
    this.drawnMs = nowMs;
    return at;
  }
}
