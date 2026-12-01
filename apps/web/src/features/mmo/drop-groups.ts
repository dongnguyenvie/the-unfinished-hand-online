// The grouping of drop labels (issue 238): drops of one payload kind lying close together share a label. No DOM,
// renderer or i18n import, so Node tests it (`test/drop-groups.test.ts`); `drop-labels.ts` places the groups.
/** A gear item: one label each. */
export const KIND_ITEM = 1;
/** Drops this close to the hero are pulled in by the server (`MAGNET` in `zone/systems/loot.rs`): no label while
 * they are, so a label names only what the hero has not reached yet. Mirrored from Rust: keep them equal. */
export const LOOT_MAGNET = 4;
/** Drops of one kind and one definition this close together (m, world space) share a label: the diameter of a kill's
 * scatter (`scatter_one_spread`, 1.5 m from its centre at most), so one kill's drops are one label. */
export const MERGE_DIST = 3;

export interface DropGroup {
  /** The entity slot of the first drop of the group: its label node and its place on screen. */
  slot: number;
  kind: number;
  /** Gold and materials: the sum of the amounts. Tonics: the number of drops. */
  amount: number;
  /** The drops in the group. */
  n: number;
  /** Normalised screen position of the first drop. */
  sx: number;
  sy: number;
}

/** Per-frame scratch: `push` the drops in view, `gather` folds them, `group` reads each one. Fixed buffers, nothing
 * allocated after construction. */
export class DropGroups {
  private readonly slot: Int32Array;
  private readonly kind: Int32Array;
  private readonly def: Int32Array;
  private readonly amount: Uint32Array;
  private readonly x: Float32Array;
  private readonly z: Float32Array;
  private readonly sx: Float32Array;
  private readonly sy: Float32Array;
  /** Per pushed drop, the group it joined. */
  private readonly groupOf: Int32Array;
  private readonly slots: Int32Array;
  private readonly kinds: Int32Array;
  private readonly amounts: Uint32Array;
  private readonly counts: Uint32Array;
  private readonly gsx: Float32Array;
  private readonly gsy: Float32Array;
  private pushed = 0;
  private readonly capacity: number;

  /** `capacity` drops a frame; a frame with more leaves the rest unlabelled. */
  constructor(capacity: number) {
    this.capacity = capacity;
    this.slot = new Int32Array(capacity);
    this.kind = new Int32Array(capacity);
    this.def = new Int32Array(capacity);
    this.amount = new Uint32Array(capacity);
    this.groupOf = new Int32Array(capacity);
    this.x = new Float32Array(capacity);
    this.z = new Float32Array(capacity);
    this.sx = new Float32Array(capacity);
    this.sy = new Float32Array(capacity);
    this.slots = new Int32Array(capacity);
    this.kinds = new Int32Array(capacity);
    this.amounts = new Uint32Array(capacity);
    this.counts = new Uint32Array(capacity);
    this.gsx = new Float32Array(capacity);
    this.gsy = new Float32Array(capacity);
  }

  /** Forgets last frame's drops. */
  reset(): void {
    this.pushed = 0;
  }

  /** A drop in view. `false` when the frame is full and it was not kept. */
  push(slot: number, kind: number, def: number, amount: number, x: number, z: number, sx: number, sy: number): boolean {
    const i = this.pushed;
    if (i >= this.capacity) return false;
    this.slot[i] = slot;
    this.kind[i] = kind;
    this.def[i] = def;
    this.amount[i] = amount;
    this.x[i] = x;
    this.z[i] = z;
    this.sx[i] = sx;
    this.sy[i] = sy;
    this.pushed = i + 1;
    return true;
  }

  /** Folds the pushed drops into groups, in the order pushed; returns how many there are. */
  gather(): number {
    let g = 0;
    const limit = MERGE_DIST * MERGE_DIST;
    for (let i = 0; i < this.pushed; i++) {
      const kind = this.kind[i] as number;
      let found = -1;
      if (kind !== KIND_ITEM) {
        const def = this.def[i] as number;
        const x = this.x[i] as number;
        const z = this.z[i] as number;
        for (let j = 0; j < i; j++) {
          if (this.kind[j] !== kind || this.def[j] !== def) continue;
          const dx = x - (this.x[j] as number);
          const dz = z - (this.z[j] as number);
          if (dx * dx + dz * dz <= limit) {
            found = this.groupOf[j] as number;
            break;
          }
        }
      }
      if (found < 0) {
        found = g;
        this.slots[g] = this.slot[i] as number;
        this.kinds[g] = kind;
        this.amounts[g] = 0;
        this.counts[g] = 0;
        this.gsx[g] = this.sx[i] as number;
        this.gsy[g] = this.sy[i] as number;
        g++;
      }
      this.groupOf[i] = found;
      this.amounts[found] = (this.amounts[found] as number) + (this.amount[i] as number);
      this.counts[found] = (this.counts[found] as number) + 1;
    }
    return g;
  }

  /** Group `g` into `out`; `out` is reused, so nothing is allocated. */
  group(g: number, out: DropGroup): DropGroup {
    out.slot = this.slots[g] as number;
    out.kind = this.kinds[g] as number;
    out.amount = this.amounts[g] as number;
    out.n = this.counts[g] as number;
    out.sx = this.gsx[g] as number;
    out.sy = this.gsy[g] as number;
    return out;
  }

  /** The drops pushed this frame. */
  get pushedCount(): number {
    return this.pushed;
  }

  /** The slot of the pushed drop `i`. */
  slotAt(i: number): number {
    return this.slot[i] as number;
  }

  /** The group the pushed drop `i` joined, after `gather`. */
  groupAt(i: number): number {
    return this.groupOf[i] as number;
  }
}
