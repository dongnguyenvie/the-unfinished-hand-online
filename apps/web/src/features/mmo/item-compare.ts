// Comparing a bag item with the worn one it would replace (the bag's paper doll): the numbers each item adds, keyed
// so two items line up stat by stat, and the worn slot the server would put it in.
import { content } from '@repo/contract';

import type { GearItem } from './economy';
import { upgradeGains } from './forge-costs';

/** `EquipSlot` rows of `rb_sim_world::rpg::inventory`. */
export const EQUIP = {
  helm: 0,
  chest: 1,
  gloves: 2,
  legs: 3,
  boots: 4,
  amulet: 5,
  ring1: 6,
  ring2: 7,
  mainhand: 8,
  offhand: 9,
  mount: 10,
} as const;

/** The worn slots an item base slot fits, as `slots_for`. */
const SLOTS_FOR: Readonly<Record<string, readonly number[]>> = {
  helm: [EQUIP.helm],
  chest: [EQUIP.chest],
  gloves: [EQUIP.gloves],
  legs: [EQUIP.legs],
  boots: [EQUIP.boots],
  amulet: [EQUIP.amulet],
  ring: [EQUIP.ring1, EQUIP.ring2],
  weapon: [EQUIP.mainhand],
  offhand: [EQUIP.offhand],
  mount: [EQUIP.mount],
};

export function isMountItem(i: GearItem): boolean {
  return content.ITEM_BASE_ART[i.base]?.slot === 'mount';
}

/** A worn item at 0 durability gives nothing (`effective_gear`). */
export function isBroken(i: GearItem): boolean {
  return i.durability === 0 && !isMountItem(i);
}

/** Whether `item` can go in worn slot `slot`. */
export function fitsSlot(item: GearItem, slot: number): boolean {
  return (SLOTS_FOR[content.ITEM_BASE_ART[item.base]?.slot ?? ''] ?? []).includes(slot);
}

/** Where equipping `item` without a slot puts it, as the server's `default_slot`: the first free fitting slot, else the first. */
export function targetSlot(item: GearItem, worn: readonly (GearItem | null)[]): number {
  const slots = SLOTS_FOR[content.ITEM_BASE_ART[item.base]?.slot ?? ''] ?? [];
  return slots.find((s) => !worn[s]) ?? slots[0] ?? -1;
}

/**
 * One number an item adds, keyed by `weapon` (damage, two values), `mount` (run speed) or a stat key (`armor`, `life`,
 * …): base armor, implicits and affixes of one stat add up. `affix` is an affix row naming it, for keys without a
 * `stat.<key>.name` text, else -1.
 */
export interface StatLine {
  key: string;
  vals: number[];
  pct: boolean;
  affix: number;
}

/** What `item` adds, by key; nothing for an empty or broken slot. */
export function statLines(item: GearItem | null): Map<string, StatLine> {
  const out = new Map<string, StatLine>();
  if (!item || isBroken(item)) return out;
  const add = (key: string, vals: readonly number[], pct: boolean, affix = -1): void => {
    const have = out.get(key);
    if (have) have.vals = have.vals.map((v, i) => v + (vals[i] ?? 0));
    else out.set(key, { key, vals: [...vals], pct, affix });
  };
  if (isMountItem(item)) {
    add('mount', [content.MOUNT_SPEED[item.rarity] ?? 0], true);
    return out;
  }
  for (const g of upgradeGains(item.base, item.ilvl, item.upgrade)) {
    add(g.stat === 'dmg' ? 'weapon' : g.stat === 'armor' ? 'armor' : (content.STAT_KEYS[g.stat] ?? ''), g.now, g.pct);
  }
  for (const a of item.affixes) add(content.AFFIX_KEYS[a.id] ?? '', [a.value], !!content.AFFIX_PCT[a.id], a.id);
  return out;
}

/** One stat that differs: `d` is what `item` has over the worn one (negative: it has less). */
export interface StatDiff {
  key: string;
  d: number[];
  pct: boolean;
  affix: number;
}

/** The stats `item` changes over `worn`, gains first. Uniques and aspects are not numbers here: the cards show them. */
export function compareItems(item: GearItem, worn: GearItem | null): StatDiff[] {
  const a = statLines(item);
  const b = statLines(worn);
  const out: StatDiff[] = [];
  for (const key of new Set([...a.keys(), ...b.keys()])) {
    const x = a.get(key);
    const y = b.get(key);
    const n = Math.max(x?.vals.length ?? 0, y?.vals.length ?? 0);
    const d: number[] = [];
    for (let i = 0; i < n; i++) d.push((x?.vals[i] ?? 0) - (y?.vals[i] ?? 0));
    const line = x ?? y;
    if (line && d.some((v) => Math.abs(v) > 1e-6)) out.push({ key, d, pct: line.pct, affix: line.affix });
  }
  // Gains first, then losses; each group keeps the card's order.
  return out.sort((p, q) => sign(q.d) - sign(p.d));
}

function sign(v: readonly number[]): number {
  return Math.sign(v.reduce((s, x) => s + x, 0));
}

/** 1 when every stat that changes goes up, -1 when every one goes down, 0 when mixed or the same. */
export function verdict(diffs: readonly StatDiff[]): -1 | 0 | 1 {
  let up = false;
  let down = false;
  for (const f of diffs) {
    for (const v of f.d) {
      if (v > 0) up = true;
      else if (v < 0) down = true;
    }
  }
  return up && !down ? 1 : down && !up ? -1 : 0;
}

/** Whether either item has a power the numbers leave out: a unique power or an aspect. */
export function hasPower(i: GearItem | null): boolean {
  return !!i && (i.unique !== 0xffff || i.aspect !== 0xffff);
}
