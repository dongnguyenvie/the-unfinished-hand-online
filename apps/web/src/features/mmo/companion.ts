// The story companion (mmo.md §13.10): its role, tree points, life and gear bonuses from the owner message.
// `onOwner` runs for every owner message and writes primitive signals only, so nothing redraws until a value changes.
import { batch, signal } from '@preact/signals';
import { ZONE_OWNER } from '@repo/engine';

/** `companion_flags` of `rb_sim_netcode::zone`. */
const UNLOCKED = 1;
const STEPPED_BACK = 2;
/** Gear slots: the weapon, then the relic. */
export const COMPANION_GEAR = 2;

export class Companion {
  readonly unlocked = signal(false);
  /** Out of it: a party, a duel or an arena. */
  readonly away = signal(false);
  /** `COMPANION_KEYS` row. */
  readonly role = signal(0);
  /** Bit `n`: node `n` of the role's tree is taken. */
  readonly picks = signal(0);
  readonly free = signal(0);
  /** 0..1, two decimals; 0 while it is down. */
  readonly hp = signal(1);
  /** Whole seconds until a fallen one gets up. */
  readonly back = signal(0);
  /** The weapon's and the relic's bonus in percent. */
  readonly weapon = signal(0);
  readonly relic = signal(0);

  onOwner(w: Uint32Array, tick: number, tickHz: number): void {
    const a = w[ZONE_OWNER.COMPANION] ?? 0;
    const b = w[ZONE_OWNER.COMPANION + 1] ?? 0;
    const ready = w[ZONE_OWNER.COMPANION + 2] ?? 0;
    batch(() => {
      this.unlocked.value = (a & UNLOCKED) !== 0;
      this.away.value = (a & STEPPED_BACK) !== 0;
      this.role.value = (a >>> 8) & 0xff;
      this.picks.value = (a >>> 16) & 0xff;
      this.free.value = a >>> 24;
      this.hp.value = Math.round(((b & 0xff) / 255) * 100) / 100;
      this.weapon.value = (b >>> 8) & 0xff;
      this.relic.value = (b >>> 16) & 0xff;
      this.back.value = ready > tick ? Math.ceil((ready - tick) / Math.max(1, tickHz)) : 0;
    });
  }
}
