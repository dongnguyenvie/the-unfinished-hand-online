// How much of each bar slot's cooldown is left, for the sweep. The owner message names only the tick a slot is ready
// on, so a cooldown's whole length is what was left when that tick was first seen to move later (it holds the gear's
// cooldown reduction); for one already running when the slot is first seen, the content's number is the least it can
// be. No allocation: fixed arrays, read every frame.
import { story } from '@repo/contract';

import { SLOT_COUNT } from '../world/hud-store';

/** The tonics' wait, seconds, until a longer one is seen. */
const TONIC_S = 1.2;

export class SlotCooldowns {
  private readonly skill = new Int32Array(SLOT_COUNT).fill(-2);
  private readonly readyOn = new Uint32Array(SLOT_COUNT);
  /** Ticks; 0 while nothing has run. */
  private readonly total = new Float32Array(SLOT_COUNT);
  private readonly cooling = new Uint8Array(SLOT_COUNT);

  /** Takes an owner message's bar (`skills[i]` -1 for an empty slot or a tonic) and ready ticks. */
  owner(skills: Int32Array, ready: Uint32Array, tick: number, tickHz: number): void {
    for (let i = 0; i < SLOT_COUNT; i++) {
      const skill = skills[i] as number;
      const on = ready[i] as number;
      const left = on > tick ? on - tick : 0;
      if (this.skill[i] !== skill) {
        this.skill[i] = skill;
        const base = i >= 4 ? TONIC_S : (story.SKILLS[skill]?.params['cooldown'] ?? 0);
        this.total[i] = Math.max(left, base * tickHz);
        this.cooling[i] = 0;
      } else if (left > 0 && on > (this.readyOn[i] as number) + 1) {
        this.total[i] = left;
      }
      this.readyOn[i] = on;
    }
  }

  /** 0..1 of slot `i`'s cooldown still to run at `tick`. */
  share(i: number, readyTick: number, tick: number): number {
    const total = this.total[i] as number;
    return readyTick > tick && total > 0 ? Math.min(1, (readyTick - tick) / total) : 0;
  }

  /** True once, when the share that was above 0 reaches 0. */
  ended(i: number, share: number): boolean {
    const was = this.cooling[i] === 1;
    this.cooling[i] = share > 0 ? 1 : 0;
    return was && share === 0;
  }
}
