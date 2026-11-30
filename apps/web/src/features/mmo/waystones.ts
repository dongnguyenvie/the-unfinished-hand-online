// What the zone map shows before a waystone jump (mmo.md §7.1, §13.8, issue #239). These mirror `zone_bit`,
// `waystone_fare` and `ATTUNE_RANGE` of `rb_sim_world`: change them together. The server stays the judge; a wrong number
// here only mislabels a button.
import { story } from '@repo/contract';

/** The overworld is `(2 · WORLD_RING + 1)²` zones. */
const WORLD_RING = 3;
/** A hero this close to a waystone travels free (`ATTUNE_RANGE`, 3.2), less a margin: the server's place of the hero
 *  may differ a little from the drawn one, and a button must not say "free" for a jump that is paid for. */
export const AT_STONE_RANGE = 2.7;

/** The bit of overworld zone `(zx, zz)` in the attuned zones (`Quests.ways`). */
export const zoneBit = (zx: number, zz: number): number => (zx + WORLD_RING) * (2 * WORLD_RING + 1) + (zz + WORLD_RING);

/** The gold a jump from away from a waystone costs: per zone of distance (the longer axis, at least 1) and level. */
export const waystoneFare = (from: readonly number[], to: readonly number[], level: number): number =>
  story.WAYSTONE_FARE_PER_ZONE *
  Math.max(1, Math.abs((from[0] ?? 0) - (to[0] ?? 0)), Math.abs((from[1] ?? 0) - (to[1] ?? 0))) *
  level;
