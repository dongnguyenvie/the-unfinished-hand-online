// Auto hunt (docs/specs/client.md §9.9): Z, or the touch menu's row, turns it on where the hero stands. The zone loop
// then picks the nearest live monster within `HUNT_RADIUS` of that spot, sends the same "target and pursue" a click
// on it sends (the server walks up and swings the basic attack), casts the bar's skills 2–6 as they come ready and
// can be paid, drinks a tonic when health runs low, and walks back to the spot when nothing is left near. It is the
// player's input sent for them: the server checks every action alike. It never picks a player. Moving by hand, a
// click on the ground, an auto-walk, death, a duel and a zone change turn it off. Nothing here allocates per frame.
import { signal } from '@preact/signals';

import type { Foes } from './target-pick';

/** On or off; the zone loop and the HUD read it, Z and the touch menu flip it. */
export const huntOn = signal(false);

/** How far (u) from where it was turned on a monster is still hunted. */
export const HUNT_RADIUS = 18;
/** The hero walks back to the spot when nothing is left and it stands farther than this (u). */
export const HUNT_HOME = 4;
/** How often (s) the hunt looks again: input rate, not every frame. */
export const HUNT_THINK_S = 0.2;
/** The target is named again with pursue this often (s): the server drops a pursuit on a step or a stagger. */
export const HUNT_PURSUE_S = 2;
/** A slot it cast is left alone this long (s), until the owner words say its cooldown. */
export const HUNT_CAST_GAP_S = 0.6;
/** A tonic is drunk below this share of health. */
export const HUNT_TONIC_AT = 0.35;
/** A skill with no range of its own (a self or area skill) is cast with the target this near (u). */
export const HUNT_SELF_REACH = 4;

/**
 * The monster to hunt: the nearest to the hero (`hx`, `hz`) among those within `radius` of the spot (`ax`, `az`).
 * The wire slot, or -1 when there is none.
 */
export function huntPick(foes: Foes, hx: number, hz: number, ax: number, az: number, radius: number): number {
  const r2 = radius * radius;
  let best = -1;
  let bestD = Infinity;
  for (let i = 0; i < foes.n; i++) {
    const x = foes.x[i] as number;
    const z = foes.z[i] as number;
    if ((x - ax) ** 2 + (z - az) ** 2 > r2) continue;
    const d = (x - hx) ** 2 + (z - hz) ** 2;
    if (d < bestD) {
      bestD = d;
      best = foes.slot[i] as number;
    }
  }
  return best;
}

/** The target is still worth hunting: a live monster in view within the radius (plus a step of slack). */
export function huntKeeps(foes: Foes, slot: number, ax: number, az: number, radius: number): boolean {
  const i = slot >= 0 ? foes.indexOf(slot) : -1;
  if (i < 0) return false;
  const r = radius + 3;
  return ((foes.x[i] as number) - ax) ** 2 + ((foes.z[i] as number) - az) ** 2 <= r * r;
}
