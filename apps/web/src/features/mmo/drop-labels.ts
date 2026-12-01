// Name labels over the drops on the ground, through the loot filter (loot-filter.ts, issue 193, client.md §10.4). One
// pooled node per entity slot, like the avatar plates: a label's words are built when its drop's `EntityInfo` arrives,
// its group changes or the filter changes, and a frame only writes the transforms that moved (`place`). Drops of one
// kind lying close together share a label with a count (`drop-groups.ts`, issue 238), and gold, materials and tonics
// within the server's magnet have none: they are on their way in.
//
// A label shows by itself for `SHOW_FOR` seconds after its drop was first seen (a drop that joins a group starts that
// time again), then fades out (`FADE`, a CSS opacity transition: a frame writes the opacity only when it changes).
// Past that it shows while the player asks for labels: holds the key (`held`, set by the zone), has the touch toggle
// on, or the mouse is on a drop of the group (`hover`, client.md §10.4, issue 303). The "always" setting keeps every
// label on. Labels that would cover each other are stacked upwards. They take no pointer: a click still lands on the
// item's figure.
// A drop with a minute left (`EXPIRING`, drop lifetimes in docs/decisions.md) blinks while its label shows. The hero's
// own rare or better item about to go is told once in a toast and keeps its label shown (blinking) whatever the label
// setting, so the warning is never about a label nobody can see.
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
import { showToast } from '../world/hud-store';
import type { ContentText } from '../../shared/i18n/content-text';
import { place, type Placed } from '../world/place';
import { DropGroups, KIND_ITEM, LOOT_MAGNET, type DropGroup } from './drop-groups';
import { DropTimes, labelFading, labelShown, type LabelMode } from './drop-visibility';
import { lootSettings, minRarity, touchLabels } from './loot-filter';

/** The payload kinds of a drop (the low byte of its zone action word). */
const GOLD = 0;
const MATERIAL = 2;
/** Drops farther than this from the hero have no label (m). */
const RANGE = 18;
/** The drops a frame gathers before they are grouped; past it a drop has no label. */
const SEEN = 256;
/** The most labels a frame places; legendary, unique and set ones are placed past it too. */
const MAX_LABELS = 32;
/** For stacking, a label's height and, per character, its width (CSS px): estimates, so no layout is read. */
const LINE = 22;
const CHAR_W = 7;
const PAD_W = 18;
/** The width of the tick CSS puts before a usable item's name. */
const MARK_W = 14;
const RARITY_CLASS = ['common', 'magic', 'rare', 'legendary', 'unique', 'set'] as const;
/** Frames between two "about to vanish" toasts (about 10 s at 60 fps). */
const WARN_GAP = 600;

interface LabelNode extends Placed {
  el: HTMLDivElement;
  halfW: number;
  /** The payload kind the words were built for; -1: build them again. */
  built: number;
  /** The amount the words were built for: a group's sum, or its number of drops. */
  sum: number;
  /** The frame that last showed it; -1 while hidden. */
  frame: number;
  /** Whether it carries the `fading` class. */
  fade: boolean;
  /** The time its showing ends (s): the latest first-seen drop of its group + SHOW_FOR. */
  until: number;
  /** Whether its opacity style is 1; a frame writes the style only when this changes. */
  shown: boolean;
}

export class DropLabels {
  private readonly nodes: (LabelNode | undefined)[] = [];
  private readonly live: LabelNode[] = [];
  private readonly at: ScreenPoint = { x: 0, y: 0, w: 0 };
  /** This frame's drops in view, folded into groups in `end`. */
  private readonly groups = new DropGroups(SEEN);
  private readonly one: DropGroup = { slot: 0, kind: 0, amount: 0, n: 0, sx: 0, sy: 0 };
  /** Per slot, the drop's `EntityInfo`: `def` is -1 until it arrives. */
  private readonly def: Int32Array;
  /** Gold or a material's count; an item's unique row + 1. */
  private readonly amount: Uint32Array;
  /** The rarity class of an item. */
  private readonly cls: Uint8Array;
  /** 1 while the drop in the slot has a minute or less left. */
  private readonly fading: Uint8Array;
  /** 1 while the drop in the slot is the hero's own rare or better item with a minute or less left: its label shows. */
  private readonly warn: Uint8Array;
  private warnedAt = -WARN_GAP;
  private readonly times: DropTimes;
  /** Per group this frame, the latest first-seen time of its drops. */
  private readonly latest: Float64Array = new Float64Array(SEEN).fill(-1);
  /** Where this frame's labels stand: x, y (CSS px) and half width, to stack the next one above them. */
  private readonly taken = new Float32Array(MAX_LABELS * 2 * 3);
  private count = 0;
  private frame = 0;
  private now = 0;
  private min = 0;
  private markUsable = true;
  private mode: LabelMode = 'auto';
  /** The touch menu's Labels row is on (client.md §10.4): every label shows. */
  private touch = false;
  /** The group of the hovered drop this frame, or -1. */
  private hoverGroup = -1;
  private hoverSlot = -1;
  private readonly classBit: number;
  private readonly stop: () => void;

  /** True while the show-labels key is held: every label in view shows then. */
  held = false;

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
    this.fading = new Uint8Array(slots);
    this.warn = new Uint8Array(slots);
    this.times = new DropTimes(slots);
    const row = (content.CLASS_KEYS as readonly string[]).indexOf(heroClass);
    this.classBit = row < 0 ? 0 : 1 << row;
    this.stop = effect(() => {
      const s = lootSettings.value;
      this.min = minRarity(s.show);
      this.markUsable = s.markUsable;
      this.mode = s.labels;
      this.touch = touchLabels.value;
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
    this.fading[slot] = 0;
    this.warn[slot] = 0;
    this.times.forget(slot);
    const n = this.nodes[slot];
    if (n) {
      n.built = -1;
      n.until = 0;
    }
  }

  /** The drop in `slot` is under the mouse this frame (-1: none): its group's label shows. */
  hover(slot: number): void {
    this.hoverSlot = slot;
  }

  /** Starts a frame at `now` (s, the zone's clock). */
  begin(now: number): void {
    this.frame++;
    this.now = now;
    this.count = 0;
    this.groups.reset();
  }

  /** Notes the drop in `slot`, of payload `kind`, for this frame, unless the filter hides it or the server is
   * already drawing it in. `end` groups the noted drops and places their labels. `expiring`: a minute or less left;
   * `mine`: a personal drop. */
  show(
    slot: number,
    e: PencilEntity,
    kind: number,
    expiring: boolean,
    mine: boolean,
    playerX: number,
    playerZ: number,
  ): void {
    const def = this.def[slot] as number;
    if (def < 0) return;
    const fade = expiring ? 1 : 0;
    const worth = expiring && mine && kind === KIND_ITEM && (this.cls[slot] as number) >= RarityClass.rare;
    this.warn[slot] = worth ? 1 : 0;
    if (this.fading[slot] !== fade) {
      this.fading[slot] = fade;
      if (worth && this.frame - this.warnedAt >= WARN_GAP) {
        this.warnedAt = this.frame;
        showToast(t('mmo.loot.fading'), t('mmo.loot.fadingHint'), 4);
      }
    }
    if (kind === KIND_ITEM) {
      if ((this.cls[slot] as number) < this.min) return;
    } else {
      // The server's magnet: gold, materials and tonics this close fly to the hero now.
      const mx = e.x - playerX;
      const mz = e.z - playerZ;
      if (mx * mx + mz * mz <= LOOT_MAGNET * LOOT_MAGNET) return;
    }
    const dx = e.x - playerX;
    const dz = e.z - playerZ;
    if (dx * dx + dz * dz > RANGE * RANGE) return;
    const s = this.at;
    if (!this.view.project(e.x, e.y + 0.7, e.z, s)) return;
    if (s.x < -0.05 || s.x > 1.05 || s.y < -0.05 || s.y > 1.05) return;
    this.times.see(slot, this.now);
    this.groups.push(slot, kind, def, this.amount[slot] as number, e.x, e.z, s.x, s.y);
  }

  /** Groups this frame's drops, places a label per group, and hides the labels it did not place. */
  end(): void {
    const total = this.groups.gather();
    this.foldTimes(total);
    const size = this.view.renderer.size;
    const taken = this.taken;
    const held = this.held || this.touch;
    const mode = this.mode;
    const now = this.now;
    for (let g = 0; g < total; g++) {
      const grp = this.groups.group(g, this.one);
      const slot = grp.slot;
      const kind = grp.kind;
      const legendary = kind === KIND_ITEM && (this.cls[slot] as number) >= RarityClass.legendary;
      if (this.count >= MAX_LABELS && !legendary) continue;
      if (this.count * 3 >= taken.length) break;
      const n = this.nodes[slot] ?? this.build(slot);
      const until = n.until;
      const asked = held || this.hoverGroup === g;
      const want = labelShown(until, now, asked, mode) || this.warn[slot] === 1;
      // A hidden label is left out: not placed, so the loop below hides it after its fade.
      if (!want && !labelFading(until, now)) continue;
      if (want !== n.shown) {
        n.shown = want;
        if (want) n.el.style.visibility = '';
        n.el.style.opacity = want ? '1' : '0';
      }
      if (n.built !== kind || n.sum !== grp.amount) this.write(slot, n, kind, grp.amount, grp.n);
      const fade = this.fading[slot] === 1;
      if (n.fade !== fade) {
        n.fade = fade;
        n.el.classList.toggle('fading', fade);
      }
      n.frame = this.frame;
      const x = grp.sx * size.cssW;
      let y = grp.sy * size.cssH;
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
    for (let i = 0; i < this.live.length; i++) {
      const n = this.live[i] as LabelNode;
      if (n.frame >= 0 && n.frame !== this.frame) {
        n.frame = -1;
        n.el.style.visibility = 'hidden';
        // A label that faded out is at opacity 0; one that went out of view while shown is not, so reset it for
        // the next time it shows, which would otherwise fade it in from 0.
        if (n.shown) {
          n.shown = false;
          n.el.style.opacity = '0';
        }
      }
    }
    this.hoverGroup = -1;
    this.hoverSlot = -1;
  }

  /**
   * Per group, the latest time one of its drops was first seen becomes its label's show-until time; and the group of
   * the hovered drop is found. One pass over the pushed drops, nothing allocated.
   */
  private foldTimes(total: number): void {
    const latest = this.latest;
    for (let g = 0; g < total; g++) latest[g] = -1;
    const pushed = this.groups.pushedCount;
    const hoverSlot = this.hoverSlot;
    for (let i = 0; i < pushed; i++) {
      const g = this.groups.groupAt(i);
      const slot = this.groups.slotAt(i);
      latest[g] = this.times.latest(slot, latest[g] as number);
      if (slot === hoverSlot) this.hoverGroup = g;
    }
    for (let g = 0; g < total; g++) {
      const n = this.nodes[this.groups.group(g, this.one).slot];
      if (n) n.until = DropTimes.until(latest[g] as number);
    }
  }

  dispose(): void {
    this.stop();
    for (const n of this.live) n.el.remove();
    this.live.length = 0;
    this.nodes.length = 0;
  }

  /** `amount` is the group's summed amount, `n` the drops in it. */
  private write(slot: number, n: LabelNode, kind: number, amount: number, drops: number): void {
    n.built = kind;
    n.sum = amount;
    const def = this.def[slot] as number;
    let words: string;
    let cls = 'np loot';
    if (kind === KIND_ITEM) {
      const rank = this.cls[slot] as number;
      const unique = amount > 0 ? content.UNIQUE_KEYS[amount - 1] : undefined;
      words = this.name(unique ? `unique.${unique}` : `item_base.${content.ITEM_BASE_KEYS[def] ?? ''}`);
      cls += ` r-${RARITY_CLASS[rank] ?? 'common'}`;
      if (this.markUsable && ((content.ITEM_BASE_CLASSES[def] ?? 0) & this.classBit) !== 0) cls += ' usable';
    } else if (kind === GOLD) {
      words = t('mmo.loot.gold', { n: amount });
      cls += ' gold';
    } else if (kind === MATERIAL) {
      const name = this.name(`material.${content.MATERIAL_KEYS[def] ?? ''}`);
      words = amount > 1 ? t('mmo.loot.count', { name, n: amount }) : name;
      cls += ' material';
    } else {
      const name = t('mmo.loot.tonic');
      words = drops > 1 ? t('mmo.loot.count', { name, n: drops }) : name;
    }
    n.el.className = cls;
    n.fade = false;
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
    el.style.opacity = '0';
    const n: LabelNode = {
      el,
      px: Number.NaN,
      py: Number.NaN,
      halfW: 0,
      built: -1,
      sum: -1,
      frame: -1,
      until: 0,
      shown: false,
      fade: false,
    };
    this.nodes[slot] = n;
    this.live.push(n);
    return n;
  }
}
