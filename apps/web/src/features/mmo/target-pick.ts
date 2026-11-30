// Picking a foe to fight without aiming at it (issue 122, client spec §9.5): the touch Attack button, a skill key
// pressed with no target, and Tab all go through here. The zone loop writes the live monsters in view into a `Foes`
// list each frame, and the other players in view (not in the party) into a second one with their zone flags (no
// allocation); the pickers read them at input rate. Which players are hostile is the zone's call (`mmo-zone.ts`
// `hostile`): outside PK a player is never picked.

/** Tab looks no farther than the server lets a target be named (`MAX_TARGET_RANGE`). */
export const TAB_RANGE = 40;
/** A skill with no range of its own (a self or area skill) still picks within this (`assist_target`). */
export const PICK_RANGE_DEFAULT = 11;
/** The least reach a skill key picks within, as the server's assist does (`max(range, 8)`). */
export const PICK_RANGE_MIN = 8;

/** The live monsters in view this frame, by wire slot and place; `sx`/`sy` and `seen` are filled by `markSeen`. */
export class Foes {
  n = 0;
  readonly slot: Int32Array;
  readonly x: Float32Array;
  readonly z: Float32Array;
  /** 1 when drawn on the screen (`markSeen`). */
  readonly seen: Uint8Array;
  /** The entity's zone flags (`zflags`), for a player list. */
  readonly flags: Uint16Array;

  constructor(cap: number) {
    this.slot = new Int32Array(cap);
    this.x = new Float32Array(cap);
    this.z = new Float32Array(cap);
    this.seen = new Uint8Array(cap);
    this.flags = new Uint16Array(cap);
  }

  clear(): void {
    this.n = 0;
  }

  add(slot: number, x: number, z: number, flags = 0): void {
    if (this.n >= this.slot.length) return;
    const i = this.n++;
    this.slot[i] = slot;
    this.x[i] = x;
    this.z[i] = z;
    this.seen[i] = 1;
    this.flags[i] = flags;
  }

  /** Adds entry `i` of `from` (input rate: the pickers build their candidate lists with it). */
  copy(from: Foes, i: number): void {
    this.add(from.slot[i] as number, from.x[i] as number, from.z[i] as number, from.flags[i] as number);
  }

  /** The entry of wire slot `slot`, or -1 when it is not a live monster in view. */
  indexOf(slot: number): number {
    for (let i = 0; i < this.n; i++) if (this.slot[i] === slot) return i;
    return -1;
  }

  /** Marks which entries `onScreen(x, z)` says are drawn (Tab picks among those). */
  markSeen(onScreen: (x: number, z: number) => boolean): void {
    for (let i = 0; i < this.n; i++) this.seen[i] = onScreen(this.x[i] as number, this.z[i] as number) ? 1 : 0;
  }
}

/**
 * The monster to fight: `keep` (the current target's slot, or -1) while it is still a live monster in view, else the
 * nearest one within `range` of the hero. The wire slot, or -1 when there is none.
 */
export function nearestFoe(foes: Foes, hx: number, hz: number, range: number, keep: number): number {
  if (keep >= 0 && foes.indexOf(keep) >= 0) return keep;
  let best = -1;
  let bestD = range * range;
  for (let i = 0; i < foes.n; i++) {
    const dx = (foes.x[i] as number) - hx;
    const dz = (foes.z[i] as number) - hz;
    const d = dx * dx + dz * dz;
    if (d <= bestD) {
      bestD = d;
      best = foes.slot[i] as number;
    }
  }
  return best;
}

/**
 * Tab (`dir` 1) and Shift+Tab (`dir` -1): the next seen monster within `range` by distance from the hero after
 * `current` (a slot, or -1), wrapping round. With no current one in the list, Tab picks the nearest and Shift+Tab the
 * farthest. The wire slot, or -1 when none is seen. Ties are broken by slot, so the order is total and every one comes
 * round.
 */
export function cycleFoe(foes: Foes, hx: number, hz: number, range: number, current: number, dir: 1 | -1): number {
  const at = current >= 0 ? foes.indexOf(current) : -1;
  const keyOf = (i: number): number => {
    const dx = (foes.x[i] as number) - hx;
    const dz = (foes.z[i] as number) - hz;
    // The slot breaks ties: less than a millimetre, far below any real gap.
    return Math.hypot(dx, dz) + (foes.slot[i] as number) * 1e-7;
  };
  const cur = at >= 0 && foes.seen[at] ? keyOf(at) : dir > 0 ? -1 : Infinity;
  let next = -1;
  let nextK = dir > 0 ? Infinity : -1;
  let wrap = -1;
  let wrapK = dir > 0 ? Infinity : -1;
  for (let i = 0; i < foes.n; i++) {
    if (!foes.seen[i] || i === at) continue;
    const k = keyOf(i);
    if (k > range) continue;
    if (dir > 0) {
      if (k > cur && k < nextK) {
        nextK = k;
        next = i;
      }
      if (k < wrapK) {
        wrapK = k;
        wrap = i;
      }
    } else {
      if (k < cur && k > nextK) {
        nextK = k;
        next = i;
      }
      if (k > wrapK) {
        wrapK = k;
        wrap = i;
      }
    }
  }
  const pick = next >= 0 ? next : wrap;
  return pick >= 0 ? (foes.slot[pick] as number) : at >= 0 ? current : -1;
}
