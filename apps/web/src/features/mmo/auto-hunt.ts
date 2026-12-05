// Auto hunt (docs/specs/client.md §9.9): Z, or the touch menu's row, turns it on where the hero stands. The zone loop
// then picks the nearest live monster within `HUNT_RADIUS` of that spot, sends the same "target and pursue" a click
// on it sends (the server walks up and swings the basic attack), casts the bar's skills 2–6 as they come ready and
// can be paid, drinks a tonic when health runs low, and walks back to the spot when nothing is left near. It is the
// player's input sent for them: the server checks every action alike. It never picks a player. Moving by hand, a
// click on the ground, an auto-walk, death, a duel and a zone change turn it off. Nothing here allocates per frame.
// Between two monsters it picks up the hero's own drops near the spot (`HuntLoot`): gold, materials and tonics by
// walking into the server's magnet, gear the loot filter labels by asking for it there. It drinks a mana tonic when
// the class's pool runs low, and the badge counts the kills, experience, gold and items of the session (`huntStats`).
import { signal } from '@preact/signals';

import type { Foes } from './target-pick';

/** On or off; the zone loop and the HUD read it, Z and the touch menu flip it. */
export const huntOn = signal(false);

/** How far (u) from where it was turned on a monster is still hunted, by default (`hunt-settings.ts` `RANGE_U`). */
export const HUNT_RADIUS = 18;
/** The hero walks back to the spot when nothing is left and it stands farther than this (u). */
export const HUNT_HOME = 4;
/** How often (s) the hunt looks again: input rate, not every frame. */
export const HUNT_THINK_S = 0.2;
/** The target is named again with pursue this often (s): the server drops a pursuit on a step or a stagger. */
export const HUNT_PURSUE_S = 2;
/** A slot it cast is left alone this long (s), until the owner words say its cooldown. */
export const HUNT_CAST_GAP_S = 0.6;
/** No drop is gone for while a monster stands this near the hero (u). */
export const HUNT_LOOT_SAFE = 5;
/** A drop not taken this long (s) after the hunt went for it is left (a full belt, a public item someone took). */
export const HUNT_LOOT_GIVE_UP_S = 8;
/** Worn gear at or below this durability is named when the hunt starts. */
export const HUNT_WORN_LOW = 20;
/** A skill with no range of its own (a self or area skill) is cast with the target this near (u). */
export const HUNT_SELF_REACH = 4;

/**
 * The monster to hunt: the nearest to the hero (`hx`, `hz`) among those within `radius` of the spot (`ax`, `az`).
 * `avoid`, by wire slot: 1 for a monster the settings leave alone (`huntAvoids`). The wire slot, or -1 when there
 * is none.
 */
export function huntPick(
  foes: Foes,
  hx: number,
  hz: number,
  ax: number,
  az: number,
  radius: number,
  avoid: Uint8Array | null = null,
): number {
  const r2 = radius * radius;
  let best = -1;
  let bestD = Infinity;
  for (let i = 0; i < foes.n; i++) {
    if (avoid && avoid[foes.slot[i] as number] === 1) continue;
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

/** The drop payload kind of a piece of gear (`drop-groups.ts` `KIND_ITEM`). */
const ITEM = 1;
/** Drops given up on that are remembered, oldest forgotten first. */
const SKIPPED = 32;

/**
 * The drop the hunt goes for next: the hero's own drop nearest the hero within the radius (plus a step) of the spot,
 * gear only of a rarity the loot filter labels and only while the bag has room, never one given up on. A frame
 * starts with `begin` and `see`s each drop in view; nothing allocates.
 */
export class HuntLoot {
  /** The wire slot of the drop chosen this frame, or -1. */
  slot = -1;
  /** Its drop id (what `pickUp` names), position and whether it is gear. */
  id = 0;
  x = 0;
  z = 0;
  item = false;
  /** The bag refused an item: gear is left until the hunt starts again. */
  bagFull = false;
  private best = Infinity;
  private readonly skipped = new Uint32Array(SKIPPED);
  private skipAt = 0;

  /** A new hunt: nothing given up on, the bag taken to have room. */
  reset(): void {
    this.skipped.fill(0);
    this.skipAt = 0;
    this.bagFull = false;
    this.begin();
  }

  begin(): void {
    this.slot = -1;
    this.best = Infinity;
  }

  /**
   * Drop `id` in `slot`, at (`x`, `z`), of payload `kind` and rarity class `cls`, seen with the hero at (`hx`, `hz`)
   * and the hunt's spot at (`ax`, `az`). `minCls`: the loot filter's lowest labelled class; `magnet`: the server
   * draws gold, materials and tonics in from this near (u), so one that close needs no walk.
   */
  see(
    slot: number,
    id: number,
    x: number,
    z: number,
    kind: number,
    cls: number,
    hx: number,
    hz: number,
    ax: number,
    az: number,
    radius: number,
    minCls: number,
    magnet: number,
  ): void {
    // Its id comes with its info, a moment after the drop.
    if (id === 0) return;
    const item = kind === ITEM;
    if (item ? this.bagFull || cls < minCls : (x - hx) ** 2 + (z - hz) ** 2 <= magnet * magnet) return;
    const r = radius + 3;
    if ((x - ax) ** 2 + (z - az) ** 2 > r * r || this.skips(id)) return;
    const d = (x - hx) ** 2 + (z - hz) ** 2;
    if (d >= this.best) return;
    this.best = d;
    this.slot = slot;
    this.id = id;
    this.x = x;
    this.z = z;
    this.item = item;
  }

  /** Drop `id` is left for the rest of the hunt. */
  skip(id: number): void {
    this.skipped[this.skipAt] = id;
    this.skipAt = (this.skipAt + 1) % SKIPPED;
  }

  skips(id: number): boolean {
    return id !== 0 && this.skipped.includes(id);
  }
}

/** What this hunt has brought in, for the badge: counted from the zone's events, kept until the next hunt starts. */
export const huntStats = {
  /** `performance.now()` when the hunt started. */
  since: signal(0),
  kills: signal(0),
  xp: signal(0),
  gold: signal(0),
  items: signal(0),
};

/** A new hunt counts from nothing. */
export function resetHuntStats(now: number): void {
  huntStats.since.value = now;
  huntStats.kills.value = 0;
  huntStats.xp.value = 0;
  huntStats.gold.value = 0;
  huntStats.items.value = 0;
}

/** Experience per hour over `ms` milliseconds; 0 before the first half minute, when a rate means little. */
export function xpPerHour(xp: number, ms: number): number {
  return ms < 30_000 ? 0 : Math.round((xp * 3_600_000) / ms);
}

/** After a death, the hunt walks back to the spot at most this many times in one hunt; the next death ends it. */
export const HUNT_RETURNS = 3;
/** Back this near the spot (u), the hunt goes on; a walk that ends farther found no way. */
export const HUNT_BACK_NEAR = 5;
/** A tab hidden this long (ms) while the hunt ran is told about on return. */
export const HUNT_AWAY_MS = 3000;

/** True while the hunt walks back to its spot after a death: the badge says so. */
export const huntReturning = signal(false);

/** The hunt set to end after `minutes` (0 never) that began at `since` has run out at `now` (ms). */
export function huntTimeUp(minutes: number, since: number, now: number): boolean {
  return minutes > 0 && now - since >= minutes * 60_000;
}
