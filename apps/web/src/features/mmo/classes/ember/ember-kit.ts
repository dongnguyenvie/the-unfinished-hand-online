// What the three parts of the Emberwright's branches share (docs/content/skill-effects.md §4.11): what the zone lends
// them, what the own hero's resource and switches say, and the shape of a part. `ember-fx.ts` puts them together.
import type { FxOpts, PencilEntity, PencilView, SkillCastFx } from '@repo/renderer-three/pencil';

import type { Cue } from '../../branch-fx';
import type { EmberMark, EmberMarks, MarkNews } from './ember-marks';
import type { Foes } from '../../target-pick';

/** Element numbers, as events and the content write them. */
export const FIRE = 1;
export const FROST = 2;
export const STORM = 3;

export interface EmberHost {
  readonly view: PencilView;
  readonly slots: readonly (PencilEntity | null)[];
  /** The live monsters in view this frame. */
  readonly foes: Foes;
  /** The own bar: a `SKILLS` row a slot, -1 for an empty one. */
  readonly bar: Int32Array;
  /** A player the hero may be hurt by, as far as the client can tell. */
  enemy(slot: number): boolean;
  /** The statuses on the figure in a slot, as the frame being drawn has them: bit `i` is `STATUS_KEYS` row `i`, the
   * first 16 rows only (`ZEntity.status`). */
  status(slot: number): number;
  readonly cue: Cue;
}

/** The own hero's life, Heat and resource switches (mmo.md §15.14), as the last owner frame told them. */
export interface EmberOwner {
  tick: number;
  hz: number;
  hp: number;
  maxHp: number;
  heat: number;
  maxHeat: number;
  /** The Barrier held, in life (the Kiln's glaze). */
  barrier: number;
  /** An Overheat that holds (the Kiln): the casts that burned in it, -1 without one. */
  hotCasts: number;
  /** Permafrost: the element changes it takes to Freeze, 0 without it. */
  target: number;
  /** The changes counted. */
  count: number;
  /** The element of the last cast that counted, -1 none. */
  element: number;
  /** The tick the count is lost at, 0 without one. */
  windowEnd: number;
  /** The tick the Freeze may fall again, 0 when it may. */
  readyEnd: number;
  /** Vented Heat that waits for a cast of another element than `ventElement` (-1 none). */
  vent: number;
  ventElement: number;
}

export const newOwner = (): EmberOwner => ({
  tick: 0,
  hz: 20,
  hp: 1,
  maxHp: 1,
  heat: 0,
  maxHeat: 0,
  barrier: 0,
  hotCasts: -1,
  target: 0,
  count: 0,
  element: -1,
  windowEnd: 0,
  readyEnd: 0,
  vent: 0,
  ventElement: -1,
});

/** What the parts read and write. One object for all of them, made once. */
export interface EmberContext {
  readonly host: EmberHost;
  readonly marks: EmberMarks;
  /** The effects' time of the frame being drawn, or of the last one drawn: events between frames are timed by it. */
  now: number;
  /** The own avatar's slot. */
  ownId: number;
  /** The own main branch (`BRANCHES` row), -1 without one. */
  branch: number;
  readonly owner: Readonly<EmberOwner>;
  /** The own value of a param its learned nodes change on any skill (`stillRod`, `coefTriangle`), else 0. */
  learned(key: string): number;
  /** `skill`'s params with the own hero's learned enhancement and upgrade. */
  params(skill: number): Readonly<Record<string, number>>;
  /** The shared particle options, filled: `fx.spawn` takes them at once. */
  options(size: number, life: number, color: FxOpts['color']): FxOpts;
}

/**
 * One branch's drawing and sounds. Every method is optional but `reset` and `draw`. Nothing may allocate in `draw`, in
 * `owner` or in an event: records and arrays are made in the constructor.
 */
export interface EmberPart {
  /** A new place: nothing of the old one is left. */
  reset(): void;
  /** One frame, after the view has packed its particles: `hero` is the player's own figure. */
  draw(hero: PencilEntity, time: number): void;
  /** One owner frame; `was` is the one before. */
  owner?(now: Readonly<EmberOwner>, was: Readonly<EmberOwner>): void;
  /** A mark of this branch was laid, told, moved, or is gone. */
  mark?(m: EmberMark, news: MarkNews): void;
  /** Before an avatar's cast is drawn: a part may move it (a zone that goes down on a nib). */
  aim?(c: SkillCastFx, skill: number, key: string, fork: number): void;
  /** Any avatar's cast of skill row `skill`, content key `key`, fork 0, 1 `:a` or 2 `:b`. */
  cast?(c: SkillCastFx, skill: number, key: string, fork: number): void;
  /** A blow of avatar `actor` (0xffff: a monster's) on slot `other`. */
  struck?(actor: number, other: number, element: number, dot: boolean, value: number): void;
  /** A Blast of avatar `actor`. True when it is drawn here whole. */
  blast?(actor: number, x: number, z: number, r: number, element: number): boolean;
  /** One jump of a Chain of avatar `actor`, onto slot `other` (0xffff: a place). True when it is drawn here whole. */
  chain?(actor: number, x: number, z: number, ax: number, az: number, other: number): boolean;
  /** Avatar `actor` evaded: a wind-up of theirs is gone. */
  evade?(actor: number): void;
  /** The own bar's slot of `skill` has something ready for it: it glows. `ready`: off cooldown. Asked every frame. */
  glows?(skill: number, ready: boolean): boolean;
  /** The number over that slot, -1 (or 0) for none. Asked every frame. */
  badge?(skill: number): number;
  /** Whether a cast of `skill` would do nothing now, so the slot is dimmed. Asked every frame. */
  blocked?(skill: number): boolean;
}
