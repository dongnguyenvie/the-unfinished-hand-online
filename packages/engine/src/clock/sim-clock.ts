// Maps main-thread time to a fractional sim tick to render (§8.5). All math in f64 (deviation 13).
import { CTRL } from '../shared/sab-layout';

const SEQLOCK_TRIES = 4;
/**
 * A worker's timer wakes a few ms late and the net clock moves the epoch by up to 2 ms, so the frame of a tick is there
 * a little after the tick was due. Drawing this much later keeps one on both sides; without it the hero stood for a
 * frame and then took a double step, about one frame in 16 on a 120 ms link (docs/performance.md "The own hero").
 */
const PUBLISH_MARGIN_MS = 10;

export class SimClock {
  private readonly offsetMs: number;
  private readonly ticksPerMs: number;
  private epochMs = 0;
  private epochTick = 0;
  private hasEpoch = false;
  /** EPOCH_SEQ of the last epoch read from a control block; 0 = never published. */
  private seq = 0;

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
}
