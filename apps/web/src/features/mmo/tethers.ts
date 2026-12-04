// The tethers this client knows of (docs/specs/mmo.md §15.14, issue #403): every line event 51 told of, ours and other
// players', from when it is laid until it is cut, its time is up, an end is dead or out of sight, or two of its
// renewals did not come. Each frame the lines that hold go to the renderer (`TetherLines`), and one cut before its
// time flicks back. No DOM: `test/tethers.test.ts`. Fixed arrays: an event and a frame allocate nothing.
import type { PencilEntity, TetherLines } from '@repo/renderer-three/pencil';

/** `ZoneEventKind::Tether`. */
export const ZEV_TETHER = 51;
/** `tether::rule::SHARE`: a line to a companion, drawn as the braid; the others hold a foe. */
const RULE_SHARE = 1;
/** `TETHER_FOE`, `TETHER_ALLY` of the renderer. */
const LOOK_FOE = 0;
const LOOK_ALLY = 1;
/** `tether::NO_END`: the ticks left of a line without an end. */
const NO_END = 0xffff;
const NO_WIRE = 0xffff;
/** The server tells a line again this often (`tether::RETELL_S`). */
const RETELL_S = 2;
/** One not told in two of those, and a little for the way here, is gone. */
const STALE_S = 2 * RETELL_S + 0.5;
/** An end out of sight this long takes its line along; its next renewal brings it back. */
const UNSEEN_S = 0.5;
/** A line cut this long or more before its time snapped; nearer than that it only ran out. */
const EARLY_S = 0.3;
/** Lines held at once: more than a client is told of in a crowd. */
export const MAX_TETHERS = 64;
/** What an event did to the book: nothing new, a line laid, one snapped before its time, one that ran out. */
export const TETHER_SAME = 0;
export const TETHER_LAID = 1;
export const TETHER_SNAPPED = 2;
export const TETHER_CUT = 3;
/** A generation not yet seen. */
const NEW = -1;

/** A line as the class layers read it (`ZoneTethers.read`). */
export interface TetherRow {
  holder: number;
  other: number;
  /** A line to a companion (the braid), not one that holds a foe. */
  ally: boolean;
  /** The stretch it snaps at, metres. */
  breakAt: number;
}

/** What the book draws with: the renderer's lines. */
export type TetherPen = Pick<TetherLines, 'begin' | 'line' | 'snap' | 'clear'>;

export class ZoneTethers {
  private readonly used = new Uint8Array(MAX_TETHERS);
  private readonly holder = new Uint16Array(MAX_TETHERS);
  /** Which of the holder's lines (0..4 its foes, 5 the shared one). */
  private readonly number = new Uint8Array(MAX_TETHERS);
  private readonly other = new Uint16Array(MAX_TETHERS);
  private readonly look = new Uint8Array(MAX_TETHERS);
  private readonly breakAt = new Float32Array(MAX_TETHERS);
  /** When it was last told, and when its time is up (seconds on the page's clock). */
  private readonly told = new Float64Array(MAX_TETHERS);
  private readonly ends = new Float64Array(MAX_TETHERS);
  private readonly unseen = new Float32Array(MAX_TETHERS);
  /** The generation of each end's slot when first seen: another one in it is another figure. */
  private readonly holderGen = new Int32Array(MAX_TETHERS);
  private readonly otherGen = new Int32Array(MAX_TETHERS);

  private readonly slots: readonly (PencilEntity | null)[];
  private readonly gens: ArrayLike<number>;
  private readonly pen: TetherPen;

  /** `slots` and `gens`: the figure in each wire slot and the slot's generation, as the page keeps them. */
  constructor(slots: readonly (PencilEntity | null)[], gens: ArrayLike<number>, pen: TetherPen) {
    this.slots = slots;
    this.gens = gens;
    this.pen = pen;
  }

  /** Lines known of, drawn or not. */
  get size(): number {
    let n = 0;
    for (let i = 0; i < MAX_TETHERS; i++) n += this.used[i] as number;
    return n;
  }

  /** Row `i` of `MAX_TETHERS` into `out`; false for an empty one. */
  read(i: number, out: TetherRow): boolean {
    if (!this.used[i]) return false;
    out.holder = this.holder[i] as number;
    out.other = this.other[i] as number;
    out.ally = this.look[i] === LOOK_ALLY;
    out.breakAt = this.breakAt[i] as number;
    return true;
  }

  /**
   * One `Tether` event: `actor` holds, `other` is the far end, `breakAt` the event's `a`, `value` the ticks left (0:
   * cut), the line's number, its rule and what the far end is. `own` is the hero's wire id, `now` the page's clock.
   * Returns what it did (`TETHER_*`); of a line that went, `read` no longer tells.
   */
  event(actor: number, other: number, breakAt: number, value: number, hz: number, now: number, own: number): number {
    const left = value & 0xffff;
    const number = (value >>> 16) & 7;
    const rule = (value >>> 19) & 3;
    let i = this.find(actor, number);
    if (left === 0) {
      if (i < 0) return TETHER_SAME;
      const early = (this.ends[i] as number) - now > EARLY_S;
      if (early) this.flick(i, own);
      this.used[i] = 0;
      return early ? TETHER_SNAPPED : TETHER_CUT;
    }
    if (actor === NO_WIRE || other === NO_WIRE) return TETHER_SAME;
    const laid = i < 0 || this.other[i] !== other;
    if (i < 0) {
      i = this.room();
      this.used[i] = 1;
      this.holder[i] = actor;
      this.number[i] = number;
      this.forget(i, other);
    } else if (this.other[i] !== other) {
      this.forget(i, other);
    }
    this.look[i] = rule === RULE_SHARE ? LOOK_ALLY : LOOK_FOE;
    this.breakAt[i] = breakAt;
    this.told[i] = now;
    this.ends[i] = left === NO_END ? Infinity : now + left / Math.max(1, hz);
    return laid ? TETHER_LAID : TETHER_SAME;
  }

  /** The figure with wire id `id` died or fell: its lines go quietly. */
  ended(id: number): void {
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (this.used[i] && (this.holder[i] === id || this.other[i] === id)) this.used[i] = 0;
    }
  }

  /** A new zone or a new socket: nothing holds. */
  clear(): void {
    this.used.fill(0);
    this.pen.clear();
  }

  /** The lines that hold this frame, to the pen. */
  frame(now: number, dt: number, own: number): void {
    this.pen.begin();
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (!this.used[i]) continue;
      if (now >= (this.ends[i] as number) || now - (this.told[i] as number) > STALE_S) {
        this.used[i] = 0;
        continue;
      }
      const holder = this.holder[i] as number;
      const other = this.other[i] as number;
      const from = this.slots[holder];
      const to = this.slots[other];
      // A slot that moved on to another figure: that end is gone.
      if ((from && this.moved(this.holderGen, i, holder)) || (to && this.moved(this.otherGen, i, other))) {
        this.used[i] = 0;
        continue;
      }
      if (!from || !to) {
        this.unseen[i] = (this.unseen[i] as number) + dt;
        if ((this.unseen[i] as number) > UNSEEN_S) this.used[i] = 0;
        continue;
      }
      this.unseen[i] = 0;
      if (from.dead || to.dead) {
        this.used[i] = 0;
        continue;
      }
      this.pen.line(from, to, this.look[i] as number, holder === own, this.breakAt[i] as number, this.seed(i));
    }
  }

  /** Slot `slot` holds another figure than the one this end was first seen as. */
  private moved(seen: Int32Array, i: number, slot: number): boolean {
    const gen = this.gens[slot] as number;
    if (seen[i] === NEW) seen[i] = gen;
    return seen[i] !== gen;
  }

  /** Line `i` snapped: it flicks, if both its ends are there and alive. */
  private flick(i: number, own: number): void {
    const holder = this.holder[i] as number;
    const other = this.other[i] as number;
    const from = this.slots[holder];
    const to = this.slots[other];
    if (!from || !to || from.dead || to.dead) return;
    if (this.moved(this.holderGen, i, holder) || this.moved(this.otherGen, i, other)) return;
    this.pen.snap(from, to, this.look[i] as number, holder === own, this.seed(i));
  }

  private find(holder: number, number: number): number {
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (this.used[i] && this.holder[i] === holder && this.number[i] === number) return i;
    }
    return -1;
  }

  /** A free row, else the one told longest ago. */
  private room(): number {
    let oldest = 0;
    for (let i = 0; i < MAX_TETHERS; i++) {
      if (!this.used[i]) return i;
      if ((this.told[i] as number) < (this.told[oldest] as number)) oldest = i;
    }
    return oldest;
  }

  private forget(i: number, other: number): void {
    this.other[i] = other;
    this.holderGen[i] = NEW;
    this.otherGen[i] = NEW;
    this.unseen[i] = 0;
  }

  /** The same for a line as long as it holds: its wobble. */
  private seed(i: number): number {
    return ((this.holder[i] as number) * 0.618 + (this.number[i] as number) * 0.173) % 1;
  }
}
