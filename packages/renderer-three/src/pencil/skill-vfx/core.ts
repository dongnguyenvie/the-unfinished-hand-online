// Shared types, stamp builders and behaviour defaults for skill VFX recipes (docs/content/skill-effects.md §3).
import { FX_COLORS, type FxType } from '../pencil-fx';
import type { Vec3 } from '../pencil-types';

const { GOLD, WHITE, DUST, LEAFY, OCHRE } = FX_COLORS;

export const DEG = Math.PI / 180;

/** Where a mark goes: on the caster, on the aim point, or along the line from the caster toward it. */
export type At = 'self' | 'aim' | 'line';

export interface Stamp {
  shape: FxType;
  at: At;
  /** Half size in world units (half width for a line); 0 takes the skill's radius, and below 0 that many radii. */
  size: number;
  life: number;
  color?: Vec3;
  /** Length of a line; 0 reaches to the aim point. */
  len?: number;
  /** Metres toward the aim at which a `line` mark starts (without a length: where it is); past the aim for `aim`. */
  ahead?: number;
  /** Metres across the line toward the aim. */
  side?: number;
  /** Radians an upright mark is turned; for a `word`, its hand (0 loop, 1 caret, 2 block). */
  rot?: number;
  /** Metres an upright mark falls, down to `up`, over its life. */
  fall?: number;
  /** Drawn for the player's own hero only. */
  own?: boolean;
  /** Drawn for other heroes only: the player's own Words are resource-fx.ts's held quads. */
  others?: boolean;
  /** Radians the mark is turned off the aim, about the caster: one ray of a fan. */
  turn?: number;
  /** Height over the ground of an upright mark; a mark without it lies on the ground. */
  up?: number;
  /** A mark that stays on the caster (on the struck monster for an on-hit stamp); on the target for an `aim` mark. */
  follow?: boolean;
  spin?: number;
  /** Milliseconds after its phase starts. */
  t?: number;
  /** A fan on the ground: half its angle in radians (`tornpage`). */
  fan?: number;
  /** Growth of the half size, metres a second. */
  grow?: number;
  alpha?: number;
  /** How many times as high as wide an upright mark is; it then stands on its height (a pillar). */
  tall?: number;
  /**
   * A held mark (§3.2): drawn complete for `life`, the time the skill's content lasts, and ended early by the caster's
   * next cast that holds marks of its own.
   */
  held?: boolean;
  /** Sent from the caster toward the aim: it moves for the flight and its `life` is not read. */
  fly?: boolean;
  /** A short light where it is drawn. */
  light?: boolean;
}

/** A stamp's `life` that lasts until the release (a wind-up mark). */
export const UNTIL_RELEASE = -1;

export interface Scatter {
  shape: FxType;
  at: At;
  count: number;
  size: number;
  color?: Vec3;
  /** Start radius around the point (along the line for a line). */
  spread: number;
  rise: number;
  out: number;
  gravity: number;
  life: number;
  /** Milliseconds after its phase starts. */
  t?: number;
  /** Where the caster is when it comes due, not where the cast was made. */
  follow?: boolean;
}

export interface Phase {
  stamps: readonly Stamp[];
  scatter?: Scatter;
}

export interface Pulse {
  stamps: readonly Stamp[];
  scatter?: Scatter;
  /** Milliseconds after the release at which it starts (0) and ends. */
  from?: number;
  to: number;
  every?: number;
  /** A `line` of a pulse points at the cast's aim point, not at the caster. */
  atAim?: boolean;
  /** Critical hits only. */
  crit?: boolean;
}

/** Strokes at each Blast of the caster's of the skill's element, from `from` to `to` ms after the release. */
export interface Falls extends Phase {
  /** `aim` is where the blast is. */
  from: number;
  to: number;
}

/** Strokes around each of the caster's companions: `self` is the companion, and the aim the cast's. */
export interface PackFx {
  /** At the cast, and at the release. */
  wind?: Phase;
  release?: Phase;
  /** The aim is the caster instead: a `line` points back at the Tamer. */
  home?: boolean;
  /** The first companion only. */
  solo?: boolean;
}

/** What a trap draws when the sim springs it. */
export interface Sprung {
  /** Its `aim` is where the trap went off. */
  stamps: readonly Stamp[];
  /** Metres across the aim at which the cast laid its traps. */
  sides: readonly number[];
  /** Milliseconds the traps stay armed. */
  to: number;
  /** For other heroes only: it ends their held Word. */
  others?: boolean;
}

export interface SkillFxRecipe {
  /** At the cast, drawn while the hero winds up. */
  wind?: Phase;
  /** At the release, the cast's hit delay. */
  release: Phase;
  /** At the aim point, once what was sent has travelled there. */
  impact?: Phase;
  /** On each monster the caster strikes around the release, drawn at the monster (`self`). */
  onHit?: Phase;
  /** While a lasting skill lasts: on the monsters it strikes, a few every `every` ms. */
  pulse?: Pulse;
  pack?: PackFx;
  sprung?: Sprung;
  falls?: Falls;
  /** Milliseconds from the release to the blow of a leap that takes longer than the on-hit window. */
  lands?: number;
  /** Camera shake at the release, own hero only. */
  shake?: number;
  /** Milliseconds from the release to the shake, for a blast that lands later. */
  shakeAt?: number;
  /** What each jump of the cast's Chain events draws, in place of an arc in the cast's element colour. */
  chain?: Chain;
}

/** A line from one struck figure to the next: its shape, half width, life and colour. */
export interface Chain {
  shape: FxType;
  size: number;
  life: number;
  color: Vec3;
  /**
   * Milliseconds from the release it also marks the jumps that come after later casts: The Red Pen, whose basics each
   * send a free Redline.
   */
  held?: number;
}

/** A recipe that is all release. */
const now = (release: Phase): SkillFxRecipe => ({ release });

export const flat = (shape: FxType, at: At, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at,
  size,
  life,
  color,
});
export const line = (shape: FxType, len: number, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at: 'line',
  size,
  len,
  life,
  color,
});
export const upright = (shape: FxType, at: At, size: number, life: number, up: number, color?: Vec3): Stamp => ({
  shape,
  at,
  size,
  life,
  up,
  color,
});
export const worn = (shape: FxType, size: number, life: number, up: number, color?: Vec3): Stamp => ({
  shape,
  at: 'self',
  size,
  life,
  up,
  follow: true,
  color,
});
export const scatter = (
  shape: FxType,
  at: At,
  count: number,
  color?: Vec3,
  spread = 0.4,
  rise = 1.6,
  out = 1.4,
  gravity = 3,
  size = 0.15,
  life = 0.55,
): Scatter => ({ shape, at, count, size, color, spread, rise, out, gravity, life });

type More = Partial<Stamp>;
/** `n` radii of the skill, for a stamp's size. */
export const radii = (n: number): number => -n;
export const more = (s: Stamp, m: More): Stamp => ({ ...s, ...m });
/** A mark on the ground that stays with the caster. */
export const under = (shape: FxType, size: number, life: number, color?: Vec3): Stamp =>
  more(flat(shape, 'self', size, life, color), { follow: true });
export const held = (s: Stamp): Stamp => more(s, { held: true });
/** An upright mark `tall` times as high as wide, standing on the ground at `at`. */
export const pillar = (at: At, size: number, life: number, tall: number, color?: Vec3): Stamp =>
  more(upright('beam', at, size, life, size * tall, color), { tall });
/** The same mark turned to each of `turns` degrees off the aim. */
export const spread = (s: Stamp, turns: readonly number[]): Stamp[] => turns.map((deg) => more(s, { turn: deg * DEG }));
/** A mark on the line toward the aim, `ahead` metres out. */
export const out = (shape: FxType, ahead: number, size: number, life: number, color?: Vec3): Stamp => ({
  shape,
  at: 'line',
  ahead,
  size,
  life,
  color,
});

export const BEHAVIOR: Record<string, SkillFxRecipe> = {
  melee: now({ stamps: [flat('slash', 'self', 2, 0.3)] }),
  projectile: now({ stamps: [upright('burst', 'self', 0.42, 0.18, 1.3)], scatter: scatter('spark', 'self', 5) }),
  nova: now({ stamps: [flat('shock', 'self', 0, 0.55)] }),
  blast: now({ stamps: [flat('mark', 'aim', 0, 0.8)] }),
  zone: now({ stamps: [flat('zone', 'aim', 0, 1.1)] }),
  dash: now({
    stamps: [line('lane', 6, 0.7, 0.45)],
    scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18),
  }),
  leap: now({
    stamps: [flat('ring', 'aim', 0, 0.6)],
    scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18),
  }),
  buff: now({ stamps: [flat('sigil', 'self', 1.4, 0.9)], scatter: scatter('spark', 'self', 6, GOLD) }),
  heal: now({
    stamps: [flat('ring', 'self', 1.6, 0.5)],
    scatter: scatter('heal', 'self', 7, LEAFY, 0.6, 1.1, 0, 0, 0.16, 0.9),
  }),
  barrier: now({ stamps: [worn('hex', 1.25, 0.9, 0.9)] }),
  chain: now({ stamps: [upright('burst', 'aim', 0.6, 0.25, 1)], scatter: scatter('spark', 'aim', 7) }),
  trap: now({ stamps: [flat('mark', 'aim', 0, 0.9)] }),
  inscribe: now({ stamps: [flat('mark', 'aim', 0, 0.9), flat('asterisk', 'aim', 1, 0.9)] }),
  mark: now({ stamps: [flat('sigil', 'aim', 1.2, 0.9)] }),
  beam: now({ stamps: [line('lane', 8, 0.7, 0.5)] }),
  // The aim of a swap is where its partner stood: both ends are marked.
  swap: now({
    stamps: [flat('loop', 'self', 1.1, 0.5), flat('loop', 'aim', 1.1, 0.5)],
    scatter: scatter('puff', 'self', 5, DUST, 0.5, 0.6, 0.9, 0, 0.18),
  }),
  command: now({ stamps: [line('streak', 3, 0.12, 0.3)] }),
  summon: now({
    stamps: [flat('dashring', 'aim', 0.8, 0.5)],
    scatter: { ...scatter('puff', 'aim', 5, OCHRE, 0.5, 0.6, 0.9, 0, 0.18), t: 150 },
  }),
  rally: now({ stamps: [{ ...flat('ring', 'self', 0.6, 0.6, OCHRE), grow: 4 }] }),
};

/** A guide ring on the aim point. */
export const aimRing = (life: number, color: Vec3, size = 0): Stamp => flat('dashring', 'aim', size, life, color);
/** The "!" over a Taunted foe. */
export const BANG = worn('bang', 0.35, 0.9, 2.4, WHITE);
/** Dust thrown up around a point. */
export const dustUp = (at: At, count: number): Scatter => scatter('puff', at, count, DUST, 0.7, 0.7, 1.3, 0, 0.18, 0.5);
/** Chips and ash flakes flung up around a point. */
export const flakes = (at: At, count: number, color: Vec3, rise = 3): Scatter =>
  scatter('bit', at, count, color, 0.6, rise, 1.8, 4, 0.12, 0.7);
