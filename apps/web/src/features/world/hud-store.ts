// What the pencil HUD shows, as signals (procedural-rpg src/ui/store.ts, MIT, THIRD_PARTY_NOTICES.md). The demo game
// writes them today; a network client can write the same ones. Values are primitives, so writing an unchanged value
// does not re-render anything: a frame writes every field and the HUD only redraws what changed.
import { signal } from '@preact/signals';

export type Screen = 'title' | 'game';

export interface Toast {
  id: number;
  title: string;
  sub: string;
  seconds: number;
}

/** One hotbar button. */
export interface SlotDef {
  /** Bound key, shown on the tab above the slot. */
  key: string;
  title: string;
  /** SVG markup. */
  icon: string;
  locked: boolean;
}

export const SLOT_COUNT = 8;

/** A short badge on a skill slot (companion orders, mmo.md §15.17): the pack fanned out or closed in, or how many of
 *  a roster are drawn. Built once by whoever writes it. */
export interface SlotTag {
  text: string;
  tone: 'out' | 'in' | 'count';
}

/** No badge. */
export const SLOT_TAG_NONE: SlotTag = { text: '', tone: 'count' };

export const hud = {
  screen: signal<Screen>('title'),
  name: signal(''),
  level: signal(1),
  gold: signal(0),
  hp: signal(1),
  maxHp: signal(1),
  mana: signal(0),
  maxMana: signal(1),
  /** The class resource's look (#205): a fill starts empty and casts add to it, a pool is spent. */
  resFill: signal(false),
  /** Its bar colour, a CSS colour. */
  resColor: signal('#4f86b4'),
  /** A line on the bar at this fraction (the Cyborg's Throttle), 0 for none. */
  resMark: signal(0),
  /** 0 calm, 1 near the overflow, 2 overflowing (Overheat). */
  resHot: signal(0),
  /** The pool is drying right now: Wet Ink left idle (`features/mmo/classes/gloss/gloss-fx.ts`). */
  resDry: signal(false),
  /** Wet Ink the Sketch-Guard's standing soldiers hold back from the maximum (`features/mmo/classes/gloss/gloss-guard.ts`). */
  resHeld: signal(0),
  /** The resource's name (aria label), and the bar's tooltip for each `resHot`, resolved once. */
  resName: signal(''),
  resTitles: signal<readonly [string, string, string]>(['', '', '']),
  /** The overflow status's name, shown in place of the numbers while it lasts. */
  resHotName: signal(''),
  /** Signs beside the resource bar (`features/mmo/opening-signs.ts`): the openings the hero could take now, and
   *  whether a shot loaded by running waits to be fired. */
  resOpenings: signal(0),
  resLoaded: signal(false),
  /** 0..1, two decimals. */
  xp: signal(0),
  low: signal(false),
  /** The hero is in a fight: a live monster targeted near, or a hit given or taken a moment ago (the touch Talk button dims). */
  fight: signal(false),
  /** Empty when there is no target. */
  targetName: signal(''),
  targetLevel: signal(0),
  /** The target is another player: its frame offers the player menu. */
  targetPlayer: signal(false),
  /** A monster target's rank (0 common, 1 elite, 2 boss): the colour of its name and bar. */
  targetRank: signal(0),
  /** 0..1, three decimals. */
  targetHp: signal(1),
  /** A monster behind a barrier: blows take that first, and its health stands still. */
  targetWarded: signal(false),
  place: signal(''),
  clock: signal(''),
  slots: signal<readonly SlotDef[]>([]),
  /** Per slot 0..1 of the cooldown left, two decimals. */
  cool: Array.from({ length: SLOT_COUNT }, () => signal(0)),
  /** Per slot the stack count, or -1 for none. */
  count: Array.from({ length: SLOT_COUNT }, () => signal(-1)),
  /** Per slot the resource a cast asks for (its cost, or the least a spender needs), 0 for none. */
  cost: Array.from({ length: SLOT_COUNT }, () => signal(0)),
  /** Per slot: the resource cannot pay the cost. */
  dry: Array.from({ length: SLOT_COUNT }, () => signal(false)),
  /** Per slot: its cooldown has just ended (the ready flash). */
  ready: Array.from({ length: SLOT_COUNT }, () => signal(false)),
  /** Per slot: a combo or upgrade proc to point at. */
  proc: Array.from({ length: SLOT_COUNT }, () => signal(false)),
  /** Per slot its badge. */
  tag: Array.from({ length: SLOT_COUNT }, () => signal<SlotTag>(SLOT_TAG_NONE)),
  /** Briefly pressed (key or click), for the pressed look. */
  fired: Array.from({ length: SLOT_COUNT }, () => signal(false)),
  toast: signal<Toast | null>(null),
  /** The menu button whose sheet is open ('' none), and those with something new (space separated). */
  menuOn: signal(''),
  menuAlert: signal(''),
};

let toastId = 0;

export function showToast(title: string, sub = '', seconds = 4): void {
  hud.toast.value = { id: ++toastId, title, sub, seconds };
}

/** Rounds to `step` so a signal only changes when the drawn value would. */
export const quant = (v: number, step: number): number => Math.round(v / step) * step;
