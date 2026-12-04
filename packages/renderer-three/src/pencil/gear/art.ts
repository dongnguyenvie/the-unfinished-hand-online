// What one item looks like (docs/content/variety.md): its parts from the content's form, tier and unique mark,
// and how its rarity reads (accent pencil, line weight, hatching). The 3D meshes and the SVG icons both start here.
import { content } from '@repo/contract';

import { FORMS, Hold } from './forms';
import { MARKS } from './marks';
import { partBounds, type Part } from './parts';

export type Rgb = readonly [number, number, number];

/** Item tiers a silhouette has (`content/item_rules.json` `tiers`). */
export const TIERS = 5;

/** How an item's rarity reads. Set pieces are uniques with a set, drawn as their own class. */
export const RarityClass = { common: 0, magic: 1, rare: 2, legendary: 3, unique: 4, set: 5 } as const;

/** The accent pencil of each class (the shader and the icons use these). */
export const ACCENTS: readonly Rgb[] = [
  [176, 128, 84],
  [84, 108, 156],
  [226, 176, 52],
  [224, 110, 56],
  [170, 66, 96],
  [86, 146, 76],
];

/** Line weight of each class, times the common outline. */
export const LINE_WEIGHT: readonly number[] = [1, 1.2, 1.45, 1.7, 1.9, 1.9];

/** Hatching of each class: 0 none, 1 one way, 2 crossed. */
export const HATCH: readonly number[] = [0, 0, 1, 2, 2, 1];

/** The upgrade level from which a worn piece glows faintly, and strongly (issue 192, docs/specs/client.md). */
export const GLOW_FAINT = 5;
export const GLOW_STRONG = 7;

/** The glow of a piece at upgrade level `upgrade`: 0 none, 1 faint, 2 strong. */
export const upgradeGlow = (upgrade: number): number => (upgrade >= GLOW_STRONG ? 2 : upgrade >= GLOW_FAINT ? 1 : 0);

/** Whether an item is a weapon (its glow shows); `ref` as for `itemArt`. */
export function isWeapon(ref: ItemRef): boolean {
  const base = ref.unique >= 0 ? (content.UNIQUE_ART[ref.unique]?.base ?? -1) : ref.base;
  return content.ITEM_BASE_ART[base]?.slot === 'weapon';
}

/** Parts one look holds at most, so that a mesh stays within 16-bit indices. */
export const MAX_PARTS = 16;

export interface ItemRef {
  /** `item_bases` row; ignored for a unique, which names its own. */
  base: number;
  /** `uniques` row, or -1. */
  unique: number;
  /** 0..4. */
  tier: number;
}

export interface ItemArt {
  parts: Part[];
  hold: Hold;
  /** The tip of a bow's string, or null. */
  tip: readonly [number, number] | null;
  /** The item's own pencil, 0..255. */
  tint: Rgb;
  /** Bounding box in item space: `[x0, y0, x1, y1, depth]`. */
  bounds: [number, number, number, number, number];
  /** Worn on both limbs (`parts` are one of them): alone, it is drawn as a pair this far from the middle, else 0. */
  pair: number;
}

/** The item tier of an item level. */
export function tierOf(ilvl: number): number {
  let tier = 0;
  const from = content.ITEM_TIER_ILVL;
  for (let i = 0; i < from.length; i++) if (ilvl >= (from[i] as number)) tier = i;
  return Math.min(tier, TIERS - 1);
}

/** The rarity class of an item (`rarity` 0..4 as the wire and the REST views carry it). */
export function rarityClass(rarity: number, unique: number): number {
  const set = unique >= 0 ? (content.UNIQUE_ART[unique]?.set ?? -1) : -1;
  return set >= 0 ? RarityClass.set : Math.max(0, Math.min(4, rarity));
}

/** The parts of an item, or null for a row this build's content does not have. */
export function itemArt(ref: ItemRef): ItemArt | null {
  const unique = ref.unique >= 0 ? content.UNIQUE_ART[ref.unique] : undefined;
  if (ref.unique >= 0 && !unique) return null;
  const base = content.ITEM_BASE_ART[unique ? unique.base : ref.base];
  if (!base) return null;
  const form = FORMS[base.form];
  const tier = Math.max(0, Math.min(TIERS - 1, ref.tier));
  const parts = form.build(tier);
  if (unique) parts.push(...MARKS[unique.mark](...form.mark));
  if (parts.length > MAX_PARTS) parts.length = MAX_PARTS;
  const bounds: ItemArt['bounds'] = [Infinity, Infinity, -Infinity, -Infinity, 0];
  for (const p of parts) {
    const b = partBounds(p);
    bounds[0] = Math.min(bounds[0], b[0]);
    bounds[1] = Math.min(bounds[1], b[1]);
    bounds[2] = Math.max(bounds[2], b[2]);
    bounds[3] = Math.max(bounds[3], b[3]);
    bounds[4] = Math.max(bounds[4], b[4]);
  }
  // Fixed spacing, so that a tier's wider ornaments do not push the pair apart and shrink it.
  const limbs = form.hold === Hold.hands || form.hold === Hold.legs || form.hold === Hold.feet;
  const pair = limbs ? 0.115 : 0;
  return { parts, hold: form.hold, tip: form.tip ?? null, tint: unique ? unique.tint : base.tint, bounds, pair };
}

// ---- An avatar's appearance (`EntityInfo` gear, rb_sim_netcode `zone/appearance.rs`) ----------------------------

/** Pieces of an appearance: weapon, offhand, helm, chest, gloves, legs, boots. */
export const GEAR_PIECES = 7;
export const NO_PIECE = 0xffff;

export interface WornPiece extends ItemRef {
  rarity: number;
}

/** One piece word, or null for an empty slot. */
export function decodePiece(word: number): WornPiece | null {
  if (word === NO_PIECE) return null;
  const row = word & 0x1ff;
  const unique = (word & 0x200) !== 0;
  return {
    base: unique ? -1 : row,
    unique: unique ? row : -1,
    tier: (word >> 10) & 7,
    rarity: (word >> 13) & 7,
  };
}
