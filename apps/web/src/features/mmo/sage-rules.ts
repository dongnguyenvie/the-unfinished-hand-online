// What the sage's three resets cost and give back, for the sage panel. The price is `respec_cost` in
// `rb_sim_world::zone::systems::progression`: free below `freeBelow`, then level² / `levelSqDiv`, at least 1. The server
// decides; this only says the price before the player pays. Both sides run the cases of
// `crates/sim/world/tests/fixtures/skill_rules_parity.json`.
export interface RespecRules {
  freeBelow: number;
  levelSqDiv: number;
}

export type ResetKind = 'stats' | 'skills' | 'mastery';

export const respecCost = (level: number, r: RespecRules): number =>
  level < r.freeBelow ? 0 : Math.max(1, Math.floor((level * level) / Math.max(1, r.levelSqDiv)));

/** Skill points a reset gives back: the class's starting skills stay learned, so they are not counted. */
export const skillsBack = (spent: number, start: number): number => Math.max(0, spent - start);

export interface ResetRow {
  kind: ResetKind;
  /** Points that come back. */
  back: number;
  /** Why the button is off, or null when it can be pressed. */
  off: 'none' | 'gold' | null;
}

/** One row of the sage panel: nothing to take back, or not enough gold, turns the button off. */
export function resetRow(kind: ResetKind, back: number, cost: number, gold: number): ResetRow {
  return { kind, back, off: back <= 0 ? 'none' : gold < cost ? 'gold' : null };
}

/** True the first time for hero `id`, false after (kept in localStorage; with no storage the line shows every time). */
export function markRespecHint(id: string): boolean {
  const key = `respec-hint:${id}`;
  try {
    if (localStorage.getItem(key)) return false;
    localStorage.setItem(key, '1');
  } catch {
    // No storage (private mode): the hint may repeat, which is harmless.
  }
  return true;
}
