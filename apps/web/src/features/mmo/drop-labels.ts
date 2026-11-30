// Name labels over the drops on the ground, through the loot filter (loot-filter.ts, issue 193, client.md §10.4). One
// pooled node per entity slot, like the avatar plates: a label's words are built when its drop's `EntityInfo` arrives
// or the filter changes, and a frame only writes the transforms that moved (`place`). Labels that would cover each other
// are stacked upwards. They take no pointer: a click still lands on the item's figure.
import { content } from '@repo/contract';
import {
  rarityClass,
  RarityClass,
  type PencilEntity,
  type PencilView,
  type ScreenPoint,
} from '@repo/renderer-three/pencil';
import { effect } from '@preact/signals';

import { t } from '../../shared/i18n';
import type { ContentText } from '../../shared/i18n/content-text';
import { place, type Placed } from '../world/place';
import { lootSettings, minRarity } from './loot-filter';

/** The payload kinds of a drop (the low byte of its zone action word); 2 is a material. */
const GOLD = 0;
const ITEM = 1;
/** A tonic: no label. Its figure is enough, and with a full belt it sits at the hero's feet (it is not taken). */
const TONIC = 3;
/** Drops farther than this from the hero have no label (m). */
const RANGE = 18;
/** The most labels a frame places; legendary, unique and set ones are placed past it too. */
const MAX_LABELS = 32;
/** For stacking, a label's height and, per character, its width (CSS px): estimates, so no layout is read. */
const LINE = 22;
const CHAR_W = 7;
const PAD_W = 18;
/** The width of the tick CSS puts before a usable item's name. */
const MARK_W = 14;
const RARITY_CLASS = ['common', 'magic', 'rare', 'legendary', 'unique', 'set'] as const;

interface LabelNode extends Placed {
  el: HTMLDivElement;
  halfW: number;
  /** The payload kind the words were built for; -1: build them again. */
  built: number;
  /** The frame that last showed it; -1 while hidden. */
  frame: number;
}

export class DropLabels {
  private readonly nodes: (LabelNode | undefined)[] = [];
  private readonly live: LabelNode[] = [];
  private readonly at: ScreenPoint = { x: 0, y: 0, w: 0 };
  /** Per slot, the drop's `EntityInfo`: `def` is -1 until it arrives. */
  private readonly def: Int32Array;
  /** Gold or a material's count; an item's unique row + 1. */
  private readonly amount: Uint32Array;
  /** The rarity class of an item. */
  private readonly cls: Uint8Array;
  /** Where this frame's labels stand: x, y (CSS px) and half width, to stack the next one above them. */
  private readonly taken = new Float32Array(MAX_LABELS * 2 * 3);
  private count = 0;
  private frame = 0;
  private min = 0;
  private markUsable = true;
  private readonly classBit: number;
  private readonly stop: () => void;

  constructor(
    private readonly view: PencilView,
    private readonly root: HTMLElement,
    private readonly words: ContentText,
    slots: number,
    heroClass: string,
  ) {
    this.def = new Int32Array(slots).fill(-1);
    this.amount = new Uint32Array(slots);
    this.cls = new Uint8Array(slots);
    const row = (content.CLASS_KEYS as readonly string[]).indexOf(heroClass);
    this.classBit = row < 0 ? 0 : 1 << row;
    this.stop = effect(() => {
      const s = lootSettings.value;
      this.min = minRarity(s.show);
      this.markUsable = s.markUsable;
      for (const n of this.live) n.built = -1;
    });
  }

  /** The `EntityInfo` of the drop in `slot`. */
  info(slot: number, def: number, level: number, rarity: number, amount: number): void {
    this.def[slot] = def;
    this.amount[slot] = amount;
    this.cls[slot] = level > 0 ? rarityClass(rarity, amount - 1) : 0;
    const n = this.nodes[slot];
    if (n) n.built = -1;
  }

  /** Another entity took `slot`. */
  forget(slot: number): void {
    this.def[slot] = -1;
    const n = this.nodes[slot];
    if (n) n.built = -1;
  }

  begin(): void {
    this.frame++;
    this.count = 0;
  }

  /** Places the label of the drop in `slot`, of payload `kind`, unless the filter hides it. */
  show(slot: number, e: PencilEntity, kind: number, playerX: number, playerZ: number): void {
    const def = this.def[slot] as number;
    if (def < 0 || kind === TONIC) return;
    const cls = this.cls[slot] as number;
    if (kind === ITEM && cls < this.min) return;
    if (this.count >= MAX_LABELS && !(kind === ITEM && cls >= RarityClass.legendary)) return;
    if (this.count * 3 >= this.taken.length) return;
    const dx = e.x - playerX;
    const dz = e.z - playerZ;
    if (dx * dx + dz * dz > RANGE * RANGE) return;
    const s = this.at;
    if (!this.view.project(e.x, e.y + 0.7, e.z, s)) return;
    if (s.x < -0.05 || s.x > 1.05 || s.y < -0.05 || s.y > 1.05) return;
    const n = this.nodes[slot] ?? this.build(slot);
    if (n.built !== kind) this.write(slot, n, kind);
    if (n.frame < 0) n.el.style.visibility = '';
    n.frame = this.frame;
    const size = this.view.renderer.size;
    const x = s.x * size.cssW;
    let y = s.y * size.cssH;
    const taken = this.taken;
    // Upwards past every label in the way; each move can meet an earlier one, so look again from the first.
    for (let i = 0; i < this.count; i++) {
      const o = i * 3;
      const ty = taken[o + 1] as number;
      if (Math.abs(y - ty) < LINE - 0.5 && Math.abs(x - (taken[o] as number)) < n.halfW + (taken[o + 2] as number)) {
        y = ty - LINE;
        i = -1;
      }
    }
    const o = this.count * 3;
    taken[o] = x;
    taken[o + 1] = y;
    taken[o + 2] = n.halfW;
    this.count++;
    place(n.el, n, x, y);
  }

  /** Hides the labels this frame did not place. */
  end(): void {
    for (let i = 0; i < this.live.length; i++) {
      const n = this.live[i] as LabelNode;
      if (n.frame >= 0 && n.frame !== this.frame) {
        n.frame = -1;
        n.el.style.visibility = 'hidden';
      }
    }
  }

  dispose(): void {
    this.stop();
    for (const n of this.live) n.el.remove();
    this.live.length = 0;
    this.nodes.length = 0;
  }

  private write(slot: number, n: LabelNode, kind: number): void {
    n.built = kind;
    const def = this.def[slot] as number;
    const amount = this.amount[slot] as number;
    let words: string;
    let cls = 'np loot';
    if (kind === ITEM) {
      const rank = this.cls[slot] as number;
      const unique = amount > 0 ? content.UNIQUE_KEYS[amount - 1] : undefined;
      words = this.name(unique ? `unique.${unique}` : `item_base.${content.ITEM_BASE_KEYS[def] ?? ''}`);
      cls += ` r-${RARITY_CLASS[rank] ?? 'common'}`;
      if (this.markUsable && ((content.ITEM_BASE_CLASSES[def] ?? 0) & this.classBit) !== 0) cls += ' usable';
    } else if (kind === GOLD) {
      words = t('mmo.loot.gold', { n: amount });
      cls += ' gold';
    } else {
      const name = this.name(`material.${content.MATERIAL_KEYS[def] ?? ''}`);
      words = amount > 1 ? `${name} ×${amount}` : name;
      cls += ' material';
    }
    n.el.className = cls;
    n.el.textContent = words;
    const mark = cls.endsWith(' usable') ? MARK_W : 0;
    n.halfW = (words.length * CHAR_W + PAD_W + mark) / 2;
  }

  private name(key: string): string {
    return this.words[`${key}.name`] ?? key;
  }

  private build(slot: number): LabelNode {
    const el = this.root.appendChild(document.createElement('div'));
    el.style.visibility = 'hidden';
    const n: LabelNode = { el, px: Number.NaN, py: Number.NaN, halfW: 0, built: -1, frame: -1 };
    this.nodes[slot] = n;
    this.live.push(n);
    return n;
  }
}
