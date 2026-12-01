// The loot filter (issue 193, docs/specs/client.md §10.4): which drops get a ground label, whether the labels hide
// by themselves (issue 303), and which labels are marked as usable by the hero's class. It changes the labels only:
// figures, beams, minimap marks, drop sounds, clicks and the server's pick-up rules are the same whatever it hides.
// Per device, never per account and never sent.
import { signal } from '@preact/signals';
import { RarityClass } from '@repo/renderer-three/pencil';
import { LABEL_MODES, type LabelMode } from './drop-visibility';

/** The lowest gear rarity that keeps its label: every one, magic and better, or rare and better. */
export type LootShow = 'all' | 'magic' | 'rare';
export const LOOT_SHOWS: readonly LootShow[] = ['all', 'magic', 'rare'];

export interface LootSettings {
  show: LootShow;
  /** Marks a gear label the hero's class can use. On by default. */
  markUsable: boolean;
  /** How long labels show: by themselves for a while after a drop (`auto`, the default), always, or only on demand. */
  labels: LabelMode;
}

const KEY = 'mmo.loot.v1';
const DEFAULT_LOOT: LootSettings = { show: 'all', markUsable: true, labels: 'auto' };

function load(): LootSettings {
  try {
    const p = JSON.parse(localStorage.getItem(KEY) ?? '{}') as {
      show?: unknown;
      markUsable?: unknown;
      labels?: unknown;
    };
    return {
      show: LOOT_SHOWS.includes(p.show as LootShow) ? (p.show as LootShow) : DEFAULT_LOOT.show,
      markUsable: p.markUsable !== false,
      labels: LABEL_MODES.includes(p.labels as LabelMode) ? (p.labels as LabelMode) : DEFAULT_LOOT.labels,
    };
  } catch {
    return { ...DEFAULT_LOOT };
  }
}
export const lootSettings = signal<LootSettings>(load());

/** The touch menu's Labels row (issue 303): on while the player holds it on, so every drop in view shows its label,
 * as the Alt key does on a desktop. For this page only, never stored. */
export const touchLabels = signal(false);

export function setLootSettings(next: LootSettings): void {
  lootSettings.value = next;
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    // Private mode
  }
}

/** The lowest `RarityClass` of gear that `show` labels. Legendary, unique and set are above every choice. */
export function minRarity(show: LootShow): number {
  return show === 'rare' ? RarityClass.rare : show === 'magic' ? RarityClass.magic : RarityClass.common;
}
