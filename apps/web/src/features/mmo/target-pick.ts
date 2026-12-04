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
/** A new pick on touch looks no farther: a phone shows less of the world than a desktop. */
export const PICK_RANGE_TOUCH = 9;
/** How far past the pick range a current target is still held: a step back must not swap it. */
export const LEASH_SLACK = 3;
/** The least reach that counts as fighting: a melee swing's range plus a monster's radius. */
export const MELEE_REACH = 3;

/** Players fight from this level on, both of them (mmo.md §15.2; `pvp::MIN_LEVEL`). A duel has no such floor. */
export const PVP_LEVEL = 20;

/** Both levels are high enough for open PvP. */
export const pvpLevels = (own: number, other: number): boolean => own >= PVP_LEVEL && other >= PVP_LEVEL;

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

  /** Marks which entries `onScreen(x, z)` says are drawn (Tab, and every pick on touch, take those). */
  markSeen(onScreen: (x: number, z: number) => boolean): void {
    for (let i = 0; i < this.n; i++) this.seen[i] = onScreen(this.x[i] as number, this.z[i] as number) ? 1 : 0;
  }
}

/** How far a new pick looks for an action that picks within `range` on desktop. */
export function pickRange(range: number, touch: boolean): number {
  return touch ? Math.min(range, PICK_RANGE_TOUCH) : range;
}

/**
 * The nearest monster within `range` of the hero, only one drawn on the screen with `seenOnly` (`markSeen`). The wire
 * slot, or -1 when there is none.
 */
export function nearestFoe(foes: Foes, hx: number, hz: number, range: number, seenOnly = false): number {
  let best = -1;
  let bestD = range * range;
  for (let i = 0; i < foes.n; i++) {
    if (seenOnly && !foes.seen[i]) continue;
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
 * The monster an action fights. `range` is what the action picks within on desktop, `reach` the range of its skill (0
 * for none), `keep` the current target's slot or -1. On `touch` the pick is shorter and only a monster on the screen
 * counts (`markSeen` first). The current target, tapped or picked, stays:
 * - while it is within the skill's reach (at least `MELEE_REACH`, never past the pick range or the leash);
 * - beyond that, while no other monster is within the reach and it is within the leash: the pick range plus
 *   `LEASH_SLACK`, never more than `PICK_RANGE_DEFAULT + LEASH_SLACK`.
 * Otherwise the nearest monster within the pick range; with none, still the current one while it is a live monster in
 * view. The wire slot, or -1 when there is none.
 */
export function keepOrPick(
  foes: Foes,
  hx: number,
  hz: number,
  range: number,
  reach: number,
  keep: number,
  touch: boolean,
): number {
  const within = pickRange(range, touch);
  const best = nearestFoe(foes, hx, hz, within, touch);
  const at = keep >= 0 ? foes.indexOf(keep) : -1;
  if (at < 0) return best;
  if (best < 0 || best === keep) return keep;
  const d = Math.hypot((foes.x[at] as number) - hx, (foes.z[at] as number) - hz);
  const leash = Math.min(within, PICK_RANGE_DEFAULT) + LEASH_SLACK;
  if (d > leash || (touch && !foes.seen[at])) return best;
  const fight = Math.min(Math.max(reach, MELEE_REACH), within, leash);
  if (d <= fight) return keep;
  return nearestFoe(foes, hx, hz, fight, touch) >= 0 ? best : keep;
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
