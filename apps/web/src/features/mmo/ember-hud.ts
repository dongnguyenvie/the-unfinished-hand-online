// What an Emberwright must read in a fight, for the plate under the own frame (ember-ui.tsx). Each branch's part writes
// its own signal, and only when something a player can see in it changed: a whole new object then, none in a frame.
import { signal } from '@preact/signals';

/** The Kiln, while its door is shut (an Overheat that holds). */
export interface KilnHud {
  /** The casts that burned in this Overheat. */
  casts: number;
  /** The percent of life the next cast burns, and the seconds casts still burn nothing (0: they burn). */
  burn: number;
  safe: number;
  /** The percent a Vent now adds to its damage, and whether the casts' part of it is the most it can be. */
  vent: number;
  full: boolean;
  /** The casts a Vent needs before they add anything, while there are fewer; else 0. */
  from: number;
  /** Life is near the share the door gives way at, and that share in percent. */
  low: boolean;
  floor: number;
  /** The next cast burns life down to that share. */
  last: boolean;
}
export const kilnHud = signal<KilnHud | null>(null);

/** Frost-Ink: the changes of element counted toward the Freeze. */
export interface TemperHud {
  count: number;
  target: number;
  /** The element of the last cast that counted (1 fire, 2 frost, 3 storm), -1 none. */
  last: number;
  /** The next change of element freezes. */
  ready: boolean;
  /** One change is left to count, but the Freeze may not fall yet: that change would be lost. */
  held: boolean;
  /** Tenths of the window left to change in, 0 without a count. */
  window: number;
  /** Seconds until the Freeze may fall again, 0 when it may. */
  cooling: number;
}
export const temperHud = signal<TemperHud | null>(null);

/** Frost-Ink: vented Heat that waits for a cast of another element than `element`. */
export interface VentHud {
  pct: number;
  element: number;
}
export const ventHud = signal<VentHud | null>(null);

/** Storm-Nib: the own nibs in the ground. */
export interface NibHud {
  /** Tenths of each nib's time left, the older first; 0 where there is none. */
  first: number;
  second: number;
  /** 0 fewer than two, 1 the pair is joined, 2 too far apart to join. */
  pair: number;
  /** The percent Ruled Bolt gains for standing still, when it is ready and gains it now; else 0. */
  steady: number;
  /** Living Storm: 0 without it or with fewer than two nibs, 1 Heat is building, 2 near the top. */
  triangle: number;
}
export const nibHud = signal<NibHud | null>(null);

export function clearEmberHud(): void {
  if (kilnHud.peek()) kilnHud.value = null;
  if (temperHud.peek()) temperHud.value = null;
  if (ventHud.peek()) ventHud.value = null;
  if (nibHud.peek()) nibHud.value = null;
}
