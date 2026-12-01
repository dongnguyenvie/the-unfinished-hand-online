// The Tamer companions in view this frame, for the strokes a skill draws around each (docs/content/skill-effects.md
// §3.6). The frame loop reports every one it sees; the effects ask for one owner's when a stroke comes due. Nothing
// here allocates after the constructor.
import type { PencilEntity } from '@repo/renderer-three/pencil';

export class PetSightings {
  private readonly seen: Uint16Array;
  private count = 0;
  private readonly slots: readonly (PencilEntity | null)[];
  private readonly owners: Uint32Array;

  /** `slots` holds each wire slot's figure, and `owners` a companion slot's owner (its info's last word). */
  constructor(slots: readonly (PencilEntity | null)[], owners: Uint32Array) {
    this.slots = slots;
    this.owners = owners;
    this.seen = new Uint16Array(slots.length);
  }

  /** A new frame. */
  reset(): void {
    this.count = 0;
  }

  /** A companion whose info has come is in this frame. */
  see(slot: number): void {
    if (this.count < this.seen.length) this.seen[this.count++] = slot;
  }

  /** Puts the live companions of the avatar in slot `actor` into `out`, lowest slot (its roster's first) first. */
  readonly collect = (actor: number, out: PencilEntity[], max: number): number => {
    let n = 0;
    let after = -1;
    while (n < max) {
      let next = -1;
      for (let i = 0; i < this.count; i++) {
        const slot = this.seen[i] as number;
        if (slot > after && (next < 0 || slot < next) && this.owners[slot] === actor && !this.slots[slot]?.dead) {
          next = slot;
        }
      }
      if (next < 0) break;
      after = next;
      const pet = this.slots[next];
      if (pet) out[n++] = pet;
    }
    return n;
  };
}
