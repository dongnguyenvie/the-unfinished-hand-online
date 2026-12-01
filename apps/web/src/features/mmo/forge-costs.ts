// What a smith or jeweller asks before the work (mmo.md §13.6), so the forge shows the price and the odds up front.
// These mirror the formulas of `rb_sim_world::zone::systems::crafting` (`upgrade_gold_cost`, `upgrade_materials`,
// `UPGRADE_CHANCE`, `reroll_*`, `imprint_*`, `add_socket_gold_cost`, `unsocket_gold_cost`): change both together. The server
// stays the judge; a wrong number here only mislabels a button.
import { content } from '@repo/contract';

export const MAX_UPGRADE = 10;
/** From this level a failed upgrade drops one level unless a ward is spent (spent only by a failure it saves). */
export const UPGRADE_DROP_AT = 7;
/** Upgrading to this level and above waits for chapter 3 (the flag of chapter 2): `UPGRADE_GATE_AT`. */
export const UPGRADE_GATE_AT = 7;
/** The chapter whose opening (the done flag of the chapter before it) lets the smith re-ink to `UPGRADE_GATE_AT`. */
export const UPGRADE_GATE_CHAPTER = 3;
export const UPGRADE_CHANCE: readonly number[] = [100, 100, 100, 100, 80, 65, 50, 40, 30, 20];
export const WARD_MATERIAL = 'fixative';
export const SOCKET_MATERIAL = 'burin_point';
export const GEM_COMBINE_COUNT = 3;
/** `Rarity` order of the wire: common, magic, rare, legendary, unique. */
const MAGIC = 1;
const RARE = 2;
const LEGENDARY = 3;

/** A material by its `MATERIAL_KEYS` row and how many. */
export interface MatCost {
  id: number;
  n: number;
}

export interface Cost {
  gold: number;
  mats: readonly MatCost[];
}

function mat(key: string, n: number): MatCost {
  return { id: (content.MATERIAL_KEYS as readonly string[]).indexOf(key), n };
}

/** Gold and materials to take an item from `next - 1` to `next`. */
export function upgradeCost(next: number, ilvl: number): Cost {
  const gold = 25 * next * next + Math.max(1, ilvl) * 4 * next;
  if (next <= 4) return { gold, mats: [mat('soot', next), mat('scrap', 2 * next)] };
  if (next <= 7) return { gold, mats: [mat('oak_gall', next - 3), mat('thread', next - 2)] };
  return { gold, mats: [mat('lampblack', next - 6), mat('inkstone', next - 7)] };
}

/** Gold and materials to reroll one affix after `count` rerolls; null for a rarity that cannot. */
export function rerollCost(rarity: number, ilvl: number, count: number): Cost | null {
  if (rarity < MAGIC || rarity > LEGENDARY) return null;
  const mult = rarity === RARE ? 2 : rarity === LEGENDARY ? 3 : 1;
  const gold = (40 + Math.max(1, ilvl) * 6) * mult * 2 ** Math.min(16, count);
  const mats = [mat('thread', 1 + Math.min(10, count))];
  if (rarity === LEGENDARY) mats.push(mat('inkstone', 1));
  return { gold: Math.min(gold, 0xffffffff), mats };
}

/** Gold and materials to imprint a codex aspect on a rare or legendary of `ilvl`. */
export function imprintCost(rarity: number, ilvl: number): Cost {
  const rare = rarity === RARE;
  const gold = (150 + Math.max(1, ilvl) * 12) * (rare ? 2 : 1);
  return { gold, mats: [mat('thread', 3 + Math.floor(ilvl / 15)), mat('inkstone', rare ? 2 : 1)] };
}

export function addSocketCost(ilvl: number): Cost {
  return { gold: 200 + Math.max(1, ilvl) * 10, mats: [mat(SOCKET_MATERIAL, 1)] };
}

/** Gold to take a gem of `grade` back out. */
export function unsocketGold(grade: number): number {
  const g = Math.max(1, grade);
  return 50 * g * g;
}

export function wardId(): number {
  return (content.MATERIAL_KEYS as readonly string[]).indexOf(WARD_MATERIAL);
}

/** Whether `have` (material counts by row) and `gold` cover `cost`. */
export function affords(cost: Cost, gold: number, have: readonly number[]): boolean {
  return gold >= cost.gold && cost.mats.every((m) => (have[m.id] ?? 0) >= m.n);
}

/** Base stat bonus per upgrade level: `UPGRADE_STAT_PCT` of `rb_sim_world::rpg::items`. */
export const UPGRADE_STAT_PCT = 0.05;

/** One base number an upgrade scales, at the item's level now and one level up. */
export interface UpgradeGain {
  /** `dmg`, `armor`, or a `STAT_KEYS` row for an implicit. */
  stat: 'dmg' | 'armor' | number;
  /** The values at +0, at `+upgrade` and at `+upgrade+1`. */
  base: readonly number[];
  now: readonly number[];
  next: readonly number[];
  /** An implicit below 1 is a fraction, read as a percentage. */
  pct: boolean;
}

function growth(ilvl: number, per: number): number {
  return 1 + per * Math.max(0, ilvl - 1);
}

/**
 * The base numbers of item base `base` of `ilvl` at +0, at `+upgrade` and one level up. What one more upgrade level adds to item base `base` of `ilvl` at `+upgrade`: weapon damage, armor and the
 * implicits, as `weapon_of`, `armor_of` and `item_effects` compute them (affixes, gems and powers do not scale).
 */
export function upgradeGains(base: number, ilvl: number, upgrade: number): UpgradeGain[] {
  const row = content.ITEM_BASE_STATS[base];
  if (!row || content.ITEM_BASE_ART[base]?.slot === 'mount') return [];
  const now = 1 + UPGRADE_STAT_PCT * upgrade;
  const next = now + UPGRADE_STAT_PCT;
  const out: UpgradeGain[] = [];
  const dmg = row.dmg;
  if (dmg) {
    const g = growth(ilvl, 0.28);
    const at = (m: number): number[] => [Math.round(dmg[0] * g * m), Math.round(dmg[1] * g * m)];
    out.push({ stat: 'dmg', base: at(1), now: at(now), next: at(next), pct: false });
  }
  if (row.armor > 0) {
    const g = growth(ilvl, 0.22);
    out.push({
      stat: 'armor',
      base: [Math.round(row.armor * g)],
      now: [Math.round(row.armor * g * now)],
      next: [Math.round(row.armor * g * next)],
      pct: false,
    });
  }
  for (const [stat, v] of row.implicit) {
    out.push({ stat, base: [v], now: [v * now], next: [v * next], pct: Math.abs(v) < 1 });
  }
  return out;
}
